//! Checks for the default library surface: ratios, splits, whole-unit shares,
//! addresses, turns and carried credit.

use std::f64::consts::TAU;

use morph::{
    LogScale,
    credit::{Credit, Share, reserve, serve, settle},
    cubic::{CubicStep, Orientation},
    cut,
    experimental::dial,
    partition::Partition,
    ring::Golden,
    split::{self, Weights},
    turn,
};

use crate::{
    Card, ends,
    ga::{
        add, boost, close, det, euclid, hyperbolic, line, near, plane, point, rotor, times,
        translator,
    },
    geometric_mean, station_factor, station_scale,
};

pub const CARDS: &[Card] = &[
    Card {
        id: "CORE.SCALE",
        arrow: "ratio; keeps; multi-scale",
        witness: scale,
    },
    Card {
        id: "CORE.CUBIC",
        arrow: "ratio; forgets",
        witness: cubic,
    },
    Card {
        id: "CORE.SPLIT",
        arrow: "ratio; keeps",
        witness: split_card,
    },
    Card {
        id: "CORE.CUT",
        arrow: "ratio; keeps",
        witness: cut_card,
    },
    Card {
        id: "CORE.WEIGHTS",
        arrow: "projection; forgets",
        witness: weights,
    },
    Card {
        id: "CORE.PARTITION",
        arrow: "shift; keeps",
        witness: partition,
    },
    Card {
        id: "CORE.TURN",
        arrow: "turn; keeps",
        witness: turn_card,
    },
    Card {
        id: "CORE.CREDIT.GRANT",
        arrow: "projection; carries",
        witness: grant,
    },
    Card {
        id: "CORE.CREDIT.SERVE",
        arrow: "projection; carries",
        witness: serve_card,
    },
    Card {
        id: "CORE.CREDIT.SETTLE",
        arrow: "shift; carries",
        witness: settle_card,
    },
    Card {
        id: "CORE.MEAN",
        arrow: "ratio; forgets",
        witness: mean,
    },
    Card {
        id: "CORE.PROMISE",
        arrow: "ratio + shift + projection; keeps + forgets + carries",
        witness: promise,
    },
];

fn log(factor: f64) -> LogScale {
    LogScale::from_factor(factor).unwrap()
}

fn scale() -> String {
    let (two, eight) = (log(2.0), log(8.0));
    let both = two.compose(eight).unwrap();
    assert!(near(both.factor().unwrap(), 16.0, 1e-12));
    assert!(near(
        both.compose(eight.inverse()).unwrap().ln(),
        two.ln(),
        1e-15
    ));
    assert!(near(
        both.fraction(0.25).unwrap().factor().unwrap(),
        2.0,
        1e-12
    ));
    assert!(near(both.apply(-3.0).unwrap(), -48.0, 1e-10));

    let h = hyperbolic();
    let product = h.gp(&boost(&h, two.ln()), &boost(&h, eight.ln()));
    assert!(close(&product, &boost(&h, both.ln()), 1e-12));
    let null = h.vector(&[1.0, -1.0]);
    assert!(close(
        &h.sandwich(&product, &null),
        &times(&null, 16.0),
        1e-10
    ));

    assert!(LogScale::from_factor(0.0).is_none() && LogScale::from_factor(-2.0).is_none());
    assert!(LogScale::from_ln(f64::INFINITY).is_none());
    "2 then 8 is 16 by adding logs and by multiplying boosts; a quarter of that step is 2; \
     a zero or negative factor is refused"
        .into()
}

fn cubic() -> String {
    for charge in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        let forward = station_scale(charge);
        let back = CubicStep::new(charge, Orientation::Reciprocal)
            .unwrap()
            .scale();
        assert_eq!(back, forward.inverse());
        let r = forward.factor().unwrap();
        let s = back.factor().unwrap();
        for (factor, orientation) in [(r, Orientation::Forward), (s, Orientation::Reciprocal)] {
            let read = dial::charge(factor, orientation).unwrap();
            assert!(near(read, charge, 1e-12));
            if charge == 0.0 {
                assert_eq!((factor, read), (1.0, 0.0));
            }
        }
        assert!(near(r.powi(3), 1.0 + charge * r, 1e-12));
        // The step that turns (1, r, r²) into r times itself keeps volume.
        let images = [
            vec![0.0, 0.0, 1.0],
            vec![1.0, 0.0, charge],
            vec![0.0, 1.0, 0.0],
        ];
        assert_eq!(det(&images), 1.0);
        let moved = [r, r * r, 1.0 + charge * r];
        assert!(
            [1.0, r, r * r]
                .iter()
                .zip(moved)
                .all(|(x, y)| near(r * x, y, 1e-12))
        );
    }

    // Q(r) = r² − 1/r in Z[φ]. Only the projections below use binary64.
    let phi = Golden([0, 1]);
    let inv = Golden([-1, 1]);
    assert_eq!(phi.checked_mul(inv), Some(Golden([1, 0])));
    for (r, inverse, charge, orientation) in [
        (phi, inv, Golden([2, 0]), Orientation::Forward),
        (inv, phi, Golden([2, -2]), Orientation::Reciprocal),
    ] {
        let square = r.checked_mul(r).unwrap();
        assert_eq!(square.checked_sub(inverse), Some(charge));
        let q = charge.value();
        let read = dial::charge(Golden::PHI, orientation).unwrap();
        assert!(near(read, q, 1e-12));
        let step = CubicStep::new(q, orientation).unwrap();
        assert_eq!((step.charge(), step.orientation()), (q, orientation));
        assert!(near(step.scale().factor().unwrap(), Golden::PHI, 1e-12));
    }
    // The opposite charge is a different station, not the way back.
    assert!(station_factor(-2.0) * station_factor(2.0) < 0.75);
    assert!(CubicStep::new(2.5, Orientation::Forward).is_none());
    "both orientations recover all five whole charges when labeled; (2, Forward) and \
     (−2/φ, Reciprocal) both give φ over the reals; charge 2.5 is refused"
        .into()
}

fn split_card() -> String {
    let ratio = split::from_weights(3.0, 1.0).unwrap();
    let [first, second] = split::shares(ratio);
    assert!(near(first, 0.75, 1e-15) && near(second, 0.25, 1e-15));
    assert!(near(split::margin(ratio), 0.5, 1e-15));
    assert!(near(
        split::from_margin(0.5).unwrap().ln(),
        ratio.ln(),
        1e-15
    ));
    // Reversing the ratio swaps the shares.
    assert!(near(split::shares(ratio.inverse())[0], 0.25, 1e-15));

    // The two null directions carry the two sides; the boost by half the log
    // ratio sets their weights, and the readout normalizes them.
    let h = hyperbolic();
    let even = add(&h.vector(&[1.0, 1.0]), &h.vector(&[1.0, -1.0]));
    let tilted = h.sandwich(&boost(&h, ratio.ln() / 2.0), &even);
    let (toward, away) = ((tilted[1] - tilted[2]) / 2.0, (tilted[1] + tilted[2]) / 2.0);
    assert!(near(toward / (toward + away), 0.75, 1e-12));
    assert!(near(toward * away, 1.0, 1e-12));

    assert!(split::from_margin(1.0).is_none() && split::from_weights(0.0, 0.0).is_none());
    "weights 3 and 1 give shares 0.75 and 0.25, margin 0.5, and back; a margin of exactly 1 has \
     no finite ratio and is refused"
        .into()
}

fn cut_card() -> String {
    let half = log(0.5);
    assert!(near(cut::transport(0.75, half).unwrap(), 0.5, 1e-12));
    assert!(near(
        cut::transport(0.5, half.inverse()).unwrap(),
        0.75,
        1e-12
    ));
    // Depth u = −ln(1 − cut) is what the power multiplies.
    let depth = |share: f64| -(1.0 - share).ln();
    assert!(near(depth(0.5) / depth(0.75), 0.5, 1e-12));
    let h = hyperbolic();
    let remaining = h.sandwich(&boost(&h, depth(0.75)), &h.vector(&[1.0, 1.0]));
    assert!(near(remaining[1], 0.25, 1e-12));
    assert!(close(
        &h.gp(&boost(&h, depth(0.5)), &boost(&h, depth(0.5))),
        &boost(&h, depth(0.75)),
        1e-12
    ));

    // Binary64 cannot hold 1 − 2⁻⁶⁴: the cut saturates and the way back is lost.
    let steep = log(64.0);
    let saturated = cut::transport(0.5, steep).unwrap();
    assert_eq!(saturated, 1.0);
    assert_eq!(cut::transport(saturated, steep.inverse()), Some(1.0));
    assert!(cut::transport(1.5, half).is_none());
    "a cut at 0.75 moved by power 1/2 lands at 0.5 and returns; power 64 saturates 0.5 to \
     exactly 1 and cannot return; a cut of 1.5 is refused"
        .into()
}

/// How many cuts, on a grid of sixty-fourths, land on each whole end when a
/// two-part split meets a budget of four units.
fn end_fibers() -> [usize; 5] {
    let mut fibers = [0; 5];
    for k in 0..=64_u32 {
        fibers[ends(&[f64::from(k), f64::from(64 - k)], 4)[0] as usize] += 1;
    }
    fibers
}

fn weights() -> String {
    assert_eq!(ends(&[3.0, 2.0, 1.0], 6), [3, 5, 6]);
    assert_eq!(ends(&[3.2, 1.9, 0.9], 6), [3, 5, 6]);
    assert_eq!(ends(&[6.0, 4.0, 2.0], 6), [3, 5, 6]);
    assert_eq!(ends(&[3.0, 2.0, 1.0], 60), [30, 50, 60]);
    assert_eq!(ends(&[3.2, 1.9, 0.9], 60), [32, 51, 60]);

    // Both proportional lists are represented exactly; only the floating sums differ.
    let n = 1_u64 << 53;
    for (scale, first_end) in [(1, n), (3, n - 1)] {
        let weights = [scale * n, scale];
        let exact = split::IntegerWeights::of(&weights).unwrap();
        assert!(exact.ends(n).eq([n - 1, n]));
        assert_eq!(ends(&weights.map(|w| w as f64), n), [first_end, n]);
    }
    // A cut exactly between two whole units goes to the even one.
    assert_eq!(ends(&[1.0, 1.0], 1), [0, 1]);
    assert_eq!(ends(&[1.0, 1.0], 3), [2, 3]);
    // Rounding is not additive: half a unit goes to 0, and twice that half
    // goes to 1 and not to twice 0. So it is no linear map.
    assert_eq!(ends(&[1.0, 1.0], 2), [1, 2]);

    let l = line();
    let all = [3.0, 2.0, 1.0]
        .iter()
        .fold(l.scalar(1.0), |acc, &w| l.gp(&acc, &translator(&l, w)));
    assert!(close(
        &l.sandwich(&all, &point(&l, 0.0)),
        &point(&l, 6.0),
        1e-12
    ));

    // The fibers of the rounding, listed. The algebra carries the running
    // point and the total; only the rounding is done outside it.
    let reach = |amounts: &[f64]| {
        let product = amounts
            .iter()
            .fold(l.scalar(1.0), |acc, &w| l.gp(&acc, &translator(&l, w)));
        l.sandwich(&product, &point(&l, 0.0))[1]
    };
    for k in 0..=64_u32 {
        let (first, rest) = (f64::from(k), f64::from(64 - k));
        let position = 4.0 * reach(&[first]) / reach(&[first, rest]);
        assert_eq!(
            ends(&[first, rest], 4)[0] as f64,
            position.round_ties_even()
        );
    }
    assert_eq!(end_fibers(), [9, 15, 17, 15, 9]);
    // An even end owns both positions half a unit away; an odd end owns neither.
    let end_at = |k: u32| ends(&[f64::from(k), f64::from(64 - k)], 4)[0];
    assert_eq!([8, 24, 40, 56].map(end_at), [0, 2, 2, 4]);

    assert!(Weights::of(&[0.0, 0.0]).is_none() && Weights::of(&[1.0, -1.0]).is_none());
    assert!(Weights::of(&[f64::NAN]).is_none());
    "weights 3:2:1 and 3.2:1.9:0.9 both end at 3, 5, 6 of six units, so the ends cannot return \
     the weights; sixty units tell them apart; of 65 cuts of four units the ends 0 to 4 own 9, \
     15, 17, 15 and 9; all-zero weights are refused"
        .into()
}

fn partition() -> String {
    let view = Partition::from_ends(&[3, 5, 6]).unwrap();
    assert_eq!(view.total(), 6);
    assert_eq!(view.locate(4), Some((1, 1)));
    assert_eq!(view.rank((1, 1)), Some(4));
    assert!(
        (0..6).all(|rank| view.locate(rank).and_then(|address| view.rank(address)) == Some(rank))
    );

    // An address is a shift by the cell's start followed by the offset.
    let l = line();
    let start = view.range(1).unwrap().start as f64;
    let address = l.gp(&translator(&l, start), &translator(&l, 1.0));
    assert!(close(
        &l.sandwich(&address, &point(&l, 0.0)),
        &point(&l, 4.0),
        1e-12
    ));

    assert_eq!(view.locate(6), None);
    assert_eq!(view.rank((1, 2)), None);
    assert!(Partition::from_ends(&[3, 2]).is_none());
    "on ends 3, 5, 6 unit 4 is cell 1 offset 1 and back, for every unit; unit 6, offset 2 of a \
     two-unit cell and unsorted ends are refused"
        .into()
}

fn turn_card() -> String {
    let unit = 2.0_f64.powi(64);
    let positions: Vec<f64> = (0..8).map(|n| turn::golden(n) as f64 / unit).collect();
    let p = plane();
    let step = rotor(&p, TAU * positions[1]);
    let mut turned = p.scalar(1.0);
    for &position in &positions {
        let v = p.sandwich(&turned, &p.vector(&[1.0, 0.0]));
        let angle = (v[2].atan2(v[1]) / TAU).rem_euclid(1.0);
        let apart = (angle - position).abs();
        assert!(!(1e-9..=1.0 - 1e-9).contains(&apart));
        turned = p.gp(&step, &turned);
    }
    let mut sorted = positions.clone();
    sorted.sort_by(f64::total_cmp);
    let mut gaps: Vec<f64> = (0..8)
        .map(|i| (sorted[(i + 1) % 8] - sorted[i]).rem_euclid(1.0))
        .collect();
    gaps.sort_by(f64::total_cmp);
    gaps.dedup_by(|a, b| near(*a, *b, 1e-9));
    assert_eq!(gaps.len(), 2);
    assert!(near(gaps[0], 0.0902, 1e-4) && near(gaps[1], 0.1459, 1e-4));

    let view = Partition::from_ends(&[3, 5, 6]).unwrap();
    assert_eq!(turn::rank(turn::golden(3), 6), 5);
    let owner = |n| view.locate(turn::rank(turn::golden(n), 6)).unwrap().0;
    // Turns 2 and 4 land in the same cell: the owner does not name the turn.
    assert_eq!((owner(2), owner(4)), (0, 0));
    let (x, y) = turn::plastic(1);
    assert!(near(x as f64 / unit, 0.7549, 1e-4) && near(y as f64 / unit, 0.5698, 1e-4));
    assert_eq!(turn::rank(u64::MAX, 0), 0);
    "eight golden turns are eight rotor steps of 0.618 of a circle with only two gap sizes \
     (0.0902, 0.1459); turn 3 reads as unit 5 of six; the owning cell does not return the turn"
        .into()
}

fn grant() -> String {
    let half = Share::of(1, 1).unwrap();
    let mut credit = Credit::EVEN;
    let mut grants = [0; 6];
    for slot in &mut grants {
        (*slot, credit) = credit.grant(1, half);
    }
    assert_eq!(grants, [1, 0, 1, 0, 1, 0]);

    let share = Share::of(3, 7).unwrap();
    let (mut credit, mut total) = (Credit::EVEN, 0);
    for round in 1..=10_u64 {
        let before = credit.owed();
        let (granted, next) = credit.grant(1, share);
        // What is not granted now is carried, exactly.
        assert!(near(next.owed(), before + 0.3 - granted as f64, 1e-12));
        total += granted;
        credit = next;
        assert!((total as f64 - 0.3 * round as f64).abs() <= 0.5 + 1e-12);
    }
    assert_eq!(total, 3);

    let l = line();
    let ten = (0..10).fold(l.scalar(1.0), |acc, _| l.gp(&acc, &translator(&l, 0.3)));
    assert!(close(
        &l.sandwich(&ten, &point(&l, 0.0)),
        &point(&l, 3.0),
        1e-12
    ));

    // The same step on the stored whole numbers, with D = 2⁶⁴: the shear
    // (n, b) ↦ (n, b + n·P), then one division b + n·P = g·D + b′.
    const D: u128 = 1 << 64;
    for (first, second, units, word) in [
        (3_u64, 7_u64, 1_u64, Credit::EVEN.bits()),
        (3, 7, 10, 0),
        (3, 7, u64::MAX, u64::MAX),
        (1, 3, 5, 1 << 62),
        (1, 0, u64::MAX, u64::MAX),
        (0, 1, 9, 12_345),
    ] {
        let share = Share::of(first, second).unwrap();
        let p = share.numerator();
        assert_eq!(p, (u128::from(first) << 64) / u128::from(first + second));
        let lifted = u128::from(word) + u128::from(units) * p;
        let (granted, carried) = Credit::from_bits(word).grant(units, share);
        assert_eq!(u128::from(granted) * D + u128::from(carried.bits()), lifted);
        // Undone from the offer, the share, the grant and the new word; with
        // the offer and the share kept, the new word alone is enough.
        assert_eq!(lifted - u128::from(units) * p, u128::from(word));
        let offered = units.wrapping_mul((p % D) as u64);
        assert_eq!(carried.bits().wrapping_sub(offered), word);
    }
    // Two offers in a row at one share are their sum offered once.
    let (early, between) = Credit::EVEN.grant(4, share);
    let (late, after) = between.grant(6, share);
    assert_eq!((early + late, after), Credit::EVEN.grant(10, share));

    // The shear through the algebra, on values binary64 holds exactly: a
    // share of 3/4 and words that are quarters of D. The translator by P
    // moves the weighted point n·e₁ + b·e₀ to n·e₁ + (b + n·P)·e₀.
    let most = Share::of(3, 1).unwrap();
    let p = most.numerator() as f64;
    let shear = translator(&l, p);
    for (units, word) in [(1_u64, D / 4), (1, D / 2), (3, D / 4), (0, D / 2)] {
        let moved = l.sandwich(&shear, &l.vector(&[word as f64, units as f64]));
        let (granted, carried) = Credit::from_bits(word as u64).grant(units, most);
        let lifted = granted as f64 * D as f64 + carried.bits() as f64;
        assert_eq!(moved, l.vector(&[lifted, units as f64]));
    }
    // The images of the two basis vectors span the unit area again, so the
    // shear has determinant 1, and the translator by −P undoes it.
    let images = [0b01, 0b10].map(|axis| l.sandwich(&shear, &l.blade(axis)));
    assert_eq!(l.wedge(&images[0], &images[1]), l.blade(0b11));
    assert_eq!(l.gp(&shear, &translator(&l, -p)), l.scalar(1.0));

    // An even-start half tie pays one. From that checkpoint the next 3/4 pays
    // zero: the half-unit bound holds from the origin, not on this suffix.
    let (_, checkpoint) = Credit::EVEN.grant(1, Share::of(1, 1).unwrap());
    let (next, carry) = Credit::from_bits(checkpoint.bits()).grant(1, most);
    assert_eq!((next, carry.owed()), (0, 0.25));

    // Dropping the carry is another map. The words D/4 and D/2 are both
    // granted 1 of one unit, and only their carries tell what comes next.
    let start = |word: u128| Credit::from_bits(word as u64).grant(1, most);
    let ((low, low_carry), (high, high_carry)) = (start(D / 4), start(D / 2));
    assert_eq!((low, high), (1, 1));
    assert_eq!(
        (low_carry.grant(1, most).0, high_carry.grant(1, most).0),
        (0, 1)
    );
    // Its fibers differ in size: a quarter of the words are granted 0 and
    // three quarters are granted 1.
    assert_eq!(
        [0, D / 4 - 1, D / 4, D - 1].map(|word| start(word).0),
        [0, 0, 1, 1]
    );

    assert!(Share::of(0, 0).is_none() && Share::from_fraction(1.5).is_none());
    "from zero debt, equal shares alternate 1, 0. After the first half-unit tie pays 1, \
     restoring that credit and offering one unit at 3/4 pays 0. The half-unit bound applies \
     to the whole history, not to the interval since restore"
        .into()
}

fn serve_card() -> String {
    let shares = Partition::from_ends(&[3, 5, 6]).unwrap();
    let mut owed = [0_i64; 3];
    let mut order = Vec::new();
    let e = euclid(3);
    for _ in 0..6 {
        order.push(serve(&mut owed, shares).unwrap());
        assert_eq!(owed.iter().sum::<i64>(), 0);
        assert!(owed.iter().all(|&balance| balance <= 5));
        let balances = e.vector(&owed.map(|balance| balance as f64));
        assert_eq!(e.dot(&balances, &e.vector(&[1.0; 3])), 0.0);
    }
    assert_eq!(order, [0, 1, 0, 2, 1, 0]);
    assert_eq!(owed, [0, 0, 0]);

    let mut offset = [0, 3, 0];
    assert_eq!(serve(&mut offset, shares), Some(1));
    assert_eq!(offset, [3, -1, 1]); // the supplied sum was three

    let mut short = [0_i64; 2];
    assert!(serve(&mut short, shares).is_none() && short == [0, 0]);
    "from zero balances, shares 3:2:1 serve members 0, 1, 0, 2, 1, 0 and finish at zero. \
     Starting instead from (0, 3, 0), one turn gives (3, −1, 1): the sum stays three"
        .into()
}

fn settle_card() -> String {
    let shares = Partition::from_ends(&[1, 4]).unwrap();
    let mut owed = [0_i64, 0];
    let picked = reserve(&mut owed, shares, 5).unwrap();
    assert_eq!((picked, owed), (1, [5, -5]));
    settle(&mut owed, shares, picked, 5, 2).unwrap();
    assert_eq!(owed, [2, -2]);
    // The same balances as charging the true cost from the start.
    let mut direct = [0_i64, 0];
    assert_eq!(reserve(&mut direct, shares, 2), Some(1));
    assert_eq!(direct, owed);

    // With a prior balance the reservation can change the winner.
    let prior = [1, -1];
    let mut booked = prior;
    let winner = serve(&mut booked, shares).unwrap();
    assert_eq!(winner, 0);
    let mut canceled = booked;
    settle(&mut canceled, shares, winner, 1, 0).unwrap();
    assert_eq!(canceled, prior);
    assert_eq!(settle(&mut canceled, shares, winner, 0, 1), None);
    assert_eq!(canceled, prior);
    settle(&mut booked, shares, winner, 1, 2).unwrap();
    let mut repicked = prior;
    assert_eq!(reserve(&mut repicked, shares, 2), Some(1));
    assert_eq!((booked, repicked), ([-5, 5], [3, -3]));

    // The correction (2 − 5)·(1, 3 − 4) is orthogonal to the all-ones reader.
    let e = euclid(2);
    let correction = e.vector(&[-3.0, 3.0]);
    assert_eq!(e.dot(&correction, &e.vector(&[1.0, 1.0])), 0.0);
    assert!(close(
        &add(&e.vector(&[5.0, -5.0]), &correction),
        &e.vector(&[2.0, -2.0]),
        0.0
    ));

    let before = owed;
    assert!(settle(&mut owed, shares, 5, 5, 2).is_none() && owed == before);
    "settling 5 at 2 leaves (2, −2) for the recorded pick. From (1, −1), booking at 1 \
     and settling at 2 charges member 0; picking afresh at 2 would charge member 1"
        .into()
}

fn mean() -> String {
    let (a, b) = (2.0_f64, 8.0_f64);
    let geometric = geometric_mean(a, b);
    let arithmetic = (a + b) / 2.0;
    let harmonic = 2.0 / (1.0 / a + 1.0 / b);
    assert!(near(geometric, 4.0, 1e-12) && arithmetic == 5.0 && near(harmonic, 3.2, 1e-12));
    // Judged by ratio, the geometric mean has the smallest worst miss.
    let worst = |pick: f64| (pick / a).max(b / pick);
    assert!(near(worst(geometric), 2.0, 1e-12));
    assert!(worst(arithmetic) == 2.5 && near(worst(harmonic), 2.5, 1e-12));
    // Judged by difference, the arithmetic mean has.
    let reach = |pick: f64| (pick - a).abs().max((b - pick).abs());
    assert!(reach(arithmetic) < reach(geometric));
    // Shares are pooled by adding counts, not by averaging the shares.
    let pooled = (1.0 + 30.0) / (2.0 + 100.0);
    assert!(near(pooled, 0.3039, 1e-4) && near((0.5 + 0.3) / 2.0, 0.4, 1e-12));

    let h = hyperbolic();
    let (x, y) = (a.ln(), b.ln());
    let middle = boost(&h, (x + y) / 2.0);
    assert!(close(
        &h.gp(&middle, &middle),
        &h.gp(&boost(&h, x), &boost(&h, y)),
        1e-12
    ));
    // Averaging the two boosts coefficient by coefficient leaves the group.
    let average = times(&add(&boost(&h, x), &boost(&h, y)), 0.5);
    let norm = h.gp(&average, &h.rev(&average))[0];
    assert!(near(norm, ((x - y) / 4.0).cosh().powi(2), 1e-12) && norm > 1.1);
    "between 2 and 8 the geometric mean is 4, the arithmetic 5, the harmonic 3.2; judged by \
     ratio the worst miss is 2 for the geometric mean and 2.5 for the others; the average of \
     two boosts is not a boost"
        .into()
}

fn promise() -> String {
    // (1) A real inverse move: a versor, undone by its reverse.
    let moved = cut::transport(0.25, log(3.0)).unwrap();
    assert!(near(
        cut::transport(moved, log(3.0).inverse()).unwrap(),
        0.25,
        1e-13
    ));
    let h = hyperbolic();
    let x = 3.0_f64.ln();
    assert!(close(
        &h.gp(&boost(&h, x), &boost(&h, -x)),
        &h.scalar(1.0),
        1e-12
    ));

    // (2) An exact address: the origin shifted to the start of the cell.
    let view = Partition::from_ends(&[3, 5, 6]).unwrap();
    assert!(
        (0..6).all(|rank| view.locate(rank).and_then(|address| view.rank(address)) == Some(rank))
    );
    let l = line();
    assert_eq!(view.locate(4), Some((1, 1)));
    assert_eq!(
        l.sandwich(&translator(&l, -3.0), &point(&l, 4.0)),
        point(&l, 1.0)
    );

    // (3) Three lossy maps. Rounding is not additive, and its fibers are not
    // shifted copies of one another; no determinant is defined for it.
    assert_eq!(ends(&[3.0, 2.0, 1.0], 6), ends(&[3.2, 1.9, 0.9], 6));
    assert_eq!((ends(&[1.0, 1.0], 1)[0], ends(&[1.0, 1.0], 2)[0]), (0, 1));
    assert_eq!(end_fibers(), [9, 15, 17, 15, 9]);
    // A read to fewer coordinates: an address read as its cell alone. Its
    // fibers are the cells, and a matrix of one row has no determinant.
    let mut owned = [0; 3];
    for rank in 0..6 {
        owned[view.locate(rank).unwrap().0] += 1;
    }
    assert_eq!(owned, [3, 2, 1]);
    // A linear projector of a named plane into itself is the one case with a
    // determinant: (quotient, remainder) ↦ (quotient, 0) is additive, and
    // the images of its two basis vectors span no area.
    let keep = |[quotient, _]: [f64; 2]| [quotient, 0.0];
    let ([a, b], [c, d]) = (keep([2.0, 5.0]), keep([1.0, 7.0]));
    assert_eq!(keep([3.0, 12.0]), [a + c, b + d]);
    assert_eq!(
        det(&[keep([1.0, 0.0]).to_vec(), keep([0.0, 1.0]).to_vec()]),
        0.0
    );

    // (4) A grant that depends on what was carried: grant and carry together
    // return the numerator they were divided from.
    let half = Share::of(1, 1).unwrap();
    let (first, carried) = Credit::EVEN.grant(1, half);
    let (second, _) = carried.grant(1, half);
    assert_eq!((first, second), (1, 0));
    assert_eq!(
        (u128::from(first) << 64) | u128::from(carried.bits()),
        u128::from(Credit::EVEN.bits()) + half.numerator()
    );
    "one move returns (a cut moved by power 3 and back), one address is exact, one rounding \
     maps two weight lists to the same ends and its fibers hold 9, 15, 17, 15 and 9 cuts, one \
     read of a cell has fibers of 3, 2 and 1, and one grant differs with the carried credit"
        .into()
}
