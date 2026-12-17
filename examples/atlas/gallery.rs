//! Worked compositions: several cards chained on coordinates small enough to
//! follow by hand, each checked in plain arithmetic and through the algebra,
//! with the step that cannot be reversed or composed shown as a refusal.

use morph::{
    LogScale,
    cubic::{CubicStep, Orientation},
    cut,
    experimental::{
        bridge::{Order, Reading, Refusal, separate},
        dial,
        evidence::{Verdict, decide},
        pump::{Entry, Hold, entry, hold},
        readiness::Work,
    },
    partition::Partition,
};

use crate::{
    ends,
    ga::{Mv, boost, close, det, euclid, hyperbolic, line, near, point, translator},
    station_factor,
};

pub fn run() -> Vec<String> {
    vec![
        retained_count(),
        paid_advice(),
        two_charts(),
        dial_advice(),
        refused_pairs(),
    ]
}

/// CORE.WEIGHTS → CORE.PARTITION → LOCAL.REFINE: whole units are kept while
/// the readout changes from fine cells to coarse groups.
fn retained_count() -> String {
    let whole = ends(&[3.0, 2.0, 1.0], 6);
    let fine = Partition::from_ends(&whole).unwrap();
    let grouped = [whole[1], whole[2]];
    let coarse = Partition::from_ends(&grouped).unwrap();
    let parent = [0, 0, 1];
    let l = line();
    for unit in 0..6 {
        let (cell, offset) = fine.locate(unit).unwrap();
        let (group, within) = coarse.locate(unit).unwrap();
        // The square commutes: re-addressing the fine answer gives the coarse one.
        let fine_start = fine.range(cell).unwrap().start;
        let coarse_start = coarse.range(parent[cell]).unwrap().start;
        assert_eq!(
            (parent[cell], offset + fine_start - coarse_start),
            (group, within)
        );
        // In the algebra both addresses are the same product of shifts.
        let by_fine = l.gp(
            &translator(&l, fine_start as f64),
            &translator(&l, offset as f64),
        );
        let by_coarse = l.gp(
            &translator(&l, coarse_start as f64),
            &translator(&l, within as f64),
        );
        assert!(close(&by_fine, &by_coarse, 1e-12));
        assert!(close(
            &l.sandwich(&by_fine, &point(&l, 0.0)),
            &point(&l, unit as f64),
            1e-12
        ));
    }
    assert_eq!((fine.total(), coarse.total()), (6, 6));
    assert_eq!(
        (fine.locate(4), coarse.locate(4)),
        (Some((1, 1)), Some((0, 4)))
    );

    // No arrow back from the whole-unit ends to the weights: two weight lists
    // share them. And a cut pushed to exactly 1 by rounding does not return.
    assert_eq!(ends(&[3.2, 1.9, 0.9], 6), whole);
    let steep = LogScale::from_factor(64.0).unwrap();
    let pushed = cut::transport(0.5, steep).unwrap();
    assert_eq!(cut::transport(pushed, steep.inverse()), Some(1.0));
    "kept count, changed readout: weights 3:2:1 become ends 3, 5, 6; unit 4 is (cell 1, offset \
     1) in the fine view and (group 0, offset 4) in the coarse view, and every unit agrees; the \
     ends do not return the weights, and a cut rounded to 1 does not return to 0.5"
        .into()
}

/// SENSE.FIBER → HOST-COST-1 → SENSE.FIBER: one paid look, bounded by a
/// budget of one, ending in advice.
fn paid_advice() -> String {
    let (possible, positive, label) = (0b1110_u64, 0b1000_u64, 0b1000_u64);
    let prices = [2, 0, 0, 0, 0, 0, 0];
    let mut spent = Work::default();
    // Advice to buy; nothing has been bought and nothing is permitted by it.
    assert_eq!(decide(possible, positive, Some(label), 7, 7), Verdict::Buy);
    // The caller buys with its own authority and the label comes back "no".
    spent = spent
        .join(Work {
            reads: 1,
            ..Work::default()
        })
        .unwrap();
    let narrowed = possible & !label;
    // The budget is spent, so no further label is on offer.
    assert_eq!(
        decide(narrowed, positive, None, 7, 7),
        Verdict::Action(false)
    );
    assert_eq!(spent.bill(&prices), Some(2));
    // Without the look and without budget the reader abstains instead of guessing.
    assert_eq!(
        decide(possible, positive, None, 7, 7),
        Verdict::Insufficient
    );
    // The same narrowed set read at a later epoch is refused.
    assert_eq!(decide(narrowed, positive, None, 7, 8), Verdict::Stale);

    // Narrowing is a projector; the decision is the sign of the action reader
    // on what the projector keeps, and it is constant there.
    let e = euclid(4);
    let keep = |mask: u64| -> Mv {
        e.vector(&[0, 1, 2, 3].map(|world| f64::from(u8::from(mask >> world & 1 == 1))))
    };
    assert_eq!(e.dot(&keep(narrowed), &keep(positive)), 0.0);
    assert!(e.dot(&keep(possible), &keep(positive)) > 0.0);
    assert!(e.dot(&keep(possible), &keep(!positive)) > 0.0);
    "paid look into advice: with three worlds possible and one calling for action the reader \
     advises one look; the caller pays 2 for it, the answer is no, and the advice becomes do \
     not act; with no budget it abstains, and at a later epoch the same reading is stale"
        .into()
}

/// HOST-COST-1: transport prices to new coordinates by inverse transpose;
/// pull them back to the original record by transposing the changes in reverse order.
fn two_charts() -> String {
    let record = |waits, moves| Work {
        waits,
        moves,
        ..Work::default()
    };
    let bill = |work: Work, wait, moved| work.bill(&[0, 0, 0, 0, 0, wait, moved]);
    assert_eq!(bill(record(7, 3), 16, 64), Some(304));
    // First chart: waits in quarters, a factor 4 taken as two equal ratio steps.
    let half = LogScale::from_factor(4.0)
        .and_then(|four| four.fraction(0.5))
        .unwrap();
    let quarters = half.apply(7.0).and_then(|x| half.apply(x)).unwrap();
    assert!(near(half.factor().unwrap(), 2.0, 1e-12) && near(quarters, 28.0, 1e-9));
    // Second chart: the two quarter-waits built into each move counted as waits.
    let charted = record(28 + 2 * 3, 3);
    // New coordinates: apply A⁻ᵀ (unit change), then B⁻ᵀ (shear).
    let to_quarters = |[w, m]: [u64; 2]| [w / 4, m];
    let to_regrouped = |[w, m]: [u64; 2]| [w, m - 2 * w];
    let old_price = [16, 64]; // divisible wait price; both subtractions below are nonnegative
    let final_price = to_regrouped(to_quarters(old_price));
    assert_eq!(final_price, [4, 56]);
    assert_eq!(bill(charted, final_price[0], final_price[1]), Some(304));
    let [w, m] = to_quarters(to_regrouped(old_price));
    assert_eq!(bill(charted, w, m), Some(232));

    // Pull back a price on the final record: (BA)ᵀ = AᵀBᵀ.
    let shear_transpose = |[w, m]: [u64; 2]| [w, m + 2 * w];
    let unit_transpose = |[w, m]: [u64; 2]| [4 * w, m];
    let intermediate = shear_transpose(final_price);
    assert_eq!(intermediate, [4, 64]);
    let recovered = unit_transpose(intermediate);
    assert_eq!(recovered, old_price);
    assert_eq!(bill(record(7, 3), recovered[0], recovered[1]), Some(304));
    let [w, m] = shear_transpose(unit_transpose(final_price));
    assert_eq!([w, m], [16, 88]);
    assert_eq!(bill(record(7, 3), w, m), Some(376));
    // Undoing the charts in reverse order returns the record.
    assert_eq!(
        ((charted.waits - 2 * charted.moves) / 4, charted.moves),
        (7, 3)
    );

    let e = euclid(2);
    let first = |v: [f64; 2]| [4.0 * v[0], v[1]];
    let second = |v: [f64; 2]| [v[0] + 2.0 * v[1], v[1]];
    let state = second(first([7.0, 3.0]));
    assert_eq!(state, [34.0, 3.0]);
    assert_eq!(e.dot(&e.vector(&[4.0, 56.0]), &e.vector(&state)), 304.0);
    assert_eq!(
        e.dot(&e.vector(&[16.0, 64.0]), &e.vector(&[7.0, 3.0])),
        304.0
    );
    // The two charts together multiply area by 4, so the way back divides by
    // 4: a charted record of 33 waits and 3 moves has no original.
    let images = [second(first([1.0, 0.0])), second(first([0.0, 1.0]))];
    assert_eq!(det(&images.map(|v| v.to_vec())), 4.0);
    assert_ne!((33 - 2 * 3) % 4, 0);
    // Thirds of a wait would need a price of 16/3: that arrow does not exist.
    assert_ne!(16 % 3, 0);
    "two charts: inverse-transpose transport takes prices (16,64) to (4,56) on (34,3); \
     the transpose pullback takes (4,56) through (4,64) to (16,64) on (7,3). Both bills are \
     304. Wrong order gives 232 going forward or 376 pulling back; (33,3) has no whole preimage"
        .into()
}

/// Votes on one question → net charge → DIAL.ENTRY → DIAL.PATH → advice. Three
/// voters give the seven nets −3 to +3, and the two ends are not adjustments.
fn dial_advice() -> String {
    let advise = |votes: &[i32], from: f64| -> Result<(&'static str, f64), &'static str> {
        let charge = f64::from(votes.iter().sum::<i32>());
        match entry(from, charge) {
            Some(Entry::Safe) => {}
            Some(Entry::Pole) => return Err("no next step from here"),
            _ => return Err("unsafe entry"),
        }
        let Hold::Rested { state, .. } = hold(from, charge, 64) else {
            return Err("did not settle");
        };
        let h = hyperbolic();
        let grown = h.sandwich(&boost(&h, state.ln()), &h.vector(&[1.0, -1.0]));
        assert!(near(grown[1], state, 1e-12));
        // Inside the kernel's range the square commutes: settling by ticks
        // reaches the closed-form station. Outside it there is no station.
        let Some(station) = CubicStep::new(charge, Orientation::Forward) else {
            let size = if state < 1.0 {
                "major cut"
            } else {
                "major growth"
            };
            return Ok((size, state));
        };
        assert!(near(state, station.scale().factor().unwrap(), 1e-12));
        Ok(match state {
            s if s < 1.0 - 1e-9 => ("shrink", s),
            s if s > 1.0 + 1e-9 => ("grow", s),
            s => ("hold", s),
        })
    };
    let ballot = |net: i32| -> [i32; 3] {
        std::array::from_fn(|voter| {
            if (voter as i32) < net.abs() {
                net.signum()
            } else {
                0
            }
        })
    };
    // From the hold state, six of the seven nets settle.
    let settled: Vec<(&str, f64)> = (-3..=2)
        .map(|net| advise(&ballot(net), 1.0).unwrap())
        .collect();
    let labels: Vec<&str> = settled.iter().map(|(label, _)| *label).collect();
    assert_eq!(
        labels,
        ["major cut", "shrink", "shrink", "hold", "grow", "grow"]
    );
    for ((_, state), expected) in settled
        .iter()
        .zip([0.3222, 0.4534, 0.6823, 1.0, 1.3247, 1.6180])
    {
        assert!(near(*state, expected, 1e-4));
    }
    // A net of +3 is the pole of the hold state: the rule has no next step.
    assert_eq!(advise(&ballot(3), 1.0), Err("no next step from here"));
    // The same net from the grown state does settle: what +3 means depends on
    // where the question stands.
    let further = advise(&ballot(3), station_factor(2.0)).unwrap();
    assert!(further.0 == "major growth" && near(further.1, 1.8794, 1e-4));
    // Both ends have a rest on the static chart; what the hold state lacks at
    // +3 is a first step toward it.
    assert!(near(dial::at(3.0).unwrap().rest, further.1, 1e-9));
    assert!(near(dial::at(-3.0).unwrap().rest, settled[0].1, 1e-9));
    // The settled state forgets the route: from the grown rest, a net of −1
    // gives the same advice and the same rest as from the hold state.
    let rerouted = advise(&ballot(-1), station_factor(2.0)).unwrap();
    assert!(rerouted.0 == "shrink" && near(rerouted.1, settled[2].1, 1e-12));
    // An entry the rule calls unsafe is refused.
    assert_eq!(advise(&ballot(2), 0.5), Err("unsafe entry"));
    "votes on one question into the dial: three voters give nets from −3 to +3; from the hold \
     state the nets −2 to +2 settle at 0.4534, 0.6823, 1, 1.3247 and 1.618 and advise shrink, \
     hold or grow; a net of −3 still settles, at 0.3222, a major cut; a net of +3 has no next \
     step from the hold state, so it is a shift to decide and not an adjustment, although from \
     the grown state it settles at 1.8794; an entry from 0.5 at charge 2 is unsafe and refused"
        .into()
}

/// Pairs that do not compose, each refused by the library.
fn refused_pairs() -> String {
    // An address in one view is not an address in a view of another total.
    let six = Partition::from_ends(&[3, 5, 6]).unwrap();
    let four = Partition::from_ends(&[2, 4]).unwrap();
    let unit = six.rank((2, 0)).unwrap();
    assert_eq!(four.locate(unit), None);
    // Two readings in different units cannot be differenced.
    let reading = |unit, ticks| Reading {
        state: 0,
        reader: 0,
        unit,
        ticks,
    };
    assert_eq!(
        separate(reading(1, 5), reading(2, 9), None, Order::ReaderFirst),
        Err(Refusal::DifferentUnits)
    );
    // In the algebra the two units are different basis vectors: the
    // difference of the readings is not a multiple of either, so no reader of
    // one unit returns it.
    let e = euclid(2);
    let difference = e.vector(&[-5.0, 9.0]);
    assert!(difference[1] != 0.0 && difference[2] != 0.0);
    // A reading taken on one epoch is not evidence on another.
    assert_eq!(decide(0b01, 0b01, None, 3, 4), Verdict::Stale);
    "pairs that do not compose: unit 5 of a six-unit view has no place in a four-unit view; \
     readings in two different units are not subtracted; a reading from one epoch does not \
     decide on another"
        .into()
}
