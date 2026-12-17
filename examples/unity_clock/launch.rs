//! A one-shot table of (signed ticks, displacement at launch) per epoch.
use super::receipt::{live, record};
use morph::ring::Plastic;
use std::sync::atomic::AtomicU64;

type Move = (i8, Plastic);

struct Epoch<'a> {
    origin: Plastic,
    moves: &'a [Move],
    events: AtomicU64,
}

// Admission bounds every intermediate, including the transported displacement.
fn shift(mut x: Plastic, ticks: i32) -> Plastic {
    let step = if ticks < 0 {
        Plastic::checked_div_rho
    } else {
        Plastic::checked_mul_rho
    };
    for _ in 0..ticks.unsigned_abs() {
        x = step(x).unwrap();
    }
    x
}

impl<'a> Epoch<'a> {
    fn new(origin: Plastic, moves: &'a [Move]) -> Option<Self> {
        if moves.len() > u32::BITS as usize {
            return None;
        }
        // Each step at most doubles the coefficient sup norm. Divide the
        // budget first so even a rejected table cannot overflow the check.
        let ticks = moves.iter().map(|m| u32::from(m.0.unsigned_abs())).sum();
        let room = (i128::MAX as u128).checked_shr(ticks).unwrap_or(0);
        let norm = |x: Plastic| x.0.into_iter().map(i128::unsigned_abs).max().unwrap();
        let mut left = room.checked_sub(norm(origin))?;
        for &(_, d) in moves {
            left = left.checked_sub(norm(d))?;
        }
        Some(Self {
            origin,
            moves,
            events: AtomicU64::new(0),
        })
    }

    fn event(&self, id: usize, withdraw: bool) -> Option<(u64, u64)> {
        self.moves.get(id)?;
        let bit = if withdraw { id + 32 } else { id };
        Some(record(&self.events, 1 << bit))
    }

    // Plain bitset baseline: reconstruct from the immutable launch table.
    fn point(&self, snapshot: u64) -> (i32, Plastic) {
        let mut active = live(snapshot);
        let (mut k, mut x) = (0, self.origin);
        while active != 0 {
            let (ticks, d) = self.moves[active.trailing_zeros() as usize];
            k += i32::from(ticks);
            x = x.checked_add(d).unwrap();
            active &= active - 1;
        }
        (k, shift(x, k))
    }

    // A local observation at the returned cut, never a shared point to write back.
    fn transport(&self, (before, after): (u64, u64)) -> (i32, Plastic) {
        let (k, x) = self.point(before);
        let changed = live(before) ^ live(after);
        if changed == 0 {
            return (k, x);
        }
        let (ticks, d) = self.moves[changed.trailing_zeros() as usize];
        let n = i32::from(ticks);
        if live(after) & changed == 0 {
            let y = shift(x, -n).checked_sub(shift(d, k - n)).unwrap();
            (k - n, y)
        } else {
            let y = shift(x, n).checked_add(shift(d, k + n)).unwrap();
            (k + n, y)
        }
    }
}

const ZERO: Plastic = Plastic([0, 0, 0]);
const ONE: Plastic = Plastic([1, 0, 0]);
const RHO: Plastic = Plastic([0, 1, 0]);

#[test]
fn every_event_from_every_cut_matches_replaying_the_survivors() {
    let moves = [(1, ONE), (2, ZERO), (-1, RHO)];
    // These 64 cuts include withdrawal before issue. Checking all outgoing
    // edges covers arbitrary prefixes and retries, not only permutations.
    for posted in 0_u64..8 {
        for retired in 0_u64..8 {
            let prefix = posted | (retired << 32);
            for id in 0..moves.len() {
                for withdraw in [false, true] {
                    let epoch = Epoch::new(ONE, &moves).unwrap();
                    record(&epoch.events, prefix);
                    let cuts = epoch.event(id, withdraw).unwrap();
                    let bit = 1_u64 << id;
                    let expected = prefix | if withdraw { bit << 32 } else { bit };
                    assert_eq!(cuts, (prefix, expected));
                    let changed = if withdraw {
                        posted & bit != 0 && retired & bit == 0
                    } else {
                        (posted | retired) & bit == 0
                    };
                    assert_eq!(live(cuts.0) != live(cuts.1), changed);
                    assert_eq!(epoch.transport(cuts), epoch.point(cuts.1));
                }
            }
        }
    }
}

#[test]
fn a_later_clock_step_moves_the_displacement_too() {
    let epoch = Epoch::new(ONE, &[(1, ONE), (2, ZERO)]).unwrap();
    epoch.event(0, false).unwrap();
    let both = epoch.event(1, false).unwrap();
    let undo = epoch.event(0, true).unwrap();
    let (_, x) = epoch.transport(both); // Still reads the old cut after withdrawal.
    assert_eq!(x, Plastic([2, 2, 0]));
    let survivor = Plastic([0, 0, 1]);
    assert_eq!(epoch.transport(undo), (2, survivor));
    let naive = x.checked_div_rho().unwrap().checked_sub(ONE).unwrap();
    assert_eq!(naive, Plastic([-1, 0, 2]));
    assert_ne!(naive, survivor);

    // In the fixed chart, adding one after two ticks is a different move.
    let other = Epoch::new(ONE, &[(1, ONE), (2, ZERO)]).unwrap();
    other.event(1, false).unwrap();
    assert_eq!(other.transport(other.event(0, false).unwrap()), (3, x));
    let fixed = shift(survivor.checked_add(ONE).unwrap(), 1);
    assert_eq!(fixed, Plastic([1, 2, 0]));
    assert_ne!(fixed, x);
}

#[test]
fn equal_points_and_clocks_disagree_on_the_next_named_withdrawal() {
    let moves = [(0, shift(ONE, 3)), (0, ONE), (0, RHO)];
    let a = Epoch::new(ZERO, &moves).unwrap();
    let b = Epoch::new(ZERO, &moves).unwrap();
    a.event(0, false).unwrap();
    b.event(1, false).unwrap();
    b.event(2, false).unwrap();
    let left = a.event(0, true).unwrap();
    let right = b.event(0, true).unwrap();
    assert_eq!(a.point(left.0), b.point(right.0));
    assert_eq!(a.transport(left), (0, ZERO));
    assert_eq!(b.transport(right), (0, Plastic([1, 1, 0])));
}

#[test]
fn reject_before_publication_and_keep_the_last_pair_of_bits_independent() {
    assert!(Epoch::new(ZERO, &[(0, ONE); 33]).is_none());
    let max = Plastic([i128::MAX, 0, 0]);
    assert!(Epoch::new(max, &[(0, ONE)]).is_none());
    assert!(Epoch::new(ONE, &[(i8::MIN, ZERO)]).is_none());
    assert!(Epoch::new(Plastic([i128::MIN, 0, 0]), &[]).is_none());
    let epoch = Epoch::new(ZERO, &[(0, ONE); 32]).unwrap();
    assert_eq!(epoch.event(32, false), None);
    assert_eq!(epoch.event(31, false), Some((0, 1 << 31)));
    let cut = epoch.event(31, true).unwrap();
    assert_eq!(cut.1, (1 << 31) | (1 << 63));
    assert_eq!(epoch.transport(cut), (0, ZERO));
}
