use super::*;

fn tree(files: &[(usize, &str, i64)]) -> Tree {
    files
        .iter()
        .map(|&(id, path, bytes)| {
            (
                id,
                File {
                    path: path.into(),
                    bytes,
                },
            )
        })
        .collect()
}
#[test]
fn nested_entitlements_are_conserved_at_each_fork() {
    let now = tree(&[
        (1, "src/a.rs", 12000),
        (2, "src/x/b.rs", 4000),
        (3, "src/x/c.rs", 4000),
        (4, "tests/a.rs", 20000),
    ]);
    let round = grants(&now, &now, &now, headroom(&now), None);
    let q = &round[5];
    assert_eq!(q.reserve, 250);
    assert_eq!(q.extra[&4], 875);
    assert_eq!(q.extra[&1], 524);
    assert_eq!(q.extra[&2] + q.extra[&3], 351);
    for q in round {
        assert_eq!(q.reserve + q.pool + q.extra.values().sum::<i64>(), 2000);
    }
}
#[test]
fn exact_rename_carries_identity_and_split_has_no_duplicate_demand() {
    let rows = "@a\n:000000 100644 0 aa A\tsrc/start.rs\n@b\n:100644 100644 aa aa R100\tsrc/start.rs\tsrc/moved.rs\n@c\n:100644 100644 aa bb M\tsrc/moved.rs\n:000000 100644 0 cc A\tsrc/piece.rs\n@d\n:100644 000000 bb 0 D\tsrc/moved.rs";
    let sizes = [("aa".into(), 80), ("bb".into(), 30), ("cc".into(), 50)].into();
    let h = history::decode(rows, &sizes);
    assert_eq!(h[1].files[&1].path.as_ref(), "src/moved.rs");
    assert_eq!(size(&h[1].files, 1), 80);
    for t in 0..3 {
        let mut demand = needs(&h[t].files, &h[t + 1].files, &h[3].files);
        assert_eq!(demand.iter().map(|n| n.bytes).sum::<i64>(), [0, 50, 0][t]);
        deduct_shrink(
            &mut demand,
            (mass(&h[t + 1].files) - mass(&h[t].files)).max(0),
        );
        assert!(demand.is_empty());
    }
    assert_eq!(mass(&h[3].files), 50);
    assert!(!h[3].files.contains_key(&1));
}
#[test]
fn unseen_paths_share_only_reserve_and_transient_bytes_do_not_displace_retained_ones() {
    let parent = tree(&[(1, "src/a.rs", 100)]);
    let new = tree(&[
        (1, "src/a.rs", 100),
        (2, "src/b.rs", 200),
        (3, "tests/t.rs", 200),
    ]);
    let end = tree(&[
        (1, "src/a.rs", 100),
        (2, "src/b.rs", 80),
        (3, "tests/t.rs", 0),
    ]);
    for q in grants(&parent, &parent, &parent, headroom(&parent), None) {
        let b = bill(&parent, &parent, &q, &q, &needs(&parent, &new, &end));
        assert_eq!((b[0].durable_short, b[0].temp_short), (16, 120));
        assert_eq!(b[2].temp_short, 136);
        assert_eq!(b[0].unused + b[3].unused, 896);
        assert_eq!((b[3].moves, b[3].requests), (0, 2));
    }
}
#[test]
fn later_sizes_change_the_score_not_the_grant() {
    let prefix =
        "@first\n:000000 100644 0 a A\tsrc/x.rs\n@second\n:100644 100644 a b M\tsrc/x.rs\n";
    let sizes = [
        ("a".into(), 16000),
        ("b".into(), 17000),
        ("c".into(), 54000),
    ]
    .into();
    let run = |suffix| history::decode(&format!("{prefix}{suffix}"), &sizes);
    let h = run("@small\n:100644 100644 b a M\tsrc/x.rs");
    let k = run("@big\n:100644 100644 b c M\tsrc/x.rs");
    let previous = measured::prepare(&h[..1], headroom(&h[0].files), None);
    for length in 1..=2 {
        let cap = headroom(&h[length - 1].files);
        assert_eq!(
            measured::prepare(&h[..length], cap, Some(&previous)),
            measured::prepare(&k[..length], cap, Some(&previous))
        );
    }
    let small = replay(&h).next().unwrap().1[STICKY];
    let big = replay(&k).next().unwrap().1[STICKY];
    assert_eq!((small.durable_short, small.temp_short), (0, 104));
    assert_eq!((big.durable_short, big.temp_short), (104, 0));
    assert_eq!(needs(&h[0].files, &h[1].files, &h[2].files)[0].lasting, 0);
    assert_eq!(
        needs(&k[0].files, &k[1].files, &k[2].files)[0].lasting,
        1000
    );
}

#[test]
fn quota_changes_cost_something_even_when_a_split_creates_no_demand() {
    let h = fixture();
    let mut rows = replay(&h);
    let (_, rename) = rows.next().unwrap();
    let (_, split) = rows.next().unwrap();
    let (_, grow) = rows.next().unwrap();
    let (_, birth) = rows.next().unwrap();
    // Initial grants are in place. The rename leaves them unchanged for the split.
    assert_eq!(rename[0].moves, 0);
    assert_eq!((split[0].moves, split[0].demand), (0, 0));
    // The following decision moves 350 out of the four old quotas and
    // 350 into the split-off path. The shortage charge alone is 17,600.
    assert_eq!((grow[0].moves, grow[0].priced()), (700, 18_300));
    // Budget rises by 50, including 6 more bytes of reserve for new paths.
    assert_eq!((birth[0].moves, birth[0].priced()), (50, 22_066));
}

#[test]
fn a_deletion_can_mask_a_birth_larger_than_reserve() {
    let old = tree(&[(1, "src/retired.rs", 600), (2, "src/still.rs", 200)]);
    let now = tree(&[(2, "src/still.rs", 200), (3, "tests/born.rs", 500)]);
    let q = grants(&old, &old, &old, headroom(&old), None);
    let mut growth = needs(&old, &now, &now);
    for b in totals(&old, &old, &q, &q, &growth) {
        assert_eq!((b.demand, b.durable_short, b.unused), (500, 372, 896));
    }
    assert_eq!(mass(&now) - mass(&old), -100);
    deduct_shrink(&mut growth, 0);
    assert!(growth.is_empty());
    let next = grants(&now, &old, &old, headroom(&now), Some(&q));
    let b = totals(&now, &old, &next, &q, &growth);
    assert_eq!(b[0].moves, 896); // retire 448, install 448
    assert_eq!(b[POOL].moves, 0);
}

#[test]
fn a_cut_does_not_restart_sticky_and_pooling_costs_a_request() {
    let old = tree(&[(1, "src/a.rs", 10), (2, "src/b.rs", 20)]);
    let now = tree(&[(1, "src/a.rs", 10), (2, "src/b.rs", 20), (3, "src/c.rs", 1)]);
    let cap = headroom(&old);
    let open = grants(&old, &old, &old, cap, None);
    let cut = grants(&now, &old, &old, cap / 2, Some(&open));
    assert_eq!(cut[STICKY].extra[&1], 224);
    assert_eq!(cut[STICKY].extra[&3], 0);
    let restored = grants(&now, &old, &old, cap, Some(&cut));
    assert_eq!(restored[STICKY].extra[&3], 150);
    let mut child = now.clone();
    child.get_mut(&3).unwrap().bytes += 400;
    let b = totals(&now, &now, &restored, &cut, &needs(&now, &child, &child));
    assert_eq!((b[STICKY].moves, b[STICKY].durable_short), (512, 250));
    assert_eq!((b[POOL].requests, b[POOL].durable_short), (1, 0));
}
