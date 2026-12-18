//! Fixed-menu release after an external certificate removes a known member.
use std::{collections::BTreeMap, ops::Range};

struct Cells<const N: usize> {
    counts: [u16; N],
    left: u8,
}

impl<const N: usize> Cells<N> {
    fn new(counts: [usize; N], budget: u8) -> Self {
        let cap = u16::from(budget) + 2;
        Self {
            counts: counts.map(|n| n.min(usize::from(cap)) as u16),
            left: budget,
        }
    }

    // Trusted boundary: a public certificate names a distinct, present
    // member and its original cell. This record cannot authenticate it.
    fn remove_certified(&mut self, cell: usize) {
        self.left -= 1;
        self.counts[cell] -= 1;
    }

    // Breaks name the first cell on the yes side. The visible interval
    // already accounts for delivered cuts; pending breaks are prospective.
    fn admits(&self, visible: Range<usize>, mut breaks: [bool; N], candidate: usize) -> bool {
        if let Some(boundary) = breaks.get_mut(candidate) {
            *boundary = true;
        }
        let (mut size, mut any) = (0, false);
        for i in visible {
            if breaks[i] {
                if size == 1 {
                    return false;
                }
                size = 0;
            }
            size = (size + self.counts[i]).min(2);
            any |= size != 0;
        }
        any && size != 1
    }
}

// Literal distinct-total oracle: build equivalence classes by the entire
// answer word, without caps, interval sums, or an assumption of nonempty bins.
fn literal(
    support: u16,
    stops: &[usize],
    visible: Range<usize>,
    pending: impl IntoIterator<Item = usize>,
) -> bool {
    let pending: Vec<_> = pending.into_iter().collect();
    let mut groups = BTreeMap::new();
    for total in visible.filter(|&sum| support & (1 << sum) != 0) {
        let word = pending.iter().fold(0, |bits, &cut| {
            (bits << 1) | usize::from(total >= stops[cut])
        });
        *groups.entry(word).or_insert(0) += 1;
    }
    !groups.is_empty() && groups.into_values().all(|size| size >= 2)
}

const STOPS: [usize; 4] = [0, 4, 6, 8];

fn check_after_removals(support: u16, initial: u16, left: u8, removed: &[usize]) {
    let starts = |i| STOPS[i]..STOPS[i + 1];
    let mut capped = Cells::new(
        std::array::from_fn(|i| starts(i).filter(|&n| initial & (1 << n) != 0).count()),
        left + removed.len() as u8,
    );
    for &member in removed {
        let cell = STOPS.partition_point(|&start| start <= member) - 1;
        capped.remove_certified(cell);
    }
    for (lo, &start) in STOPS.iter().enumerate() {
        for (hi, &stop) in STOPS.iter().enumerate().skip(lo + 1) {
            for pending in 0..4 {
                let cuts = [false, pending & 1 != 0, pending & 2 != 0];
                for candidate in 0..=3 {
                    assert_eq!(
                        capped.admits(lo..hi, cuts, candidate),
                        literal(
                            support,
                            &STOPS,
                            start..stop,
                            (1..3).filter(|&i| cuts[i]).chain([candidate])
                        ),
                        "initial={initial:08b} removals={removed:?} visible={lo}..{hi} pending={cuts:?} candidate={candidate}"
                    );
                }
            }
        }
    }
}

#[test]
fn meter_release_removals_match_distinct_support_for_every_tiny_tape() {
    for support in 0_u16..1 << STOPS[3] {
        for budget in 0..=2 {
            check_after_removals(support, support, budget, &[]);
        }
        for first in (0..STOPS[3]).filter(|&i| support & (1 << i) != 0) {
            let after = support ^ (1 << first);
            for left in 0..=1 {
                check_after_removals(after, support, left, &[first]);
            }
            for second in (0..STOPS[3]).filter(|&i| after & (1 << i) != 0) {
                check_after_removals(after ^ (1 << second), support, 0, &[first, second]);
            }
        }
    }
}

#[test]
fn meter_release_removals_distinguish_every_level_with_the_same_menu() {
    for budget in 0_u8..=4 {
        let ceiling = usize::from(budget) + 2;
        // Same menu: two exterior pairs, target cell, and one neighbor.
        let stops = [0, 2, 2 + ceiling, 3 + ceiling, 5 + ceiling];
        let all = (1_u16 << stops[4]) - 1;
        let target = ((1 << ceiling) - 1) << stops[1];
        let exterior = all ^ target;
        for smaller in 0..ceiling {
            for larger in smaller + 1..=ceiling {
                let removed = smaller.saturating_sub(1);
                let candidate = if smaller == 0 && larger > 1 { 3 } else { 2 };
                let [a, b] = [smaller, larger].map(|count| {
                    let mut record = Cells::new([2, count, 1, 2], budget);
                    for _ in 0..removed {
                        record.remove_certified(1);
                    }
                    let support = exterior | (((1 << count) - (1 << removed)) << stops[1]);
                    // First independently permitted cut, then a joint check
                    // with its reply pending. Neither history changes menu.
                    assert!(record.admits(0..4, [false; 4], 1));
                    let actual = record.admits(0..4, [false, true, false, false], candidate);
                    assert_eq!(
                        actual,
                        literal(support, &stops, 0..stops[4], [1, candidate])
                    );
                    actual
                });
                assert_ne!(a, b, "budget={budget} levels={smaller},{larger}");
            }
        }
    }

    let mut full = Cells::new([2, 4, 2], 2);
    let mut larger = Cells::new([2, 100, 2], 2);
    let mut crosses_floor = Cells::new([2, 3, 2], 2);
    for _ in 0..2 {
        for state in [&mut full, &mut larger, &mut crosses_floor] {
            state.remove_certified(1);
        }
    }
    let pending = [false, true, false];
    assert!(full.admits(0..3, pending, 2));
    assert!(larger.admits(0..3, pending, 2));
    assert!(!crosses_floor.admits(0..3, pending, 2));
}

#[test]
fn meter_release_removals_refusal_timing_is_not_a_membership_oracle() {
    use super::{
        PAIRS, Reply, readings,
        replay::{Policy, TAPE, query, run},
    };

    // An external certificate removes 3, not the branch containing the
    // hidden true sum. The same public update applies to every survivor.
    let mut record = Cells::new([2, 2, 2], 1);
    let pending = [false, true, false];
    assert!(record.admits(0..3, pending, 2));
    record.remove_certified(1);
    assert!(record.admits(0..3, [false; 3], 2));
    assert!(!record.admits(0..3, pending, 2));

    let survivors: Vec<_> = PAIRS
        .into_iter()
        .filter(|&row| readings(row)[0] != 3)
        .collect();
    let tape = [TAPE[0], query(2, 4, 6, 11)];
    let mut refused = None;
    for &world in &survivors {
        let guarded = run(&survivors, world, &tape, Policy::Shield, None, &[]);
        let frame = guarded.frames.last().unwrap();
        let receipt = (frame.start, frame.arrival, frame.wire.clone());
        assert_eq!(
            (frame.start, frame.arrival, frame.packet().value),
            (9, 11, Reply::Refuse as u8)
        );
        assert_eq!(refused.get_or_insert_with(|| receipt.clone()), &receipt);
        assert_eq!(guarded.answered.len(), 1);
        let unguarded = run(&survivors, world, &tape, Policy::DeliveredOnly, None, &[]);
        if readings(world)[0] == 2 {
            assert_eq!(unguarded.narrowing.last().unwrap().1, 1 << 2);
        }
    }
}
