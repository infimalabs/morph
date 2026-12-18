use super::{
    replay::{self, Fault, Frame, Policy},
    *,
};

fn direct(tape: &[u8], plant: Plant) -> i64 {
    let [a, b, c] = plant.gains;
    tape.iter().fold(0, |running, mask| {
        running
            + plant.ambient
            + match mask {
                0 => 0,
                1 => a,
                2 => b,
                4 => c,
                _ => panic!("not an acquired mask"),
            }
    })
}

#[test]
fn pulse_meter_dark_distinguishes_zero_gain_from_background() {
    let a = Plant {
        ambient: 1,
        gains: [5, 2, 0],
    };
    let b = Plant {
        ambient: 0,
        gains: [6, 3, 1],
    };
    let mut carried = Divider::new();
    for outer in 0..=4 {
        for inner in 0..=4 {
            let mut tape = [0; TICKS];
            carried.paint(
                Run {
                    ticks: TICKS,
                    outer,
                    inner,
                },
                &mut tape,
            );
            for end in 1..=TICKS {
                assert_eq!(direct(&tape[..end], a), direct(&tape[..end], b));
            }
        }
    }
    assert_eq!([direct(&[0; TICKS], a), direct(&[0; TICKS], b)], [16, 0]);
    let frame = Frame {
        plant: a,
        ..replay::fixture()[0]
    };
    let next = forecast(&Divider::new());
    let lit = std::array::from_fn::<_, 3, _>(|i| {
        frame.measure(0, 0, &pulse(&mut Divider::new(), i), Fault::Clear)
    });
    let without = solve(&lit, next);
    let dark = frame.measure(0, 0, &[0; TICKS], Fault::Clear);
    let with = solve(&[lit[0], lit[1], lit[2], dark], next);
    assert_eq!(
        (without.ambient, with.ambient),
        (Some((0, 1)), Some((1, 1)))
    );
    assert_eq!(without.contrasts, Some([(5, 5), (2, 2)]));
    assert_eq!((without.choice(2), with.choice(2)), (Some(0), Some(0)));
}

#[test]
fn pulse_meter_achieved_rank_not_commanded_rank() {
    let rows = forecast(&Divider::new());
    assert_eq!(rows, [[9, 3, 4], [3, 9, 4], [4, 4, 8]]);
    assert_eq!(determinant(rows), 384);
    assert_eq!(determinant([rows[0], rows[0], rows[2]]), 0);
    let starved = replay::phase_starved();
    assert_eq!(starved, [[0, 4, 4], [0, 8, 0], [0, 0, 8]]);
    assert_eq!(
        (
            determinant(starved),
            determinant([[2, 2, 4], starved[1], starved[2]])
        ),
        (0, 128)
    );
    let ticks = 8;
    let baseline_count = 2 * ticks;
    let stronger_count = 5 * ticks;
    let shape = Receipt {
        shot: 0,
        end: 0,
        arrives: 0,
        ticks,
        on: [0; 3],
        lower: baseline_count,
        upper: baseline_count,
        raw: baseline_count,
        clipped: false,
    };
    let partial = starved.map(|on| Receipt { on, ..shape });
    assert_eq!(solve(&partial, rows).choice(0), None);
    let measured_a = Receipt {
        on: [8, 0, 0],
        lower: stronger_count,
        upper: stronger_count,
        raw: stronger_count,
        ..shape
    };
    assert_eq!(
        solve(&[partial[0], partial[1], partial[2], measured_a], rows).choice(2),
        Some(0)
    );
}

#[test]
fn pulse_meter_solver_agrees_with_literal_tick_and_quantizer_oracle() {
    const COARSE_QUANTUM: i64 = 32;
    let tapes = std::array::from_fn::<_, 3, _>(|i| pulse(&mut Divider::new(), i));
    let predictions = tapes.map(|tape| achieved(&tape));
    let mut tested_uncertain = false;
    for quantum in [1, 7, COARSE_QUANTUM] {
        for noise in [-1, 0, 1] {
            for gains in [[6, 2, 2], [2, 6, 2], [2, 2, 6], [3, 3, 3], [0, 4, 6]] {
                let scene = Frame {
                    plant: Plant { ambient: 1, gains },
                    quantum,
                    noise,
                    ..replay::fixture()[0]
                };
                let readings = tapes.map(|tape| scene.measure(0, 0, &tape, Fault::Clear));
                let actual = solve(&readings, predictions);
                let mut survivors = 0;
                let mut best = [true; 3];
                for word in 0..4 * 7_i64.pow(3) {
                    let mut digits = word / 4;
                    let gains = std::array::from_fn(|_| {
                        let gain = digits % 7;
                        digits /= 7;
                        gain
                    });
                    let world = Plant {
                        ambient: word % 4,
                        gains,
                    };
                    if !readings.iter().zip(&tapes).all(|(r, t)| {
                        (-1..=1).any(|offset| {
                            (direct(t, world) + offset).div_euclid(quantum) * quantum == r.raw
                        })
                    }) {
                        continue;
                    }
                    survivors += 1;
                    let next = tapes.map(|t| direct(&t, world));
                    for i in 0..3 {
                        best[i] &= next.iter().all(|&n| n <= next[i]);
                    }
                }
                assert_eq!(actual.feasible, survivors);
                assert_eq!(best, std::array::from_fn(|i| actual.best & (1 << i) != 0));
                tested_uncertain |=
                    quantum == COARSE_QUANTUM && survivors > 1 && actual.choice(0).is_none();
            }
        }
    }
    assert!(tested_uncertain);
    let conflicting = Receipt {
        shot: 0,
        end: 0,
        arrives: 0,
        ticks: TICKS as i64,
        on: [TICKS as i64, 0, 0],
        lower: -3,
        upper: -1,
        raw: -2,
        clipped: false,
    };
    let verdict = solve(&[conflicting], predictions);
    assert_eq!((verdict.feasible, verdict.choice(0)), (0, None));
}

#[test]
fn pulse_meter_late_distinguishing_reply_cannot_change_the_duty() {
    let prefix = replay::fixture()[0];
    let a = Frame {
        plant: Plant {
            ambient: 0,
            gains: [4, 4, 1],
        },
        ..prefix
    };
    let c = Frame {
        plant: Plant {
            ambient: 0,
            gains: [3, 3, 4],
        },
        ..prefix
    };
    let unresolved_a = replay::play(
        &[
            prefix,
            Frame {
                fault: Fault::Late,
                ..a
            },
        ],
        Policy::Causal,
    );
    let unresolved_c = replay::play(
        &[
            prefix,
            Frame {
                fault: Fault::Late,
                ..c
            },
        ],
        Policy::Causal,
    );
    let delivered = replay::play(&[prefix, c], Policy::Causal);
    assert_eq!(unresolved_a[1].verdict, unresolved_c[1].verdict);
    assert_eq!(unresolved_c[1].verdict.as_ref().unwrap().choice(0), None);
    assert_eq!((unresolved_c[1].duty, delivered[1].duty), (0, 2));
    assert_eq!((unresolved_c[1].fees, delivered[1].fees), (6, 9));
    assert_eq!((unresolved_c[1].count, delivered[1].count), (52, 56));
    let clipped = replay::play(
        &[
            prefix,
            Frame {
                fault: Fault::Clip,
                ..c
            },
        ],
        Policy::Causal,
    );
    assert_eq!(clipped[1].verdict, unresolved_c[1].verdict);
    assert_eq!((clipped[1].duty, clipped[1].fees), (0, 6));
}

#[test]
fn pulse_meter_scores_emitted_service_after_change_and_return() {
    let frames = replay::fixture();
    let held = replay::play(&frames, Policy::Hold);
    let fixed = replay::play(&frames, Policy::Fixed);
    let live = replay::play(&frames, Policy::Causal);
    let dark = replay::play(&frames, Policy::Dark);
    assert_eq!(held, fixed);
    assert_eq!(
        [live[0].duty, live[2].duty, live[5].duty, live[6].duty],
        [0, 2, 2, 0]
    );
    assert!(live[2].count - live[2].fees > held[2].count - held[2].fees);
    assert_eq!(dark[0].service, held[0].service);
    assert!(dark[0].count - dark[0].fees < held[0].count - held[0].fees);
    assert_eq!(dark[3].fees, live[3].fees);
    for outcomes in [&held, &fixed, &live, &dark] {
        for (o, f) in outcomes.iter().zip(frames) {
            assert_eq!(o.count, direct(&o.service, f.plant));
            assert!(o.reading.fits(f.plant));
        }
    }
}
