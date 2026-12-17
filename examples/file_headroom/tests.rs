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
    let q = grant(&now, &now, &now, 5);
    assert_eq!(q.reserve, 250);
    assert_eq!(q.extra[&4], 875);
    assert_eq!(q.extra[&1], 524);
    assert_eq!(q.extra[&2] + q.extra[&3], 351);
    for rule in 0..6 {
        let q = grant(&now, &now, &now, rule);
        assert_eq!(q.reserve + q.extra.values().sum::<i64>(), 2000);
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
        assert!(needs(&h[t].files, &h[t + 1].files, &h[3].files).is_empty());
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
    for r in 0..6 {
        let q = grant(&parent, &parent, &parent, r);
        let b = bill(&parent, &parent, &q, &q, &needs(&parent, &new, &end));
        assert_eq!((b[0].durable_short, b[0].temp_short), (16, 120));
        assert_eq!(b[2].temp_short, 136);
        assert_eq!((b[0].unused, b[3].unused, b[3].moves), (896, 0, 0));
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
    for r in 0..6 {
        assert_eq!(
            grant(&h[1].files, &h[0].files, &h[0].files, r),
            grant(&k[1].files, &k[0].files, &k[0].files, r)
        );
    }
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
