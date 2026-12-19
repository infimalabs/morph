//! Three binary signs from the same suppliers, with a fixed set of bad domains.
use super::*;

#[path = "phase_block_tests.rs"]
mod block;
#[path = "phase_three_waves_tests.rs"]
mod three_waves;

type Triple = Order<3>;
const MENU: u16 = (1 << 9) - 1;
const XY: u16 = (1 << 5) - 1;
const BLOCK: Triple = [XY, XY, MENU ^ XY];
const DISPUTE: Triple = [1 << 3, 1 << 4, 0];
const FAULTS: u32 = 4;
const SEQUENTIAL: u32 = 3 * (FAULTS + 1) + FAULTS;
const EVEN: [usize; 4] = [0, 3, 5, 6];

fn conflicts(first: Triple, prefix: Triple) -> [u16; 8] {
    std::array::from_fn(|i| forced_bad(first, prefix, i as u8))
}

fn joined(left: Triple, right: Triple) -> Triple {
    std::array::from_fn(|i| left[i] | right[i])
}

// Enumerate every legal per-axis order. Ignoring the four antipodal
// pairs relaxes the lower bound; check them separately for sufficiency.
fn single_flips(first: Triple, bad: [u16; 8]) -> Triple {
    let spare = excluding(MENU, first);
    std::array::from_fn(|axis| {
        let rules = EVEN.map(|i| demand(bad[i], bad[i ^ (1 << axis)], FAULTS));
        buy_axis(spare[axis], rules).unwrap()
    })
}

fn separates_opposites(bad: [u16; 8], [x, y, z]: Triple) -> bool {
    EVEN.into_iter().all(|i| {
        let (fresh, need) = demand(bad[i], bad[i ^ 7], FAULTS);
        ((x | y | z) & fresh).count_ones() >= need
    })
}

fn optimum(t: u32) -> u32 {
    4 * t + 3 + 2 * t.saturating_sub(1) / 5
}

// Sorted counts x >= y >= z. Every witness is a legal corruption of 000.
fn witness(first @ [_, y, z]: Triple, t: u32, bound: u32) -> Triple {
    let n = first.map(u16::count_ones);
    let full = 2 * t + 1;
    if n[1] <= t || n[2] == full {
        return [0; 3];
    }
    if n[0] + n[1] + full >= bound {
        return [0, 0, keep(z, n[2].saturating_sub(t))];
    }
    let b = n[1] - t;
    if n[2] + b <= t {
        return [0, keep(y, b), 0];
    }
    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
        if first[i] | first[j] == source_mask(full) {
            continue;
        }
        let common = first[i] & first[j];
        let mut reply = [0; 3];
        reply[j] = keep(common, n[j].saturating_sub(t));
        reply[i] = keep(common ^ reply[j], n[i] - t);
        // A short second bank may not share enough suppliers for all flips.
        reply[i] |= keep(first[i] & !common, n[i] - t - reply[i].count_ones());
        return reply;
    }
    unreachable!("three full pair unions already force the single-axis bound")
}

// A multiset of source menus (including the empty menu) describes
// every first order up to source permutation. Never permute after replies.
fn openings(mut first: Triple, source: u32, start: u8, t: u32) -> usize {
    if source == 2 * t + 1 {
        if count(first) < optimum(t) {
            first.sort_by_key(|row| std::cmp::Reverse(row.count_ones()));
            for losses in 0..=t + 1 {
                let bound = if losses == 0 {
                    optimum(t)
                } else {
                    optimum(t).min(4 * t + 2 + losses)
                };
                if count(first) >= bound {
                    continue;
                }
                let reply = witness(first, t, bound);
                assert_eq!(joined(first, reply), first);
                let bad = conflicts(first, reply);
                assert!(bad[0].count_ones() <= t);
                let required = [1, 2, 4]
                    .into_iter()
                    .filter(|&i| losses == 0 || (bad[0] & bad[i]).count_ones() < losses)
                    .map(|i| demand(bad[0], bad[i], t).1)
                    .sum::<u32>();
                assert!(
                    count(first) + required >= bound,
                    "{first:?} {reply:?} {losses}"
                );
                if t == FAULTS && losses == 0 {
                    assert!(count(first) + count(single_flips(first, bad)) > SEQUENTIAL);
                }
            }
        }
        return 1;
    }
    (start..8)
        .map(|axes| {
            let add = observed(axes, [1 << source; 3]);
            let next = std::array::from_fn(|i| first[i] | add[i]);
            openings(next, source + 1, axes, t)
        })
        .sum()
}

#[test]
fn phase_purchase_corruptions_defeat_every_cheaper_two_wave_opening() {
    let shapes = [8, 120, 792, 3432, 11_440, 31_824, 77_520];
    for (t, expected) in shapes.into_iter().enumerate() {
        // C(2t+1+8-1,8-1) including the empty source menu.
        assert_eq!(openings([0; 3], 0, 0, t as u32), expected);
    }
}

#[test]
fn phase_purchase_twenty_covers_the_block() {
    let mut worst = 0;
    for prefix in replies(BLOCK) {
        let bad = conflicts(BLOCK, prefix);
        if bad.iter().all(|b| b.count_ones() > FAULTS) {
            continue;
        }
        let second = single_flips(BLOCK, bad);
        assert!(separates_opposites(bad, second));
        worst = worst.max(count(BLOCK) + count(second));
    }
    assert_eq!(worst, 20);
    for (prefix, extra) in [([0; 3], 5), (DISPUTE, 6)] {
        let second = single_flips(BLOCK, conflicts(BLOCK, prefix));
        assert_eq!(count(second), extra);
        assert!(literal_suffices(FAULTS, BLOCK, prefix, second));
        for i in 0..3 {
            let mut smaller = second;
            for source in 0..9 {
                if second[i] & (1 << source) != 0 {
                    smaller[i] = second[i] ^ (1 << source);
                    assert!(!literal_suffices(FAULTS, BLOCK, prefix, smaller));
                }
            }
        }
    }
}

#[test]
fn phase_purchase_two_axes_at_one_supplier_do_not_separate_antipodes() {
    let first = [source_mask(7); 3];
    let prefix = [source_mask(3); 3];
    let bad = conflicts(first, prefix);
    assert_eq!(single_flips(first, bad), [0; 3]);
    for (y, wins) in [(7, false), (8, true)] {
        let last = [1 << 7, 1 << y, 0];
        assert_eq!(separates_opposites(bad, last), wins);
        assert_eq!(literal_suffices(FAULTS, first, prefix, last), wins);
    }
}

fn product(run: &Run, by: u8) -> Option<u8> {
    let mut products = 0_u8;
    for truth in 0_u8..8 {
        let mut bad = 0_u16;
        for &[_, _, _, source, axis, _, bit] in run.delivered(by) {
            if (truth >> axis) & 1 != bit {
                bad |= 1 << source;
            }
        }
        if bad.count_ones() <= FAULTS {
            products |= 1 << (truth.count_ones() % 2);
        }
    }
    (products.count_ones() == 1).then(|| products.trailing_zeros() as u8)
}

#[test]
fn phase_purchase_three_sign_stamps_must_arrive_before_actuation() {
    for (prefix, cost) in [([0; 3], 19), (DISPUTE, 20)] {
        let mut run = Run::default();
        record(&mut run, BLOCK, prefix, ISSUE);
        let received = opening_reply(&run);
        assert_eq!(product(&run, ISSUE + 1), None);
        let second = single_flips(BLOCK, conflicts(BLOCK, received));
        // Truth 000. On dispute two first suppliers and two fresh y
        // suppliers lie; until the last y, truth 010 also fits.
        let mut tape = [0; 3];
        if prefix == DISPUTE {
            tape[1] = second[1] ^ keep(second[1], 1);
        }
        record(&mut run, second, tape, ISSUE + 1);
        run.issued = product(&run, CLOSE - 1).map(|p| (CLOSE, p));
        assert_eq!(run.issued, Some((CLOSE, 0)));
        assert_eq!(run.bill(), (cost, 7 * cost, 9 * cost as u32));
        if prefix == DISPUTE {
            let last = run.log.last_mut().unwrap();
            assert_eq!((last.ordered, last.release), (ISSUE + 1, Some(CLOSE - 1)));
            last.release = Some(CLOSE + 1);
            run.issued = product(&run, CLOSE - 1).map(|p| (CLOSE, p));
            assert_eq!(run.issued, None);
            assert_eq!(product(&run, CLOSE + 1), Some(0));
        }
    }
}
