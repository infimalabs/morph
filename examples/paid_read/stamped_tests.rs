use super::*;

// A source may give a whole arbitrary tuple. Count disagreeing domains,
// without constructing the decoder's per-source intersections.
fn literal(reports: &[Report], one_bad: bool) -> (u64, Verdict) {
    let mut worlds = 0;
    let mut possible = [false; 2];
    for x in 0..=1 {
        for b in 0..=1 {
            let mut errors = [false; 3];
            for report in reports {
                let (source, expected) = match report.channel {
                    Sum => (0, x + b),
                    Reference => (0, b),
                    Direct => (1, x),
                    Audit => (2, x),
                };
                if expected != report.value {
                    errors[source] = true;
                }
            }
            if errors.into_iter().filter(|&bad| bad).count() <= usize::from(one_bad) {
                worlds |= 1 << (2 * x + b);
                possible[x as usize] = true;
            }
        }
    }
    let verdict = match possible {
        [false, false] => Verdict::Contradiction,
        [true, true] => Verdict::Insufficient,
        [_, high] => Verdict::Action(high),
    };
    (worlds, verdict)
}

#[test]
fn a_fault_may_replace_the_whole_calibration_tuple() {
    for sum in 0..=2 {
        for copy in 0..=2 {
            for bits in 0..8 {
                let reports = [
                    Sum.report(sum),
                    Sum.report(copy),
                    Reference.report(bits & 1),
                    Direct.report(bits >> 1 & 1),
                    Audit.report(bits >> 2),
                ];
                for end in 1..=reports.len() {
                    for one_bad in [false, true] {
                        let slice = &reports[..end];
                        let worlds = support(slice.iter().copied(), one_bad);
                        let actual = decide(worlds, SIGNAL, None, EPOCH, EPOCH);
                        assert_eq!((worlds, actual), literal(slice, one_bad));
                    }
                }
            }
        }
    }
}

#[test]
fn match_the_authorized_reply_before_billing_the_action() {
    for channel in [Sum, Reference, Direct] {
        for value in 0..=2 {
            let ok = channel.report(value);
            let rejected = [
                None,
                Some(Report {
                    sample: SAMPLE - 1,
                    ..ok
                }),
                Some(Report {
                    epoch: EPOCH - 1,
                    ..ok
                }),
                Some(Report {
                    arrival: DEADLINE + 1,
                    ..ok
                }),
                Some(Report {
                    source: Source::Inspector,
                    ..ok
                }),
                Some(Audit.report(value)),
            ];
            for one_bad in [false, true] {
                for may_act in [false, true] {
                    let check = |reply, accepted: &[Report]| {
                        let out = follow(Some((channel, 2)), |_| reply, one_bad, may_act);
                        let (worlds, verdict) = literal(accepted, one_bad);
                        assert_eq!((out.worlds, out.verdict), (worlds, verdict));
                        let action = match verdict {
                            Verdict::Action(x) if may_act => Some(x),
                            _ => None,
                        };
                        assert_eq!(out.action, action);
                        for truth in [false, true] {
                            let cost = action.map_or(PASS, |x| WRONG * u64::from(x != truth));
                            assert_eq!(out.bill(truth), 2 + cost);
                        }
                    };
                    check(Some(ok), &[Sum.report(1), ok]);
                    for reply in rejected {
                        check(reply, &[Sum.report(1)]);
                    }
                }
            }
        }
    }
}

#[test]
fn price_every_timeout_without_converting_the_quote_to_authority() {
    let offers = [(Sum, 0), (Reference, 2), (Direct, 1)];
    assert_eq!(choose(&offers), Some((Direct, 1)));
    assert_eq!(choose(&offers[..2]), Some((Reference, 2)));
    assert_eq!(choose(&[(Direct, 3)]), None);
    for menu in [&offers[..1], &[]] {
        let out = follow(choose(menu), |_| panic!("unearned read"), false, true);
        assert_eq!(out.bill(true), 4);
    }
    for offer in offers {
        let (channel, fee) = offer;
        let mut total = 0;
        let mut histories = 0;
        for x in [false, false, true] {
            for timely in [false, true, true, true] {
                let value = match channel {
                    Sum => 1,
                    Reference => u8::from(!x),
                    _ => u8::from(x),
                };
                let reply = timely.then(|| channel.report(value));
                let out = follow(Some(offer), |_| reply, false, true);
                total += out.bill(x);
                histories += 1;
            }
        }
        let price = quote(offer);
        let abstain = histories * PASS;
        assert_eq!(price.stop, abstain);
        assert_eq!(total, price.informed + histories * fee);
        assert_eq!(price.buy, total < abstain);
    }
    let buy = choose(&[(Reference, 2)]);
    let out = follow(buy, |_| Some(Reference.report(0)), true, true);
    assert_eq!(out.verdict, Verdict::Insufficient);
    assert_eq!(out.bill(true), 6);
}
