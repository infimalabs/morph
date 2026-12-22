//! Checks for the sensing mechanisms: what a reading can still decide, what
//! lines two readings up, what a reading is worth, and how sampling aliases.

#[cfg(test)]
#[path = "cube_reports.rs"]
mod cube_reports;

#[cfg(test)]
#[path = "interval_cover.rs"]
mod interval_cover;

#[cfg(test)]
#[path = "report_compatibility.rs"]
mod report_compatibility;

#[cfg(test)]
#[path = "report_adaptive.rs"]
mod report_adaptive;

#[cfg(test)]
#[path = "report_faults.rs"]
mod report_faults;

#[cfg(test)]
#[path = "signed_retrieval.rs"]
mod signed_retrieval;

#[cfg(test)]
#[path = "source_faults.rs"]
mod source_faults;

use std::f64::consts::{FRAC_PI_3, FRAC_PI_6, TAU};

use morph::{
    LogScale,
    credit::{Credit, Share},
    experimental::evidence::{Verdict, decide},
    paid_read::price_read,
    split, turn,
};

use crate::{
    Card, ends,
    ga::{Mv, add, boost, close, euclid, hyperbolic, line, near, plane, rotor, translator},
    geometric_mean,
};

pub const CARDS: &[Card] = &[
    Card {
        id: "SENSE.FIBER",
        arrow: "projection; buys; aligns",
        witness: fiber,
    },
    Card {
        id: "SENSE.ALIGN",
        arrow: "reading; forgets; aligns",
        witness: align,
    },
    Card {
        id: "SENSE.VALUE",
        arrow: "reading; buys",
        witness: value,
    },
    Card {
        id: "SENSE.DITHER",
        arrow: "projection; carries",
        witness: dither,
    },
    Card {
        id: "SENSE.SCAN",
        arrow: "turn; keeps; multi-scale",
        witness: scan,
    },
    Card {
        id: "SENSE.ODDS",
        arrow: "ratio; keeps",
        witness: odds,
    },
    Card {
        id: "SENSE.ALIAS",
        arrow: "turn; forgets; aligns",
        witness: alias,
    },
];

fn fiber() -> String {
    use morph::experimental::leech::shortest_completions;
    assert_eq!(shortest_completions([None, None, Some(0)]), 4_320);
    assert_eq!(shortest_completions([Some(0), Some(0), None]), 240);
    assert_eq!(decide(0b1110, 0b1000, Some(0b1000), 7, 7), Verdict::Buy);
    assert_eq!(decide(0b0110, 0b1000, None, 7, 7), Verdict::Action(false));
    assert_eq!(decide(0b1110, 0b1000, None, 7, 7), Verdict::Insufficient);
    assert_eq!(decide(0b1000, 0b1000, None, 7, 8), Verdict::Stale);
    assert_eq!(
        decide(0, 0b1000, Some(0b1000), 7, 7),
        Verdict::Contradiction
    );
    // A label that does not separate the remaining worlds is not worth buying.
    assert_eq!(
        decide(0b1100, 0b1000, Some(0b0011), 7, 7),
        Verdict::Insufficient
    );

    // Each label is a projector onto the worlds it leaves possible; two labels
    // compose to the projector of the intersection, in either order.
    let e = euclid(4);
    let project = |mask: u64, v: &Mv| {
        let mut out = e.scalar(0.0);
        for world in (0..4).filter(|world| mask >> world & 1 == 1) {
            out[1 << world] = e.dot(v, &e.blade(1 << world));
        }
        out
    };
    let belief = e.vector(&[1.0, 2.0, 3.0, 4.0]);
    let (first, second) = (0b1110, 0b0111);
    let both = project(first & second, &belief);
    assert!(close(
        &project(first, &project(second, &belief)),
        &both,
        0.0
    ));
    assert!(close(
        &project(second, &project(first, &belief)),
        &both,
        0.0
    ));
    assert!(close(&project(first, &both), &both, 0.0));
    "with worlds 1, 2, 3 possible and only world 3 calling for action, one label on world 3 is \
     worth buying; without it the answer is insufficient, not a guess; a reading from epoch 7 \
     used at epoch 8 is stale"
        .into()
}

fn align() -> String {
    // Two records with the same energy: the sum depends on how they line up.
    let e = euclid(2);
    let x = e.vector(&[1.0, 2.0]);
    for (y, cross, energy) in [([2.0, -1.0], 0.0, 10.0), ([1.0, 2.0], 5.0, 20.0)] {
        let y = e.vector(&y);
        assert_eq!((e.dot(&x, &x), e.dot(&y, &y)), (5.0, 5.0));
        assert_eq!(e.dot(&x, &y), cross);
        let sum = add(&x, &y);
        assert_eq!(e.dot(&sum, &sum), energy);
        assert_eq!(energy, 5.0 + 5.0 + 2.0 * cross);
    }
    // A cyclic shift pairs both samples; cropping keeps just the overlap.
    let shifted = e.vector(&[2.0, 1.0]);
    assert_eq!(e.dot(&x, &shifted), 4.0);
    let overlap = e.vector(&[0.0, 1.0]);
    assert_eq!(e.dot(&x, &overlap), 2.0);
    // Readings are comparable only on one epoch; the reader refuses otherwise.
    assert_eq!(decide(0b01, 0b01, None, 3, 4), Verdict::Stale);
    "records (1, 2) and (2, −1) each have energy 5 and sum to energy 10; (1, 2) with itself \
     sums to 20; the difference is twice the cross term, which neither energy shows; a \
     one-sample shift moves the cross term from 5 to 4 cyclically or 2 on the overlap"
        .into()
}

fn value() -> String {
    // Columns: skip, act. Regret relative to the best payoff in each world
    // is (4,0) in the first and (0,6) in the second. Each has mass 20/40.
    let perfect = price_read(&[[80, 0], [0, 120]], 40, 1).unwrap();
    let weak = price_read(&[[11 * 4, 9 * 6], [9 * 4, 11 * 6]], 40, 1).unwrap();
    assert_eq!((perfect.stop, perfect.informed, perfect.buy), (80, 0, true));
    assert_eq!((weak.stop, weak.informed, weak.buy), (80, 80, false));

    // Value is the gain in the best reading of the belief by the payoff
    // covector; a reading that never changes the sign of that product is worth 0.
    let e = euclid(2);
    let reader = e.vector(&[4.0, -6.0]);
    let sign = |belief: [f64; 2]| e.dot(&reader, &e.vector(&belief)) > 0.0;
    assert_eq!((sign([0.55, 0.45]), sign([0.45, 0.55])), (false, false));
    assert_eq!((sign([1.0, 0.0]), sign([0.0, 1.0])), (true, false));
    "when acting pays 4 in one world and costs 6 in the other at even odds, a perfect reading \
     is worth 2 and a reading that only shifts the odds to 55:45 is worth 0, because it never \
     changes the decision"
        .into()
}

fn dither() -> String {
    let share = Share::of(3, 7).unwrap();
    let (mut credit, mut carried, mut plain) = (Credit::EVEN, 0, 0);
    for _ in 0..10 {
        let (granted, next) = credit.grant(1, share);
        carried += granted;
        credit = next;
        plain += 0.3_f64.round() as u64;
    }
    assert_eq!((carried, plain), (3, 0));
    // Whole-unit widths do not return the fractions they were cut from.
    let cut = ends(&[3.2, 1.9, 0.9], 6);
    assert_eq!([cut[0], cut[1] - cut[0], cut[2] - cut[1]], [3, 2, 1]);

    // The carried word is the missing coordinate. Output and word together
    // return the numerator they were divided from; the output alone is
    // shared by other words.
    let (out, kept) = Credit::EVEN.grant(1, share);
    assert_eq!(
        (u128::from(out) << 64) | u128::from(kept.bits()),
        u128::from(Credit::EVEN.bits()) + share.numerator()
    );
    let other = Credit::from_bits(Credit::EVEN.bits() + 1).grant(1, share);
    assert_eq!(other.0, out);
    assert_ne!(other.1, kept);

    // In the algebra each input is a translator by the share numerator and
    // each whole output a translator back by 2⁶⁴. At a share of 3/4 four
    // inputs give three units and the translators multiply to 1.
    let most = Share::of(3, 1).unwrap();
    let (mut word, mut total) = (Credit::EVEN, 0);
    for _ in 0..4 {
        let (granted, next) = word.grant(1, most);
        total += granted;
        word = next;
    }
    assert_eq!((total, word), (3, Credit::EVEN));
    let l = line();
    let inputs = translator(&l, 4.0 * most.numerator() as f64);
    let outputs = translator(&l, -(total as f64) * 2.0_f64.powi(64));
    assert_eq!(l.gp(&inputs, &outputs), l.scalar(1.0));
    "three tenths of a unit, ten times: carrying the remainder grants 3 whole units, rounding \
     each time grants 0; widths 3, 2, 1 do not return the weights 3.2, 1.9, 0.9"
        .into()
}

fn gaps(positions: &mut [f64]) -> (f64, f64) {
    positions.sort_by(f64::total_cmp);
    let count = positions.len();
    let all = (0..count).map(|i| (positions[(i + 1) % count] - positions[i]).rem_euclid(1.0));
    all.fold((1.0, 0.0), |(low, high): (f64, f64), gap| {
        (low.min(gap), high.max(gap))
    })
}

fn scan() -> String {
    let unit = 2.0_f64.powi(64);
    let golden =
        |count: u64| -> Vec<f64> { (0..count).map(|n| turn::golden(n) as f64 / unit).collect() };
    // Eight golden points are less even than eight equal steps...
    let (_, widest) = gaps(&mut golden(8));
    assert!(near(widest, 0.1459, 1e-4) && widest > 0.125);
    // ...but every prefix is fairly even, where a sweep stopped early is not.
    let mut worst = 0.0_f64;
    for count in 2..=64 {
        let (narrowest, widest) = gaps(&mut golden(count));
        worst = worst.max(widest * count as f64);
        assert!(widest / narrowest < 2.62);
    }
    assert!(worst < 1.87);
    let mut sweep: Vec<f64> = (0..5).map(|n| f64::from(n) / 8.0).collect();
    assert_eq!(gaps(&mut sweep).1 * 5.0, 2.5);

    let p = plane();
    let step = rotor(&p, TAU * golden(2)[1]);
    let twice = p.gp(&step, &step);
    let v = p.sandwich(&twice, &p.vector(&[1.0, 0.0]));
    assert!(near(
        (v[2].atan2(v[1]) / TAU).rem_euclid(1.0),
        golden(3)[2],
        1e-9
    ));
    "eight golden points leave a widest gap of 0.1459 against 0.125 for eight equal steps, but \
     for every count from 2 to 64 the widest gap is under 1.87 times the even gap and under \
     2.62 times the narrowest; an equal-step sweep stopped at 5 of 8 leaves 2.5 times"
        .into()
}

fn odds() -> String {
    let prior = split::from_weights(1.0, 3.0).unwrap();
    let evidence = LogScale::from_factor(9.0).unwrap();
    let posterior = prior.compose(evidence).unwrap();
    assert!(near(split::shares(posterior)[0], 0.75, 1e-12));
    // Two opinions at odds 1 and 4 pool to odds 2, their geometric mean.
    let pooled = LogScale::from_factor(geometric_mean(1.0, 4.0)).unwrap();
    assert!(near(split::shares(pooled)[0], 2.0 / 3.0, 1e-12));
    assert!(near((0.5 + 0.8) / 2.0, 0.65, 1e-12));
    // Pooling then updating equals updating then pooling only for the geometric pool.
    let update = |odds: f64| odds * 9.0;
    assert!(near(
        geometric_mean(update(1.0), update(4.0)),
        update(geometric_mean(1.0, 4.0)),
        1e-9
    ));
    // On the angle chart a share is sin²: 1/4 is 30 degrees, 3/4 is 60.
    assert!(near(0.25_f64.sqrt().asin(), FRAC_PI_6, 1e-12));
    assert!(near(0.75_f64.sqrt().asin(), FRAC_PI_3, 1e-12));

    let h = hyperbolic();
    let product = h.gp(&boost(&h, prior.ln()), &boost(&h, evidence.ln()));
    assert!(close(&product, &boost(&h, posterior.ln()), 1e-12));
    "odds of 1 to 3 times evidence of 9 to 1 are odds of 3 to 1, a share of 0.75; opinions at \
     odds 1 and 4 pool to odds 2, a share of 2/3, where averaging the shares gives 0.65 and \
     does not commute with new evidence"
        .into()
}

fn alias() -> String {
    // Sampled eight times a turn, one cycle and nine cycles are the same record.
    let p = plane();
    for n in 0..8 {
        let at = |cycles: f64| {
            let r = rotor(&p, TAU * cycles * f64::from(n) / 8.0);
            p.sandwich(&r, &p.vector(&[1.0, 0.0]))
        };
        assert!(close(&at(1.0), &at(9.0), 1e-9));
        assert!(n % 4 == 0 || !close(&at(1.0), &at(7.0), 1e-9));
    }
    // A pulse every 4 slots at offset 1, looked for 16 times.
    let pulse = |slot: u64| slot % 4 == 1;
    let clocked = (0..16).filter(|look| pulse(look * 4)).count();
    let order: Vec<u64> = (0..16).map(|n| turn::rank(turn::golden(n), 16)).collect();
    assert_eq!(order, [0, 9, 3, 13, 7, 1, 11, 5, 15, 8, 2, 12, 6, 0, 10, 4]);
    let spread = order.iter().filter(|&&slot| pulse(slot)).count();
    assert_eq!((clocked, spread), (0, 4));

    // Every tape is inverted against a forward simulation. Compressing the
    // seven steps into one keeps the endpoints, where the bottom unit and
    // zero agree; only tick 5 separates them.
    let axis = |j| -> [i64; 8] { std::array::from_fn(|i| i64::from(i == j)) };
    let recovered = (0..8)
        .filter(|&j| crate::frame::scalar_scan(axis(j)).2 == axis(j))
        .count();
    assert_eq!(recovered, 8);
    let (bottom, _, _) = crate::frame::scalar_scan(axis(7));
    let (zero, _, _) = crate::frame::scalar_scan([0; 8]);
    assert_eq!([bottom[0], bottom[7]], [zero[0], zero[7]]);
    let seen: Vec<usize> = (0..8).filter(|&t| bottom[t] != zero[t]).collect();
    assert_eq!(seen, [5]);
    let (tape, next, closed) = crate::frame::scalar_scan([1, 2, 3, 4, 5, 6, 7, 8]);
    format!(
        "at eight samples a turn, one cycle and nine cycles give identical samples; a look every 4 \
         slots misses the pulse that sixteen golden-ordered looks see {spread} times. \
         Split scan 1213121: the bottom unit reads {bottom:?} and zero reads {zero:?}, apart \
         only at tick {}. All {recovered} basis axes are recovered. The mixed start reads \
         {tape:?}; a held-out label-3 step reads {next}, as forecast; closing instead restores \
         {closed:?}.",
        seen[0]
    )
}
