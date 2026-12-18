use super::*;

// A nonempty feasible gain interval either contains a host endpoint or
// starts where some two boundary lines meet within one exposure. Test
// those rational candidates by direct substitution, allowing a different
// intercept for each exposure when only gain carries.
fn compatible(groups: &[&[Band]], low: i32, high: i32) -> bool {
    let d = i128::from;
    let on_gain = |n: i128, q: i128| {
        (d(low) * q..=d(high) * q).contains(&n)
            && groups.iter().all(|group| {
                let offsets = group.iter().map(|band| {
                    let (lo, hi) = band.bounds();
                    let at_x = n * d(band.x);
                    (q * d(lo) - at_x, q * d(hi) - at_x)
                });
                offsets.clone().map(|(lo, _)| lo).max() <= offsets.map(|(_, hi)| hi).min()
            })
    };
    if on_gain(d(low), 1) || on_gain(d(high), 1) {
        return true;
    }
    for group in groups {
        for a in *group {
            for b in group.iter().filter(|b| b.x > a.x) {
                let (l, h) = a.bounds();
                let (u, v) = b.bounds();
                for y in [l, h] {
                    for z in [u, v] {
                        if on_gain(d(z) - d(y), d(b.x) - d(a.x)) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

fn oracle(evidence: &Evidence<'_>, prior: &[Band], change: Change) -> Option<(i32, i32)> {
    let [lo, hi] = evidence.counts;
    let mut fresh = evidence.rows.to_vec();
    fresh.push(Band::new(0, lo, hi)?);
    let last = fresh.len() - 1;
    let mut expected = Vec::new();
    for mass in GRID {
        fresh[last].x = mass;
        let past = if change == Change::Offset { prior } else { &[] };
        if compatible(&[past, &fresh], 1, 4) {
            expected.push(mass);
        }
    }
    expected.first().copied().zip(expected.last().copied())
}

#[test]
fn retare_policy_verdicts_match_independent_half_planes() {
    let (calibration, plants) = parse(DEMO).unwrap();
    for plant in &plants {
        for policy in POLICIES {
            let (evidence, _) = run(&calibration, plant, policy, io::sink()).unwrap();
            let expected = if policy == Policy::Direct && plant.delay <= DEADLINE {
                Some((plant.mass, plant.mass))
            } else {
                oracle(&evidence, &calibration.prior, plant.change)
            };
            assert_eq!(evidence.assess(), expected, "{} {policy:?}", plant.name);
        }
    }

    let uncertain = parse(&DEMO.replace("0 0 0", "0 -1 1").replace("4 8 8", "4 7 9"))
        .unwrap()
        .0;
    for change in [Change::Same, Change::Offset, Change::Gain] {
        for lo in -3..=11 {
            for width in 0..=2 {
                for zero in -1..=1 {
                    let mut evidence = Evidence::new(&uncertain, change, FRESH, [lo, lo + width]);
                    evidence.accept(Readout::Zero, [zero, zero + width]);
                    evidence.accept(Readout::Span, [8 - width, 8 + width]);
                    assert_eq!(
                        evidence.assess(),
                        oracle(&evidence, &uncertain.prior, change)
                    );
                }
            }
        }
    }
}

#[test]
fn retare_exact_repeat_and_zero_have_distinct_blind_spots() {
    let (calibration, plants) = parse(DEMO).unwrap();
    let check = |name, policy| {
        let plant = plants.iter().find(|p| p.name == name).unwrap();
        let (evidence, bill) = run(&calibration, plant, policy, io::sink()).unwrap();
        (evidence.counts, verdict(evidence.assess()), bill.fees)
    };
    for (a, b, read, next, fee) in [
        (
            "drift-pass",
            "drift-reject",
            Policy::Repeat,
            Policy::Tare,
            1,
        ),
        ("gain-pass", "gain-reject", Policy::Tare, Policy::Full, 2),
    ] {
        assert_eq!(check(a, read), ([6, 6], Verdict::Hold, 1));
        assert_eq!(check(b, read), ([6, 6], Verdict::Hold, 1));
        assert_eq!(check(a, next), ([6, 6], Verdict::Pass, fee));
        assert_eq!(check(b, next), ([6, 6], Verdict::Reject, fee));
        assert_eq!(check(a, Policy::Selective), check(a, next));
        assert_eq!(check(b, Policy::Selective), check(b, next));
    }
    assert_eq!(
        check("quiet", Policy::Selective),
        ([4, 4], Verdict::Pass, 0)
    );
    assert_eq!(check("quiet", Policy::Full), ([4, 4], Verdict::Pass, 2));
    assert_eq!(check("conflict", Policy::Cached).1, Verdict::Inconsistent);
}

#[test]
fn retare_receipt_gates_preserve_the_paid_drain() {
    let (calibration, plants) = parse(DEMO).unwrap();
    for (name, fees, late_or_refused) in [
        ("late", 2, "arrival=3 stamp=1 values=[12, 12] late"),
        ("denied", 0, "refused fee=0"),
        ("foreign", 2, "mixed-exposure"),
    ] {
        let plant = plants.iter().find(|p| p.name == name).unwrap();
        let mut trace = Vec::new();
        let (evidence, bill) = run(&calibration, plant, Policy::Full, &mut trace).unwrap();
        assert_eq!(verdict(evidence.assess()), Verdict::Hold);
        assert_eq!(
            bill,
            Bill {
                attempts: fees,
                replies: fees,
                fees
            }
        );
        assert!(
            std::str::from_utf8(&trace)
                .unwrap()
                .contains(late_or_refused)
        );
    }

    // At the deadline the first reply can inform the decision but cannot
    // justify a second purchase. A fixed full calibration still pays both.
    let late = plants.iter().find(|p| p.name == "late").unwrap();
    let (evidence, bill) = run(&calibration, late, Policy::Selective, io::sink()).unwrap();
    assert_eq!(evidence.rows.as_ref(), &[Band::new(0, 0, 0).unwrap()]);
    assert_eq!(verdict(evidence.assess()), Verdict::Hold);
    assert_eq!(bill.fees, 1);
}
