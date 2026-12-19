use super::*;

const SEAL_FEE: usize = 2;
const RECORD_DECISIONS: usize = 2;
const RAW_PREFIX: [Command; 3] = [A, B, A];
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

fn feedback_record(clock: &mut Clock, x: u8, turnaround: usize) -> [u8; 2] {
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
    [first, first ^ middle]
}

fn feedback_raw(clock: &mut Clock, x: u8, turnaround: usize) -> [u8; 2] {
    let [first, before, second] = RAW_PREFIX.map(|command| clock.command(command));
    let p = parity(x, first);
    let q = parity(before, second);
    let z = p ^ q;
    clock.elapsed += turnaround;
    let tail: &[Command] = match (z, q) {
        (0, _) => &[B],
        (_, 1) => &[A, B, B, B],
        _ => &[B, A, B, B],
    };
    for &command in tail {
        clock.command(command);
    }
    [p, z]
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
        Method::Feedback(Quality::Record)
            if rights.ticks
                && RECORD_LIMIT + RECORD_DECISIONS * rights.turnaround <= rights.deadline =>
        {
            Some(feedback_record(&mut plant, x, rights.turnaround))
        }
        Method::Feedback(Quality::Raw)
            if rights.ticks && RAW_LIMIT + rights.turnaround <= rights.deadline =>
        {
            Some(feedback_raw(&mut plant, x, rights.turnaround))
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
        let (resume, read, label) = packed_tick(true, Q, cmd, result.label.unwrap()).unwrap();
        let expected = (phase as u8, reply, packed(true, phase, state));
        assert_eq!(expected, (resume as u8, read, label));
        assert_eq!(
            expected,
            (actual as u8, observed, packed(true, actual, successor))
        );
    }
    if matches!(quality, Quality::Raw) {
        assert_eq!(clock.state, opening);
    }
}

fn assert_tape(result: &Settlement, replies: &[u8], delay: impl Fn(usize) -> usize) {
    let clock = &result.plant;
    assert_eq!(
        (clock.ticks, result.fee, result.seal_attempts),
        (replies.len(), replies.len(), 0)
    );
    for (i, (&reply, &received)) in replies.iter().zip(&clock.receipts).enumerate() {
        assert_eq!(
            received,
            Reply {
                at: i + 1 + delay(i),
                x: reply
            }
        );
    }
    assert_eq!(clock.elapsed, replies.len() + delay(replies.len() - 1));
}

fn assert_hold(result: &Settlement, opening: Word) {
    assert!(matches!(result.plant.phase, Q));
    assert_eq!(result.label, None);
    assert_eq!(result.plant.state, opening);
    assert_eq!(
        (
            result.plant.ticks,
            result.plant.elapsed,
            result.seal_attempts,
            result.fee
        ),
        (0, 0, 0, 0)
    );
}

#[test]
fn clock_adaptive_diagnostic_settles_every_opening_at_its_promised_quality() {
    for i in 0..STATES {
        let opening @ [x, y, z] = word(i);
        let p = y % 2;
        let odd = z % 2;
        let q = p ^ odd;
        let a = (x + 2 * p) % MOD;
        let b = (x + 2 * q) % MOD;
        let shifted_y = (y + 2 * z) % MOD;
        for quality in [Quality::Record, Quality::Raw] {
            let rights = Rights {
                deadline: preset(quality).len(),
                ..LIVE
            };
            let fixed = run(opening, Method::Preset(quality), rights, None);
            assert_return(opening, &fixed, quality);
            let tape = [a, x, x, b, x, x, x, x];
            assert_tape(&fixed, &tape[..preset(quality).len()], |_| 0);
            if matches!(quality, Quality::Record) {
                assert_eq!(fixed.plant.direct_y(true), Some(shifted_y));
            }
        }
        let record = run(opening, Method::Feedback(Quality::Record), LIVE, None);
        assert_return(opening, &record, Quality::Record);
        let record_tape: &[u8] = match (p, q) {
            (0, 0) => &[x, x, x, x],
            (0, _) => &[x, x, b, x, x],
            (_, 0) => &[a, x, x, x, x],
            _ => &[a, x, x, b, x, x],
        };
        assert_tape(&record, record_tape, |_| 0);
        assert_eq!(record.plant.direct_y(false), None);
        assert_eq!(record.plant.direct_y(true), Some(shifted_y));

        let moved = (x + 2) % MOD;
        let raw_tape: &[u8] = match (odd, q) {
            (0, _) => &[a, a, x, x],
            (_, 1) => &[a, a, moved, x, x, x, x],
            _ => &[a, a, moved, moved, x, x, x],
        };
        for turnaround in 0..=1 {
            let rights = Rights {
                turnaround,
                deadline: RAW_LIMIT + turnaround,
                ..LIVE
            };
            let raw = run(opening, Method::Feedback(Quality::Raw), rights, None);
            assert_return(opening, &raw, Quality::Raw);
            assert_tape(&raw, raw_tape, |i| turnaround * usize::from(i >= 3));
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

    assert!(early.fee < run(opening, Method::Preset(Quality::Record), LIVE, None).fee);
    for (turnaround, best_raw) in [7, 8, 8].into_iter().enumerate() {
        // Odd y, even z is the serial record peak; odd z is the raw peak.
        for (quality, case, elapsed, best) in [
            (Quality::Record, [0, 1, 0], 6 + 2 * turnaround, 6),
            (Quality::Raw, opening, 7 + turnaround, best_raw),
        ] {
            let rights = Rights { turnaround, ..LIVE };
            let mut fastest = usize::MAX;
            for (method, cutoff) in [
                (Method::Feedback(quality), elapsed),
                (Method::Preset(quality), preset(quality).len()),
            ] {
                let exact = Rights {
                    deadline: cutoff,
                    ..rights
                };
                let actual = run(case, method, exact, None);
                assert_return(case, &actual, quality);
                assert_eq!(actual.plant.elapsed, cutoff);
                let short = Rights {
                    deadline: cutoff - 1,
                    ..rights
                };
                assert_hold(&run(case, method, short, None), case);
                fastest = fastest.min(actual.plant.elapsed);
            }
            assert_eq!(fastest, best);
        }
    }
    let denied = Rights {
        ticks: false,
        deadline: RAW.len(),
        ..LIVE
    };
    for method in [
        Method::Feedback(Quality::Record),
        Method::Preset(Quality::Raw),
    ] {
        assert_hold(&run(opening, method, denied, None), opening);
    }
    assert_hold(
        &run(
            opening,
            Method::Seal,
            Rights {
                read: false,
                ..LIVE
            },
            Some(seal),
        ),
        opening,
    );
}

#[test]
fn clock_adaptive_diagnostic_rejects_late_and_wrong_opening_advice() {
    let opening = [0, 2, 1];
    let timely = Seal {
        stamp: REQUEST,
        arrival: LIVE.deadline,
        parities: [0, 1],
    };
    let late = Seal {
        arrival: timely.arrival + 1,
        ..timely
    };
    let wrong_stamps = [
        Stamp {
            source: REQUEST.source + 1,
            ..REQUEST
        },
        Stamp {
            epoch: REQUEST.epoch - 1,
            ..REQUEST
        },
        Stamp {
            sample: REQUEST.sample - 1,
            ..REQUEST
        },
    ];
    let invalid = [(None, 0), (Some(late), 0)]
        .into_iter()
        .chain(wrong_stamps.map(|stamp| (Some(Seal { stamp, ..timely }), 1)));
    for (bad, delivered) in invalid {
        // A preannouncement can justify Hold before issue. Blind purchase
        // uses the same underlying offer without knowing whether it will fit.
        assert_hold(&run(opening, Method::Hold, LIVE, bad), opening);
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
        assert_eq!(held.plant.elapsed, LIVE.deadline);
    }
    let shifted = run(opening, Method::Feedback(Quality::Record), LIVE, None);
    let other_opening = [0, 0, 1];
    let unchanged = run(other_opening, Method::Feedback(Quality::Raw), LIVE, None);
    assert_return(other_opening, &unchanged, Quality::Raw);
    assert_eq!(shifted.plant.state, unchanged.plant.state);
    assert_eq!(shifted.plant.direct_y(true), Some(other_opening[1]));
    assert_ne!(shifted.plant.direct_y(true), Some(opening[1]));
}
