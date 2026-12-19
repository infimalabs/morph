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
        frame
            .measure(0, 0, &pulse(&mut Divider::new(), i), Fault::Clear)
            .0
    });
    let without = solve(lit.iter(), next);
    let (dark, _) = frame.measure(0, 0, &[0; TICKS], Fault::Clear);
    let with = solve(lit.iter().chain([&dark]), next);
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
    // Repeat each eight-tick diagnostic twice for a full meter window.
    let ticks = TICKS as i64;
    let exact = |on, count| Receipt {
        shot: 0,
        end: 0,
        arrives: 0,
        on,
        lower: count,
        upper: count,
        raw: count,
        clipped: false,
    };
    let partial = starved.map(|row| exact(row.map(|n| 2 * n), 2 * ticks));
    assert_eq!(solve(partial.iter(), rows).choice(0), None);
    let measured_a = exact([ticks, 0, 0], 5 * ticks);
    assert_eq!(
        solve(partial.iter().chain([&measured_a]), rows).choice(2),
        Some(0)
    );
}

#[test]
fn pulse_meter_unequal_durations_can_reverse_the_best_duty() {
    assert_eq!(
        [0, 1].map(|ambient| {
            let plant = Plant {
                ambient,
                gains: [1, 0, 0],
            };
            direct(&[1], plant) - direct(&[2; 3], plant)
        }),
        [1, -1]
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
            for [ambient, a, b, c] in [
                [1, 6, 2, 2],
                [1, 2, 6, 2],
                [1, 2, 2, 6],
                [1, 3, 3, 3],
                [1, 0, 4, 6],
                [0; 4],
            ] {
                let scene = Frame {
                    plant: Plant {
                        ambient,
                        gains: [a, b, c],
                    },
                    quantum,
                    noise,
                    ..replay::fixture()[0]
                };
                let readings = tapes.map(|tape| scene.measure(0, 0, &tape, Fault::Clear).0);
                let actual = solve(readings.iter(), predictions);
                let mut survivors = 0;
                let mut bounds = [(i64::MAX, i64::MIN); 3];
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
                    let [a, b, c] = gains;
                    for ((lo, hi), x) in bounds.iter_mut().zip([world.ambient, a - c, b - c]) {
                        *lo = (*lo).min(x);
                        *hi = (*hi).max(x);
                    }
                    let next = tapes.map(|t| direct(&t, world));
                    for i in 0..3 {
                        best[i] &= next.iter().all(|&n| n <= next[i]);
                    }
                }
                assert_eq!(actual.feasible, survivors);
                let [ambient, ac, bc] = bounds;
                assert_eq!(actual.ambient, Some(ambient));
                assert_eq!(actual.contrasts, Some([ac, bc]));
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
        on: [TICKS as i64, 0, 0],
        lower: -3,
        upper: -1,
        raw: -2,
        clipped: false,
    };
    let verdict = solve([&conflicting].into_iter(), predictions);
    assert_eq!((verdict.feasible, verdict.choice(0)), (0, None));
    assert_eq!((verdict.ambient, verdict.contrasts), (None, None));
}

#[test]
fn pulse_meter_late_distinguishing_reply_cannot_change_the_duty() {
    let prefix = replay::fixture()[0];
    let [a, c] = [[4, 4, 1], [3, 3, 4]].map(|gains| Frame {
        plant: Plant { ambient: 0, gains },
        ..prefix
    });
    let run =
        |frame: Frame, fault| replay::play(&[prefix, Frame { fault, ..frame }], Policy::Causal);
    let unresolved_a = run(a, Fault::Late);
    let unresolved_c = run(c, Fault::Late);
    let delivered = run(c, Fault::Clear);
    assert_eq!(unresolved_a[1].verdict, unresolved_c[1].verdict);
    assert_eq!(unresolved_c[1].verdict.as_ref().unwrap().choice(0), None);
    assert_eq!((unresolved_c[1].duty, delivered[1].duty), (0, 2));
    assert_eq!((unresolved_c[1].fees, delivered[1].fees), (6, 9));
    assert_eq!((unresolved_c[1].count, delivered[1].count), (52, 56));
    let clipped = run(c, Fault::Clip);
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
            assert!((o.reading.lower..=o.reading.upper).contains(&o.count));
            assert_eq!(
                o.count,
                TICKS as i64 * f.plant.ambient + dot(o.reading.on, f.plant.gains)
            );
        }
    }
}
