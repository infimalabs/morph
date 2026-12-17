//! Two marked A₂ packets; the time labels, actuator schedule and observations
//! are separate. Arithmetic is exact for the finite fixtures below.
use super::{
    exact::{Q, int},
    packet_turn,
};
use std::array;

type Packet = [Q; 2];
type Joint = [Packet; 2];
const PERIOD: i32 = 12;
const END: i32 = 36;
const KICK: i32 = 18;
const START: [[i128; 2]; 2] = [[1, 0], [0, 2]];
fn start() -> Joint {
    START.map(|p| p.map(int))
}
fn turn(p: Packet, n: usize) -> Packet {
    packet_turn(p, n, int(0))
}
fn norm([a, b]: Packet) -> Q {
    a * a - a * b + b * b
}
fn total([a, b]: Joint) -> Q {
    norm(a) + norm(b)
}
fn frame(q: Joint, marks: [usize; 2]) -> Joint {
    array::from_fn(|i| turn(q[i], marks[i]))
}
fn unframe(q: Joint, marks: [usize; 2]) -> Joint {
    frame(q, marks.map(|k| (3 - k % 3) % 3))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Law {
    Simultaneous,
    LeftFirst,
    RightFirst,
    Uncoupled,
    Common,
    Broken,
}
// A left crossing opens an exchange; a right crossing turns its own marked
// packet. At a tie both centers take their input from the very same snapshot.
fn evolve(mut q: Joint, [l, r]: [bool; 2], law: Law) -> Joint {
    if l && r && matches!(law, Law::LeftFirst | Law::RightFirst) {
        let a = [law == Law::LeftFirst, law == Law::RightFirst];
        return evolve(
            evolve(q, a, Law::Simultaneous),
            [!a[0], !a[1]],
            Law::Simultaneous,
        );
    }
    q[0] = turn(q[0], usize::from(l));
    q[1] = turn(q[1], usize::from(if law == Law::Common { l } else { r }));
    if !l || matches!(law, Law::Uncoupled | Law::Common) {
        return q;
    }
    let [x, y] = q;
    let s = if law == Law::Broken { 4 } else { -4 };
    [
        array::from_fn(|i| (int(3) * x[i] + int(4) * y[i]) / int(5)),
        array::from_fn(|i| (int(s) * x[i] + int(3) * y[i]) / int(5)),
    ]
}

#[derive(Clone, Copy, Debug)]
struct Clocks {
    phase: [i32; 2],
    rate: [i32; 2],
    feedback: bool,
}
impl Clocks {
    fn advance(&mut self, kick: i32) -> [bool; 2] {
        let [l, r] = self.phase;
        // Weak reciprocal feedback outside a one-unit dead band. Never assign
        // one phase to the other. The free rates remain independent inputs.
        let correction = if self.feedback && (r - l).abs() > 1 {
            (r - l).signum()
        } else {
            0
        };
        self.phase = [
            l + self.rate[0] + correction,
            r + self.rate[1] - correction + kick,
        ];
        array::from_fn(|i| self.phase[i].div_euclid(PERIOD) > [l, r][i].div_euclid(PERIOD))
    }
}

/// `(physical tick, completed native turns per clock, turns applied to each packet)`.
type Stamp = (i32, [i32; 2], [i32; 2]);

#[derive(Debug, Default)]
struct PhaseRead {
    before: bool,
    recovered: Option<i32>,
    final_band: bool,
    slips: usize,
    max_late: i32,
    balance_faults: usize,
    kick: Stamp,
    entry: Option<Stamp>,
    end: Stamp,
}
fn experiment(
    rate: [i32; 2],
    offset: i32,
    feedback: bool,
    kick: i32,
    law: Law,
    verbose: bool,
) -> (PhaseRead, Joint) {
    let mut c = Clocks {
        phase: [0, offset],
        rate,
        feedback,
    };
    let mut q = start();
    let initial = total(q);
    let mut a = PhaseRead::default();
    let mut last_band = 0;
    let mut driven = [0; 2];
    for t in 1..=END {
        let old = q;
        let flags = c.advance(if t == KICK { kick } else { 0 });
        driven[0] += i32::from(flags[0]);
        driven[1] += i32::from(if law == Law::Common {
            flags[0]
        } else {
            flags[1]
        });
        let stamp = (t, c.phase.map(|p| p.div_euclid(PERIOD)), driven);
        if t == KICK {
            a.kick = stamp;
        }
        if t == END {
            a.end = stamp;
        }
        q = evolve(old, flags, law);
        let lag = c.phase[1] - c.phase[0];
        let band = (lag + PERIOD / 2).div_euclid(PERIOD);
        if t == KICK - 1 {
            a.before = lag.abs() <= 2;
        }
        if t >= KICK {
            if lag.abs() > 2 {
                a.entry = None;
            } else {
                a.entry.get_or_insert(stamp);
            }
        }
        if t > END - 8 {
            a.max_late = a.max_late.max(lag.abs());
            a.slips += (band - last_band).unsigned_abs() as usize;
        }
        last_band = band;
        a.balance_faults += usize::from(total(q) != initial);
        if verbose && flags != [false, false] {
            let local = q.map(norm);
            let delta = array::from_fn::<_, 2, _>(|i| local[i] - norm(old[i]));
            println!(
                "physical issue {} target {t}; native crossings {:?}, due {flags:?}, phase {:?}; local Q {:?} exchange {:?} total {:?}",
                t - 1,
                c.phase.map(|p| p.div_euclid(PERIOD)),
                c.phase,
                local.map(Q::parts),
                delta.map(Q::parts),
                total(q).parts()
            );
        }
    }
    a.final_band = a.max_late <= 2 && a.slips == 0;
    if !a.final_band {
        a.entry = None;
    } else if a.before {
        a.recovered = a.entry.map(|(t, _, _)| t - KICK);
    }
    (a, q)
}

// Different labels on the *same* physical events, including exact half-ticks.
// Reference coordinates are what an independent shared-clock read would see.
fn relabel() -> (Joint, Joint, usize) {
    let marks = [1, 2];
    let mut native = unframe(start(), marks);
    let mut reference = start();
    let mut wrong = native;
    let mut misses = 0;
    let mut c = Clocks {
        phase: [0, 2],
        rate: [3, 4],
        feedback: false,
    };
    for t in 1..=END {
        let flags = c.advance(0);
        let labels = [Q::new(3 * t as i128 + 1, 2), Q::new(2 * t as i128 - 1, 3)];
        assert_eq!(
            [
                (int(2) * labels[0] - int(1)) / int(3),
                (int(3) * labels[1] + int(1)) / int(2)
            ],
            [int(t as i128); 2]
        );
        reference = evolve(reference, flags, Law::Simultaneous);
        native = unframe(
            evolve(frame(native, marks), flags, Law::Simultaneous),
            marks,
        );
        // Decoder incorrectly assumes the remote zero mark equals the left one.
        wrong = unframe(
            evolve(frame(wrong, [1, 1]), flags, Law::Simultaneous),
            [1, 1],
        );
        assert_eq!(reference, frame(native, marks));
        misses += usize::from(reference != frame(wrong, marks));
    }
    (reference, frame(native, marks), misses)
}

// Estimator knows two admissible remote offsets and the initial packets. It
// gets the left clock pulse each tick, and only the native left packet on a
// paid read. No remote samples, hidden offset, or scorer state in this API.
#[derive(Clone, Copy)]
struct Hypothesis {
    clock: Clocks,
    packet: Joint,
}
impl Hypothesis {
    fn step(&mut self) -> [bool; 2] {
        let e = self.clock.advance(0);
        self.packet = evolve(self.packet, e, Law::Simultaneous);
        e
    }
}
#[derive(Clone, Copy, Debug)]
enum Sample {
    Shared,
    Local,
    Event,
}
const READS: usize = 8;
#[derive(Debug, Default)]
struct Bill {
    reads: usize,
    repeat: usize,
    delivered: usize,
    wrong: usize,
    ambiguous: usize,
    pulse_reads: usize,
    hypotheses_advanced: usize,
    triggers: usize,
    peak_hypotheses: usize,
    retained_events: usize,
    phase_unresolved: usize,
    l1: f64,
}
fn forecasts(policy: Sample, offset: i32) -> Bill {
    let init = |o| Hypothesis {
        clock: Clocks {
            phase: [0, o],
            rate: [3, 4],
            feedback: false,
        },
        packet: start(),
    };
    let mut world = init(offset);
    let mut hypotheses = [Some(init(0)), Some(init(4))];
    let mut b = Bill::default();
    let mut last = None;
    let mut event_tick = 0;
    for t in 1..=END {
        let mut prediction = None;
        let mut agree = true;
        for h in hypotheses.iter_mut().flatten() {
            h.step();
            b.hypotheses_advanced += 1;
            let x = h.packet[0];
            if prediction.is_some_and(|p| p != x) {
                agree = false;
            }
            prediction = Some(x);
        }
        // Forecast for t is now immutable. Only the scorer and, if granted,
        // the sensor below can inspect the actual next packet.
        let pulse = world.step()[0];
        b.pulse_reads += 1;
        event_tick += i32::from(pulse);
        if t > 4 {
            if agree {
                let x = prediction.expect("source is an admitted hypothesis");
                b.delivered += 1;
                b.wrong += usize::from(x != world.packet[0]);
                b.l1 += (0..2)
                    .map(|i| (x[i] - world.packet[0][i]).f64().abs())
                    .sum::<f64>();
            } else {
                b.ambiguous += 1;
            }
        }
        b.peak_hypotheses = b.peak_hypotheses.max(hypotheses.iter().flatten().count());
        b.phase_unresolved += usize::from(hypotheses.iter().flatten().count() > 1);
        b.triggers += 1;
        let due = match policy {
            Sample::Shared => t % 4 == 0,
            Sample::Local => (4 * t + 2).div_euclid(12) != (4 * (t - 1) + 2).div_euclid(12),
            Sample::Event => pulse && event_tick >= 2,
        };
        if due && b.reads < READS {
            let x = world.packet[0];
            b.reads += 1;
            b.repeat += usize::from(last == Some(x));
            last = Some(x);
            b.retained_events = 1; // Last paid packet only; two model states are billed separately.
            for h in &mut hypotheses {
                if h.is_some_and(|h| h.packet[0] != x) {
                    *h = None;
                }
            }
        }
    }
    b
}

// Every row has exactly one positive root. Compare rationals with that root
// by homogeneous polynomial evaluation; no floating point near a crossing.
const FAMILIES: [(&str, [i32; 4]); 4] = [
    ("golden", [0, 1, -1, -1]),
    ("plastic", [1, 0, -1, -1]),
    ("supergolden", [1, -1, 0, -1]),
    ("supersilver", [1, -2, 0, -1]),
];
fn crossings(t: i32, [a, b, c, d]: [i32; 4], inv: bool) -> i32 {
    if t == 0 {
        return 0;
    }
    let sign = |n: i32, m: i32| a * n * n * n + b * n * n * m + c * n * m * m + d * m * m * m;
    (1..)
        .take_while(|&k| {
            if inv {
                sign(t, 4 * k) >= 0
            } else {
                sign(4 * k, t) <= 0
            }
        })
        .count() as i32
}

fn families() {
    for (name, poly) in FAMILIES {
        for inv in [false, true] {
            let mut q = start();
            let mut prev = 0;
            let mut ties = 0;
            for t in 1..=END {
                let next = crossings(t, poly, inv);
                let due = [t % 4 == 0, next != prev];
                ties += usize::from(due == [true, true]);
                q = evolve(q, due, Law::Simultaneous);
                assert_eq!(total(q), total(start()));
                prev = next;
            }
            println!(
                "{name} inverse={inv}: supplied clock only, native turns=[{}, {prev}], ties={ties}, final left Q={:?}; identical conserved joint Q={:?}",
                END / 4,
                norm(q[0]).parts(),
                total(q).parts()
            );
        }
    }
}

pub(super) fn run() {
    println!(
        "A2 Q=a²−ab+b²; 12 phase units per turn. A left crossing opens the link. On ties, twist both pre-event packets then mix by (3,4;-4,3)/5. Physical ticks, not sample number, score forecasts. Lock test fixed in advance: unwrapped 1:1 phase lag at most two units and no full-cycle slip throughout the last eight ticks; recovery requires occupancy before the kick too."
    );
    let (a, b, wrong) = relabel();
    println!(
        "Relabelled trajectory equals reference: {}; wrong phase-map mismatches {wrong}/{END}",
        a == b
    );
    for law in [
        Law::Simultaneous,
        Law::LeftFirst,
        Law::RightFirst,
        Law::Uncoupled,
        Law::Common,
        Law::Broken,
    ] {
        let (p, q) = experiment([3, 3], 0, false, 0, law, law == Law::Simultaneous);
        println!(
            "equal clocks {law:?}: return {:?}; global balance failures={}",
            q.map(|p| p.map(Q::parts)),
            p.balance_faults
        );
    }
    families();
    println!(
        "Snapshots (physical tick, native crossings, driven packet turns) after the kick, at entry to the final band, and at end. A tie is two crossings in one observed tick, not evidence of continuous-time simultaneity."
    );
    for ([l, r], label) in [([3, 3], "equal"), ([3, 4], "detuned"), ([3, 6], "far")] {
        for offset in [0, 5] {
            for (arm, law, fb) in [
                ("passive common drive", Law::Common, false),
                ("uncoupled", Law::Uncoupled, false),
                ("exchange only", Law::Simultaneous, false),
                ("reciprocal feedback", Law::Simultaneous, true),
            ] {
                let (p, _) = experiment([l, r], offset, fb, 4, law, false);
                println!(
                    "{label} offset={offset} {arm} kick=+4@{KICK}; kick={:?} final-band entry={:?} end={:?} late max unwrapped lag={} slips={} band={} recovery_ticks={:?} balance_failures={}",
                    p.kick,
                    p.entry,
                    p.end,
                    p.max_late,
                    p.slips,
                    p.final_band,
                    p.recovered,
                    p.balance_faults
                );
            }
        }
    }
    for sample in [Sample::Shared, Sample::Local, Sample::Event] {
        for offset in [0, 4] {
            println!(
                "{sample:?}, hidden remote offset {offset}, issue=t−1 target t=5..{END}: {:?}",
                forecasts(sample, offset)
            );
        }
    }
    let mut alias = start();
    alias[1] = [int(1), int(-1)];
    println!(
        "Same left initial mark {:?}, different remote state: next left on tie {:?} versus {:?}",
        start()[0].map(Q::parts),
        evolve(start(), [true, true], Law::Simultaneous)[0].map(Q::parts),
        evolve(alias, [true, true], Law::Simultaneous)[0].map(Q::parts)
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reciprocal_exchange_conserves_norm_without_fixing_either_center() {
        let q = start();
        let s = evolve(q, [true, true], Law::Simultaneous);
        assert_eq!(total(s), total(q));
        assert_ne!(norm(q[0]), norm(s[0]));
        assert_ne!(total(q), total(evolve(q, [true, true], Law::Broken)));
        assert_ne!(s, evolve(q, [true, true], Law::LeftFirst));
        assert_eq!(s, evolve(q, [true, true], Law::RightFirst));
        let (a, b, wrong) = relabel();
        assert_eq!(a, b);
        assert!(wrong > 0);
    }
    #[test]
    fn coupling_recovers_small_detuning_but_conservation_does_not_imply_lock() {
        let a = experiment([3, 4], 0, true, 4, Law::Simultaneous, false).0;
        let b = experiment([3, 6], 0, true, 4, Law::Simultaneous, false).0;
        assert_eq!((a.balance_faults, b.balance_faults), (0, 0));
        assert!(a.recovered.is_some() && a.final_band);
        assert!(!b.final_band);
        let passive = experiment([3, 4], 0, false, 4, Law::Common, false).0;
        let free = experiment([3, 4], 0, false, 4, Law::Uncoupled, false).0;
        assert_eq!(passive.kick, (18, [4, 6], [4, 4]));
        assert_eq!(passive.end, (36, [9, 12], [9, 9]));
        assert_eq!(free.end, (36, [9, 12], [9, 12]));
        assert_eq!((passive.entry, free.entry), (None, None));
        assert_eq!(a.kick, (18, [5, 5], [5, 5]));
        assert_eq!(a.entry, Some((22, [6, 6], [6, 6])));
        assert_eq!(a.recovered, Some(4));
    }
    #[test]
    fn matched_readers_never_fill_in_a_hidden_phase() {
        for mode in [Sample::Local, Sample::Shared, Sample::Event] {
            for o in [0, 4] {
                let b = forecasts(mode, o);
                assert_eq!(b.delivered + b.ambiguous, (END - 4) as usize);
                assert_eq!(b.wrong, 0);
                assert!(b.reads <= READS && b.phase_unresolved > 0);
            }
        }
        assert!(forecasts(Sample::Event, 0).ambiguous > 0);
    }
    #[test]
    fn exact_named_rates_and_reciprocals_change_events_not_the_invariant() {
        assert_eq!(
            FAMILIES.map(|(_, p)| [crossings(36, p, false), crossings(36, p, true)]),
            [[14, 5], [11, 6], [13, 6], [19, 4]]
        );
        families();
    }
}
