//! A paid endpoint read is issued one tick ahead. The endpoint is not the parity tap.
use super::{Long, Short, Split, advance};

const N: usize = 16;
#[derive(Clone, Copy, Debug)]
enum Arm {
    Shared,
    AlwaysSplit,
    Tap,
    Counter,
    Contact,
}
#[derive(Clone, Copy)]
struct Parts {
    r: i64,
    g: i64,
    prev_g: i64,
    input: i64,
}
impl Parts {
    fn from_raw([y, last, third]: [i64; 3], input: i64) -> Self {
        let r = y - last - third;
        Self {
            r,
            g: y - r,
            prev_g: last - (input - r),
            input,
        }
    }
    fn tick(&mut self, input: i64) -> i64 {
        let g = self.g + self.prev_g + self.input;
        self.prev_g = self.g;
        self.g = g;
        self.r = input - self.r;
        self.input = input;
        g + self.r
    }
    fn raw(self) -> [i64; 3] {
        let last = self.prev_g + self.input - self.r;
        [self.g + self.r, last, self.g - last]
    }
}
#[derive(Clone, Copy)]
enum Center {
    Joint([i64; 3]),
    Split(Parts),
}
#[derive(Debug, Default)]
struct Score {
    pulses: i64,
    issued: usize,
    hits: usize,
    missed: usize,
    opens: usize,
    closes: usize,
    split_ticks: usize,
    side_reads: usize,
    contacts: usize,
    checks: usize,
    // A request issued at t is delivered at t+1. No queue entry contains a future value.
    requests: [bool; N],
    delivered: [Option<i64>; N],
}
fn arrivals(launches: &[(usize, Split)]) -> [i64; N] {
    let mut a = [0; N];
    for &(start, choice) in launches {
        for (d, w) in choice.pulses() {
            a[start + d] += w;
        }
    }
    a
}
fn replay(arm: Arm, input: [i64; N], missing: Option<usize>, offset: usize) -> Score {
    let mut state = Center::Joint([0; 3]);
    let mut oracle = [0; 3];
    let mut pending = None;
    let mut score = Score::default();
    for (t, u) in input.into_iter().enumerate() {
        score.pulses += u;
        // Independent application: a sensor exposes an arbitrary integer on requested slots.
        // Deadlines on the fixed application calendar do not depend on which clock runs.
        let due = t >= 4 && (t + offset).is_multiple_of(2);
        if let Some(issue) = pending.take() {
            assert_eq!(issue + 1, t);
            score.delivered[t] = Some((17 * t as i64 + 3) % 29);
            score.hits += usize::from(due);
        } else {
            score.missed += usize::from(due);
        }
        let (expected, _) = advance(&mut oracle, u);
        let (y, r) = match &mut state {
            Center::Joint(raw) => advance(raw, u),
            Center::Split(parts) => {
                score.split_ticks += 1;
                (parts.tick(u), parts.r)
            }
        };
        assert_eq!(y, expected, "same-tick full receiver output");
        let read = if matches!(arm, Arm::Tap) {
            score.side_reads += 1;
            (missing != Some(t)).then_some(r)
        } else {
            None
        };
        let active = matches!(arm, Arm::AlwaysSplit) || read.is_some_and(|r| r != 0);
        state = match (state, active) {
            (Center::Joint(raw), true) => {
                score.opens += 1;
                Center::Split(Parts::from_raw(raw, u))
            }
            (Center::Split(parts), false) => {
                score.closes += 1;
                Center::Joint(parts.raw())
            }
            (s, _) => s,
        };
        // The exact signed channels must reconstruct *all three* current samples.
        assert_eq!(
            match state {
                Center::Joint(raw) => raw,
                Center::Split(p) => p.raw(),
            },
            oracle
        );
        if t + 1 == N {
            continue;
        }
        let request = match arm {
            Arm::Shared => false,
            Arm::AlwaysSplit => true,
            Arm::Tap => read.is_some_and(|r| r > 0),
            Arm::Counter => !t.is_multiple_of(2),
            Arm::Contact => {
                score.contacts += 1;
                u != 0
            }
        };
        score.checks += usize::from(matches!(arm, Arm::Tap | Arm::Counter | Arm::Contact));
        if request {
            pending = Some(t);
            score.requests[t] = true;
            score.issued += 1;
        }
    }
    score
}

#[test]
fn parity_center_issues_for_an_independent_target_and_recombines() {
    let short = arrivals(&[(0, Short)]);
    let long = arrivals(&[(0, Long)]);
    // The second long launch reverses parity, cancelling the autonomous tail.
    let cancel = arrivals(&[(0, Long), (7, Long)]);
    for (name, input, offset, missing) in [
        ("short", short, 0, None),
        ("long", long, 0, None),
        ("opposite deadlines", long, 1, None),
        ("cancel", cancel, 0, None),
        ("lost first tap", long, 0, Some(1)),
        ("no drive", [0; N], 0, None),
    ] {
        for arm in [
            Arm::Shared,
            Arm::AlwaysSplit,
            Arm::Tap,
            Arm::Counter,
            Arm::Contact,
        ] {
            let s = replay(arm, input, missing, offset);
            println!(
                "{name} {arm:?}: hits={} misses={} reads={} launches' unit arrivals={} side polls={} arrival polls={} scheduling checks={} split updates={} opened/retired={}/{}; at most one outstanding read",
                s.hits,
                s.missed,
                s.issued,
                s.pulses,
                s.side_reads,
                s.contacts,
                s.checks,
                s.split_ticks,
                s.opens,
                s.closes
            );
        }
    }
    let selected = replay(Arm::Tap, long, None, 0);
    let counter = replay(Arm::Counter, long, None, 0);
    assert_eq!((selected.hits, selected.missed), (counter.hits, 0));
    assert_eq!(replay(Arm::Tap, long, None, 1).hits, 0);
    assert_eq!(replay(Arm::Tap, [0; N], None, 0).opens, 0);
    assert!(!replay(Arm::Tap, cancel, None, 0).requests[12..].contains(&true));
    assert_eq!(replay(Arm::Tap, cancel, None, 0).closes, 1);
    let withheld = replay(Arm::Tap, long, Some(1), 0);
    assert!(!withheld.requests[1] && selected.requests[1]);
    assert_eq!(
        withheld.requests[..2],
        replay(Arm::Tap, short, Some(1), 0).requests[..2]
    );
    // Compare the delivered payload on equal slots, not the parity or an inferred launch label.
    let all = replay(Arm::AlwaysSplit, long, None, 0);
    for (got, control) in selected.delivered.into_iter().zip(all.delivered) {
        if got.is_some() {
            assert_eq!(got, control);
        }
    }
}

#[test]
fn parity_center_does_not_infer_launches_from_an_aliased_receiver() {
    let a = arrivals(&[(0, Short), (4, Short)]);
    let b = arrivals(&[(1, Long), (2, Long)]);
    assert_eq!(a, b);
    let (a, b) = (replay(Arm::Tap, a, None, 0), replay(Arm::Tap, b, None, 0));
    assert_eq!(a.requests, b.requests);
    assert_eq!(a.delivered, b.delivered);
}
