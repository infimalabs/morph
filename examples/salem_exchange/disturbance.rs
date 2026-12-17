use super::History;
use morph::experimental::joining::port;

// Events are (surface kick, bulk kick, meter offset), applied after reading
// the pre-tick history; the offset applies to that tick's reading itself.
fn observe(
    mut w: History,
    reuse_meter: bool,
    event: impl Fn(usize) -> [i64; 3],
) -> [(i64, History); 9] {
    std::array::from_fn(|i| {
        let [surface, bulk, offset] = event(i);
        let y = w[2] + offset;
        let sample = (y, w);
        if i < 8 {
            let feedback = if reuse_meter { y } else { w[2] };
            w = port::next(w, surface - feedback).unwrap();
            w[3] += bulk;
        }
        sample
    })
}

fn centered(i: usize, event: [i64; 3]) -> [i64; 3] {
    if i == 4 { event } else { [0; 3] }
}

fn residuals(y: [i64; 9]) -> [i128; 5] {
    std::array::from_fn(|i| i128::from(y[i]) + i128::from(y[i + 4]))
}

pub(super) fn print() {
    let start = [4, 1, 7, 2];
    for (name, event, reuse) in [
        ("surface", [1, 0, 0], false),
        ("bulk", [0, 1, 0], false),
        ("meter", [0, 0, 1], false),
        ("meter reused for feedback", [0, 0, 1], true),
    ] {
        let tape = observe(start, reuse, |i| centered(i, event));
        let y = tape.map(|sample| sample.0);
        let impulse = port::impulse(y).unwrap();
        println!("{name}: residuals {:?}; {impulse:?}", residuals(y));
        if event == [1, 0, 0] {
            let h = i64::try_from(impulse.surface).unwrap();
            let repaired = port::next(tape[8].1, h - y[8]).unwrap();
            let clean = port::next(start, -start[2]).unwrap(); // clean tick 8 restores start
            let wrong = port::next(tape[8].1, -h - y[8]).unwrap();
            assert_eq!(repaired, clean);
            assert_ne!(wrong, clean);
            println!("same-sign repair {repaired:?}; opposite-sign kick gives {wrong:?}");
        }
    }
    let tape = observe(start, false, |i| {
        [i64::from(i == 4), -i64::from((3..=5).contains(&i)), 0]
    });
    let quiet = observe(start, false, |_| [0; 3]);
    assert_eq!(tape.map(|x| x.0), quiet.map(|x| x.0));
    assert_eq!(tape[4].1[3], quiet[4].1[3] - 1);
    assert_eq!(tape[8].1, quiet[8].1);
    println!("quiet surface, nonquiet bulk: identical nine reads and final history");
    let late = observe(start, false, |i| [i64::from(i == 5), 0, 0]);
    assert!(port::impulse(late.map(|x| x.0)).is_none());
    println!("a surface kick one tick late is inconsistent with these center-tick residuals");
    let alone = observe(start, false, |i| centered(i, [1, 0, 0])).map(|x| x.0);
    let views = |y: &[i64]| port::candidates(y).collect::<Vec<_>>();
    let interior = views(&alone);
    assert_eq!(interior, [(4, port::Event::Surface, 1)]);
    let clipped = views(&alone[2..7]);
    println!(
        "untimed surface pulse: {interior:?}; clipping to one residual leaves {} explanations",
        clipped.len()
    );
    let biased = observe(start, false, |i| [0, 0, if i % 2 == 0 { 3 } else { -3 }]);
    let r = residuals(biased.map(|x| x.0));
    println!(
        "alternating meter offset: quartic {r:?}; quintic {:?}",
        quintic(r)
    );
}

fn quintic(r: [i128; 5]) -> [i128; 4] {
    std::array::from_fn(|i| r[i] + r[i + 1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::experimental::joining::{long_next, port::ParkedImpulse, short_next};

    #[test]
    fn untimed_parked_pulses_include_every_clipped_candidate() {
        use port::Event::*;
        // Build traces from independent physical updates, not the shape table.
        let record = |j, kind, h: i64| {
            let mut w = [11, -5, 3, 7];
            std::array::from_fn::<_, 21, _>(|i| {
                let delta = if i == j { h } else { 0 };
                let y = w[2]
                    + if matches!(kind, Meter | FeedbackMeter) {
                        delta
                    } else {
                        0
                    };
                let kick = if kind == FeedbackMeter { -y } else { -w[2] };
                w = port::next(w, kick + if kind == Surface { delta } else { 0 }).unwrap();
                if kind == Bulk {
                    w[3] += delta;
                }
                y
            })
        };
        for j in [8, 9, 12] {
            for kind in [Surface, Bulk, Meter, FeedbackMeter] {
                for h in [-7, 2] {
                    let y = record(j, kind, h);
                    assert_eq!(
                        port::candidates(&y).collect::<Vec<_>>(),
                        [(j, kind, i128::from(h))]
                    );
                }
            }
        }
        let quiet = record(8, Surface, 0);
        assert!(port::candidates(&quiet).next().is_none());
        assert!(port::candidates(&quiet[..4]).next().is_none());
        let mut impossible = quiet;
        impossible[0] += 1;
        impossible[20] += 1;
        assert!(port::candidates(&impossible).next().is_none());
        // At the last tick a sensor spike is indistinguishable from one reused
        // for feedback: the kick from that feedback has not reached the meter.
        let end = record(20, Meter, -7);
        assert_eq!(end, record(20, FeedbackMeter, -7));
        let candidates = port::candidates(&end).collect::<Vec<_>>();
        assert!(
            candidates.contains(&(20, Meter, -7)) && candidates.contains(&(20, FeedbackMeter, -7))
        );
        // For a single observed nonzero sum every nonzero template coefficient
        // yields a distinct explanation. Sums may need more than 64 bits.
        let one = [i64::MAX; 5];
        let h = 2 * i128::from(i64::MAX);
        let mut expected = vec![
            (0, Meter, h),
            (0, FeedbackMeter, h),
            (1, Surface, h),
            (1, FeedbackMeter, -h),
            (2, Surface, h),
            (2, Bulk, h),
            (2, FeedbackMeter, -h),
            (3, Surface, h),
            (3, FeedbackMeter, -h),
            (4, Meter, h),
            (4, FeedbackMeter, h),
        ];
        let answers = port::candidates(&one).collect::<Vec<_>>();
        assert_eq!(answers.len(), expected.len());
        assert!(expected.drain(..).all(|answer| answers.contains(&answer)));
    }

    #[test]
    fn nominated_pulses_recover_net_values_but_not_the_command_source() {
        let start = [11, -5, 3, 7];
        for s in [-3, 0, 2] {
            for b in [-2, 0, 1] {
                for e in [-4, 0, 3] {
                    for reuse in [false, true] {
                        let tape = observe(start, reuse, |i| centered(i, [s, b, e]));
                        let net = s - if reuse { e } else { 0 };
                        let equivalent = observe(start, false, |i| centered(i, [net, b, e]));
                        assert_eq!(tape, equivalent);
                        assert_eq!(
                            port::impulse(tape.map(|x| x.0)),
                            Some(ParkedImpulse {
                                meter: e.into(),
                                surface: net.into(),
                                bulk: b.into(),
                            })
                        );
                    }
                }
            }
        }
        for j in [3, 5] {
            let tape = observe(start, false, |i| [i64::from(i == j), 0, 0]);
            assert_eq!(port::impulse(tape.map(|x| x.0)), None);
        }
    }

    #[test]
    fn same_sign_repair_restores_the_full_unforced_forecast() {
        let start = [-5, 2, 9, -1];
        for h in [-2, 3] {
            let tape = observe(start, false, |i| centered(i, [h, 0, 0]));
            let (s, actual) = tape[8];
            let repair = i64::try_from(port::impulse(tape.map(|x| x.0)).unwrap().surface).unwrap();
            let restored = port::next(actual, repair - s).unwrap();
            let wanted = port::next(start, -start[2]).unwrap();
            assert_eq!(restored, wanted);
            assert_eq!(port::next(restored, 0), port::next(wanted, 0));
            let wrong = port::next(actual, -repair - s).unwrap();
            assert_eq!(wrong[2], wanted[2] - 2 * h);
            assert_ne!(port::next(wrong, 0), port::next(restored, 0));
        }
    }

    #[test]
    fn a_quintic_multiple_is_blind_to_an_alternating_meter_offset() {
        let tape = observe([4, 1, 7, 2], false, |i| {
            [0, 0, if i % 2 == 0 { 3 } else { -3 }]
        });
        let y = tape.map(|x| x.0);
        let r = residuals(y);
        assert_eq!(r, [6, -6, 6, -6, 6]);
        assert_eq!(quintic(r), [0; 4]);
        // Even a symmetric residual is only a *compatible* center event.
        assert_eq!(
            port::impulse(y),
            Some(ParkedImpulse {
                meter: 6,
                surface: -6,
                bulk: 12
            })
        );
    }

    #[test]
    fn the_independent_six_tick_mode_obeys_only_the_long_plastic_law() {
        let clock = [1, 1, 0, -1, -1, 0];
        let mut w = [1, 1, 0, -1, -1];
        for i in 0..6 {
            w = long_next(w).unwrap();
            assert_eq!(w[4], clock[(i + 5) % 6]);
        }
        assert_eq!(clock[3] - short_next([1, 1, 0]).unwrap()[2], -3);
    }

    #[test]
    fn residuals_and_bulk_difference_can_exceed_i64() {
        let (a, b) = (i64::MIN, i64::MAX);
        let y = [0, a, b, a, 0, a, b, a, 0];
        assert_eq!(
            port::impulse(y),
            Some(ParkedImpulse {
                meter: 0,
                surface: 2 * i128::from(a),
                bulk: 2 * (i128::from(b) - i128::from(a)),
            })
        );
    }
}
