//! Whole parent turns, two eligible children. Only the referee keeps totals.
use super::{Credit, Share, check_path};

const D: u64 = 16;
const UNIT: i64 = (D * D) as i64;
const CAP: i64 = 3 * UNIT / 4;
const WORST: i64 = CAP + UNIT / 2 - D as i64;

type Offer = (u64, u64, u64); // offered units, parent and child numerators over D

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Split {
    parent: Credit,
    due: i16, // nominal A less issued A in 1/256 turns
}

const START: Split = Split {
    parent: Credit::EVEN,
    due: 0,
};

impl Split {
    fn issue(self, (units, p, q): Offer) -> Option<([u64; 2], Self)> {
        // Project the parent first. Commit neither grant if the scaled
        // computation refuses. This test host admits only fractions on its grid.
        let share = Share::of(p, D.checked_sub(p)?)?;
        if q > D {
            return None;
        }
        let (turns, parent) = self.parent.grant(units, share);
        let increment = i64::try_from(units).ok()?.checked_mul((p * q) as i64)?;
        let available = increment.checked_add(CAP + i64::from(self.due))?;
        let a = (available / UNIT).min(i64::try_from(turns).ok()?);
        let due = i16::try_from(available - a * UNIT - CAP).unwrap();
        Some(([a as u64, turns - a as u64], Self { parent, due }))
    }
}

fn prefixes(tape: &[Offer]) -> [i64; 2] {
    let mut state = START;
    let mut issued = [0; 2];
    let mut target = [0; 2];
    let mut error = [0; 2];
    for &(m, p, q) in tape {
        let old = issued;
        let (grant, next) = state.issue((m, p, q)).unwrap();
        for i in 0..2 {
            issued[i] += grant[i] as i64;
            target[i] += (m * p * [q, D - q][i]) as i64;
            error[i] = target[i] - issued[i] * UNIT;
            assert!((-CAP..=WORST).contains(&error[i]));
        }
        let total = (target[0] + target[1] + UNIT / 2) / UNIT;
        assert_eq!(issued[0] + issued[1], total);
        let bounds = [0, 1].map(|i| (target[i] + CAP) / UNIT);
        let low = old[0].max(total - bounds[1]);
        let high = (total - old[1]).min(bounds[0]);
        assert!(low <= high);
        assert_eq!(issued[0], high);
        assert_eq!(i64::from(next.due), error[0]);
        state = next;
    }
    error
}

// Independent two-release game. Adversary chooses any dyadic pair
// totalling at most one; dispatcher sees it and chooses every legal split.
fn game(grid: i64, debt: [i64; 2], left: u8) -> i64 {
    let loss = debt[0].abs().max(debt[1].abs());
    if left == 0 {
        return loss;
    }
    let mut worst = loss;
    for y in 0..=grid {
        for z in 0..=grid - y {
            let [a, b] = [debt[0] + y, debt[1] + z];
            let turns = (a + b + grid / 2) / grid;
            let best = (0..=turns)
                .map(|i| game(grid, [a - i * grid, b - (turns - i) * grid], left - 1))
                .min()
                .unwrap();
            worst = worst.max(best);
        }
    }
    worst
}

#[test]
fn nested_grant_causal_bound() {
    for grid in [4, 8, 16] {
        assert_eq!(game(grid, [0, 0], 2), 5 * grid / 4 - 1);
    }
    let offers = (0..=D).flat_map(|p| (0..=D).map(move |q| (1, p, q)));
    for first in offers.clone() {
        for second in offers.clone() {
            prefixes(&[first, second]);
        }
    }
    // First release rounds up and A wins. Send the next almost-unit to B.
    let half = D / 2;
    assert_eq!(prefixes(&[(1, half, half), (1, D - 1, 0)]), [-CAP, WORST]);
    let (one, parent) = Credit::EVEN.grant(1, Share::of(1, 1).unwrap());
    let (none, closing) = parent.grant(1, Share::of(u64::MAX, 1).unwrap());
    assert_eq!((one, none, closing.bits()), (1, 0, u64::MAX));
    prefixes(&[
        (0, D, D),
        (8, 0, D),
        (7, D, half),
        (3, D - 1, 1),
        (1, half, 0),
    ]);
    assert_eq!(START.issue((u64::MAX, D, D)), None);
}

#[test]
fn nested_grant_restart_keeps_unpaid_nominal_work() {
    let quarter = D / 4;
    let (nothing, owed) = START.issue((1, quarter, D)).unwrap();
    let (_, other) = START.issue((1, quarter, 0)).unwrap();
    assert_eq!(nothing, [0, 0]);
    assert_eq!(owed.parent, other.parent);
    let saved = (owed.parent.bits(), owed.due);
    let restored = Split {
        parent: Credit::from_bits(saved.0),
        due: saved.1,
    };
    let offer = (1, quarter, 0);
    assert_eq!(restored.issue(offer), owed.issue(offer));
    assert_eq!(restored.issue(offer).unwrap().0, [1, 0]);
    assert_eq!(other.issue(offer).unwrap().0, [0, 1]);
}

#[test]
fn nested_grant_zero_weight_is_not_a_permission() {
    let phase = [0, 4, 0, 4, 0, 4, 0, 4].map(|q| (1, [2, q]));
    let local = check_path([0; 2], &phase, None);
    // When only the positive-weight child is eligible the split is forced.
    // Never install the unrestricted proposal under this contract.
    let mut parent = Credit::EVEN;
    let mut legal = [0; 2];
    for (_, [_, q]) in phase {
        let (n, next) = parent.grant(1, Share::of(1, 1).unwrap());
        legal[usize::from(q == 0)] += n;
        parent = next;
    }
    assert_eq!((legal, local.issued, local.nominal), ([0, 4], 0, 32));
    assert_eq!(
        prefixes(&phase.map(|(m, [p, q])| (m, p * D / 4, q * D / 4))),
        [0, 0]
    );
    // Fixed full parent, quarter A. Ordinary nested rounding is closer.
    let fixed = check_path([0; 2], &[(1, [4, 1])], None);
    assert_eq!((fixed.issued, fixed.nominal), (0, 4));
    assert_eq!(prefixes(&[(1, D, D / 4)]), [-CAP, CAP]);
}
