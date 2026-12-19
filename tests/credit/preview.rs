//! Plan on a public family. At issue time only a visible prefix is a key.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Choice {
    // Safe cumulative A after this decision, and the legal current split.
    lo: i64,
    hi: i64,
    low: i64,
    high: i64,
}

impl Choice {
    fn grant(self, paid: i64) -> Option<i64> {
        let take = self.low.max(self.lo - paid);
        (take <= self.high.min(self.hi - paid)).then_some(take)
    }
}

type Policy<'a, const N: usize> = [BTreeMap<&'a [Offer], Choice>; N];

fn compile<'a, const N: usize>(
    family: &'a [[Offer; N]],
    rows: &[[Release; N]],
    h: usize,
    error: i64,
) -> Option<Policy<'a, N>> {
    let mut plan: Policy<N> = std::array::from_fn(|_| BTreeMap::new());
    for t in (0..N).rev() {
        let end = N.min(t + 1 + h);
        for (tape, releases) in family.iter().zip(rows) {
            let row = releases[t];
            let (lo, hi) = row.interval(error);
            if row.low > row.high || lo > hi {
                return None;
            }
            let next = plan.get(t + 1).map(|p| p[&tape[..N.min(end + 1)]]);
            let here = plan[t].entry(&tape[..end]).or_insert(Choice {
                lo,
                hi,
                low: row.low,
                high: row.high,
            });
            if let Some(child) = next {
                here.lo = here.lo.max(child.lo - child.high);
                here.hi = here.hi.min(child.hi - child.low);
            }
            if here.lo > here.hi || (t == 0 && here.grant(0).is_none()) {
                return None;
            }
        }
    }
    Some(plan)
}

fn minimax<const N: usize>(family: &[[Offer; N]], h: usize) -> Option<(i64, Policy<'_, N>)> {
    let rows: Vec<_> = family.iter().copied().map(seal).collect();
    let mut high = rows
        .iter()
        .map(|t| t.iter().map(|r| r.turns).sum::<i64>())
        .max()?
        * UNIT
        + UNIT / 2;
    let mut low = 0;
    while low < high {
        let mid = (low + high) / 2;
        if compile(family, &rows, h, mid).is_some() {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    Some((low, compile(family, &rows, h, low)?))
}

// Independent policy trees: split by the announced prefix and enumerate
// every legal pair of grants. Recompute both debts from raw entitlements.
fn literal<const N: usize>(family: &[&[Offer; N]], h: usize, t: usize, paid: i64) -> Option<i64> {
    if t == N {
        return Some(0);
    }
    let end = N.min(t + 1 + h);
    let mut worst = 0;
    for (i, tape) in family.iter().enumerate() {
        let matches = |other: &&[Offer; N]| other[..end] == tape[..end];
        if family[..i].iter().any(matches) {
            continue;
        }
        let branch: Vec<_> = family[i..].iter().copied().filter(matches).collect();
        let book = Ledger::at(&tape[..=t]);
        let turns = book.paid - Ledger::at(&tape[..t]).paid;
        let best = (0..=turns)
            .filter(|&a| legal(tape[t].3, a, turns - a))
            .filter_map(|a| {
                literal(&branch, h, t + 1, paid + a).map(|e| e.max(book.error(paid + a)))
            })
            .min()?;
        worst = worst.max(best);
    }
    Some(worst)
}

fn audit_family<const N: usize>(family: &[[Offer; N]]) {
    let refs: Vec<_> = family.iter().collect();
    for h in 0..N {
        let found = minimax(family, h);
        assert_eq!(
            found.as_ref().map(|p| p.0),
            literal(&refs, h, 0, 0),
            "{family:?}, h={h}"
        );
        let Some((bound, plan)) = found else { continue };
        let mut peak = 0;
        for tape in family {
            let mut paid = 0;
            for (t, layer) in plan.iter().enumerate() {
                let choice = layer[&tape[..N.min(t + 1 + h)]];
                let a = choice.grant(paid).unwrap();
                let book = Ledger::at(&tape[..=t]);
                let turns = book.paid - Ledger::at(&tape[..t]).paid;
                assert!((0..=turns).contains(&a) && legal(tape[t].3, a, turns - a));
                paid += a;
                peak = peak.max(book.error(paid));
            }
        }
        assert_eq!(peak, bound);
    }
}

const SPLIT: Offer = (1, D, D / 2, Both);
const FORCED: Offer = (1, D, D, A);
fn lock(a: bool) -> Offer {
    (1, D, D / 2, if a { A } else { B })
}

#[test]
fn nested_grant_preview_matches_literal_policy_trees() {
    let menu = [
        SPLIT,
        (1, 1, 3, Neither),
        (2, 3, 1, Band(0, 1)),
        lock(true),
        lock(false),
        (1, D, 0, Neither),
    ];
    for x in menu {
        for y in menu {
            for z in menu {
                audit_family(&[[x, y, z], [x, y, lock(true)], [x, z, y], [z, x, y]]);
            }
        }
    }
    // A mandatory positive issue with no recipient defeats every preview.
    assert!(minimax(&[[SPLIT, (1, D, D, Neither)]], 1).is_none());
}

fn delayed<const N: usize>() {
    let family = [true, false].map(|last| {
        let mut tape = [FORCED; N];
        tape[0] = SPLIT;
        tape[N - 1] = lock(last);
        assert_eq!(minimum(&seal(tape)), Some(UNIT / 2));
        tape
    });
    assert_eq!(minimax(&family, N - 2).unwrap().0, UNIT);
    let (error, plan) = minimax(&family, N - 1).unwrap();
    assert_eq!(error, UNIT / 2);
    for (tape, required) in family.iter().zip([0, 1]) {
        assert_eq!(plan[0][tape.as_slice()].grant(0), Some(required));
    }
}

#[test]
fn nested_grant_preview_last_hidden_lock() {
    const LONG_SHIFT: usize = 64;
    delayed::<2>();
    delayed::<3>();
    delayed::<8>();
    delayed::<LONG_SHIFT>();
}

#[path = "preview_notice.rs"]
mod notice;

#[path = "notice_labels.rs"]
mod labels;
