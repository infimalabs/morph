use super::*;

const SEAL_FEE: usize = 2;
const DECISIONS: usize = 2;
const PRESET_MIDDLE: usize = RECORD.len() / 2;
const TICK_DEADLINE: usize = RAW_LIMIT;

#[derive(Clone, Copy)]
enum Method {
    Feedback(Quality),
    Preset(Quality),
    Seal,
    Hold,
}

// The host declares the matched source opening; this is not its raw word.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    source: u8,
    epoch: u8,
    sample: u8,
}

const REQUEST: Stamp = Stamp {
    source: 5,
    epoch: 2,
    sample: 9,
};

#[derive(Clone, Copy)]
struct Seal {
    stamp: Stamp,
    arrival: usize,
    parities: [u8; 2],
}

#[derive(Clone, Copy)]
struct Rights {
    ticks: bool,
    read: bool,
    deadline: usize,
    turnaround: usize,
    request: Stamp,
}

const LIVE: Rights = Rights {
    ticks: true,
    read: true,
    deadline: TICK_DEADLINE,
    turnaround: 0,
    request: REQUEST,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reply {
    at: usize,
    x: u8,
}

const NO_REPLY: Reply = Reply { at: 0, x: 0 };

struct Clock {
    phase: Phase,
    state: Word,
    elapsed: usize,
    ticks: usize,
    receipts: [Reply; RAW.len()],
}

impl Clock {
    fn new(state: Word) -> Self {
        Self {
            phase: Q,
            state,
            elapsed: 0,
            ticks: 0,
            receipts: [NO_REPLY; RAW.len()],
        }
    }

    fn command(&mut self, command: Command) -> u8 {
        let (phase, x, next) = tick(true, self.phase, command, self.state).unwrap();
        self.elapsed += 1;
        self.receipts[self.ticks] = Reply {
            at: self.elapsed,
            x,
        };
        self.ticks += 1;
        (self.phase, self.state) = (phase, next);
        x
    }

    fn direct_y(&self, admitted: bool) -> Option<u8> {
        admitted.then(|| self.state[1])
    }
}

fn parity(x: u8, reply: u8) -> u8 {
    ((MOD + reply - x) % MOD) / 2
}

fn feedback(clock: &mut Clock, x: u8, quality: Quality, turnaround: usize) -> [u8; 2] {
    let first = parity(x, clock.command(A));
    clock.elapsed += turnaround;
    if first != 0 {
        clock.command(A);
    }
    let before = clock.command(B);
    let middle = parity(before, clock.command(A));
    clock.elapsed += turnaround;
    if middle != 0 {
        clock.command(A);
    }
    clock.command(B);
    let z = first ^ middle;
    if matches!(quality, Quality::Raw) && z != 0 {
        clock.command(B);
        clock.command(B);
    }
    [first, z]
}

fn preset(quality: Quality) -> &'static [Command] {
    match quality {
        Quality::Record => &RECORD,
        Quality::Raw => &RAW,
    }
}

struct Settlement {
    plant: Clock,
    label: Option<u8>,
    seal_attempts: usize,
    seal_delivered: usize,
    fee: usize,
}

fn run(opening: Word, method: Method, rights: Rights, offer: Option<Seal>) -> Settlement {
    let x = packed(false, Q, opening);
    let mut plant = Clock::new(opening);
    let mut seal_attempts = 0;
    let mut seal_delivered = 0;
    let parities = match method {
        Method::Feedback(quality)
            if rights.ticks
                && quality.limit() + DECISIONS * rights.turnaround <= rights.deadline =>
        {
            Some(feedback(&mut plant, x, quality, rights.turnaround))
        }
        Method::Preset(quality) if rights.ticks && preset(quality).len() <= rights.deadline => {
            for &command in preset(quality) {
                plant.command(command);
            }
            let p = parity(x, plant.receipts[0].x);
            Some([p, p ^ parity(x, plant.receipts[PRESET_MIDDLE].x)])
        }
        Method::Seal if rights.read => {
            seal_attempts = 1;
            plant.elapsed = rights.deadline;
            offer
                .filter(|seal| seal.arrival <= rights.deadline)
                .and_then(|seal| {
                    seal_delivered = 1;
                    plant.elapsed = seal.arrival;
                    (seal.stamp == rights.request).then_some(seal.parities)
                })
        }
        _ => None,
    };
    Settlement {
        label: parities.map(|[p, z]| packed(true, Q, [x, p, z])),
        fee: plant.ticks + seal_attempts * SEAL_FEE,
        plant,
        seal_attempts,
        seal_delivered,
    }
}

fn assert_return(opening: Word, result: &Settlement, quality: Quality) {
    let clock = &result.plant;
    assert_eq!(result.label, Some(packed(true, Q, opening)));
    assert!(matches!(clock.phase, Q));
    for cmd in COMMANDS {
        let (phase, reply, state) = tick(true, Q, cmd, opening).unwrap();
        let (actual, observed, successor) = tick(true, clock.phase, cmd, clock.state).unwrap();
        assert_eq!(
            (phase as u8, reply, packed(true, phase, state)),
            (actual as u8, observed, packed(true, actual, successor))
        );
    }
    if matches!(quality, Quality::Raw) {
        assert_eq!(clock.state, opening);
    }
}

#[test]
fn clock_adaptive_diagnostic_settles_every_opening_at_its_promised_quality() {
    let fixed_rights = Rights {
        deadline: RAW.len(),
        ..LIVE
    };
    for i in 0..STATES {
        let opening @ [x, y, z] = word(i);
        let p = y % 2;
        let odd = z % 2;
        let q = p ^ odd;
        let expected_ticks = 4 + usize::from(p + q);
        for quality in [Quality::Record, Quality::Raw] {
            let feedback = run(opening, Method::Feedback(quality), LIVE, None);
            let fixed = run(opening, Method::Preset(quality), fixed_rights, None);
            for result in [&feedback, &fixed] {
                assert_return(opening, result, quality);
            }
            let restore_tail = if matches!(quality, Quality::Raw) {
                2 * usize::from(odd)
            } else {
                0
            };
            let end = expected_ticks + restore_tail;
            assert_eq!(
                (feedback.plant.ticks, feedback.plant.elapsed, feedback.fee),
                (end, end, end)
            );
            assert_eq!(fixed.plant.ticks, preset(quality).len());
            let observations = &feedback.plant.receipts[..end];
            assert_eq!(
                observations[0],
                Reply {
                    at: 1,
                    x: (x + 2 * p) % MOD
                }
            );
            let middle = 2 + usize::from(p);
            assert_eq!(observations[middle].x, (x + 2 * q) % MOD);
            assert_eq!(observations[end - 1], Reply { at: end, x });
            assert_eq!(feedback.plant.direct_y(false), None);
            assert_eq!(
                feedback.plant.direct_y(true),
                Some((y + 2 * z + restore_tail as u8 * z) % MOD)
            );
        }
    }
}

#[test]
fn clock_adaptive_diagnostic_prices_choices_before_the_first_tick() {
    let opening = [0, 2, 1];
    let seal = Seal {
        stamp: REQUEST,
        arrival: LIVE.deadline,
        parities: [0, 1],
    };
    let early = run(opening, Method::Seal, LIVE, Some(seal));
    assert_return(opening, &early, Quality::Raw);
    assert_eq!(
        (
            early.plant.elapsed,
            early.plant.ticks,
            early.seal_attempts,
            early.seal_delivered,
            early.fee
        ),
        (LIVE.deadline, 0, 1, 1, SEAL_FEE)
    );

    let slow = Rights {
        turnaround: 1,
        deadline: RAW.len(),
        ..LIVE
    };
    for (i, (record_elapsed, raw_elapsed)) in
        [(6, 6), (7, 9), (8, 8), (7, 9)].into_iter().enumerate()
    {
        let case = [0, (i / 2) as u8, (i % 2) as u8];
        let ample = Rights {
            deadline: RAW_LIMIT + DECISIONS,
            ..slow
        };
        for (quality, elapsed) in [
            (Quality::Record, record_elapsed),
            (Quality::Raw, raw_elapsed),
        ] {
            let active = run(case, Method::Feedback(quality), ample, None);
            assert_eq!(active.plant.elapsed, elapsed);
            assert_return(case, &active, quality);
            let fixed = run(case, Method::Preset(quality), slow, None);
            assert_return(case, &fixed, quality);
            assert!(fixed.plant.elapsed <= ample.deadline);
        }
    }

    for (method, rights) in [
        (Method::Hold, LIVE),
        (Method::Feedback(Quality::Raw), slow),
        (Method::Preset(Quality::Raw), LIVE),
        (
            Method::Feedback(Quality::Record),
            Rights {
                ticks: false,
                ..LIVE
            },
        ),
        (
            Method::Seal,
            Rights {
                read: false,
                ..LIVE
            },
        ),
    ] {
        let result = run(opening, method, rights, Some(seal));
        assert_eq!(
            (
                result.label,
                result.plant.state,
                result.plant.ticks,
                result.plant.elapsed,
                result.fee
            ),
            (None, opening, 0, 0, 0)
        );
    }
}

#[test]
fn clock_adaptive_diagnostic_rejects_late_and_wrong_opening_advice() {
    let opening = [0, 2, 1];
    let timely = Seal {
        stamp: REQUEST,
        arrival: LIVE.deadline,
        parities: [0, 1],
    };
    for (bad, delivered) in [
        (None, 0),
        (
            Some(Seal {
                arrival: timely.arrival + 1,
                ..timely
            }),
            0,
        ),
        (
            Some(Seal {
                stamp: Stamp {
                    source: REQUEST.source + 1,
                    ..REQUEST
                },
                ..timely
            }),
            1,
        ),
        (
            Some(Seal {
                stamp: Stamp {
                    epoch: REQUEST.epoch - 1,
                    ..REQUEST
                },
                ..timely
            }),
            1,
        ),
        (
            Some(Seal {
                stamp: Stamp {
                    sample: REQUEST.sample - 1,
                    ..REQUEST
                },
                ..timely
            }),
            1,
        ),
    ] {
        let held = run(opening, Method::Seal, LIVE, bad);
        assert_eq!(
            (
                held.label,
                held.plant.state,
                held.plant.ticks,
                held.seal_attempts,
                held.seal_delivered,
                held.fee
            ),
            (None, opening, 0, 1, delivered, SEAL_FEE)
        );
    }
    let shifted = run(opening, Method::Feedback(Quality::Record), LIVE, None);
    let other_opening = [0, 0, 1];
    let unchanged = run(other_opening, Method::Feedback(Quality::Raw), LIVE, None);
    assert_return(other_opening, &unchanged, Quality::Raw);
    assert_eq!(shifted.plant.state, unchanged.plant.state);
    assert_eq!(shifted.plant.direct_y(true), Some(other_opening[1]));
    assert_ne!(shifted.plant.direct_y(true), Some(opening[1]));
}
