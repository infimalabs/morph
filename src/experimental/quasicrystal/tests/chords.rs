//! Equal divisions between two ticks of one plastic clock, read on the
//! fixed disk's whole addresses. A tick multiplies an address by ρ.

use crate::ring::Plastic;
use std::{collections::HashMap, vec::Vec};

/// One mark of a chord: its norm over the start's, and its tick if the
/// starting clock reaches it.
type Mark = (i128, Option<u32>);

const HALVES: [Mark; 3] = [(1, Some(0)), (1, Some(5)), (1, Some(7))];
const QUARTERS: [Mark; 5] = [
    (1, Some(0)),
    (7, None),
    (5, None),
    (1, Some(13)),
    (1, Some(14)),
];
const EIGHTHS: [Mark; 9] = [
    (1, Some(0)),
    (253, None),
    (373, None),
    (391, None),
    (337, None),
    (241, None),
    (133, None),
    (43, None),
    (1, Some(28)),
];
/// (ρ²⁸ − 1)/8. The halves and quarters step by ρ⁴ and ρ⁹.
const EIGHTH: Plastic = Plastic([58, 102, 77]);

fn tick(address: Plastic, ticks: u32) -> Plastic {
    (0..ticks).fold(address, |a, _| a.checked_mul(Plastic([0, 1, 0])).unwrap())
}

fn content(Plastic([a, b, c]): Plastic) -> i128 {
    let gcd = |mut x: i128, mut y: i128| {
        while y != 0 {
            (x, y) = (y, x % y);
        }
        x.abs()
    };
    gcd(gcd(a, b), c)
}

struct Deal {
    order: Vec<Plastic>,
    place: HashMap<[i128; 3], usize>,
}

impl Deal {
    fn new(count: u32) -> Self {
        let order: Vec<_> = super::super::plastic_disk(count)
            .unwrap()
            .iter()
            .map(|dot| {
                let [a, b, c, _] = dot.coefficients.map(i128::from);
                Plastic([a, b, c])
            })
            .collect();
        let place = order.iter().enumerate().map(|(i, a)| (a.0, i)).collect();
        Self { order, place }
    }

    /// The nonzero starts whose last mark is dealt, each with every whole
    /// address of its closed chord. The marks are `start + t · start · step`.
    fn chords(&self, marks: &[Mark], step: Plastic) -> Vec<Vec<usize>> {
        let last = marks.len() - 1;
        let mut found = Vec::new();
        for (i, &start) in self.order.iter().enumerate().skip(1) {
            let unit = start.checked_mul(step).unwrap();
            let norm = start.norm().unwrap();
            let mut mark = start;
            for &(ratio, ticks) in marks {
                assert_eq!(mark.norm().unwrap(), norm * ratio);
                if let Some(ticks) = ticks {
                    assert_eq!(mark, tick(start, ticks));
                }
                mark = mark.checked_add(unit).unwrap();
            }
            // The order is by the real reading, which a tick multiplies by
            // ρ while the drawn dot only moves inward: the starts are the
            // nonzero dots of a shorter deal.
            let end = unit.0.map(|x| x * last as i128);
            let end = start.checked_add(Plastic(end)).unwrap();
            if !self.place.contains_key(&end.0) {
                continue;
            }
            assert_eq!(found.len(), i - 1);
            // Every whole address of the closed chord is dealt, in order.
            let whole = content(unit);
            let pace = Plastic(unit.0.map(|x| x / whole));
            let mut at = start;
            let mut chord = Vec::new();
            for _ in 0..=last as i128 * whole {
                let here = self.place[&at.0];
                assert!(chord.last().is_none_or(|&before| before < here));
                chord.push(here);
                at = at.checked_add(pace).unwrap();
            }
            found.push(chord);
        }
        found
    }
}

#[test]
fn every_new_power_replaces_all_the_closest_pairs() {
    let deal = Deal::new(256);
    let mut paired = [false; 256];
    let mut pairs = 0;
    let mut step = Plastic([1, 0, 0]);
    let mut next = tick(step, 1);
    for (j, &end) in deal.order.iter().enumerate().skip(1) {
        if end == next {
            step = next;
            next = tick(step, 1);
            paired.fill(false);
            pairs = 0;
        }
        // Each old distance already met the previous (no smaller) bound.
        // Compare every new squared distance N(h)/h to 1/step. A norm
        // has the sign of its real reading, including at an exact tie.
        for (i, &start) in deal.order[..j].iter().enumerate() {
            let h = end.checked_sub(start).unwrap();
            let norm = h.norm().unwrap();
            assert!(norm > 0);
            let scaled = Plastic(step.0.map(|x| x * norm));
            let gap = scaled.checked_sub(h).unwrap().norm().unwrap();
            assert!(gap >= 0, "shorter pair {i}, {j}");
            assert_eq!(gap == 0, h == step, "pair {i}, {j}");
            if gap == 0 {
                assert!(!paired[i] && !paired[j]);
                paired[i] = true;
                paired[j] = true;
                pairs += 1;
            }
        }
        assert!(paired[0]);
        if end == step {
            assert_eq!(pairs, 1);
        }
        if j == 67 {
            assert_eq!(step, tick(deal.order[1], 13));
            assert!(paired[deal.place[&tick(deal.order[1], 5).0]]);
        }
        if j == 68 {
            assert_eq!(end, tick(deal.order[1], 14));
        }
    }
}

#[test]
fn ticks_seven_fourteen_and_twenty_eight_cut_their_chords_evenly() {
    let spans = [
        (
            &HALVES[..],
            tick(Plastic([1, 0, 0]), 4),
            [143, 573, 2293, 9154],
        ),
        (
            &QUARTERS[..],
            tick(Plastic([1, 0, 0]), 9),
            [21, 80, 322, 1276],
        ),
        (&EIGHTHS[..], EIGHTH, [0, 1, 6, 26]),
    ];
    for (n, count) in [1 << 10, 1 << 12, 1 << 14, 1 << 16].into_iter().enumerate() {
        let deal = Deal::new(count);
        for (marks, step, starts) in spans {
            let chords = deal.chords(marks, step);
            assert_eq!(chords.len(), starts[n]);
            for (i, chord) in chords.iter().enumerate() {
                // A start of content g has g whole steps to each mark.
                let whole = content(deal.order[i + 1]) as usize;
                assert_eq!(chord.len(), (marks.len() - 1) * whole + 1);
            }
        }
        if count == 1 << 12 {
            assert_eq!(deal.order[1], Plastic([1, 0, 0]));
            assert_eq!(deal.chords(&HALVES, spans[0].1)[0], [1, 6, 9]);
            assert_eq!(deal.chords(&QUARTERS, spans[1].1)[0], [1, 19, 35, 53, 68]);
            assert_eq!(
                deal.chords(&EIGHTHS, EIGHTH)[0],
                [1, 431, 860, 1290, 1724, 2156, 2588, 3017, 3448]
            );
        }
    }
}

#[test]
fn a_twenty_eight_tick_chord_holds_nine_dots_or_forty_one() {
    let five = Plastic([5, 8, 6]);
    assert_eq!(five.norm(), Some(5));
    assert_eq!(tick(Plastic([1, 0, 0]), 9).checked_mul(five), Some(EIGHTH));
    // Multiplying by the eighth step sends exactly one line to zero modulo
    // five.
    for v in 0..125_i128 {
        let v = [v / 25, v / 5 % 5, v % 5];
        let gone = Plastic(v).checked_mul(EIGHTH).unwrap();
        assert_eq!(
            gone.0.iter().all(|x| x % 5 == 0),
            (0..5).any(|u| v == [3 * u % 5, 2 * u % 5, u])
        );
    }
    let deal = Deal::new(1 << 17);
    let chords = deal.chords(&EIGHTHS, EIGHTH);
    let mut long = Vec::new();
    for (i, chord) in chords.iter().enumerate() {
        let start = deal.order[i + 1];
        let whole = content(start);
        let [a, b, c] = start.0.map(|x| (x / whole).rem_euclid(5));
        let kernel = (1..5).any(|u| [a, b, c] == [3 * u % 5, 2 * u % 5, u]);
        let dots = if kernel { 40 } else { 8 } * whole as usize + 1;
        assert_eq!(chord.len(), dots);
        if kernel {
            long.push(start.0);
        }
    }
    assert_eq!(chords.len(), 52);
    assert_eq!(long, [[6, 9, 7]]);

    // From (6,9,7) the fortieths run one step past tick 28 to an address
    // of the same norm that no tick of this clock reaches.
    let start = Plastic([6, 9, 7]);
    let pace = tick(Plastic([1, 0, 0]), 27);
    assert_eq!(
        start.checked_mul(EIGHTH),
        Some(Plastic(pace.0.map(|x| 5 * x)))
    );
    let far = start.checked_add(Plastic(pace.0.map(|x| 41 * x))).unwrap();
    assert_eq!(far, Plastic([14397, 25265, 19072]));
    assert_eq!(
        [start, tick(start, 28), far].map(|a| (a.norm().unwrap(), deal.place[&a.0])),
        [(25, 41), (25, 103_969), (25, 106_565)]
    );
    // start · (5+8ρ+6ρ²) = 5ρ¹⁸ and far = ρ¹⁷(5+8ρ+6ρ²)²: far is a tick of
    // start only if (5+8ρ+6ρ²)³ is five times a unit, and it is not
    // divisible by five.
    assert_eq!(
        start.checked_mul(five),
        Some(Plastic(tick(Plastic([1, 0, 0]), 18).0.map(|x| 5 * x)))
    );
    let square = five.checked_mul(five).unwrap();
    assert_eq!(tick(square, 17), far);
    let cube = square.checked_mul(five).unwrap();
    assert!(cube.0.iter().any(|x| x % 5 != 0));
}
