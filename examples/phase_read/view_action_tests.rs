use super::*;
use geometry::{BLIND, COARSE, FINE, OTHER, TILTED};

// Independent row normalization and angular enclosure; no scaled cross
// products or word encoder. The epsilon only adjudicates the known tangency.
fn literal(mode: Mode, direction: Direction, RadiusSq(num, den): RadiusSq) -> Mask {
    let coefficients = match mode {
        Mode::Opening | Mode::Precision => BLIND,
        Mode::Near | Mode::NearFine => TILTED,
        Mode::Alternate => OTHER,
        Mode::Direct => unreachable!(),
    };
    let norm = |x: [f64; 3]| x[0].hypot(x[1]).hypot(x[2]);
    let p = direction.map(f64::from);
    let re = coefficients.map(|a| a[0] as f64);
    let im = coefficients.map(|a| a[1] as f64);
    let normalizer = norm(re).hypot(norm(im)) * norm(p);
    let u = (re[0] * p[0] + re[1] * p[1] + re[2] * p[2]) / normalizer;
    let v = (im[0] * p[0] + im[1] * p[1] + im[2] * p[2]) / normalizer;
    let center = v.atan2(u);
    let error = ((num as f64 / den as f64).sqrt() / u.hypot(v)).asin();
    let edges: &[_] = match mode {
        Mode::Precision | Mode::NearFine => &FINE,
        _ => &COARSE,
    };
    let cut = |i: usize| (edges[i][1] as f64).atan2(edges[i][0] as f64);
    const TOL: f64 = 1e-12;
    (0..=edges.len())
        .filter(|&b| {
            (b == 0 || center + error >= cut(b - 1) - TOL)
                && (b == edges.len() || center - error < cut(b) - TOL)
        })
        .fold(0, |mask, b| mask | (1 << b))
}

#[test]
fn view_action_keeps_exact_alias_and_near_alias_distinct() {
    let [a, b, _] = DIRECTIONS;
    assert_eq!(disk(BLIND, a), disk(BLIND, b));
    assert_ne!(Goal::Changed.side(a), Goal::Changed.side(b));
    assert_eq!(
        words(Mode::Precision, a, SMALL),
        words(Mode::Precision, b, SMALL)
    );
    assert_eq!(disk(TILTED, a).0, [96, 49]);
    assert_eq!(disk(TILTED, b).0, [96, 50]);
    assert_eq!(words(Mode::Near, a, SMALL), words(Mode::Near, b, SMALL));
    assert_eq!(
        words(Mode::NearFine, a, SMALL) & words(Mode::NearFine, b, SMALL),
        0
    );

    // Independent normalized orthonormal rows for the alternate: real
    // (3,0,0)/5 and imaginary (0,4,0)/5 on the real direction subspace,
    // accompanied by the corresponding imaginary-coordinate axes.
    // With unit inputs, the distances squared to the pi/4 ray are
    // (3*x - 4*y)^2 / (2*25*5). The nearer one touches at 2/125.
    for p in [a, b] {
        let side = 3 * i64::from(p[0]) - 4 * i64::from(p[1]);
        assert!(side * side * SMALL.1 > 2 * 25 * 5 * SMALL.0);
    }
    assert_eq!(words(Mode::Alternate, a, SMALL), 0b01);
    assert_eq!(words(Mode::Alternate, b, SMALL), 0b10);
    assert_eq!(Mode::Alternate.encode([5, 5]), Word::Phase(1));
    assert_eq!(words(Mode::Alternate, a, TANGENCY), 0b11);
    assert_eq!(words(Mode::Alternate, b, TANGENCY), 0b10);
}

#[test]
fn view_action_all_words_agree_with_literal_disk_and_consumer() {
    for radius in [SMALL, TANGENCY, RadiusSq(0, 1)] {
        for mode in MODES.into_iter().filter(|&m| m != Mode::Direct) {
            for p in DIRECTIONS {
                assert_eq!(
                    words(mode, p, radius),
                    literal(mode, p, radius),
                    "{mode:?} at {p:?}"
                );
                for initial in 0..=1 {
                    if literal(Mode::Opening, p, radius) & (1 << initial) == 0 {
                        continue;
                    }
                    let old = support(Mode::Opening, Word::Phase(initial), radius);
                    for bin in 0..=mode.cuts().len() as u8 {
                        if literal(mode, p, radius) & (1 << bin) == 0 {
                            continue;
                        }
                        let live = old & support(mode, Word::Phase(bin), radius);
                        let expected = DIRECTIONS
                            .iter()
                            .enumerate()
                            .filter(|&(_, &q)| {
                                literal(Mode::Opening, q, radius) & (1 << initial) != 0
                                    && literal(mode, q, radius) & (1 << bin) != 0
                            })
                            .fold(0, |set, (i, _)| set | (1 << i));
                        assert_eq!(live, expected);
                        for goal in [Goal::Opening, Goal::Changed] {
                            if let Verdict::Side(side) = decide(goal, live) {
                                assert_eq!(side, goal.side(p));
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn view_action_prices_settlement_and_failed_acquisition() {
    let early = run(&CASES[1], Policy::Select, false);
    assert_eq!(
        (early.chosen, early.verdict, early.loss),
        (Some(Mode::Alternate), Verdict::Side(true), 0)
    );
    assert_eq!(
        early.bill,
        Bill {
            read: 2,
            setup: 1,
            payload_bits: 2,
            bytes: 14
        }
    );
    assert_eq!(
        run(&CASES[2], Policy::Select, false).verdict,
        Verdict::Side(false)
    );
    for i in [0, 7] {
        let hold = run(&CASES[i], Policy::Select, false);
        assert_eq!(
            (hold.chosen, hold.verdict, hold.loss),
            (None, Verdict::Side(true), 0)
        );
        assert_eq!(
            (hold.bill.bytes, hold.bill.read, hold.bill.setup),
            (7, 0, 0)
        );
    }
    for (i, expected) in [
        (3, (2, 1, 2, 14)),
        (4, (0, 0, 1, 7)),
        (5, (2, 1, 1, 13)),
        (6, (2, 1, 2, 14)),
    ] {
        let failed = run(&CASES[i], Policy::Buy(Mode::Alternate), false);
        assert_eq!((failed.verdict, failed.loss), (Verdict::Hold, HOLD));
        let Bill {
            read,
            setup,
            payload_bits,
            bytes,
        } = failed.bill;
        assert_eq!((read, setup, payload_bits, bytes), expected);
    }
    assert_eq!(
        run(&CASES[4], Policy::Select, false).chosen,
        Some(Mode::NearFine)
    );
    assert_eq!(
        run(&CASES[6], Policy::Select, false).chosen,
        Some(Mode::Direct)
    );
    let direct = run(&CASES[1], Policy::Buy(Mode::Direct), false);
    assert_eq!(direct.verdict, early.verdict);
    assert_eq!((direct.bill.bytes, direct.bill.payload_bits), (16, 25));
}

#[test]
fn view_action_a_mismatched_receipt_cannot_shrink_support() {
    let case = &CASES[1];
    let request = Request::for_mode(Mode::Alternate);
    let mut wrong = case.expose(request);
    wrong.bytes[3] ^= 1;
    let mut live = 0b011;
    let mut bill = Bill::default();
    receive(&mut live, &mut bill, &wrong, request, case.rights(), false);
    assert_eq!(decide(case.goal, live), Verdict::Hold);
    assert_eq!(bill.bytes, wrong.len);
    assert_eq!(bill.payload_bits, 0);
}
