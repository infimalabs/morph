//! A label selects one causal policy, not one particular future.
use super::*;

#[path = "notice_blocks.rs"]
mod blocks;

const TAPES: usize = 4;
type Colors = [usize; TAPES];

fn color(edges: &[u8; TAPES], colors: &mut Colors, next: usize, limit: usize) -> bool {
    if next == TAPES {
        return true;
    }
    for label in 0..limit {
        if (0..next).any(|i| edges[next] & (1 << i) != 0 && colors[i] == label) {
            continue;
        }
        colors[next] = label;
        if color(edges, colors, next + 1, limit) {
            return true;
        }
    }
    false
}

fn conflicts<const N: usize>(
    family: &[[Offer; N]; TAPES],
    h: usize,
    bound: i64,
) -> Option<[u8; TAPES]> {
    let rows = family.map(seal);
    let mut edges = [0; TAPES];
    for i in 0..TAPES {
        assign(&rows[i], bound).ok()?;
        for j in 0..i {
            if compile(&[family[i], family[j]], &[rows[i], rows[j]], h, bound).is_none() {
                edges[i] |= 1 << j;
            }
        }
    }
    Some(edges)
}

// Independent decoder: try all assignments, testing each class by branching
// over literal legal splits. Cache by class, without consulting any pairs.
fn census<const N: usize>(family: &[[Offer; N]; TAPES], h: usize, bound: i64) -> Option<usize> {
    let feasible: [bool; 1 << TAPES] = std::array::from_fn(|set| {
        let members: Vec<_> = (0..TAPES)
            .filter(|i| set & (1 << i) != 0)
            .map(|i| &family[i])
            .collect();
        literal(&members, h, 0, 0).is_some_and(|peak| peak <= bound)
    });
    (1..=TAPES).find(|&count| {
        (0..count.pow(TAPES as u32)).any(|mut code| {
            let mut sets = [0; TAPES];
            for i in 0..TAPES {
                sets[code % count] |= 1 << i;
                code /= count;
            }
            sets.into_iter().all(|s| feasible[s])
        })
    })
}

fn check<const N: usize>(family: [[Offer; N]; TAPES], h: usize, bound: i64) -> Option<usize> {
    let expected = census(&family, h, bound);
    let Some(edges) = conflicts(&family, h, bound) else {
        assert_eq!(expected, None);
        return None;
    };
    let mut labels = [0; TAPES];
    let size = (1..=TAPES).find(|&k| color(&edges, &mut labels, 0, k));
    assert_eq!(size, expected);
    for label in 0..size.unwrap() {
        let group: Vec<_> = (0..TAPES)
            .filter(|&i| labels[i] == label)
            .map(|i| family[i])
            .collect();
        let rows: Vec<_> = group.iter().copied().map(seal).collect();
        let policy = compile(&group, &rows, h, bound).unwrap();
        for tape in &group {
            let mut paid = 0;
            for (t, layer) in policy.iter().enumerate() {
                let a = layer[&tape[..N.min(t + 1 + h)]].grant(paid).unwrap();
                let book = Ledger::at(&tape[..=t]);
                let turns = book.paid - Ledger::at(&tape[..t]).paid;
                assert!((0..=turns).contains(&a) && legal(tape[t].3, a, turns - a));
                paid += a;
                assert!(book.error(paid) <= bound);
            }
        }
    }
    size
}

#[test]
fn nested_grant_notice_matches_literal_decoders() {
    let ends = [
        lock(false),
        lock(true),
        (2, 3, 1, Band(0, 1)),
        (1, 1, 3, Neither),
    ];
    for x in ends {
        for y in ends {
            let family = [
                [SPLIT, x, y],
                [SPLIT, x, lock(false)],
                [SPLIT, y, lock(true)],
                [FORCED, y, x],
            ];
            for h in 0..3 {
                for bound in [0, UNIT / 2, UNIT] {
                    check(family, h, bound);
                }
            }
        }
    }
    assert_eq!(check([[(1, D, 0, Neither)]; TAPES], 0, UNIT), None);
    // Distances two and one: each lock just visible removes one bit.
    let family =
        std::array::from_fn(|i| [SPLIT, FORCED, lock(i & 1 != 0), SPLIT, lock(i & 2 != 0)]);
    for (h, count) in [4, 2, 1].into_iter().enumerate() {
        assert_eq!(check(family, h, UNIT / 2), Some(count));
    }
}
