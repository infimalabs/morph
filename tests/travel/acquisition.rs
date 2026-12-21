//! Compare buying a current equality, not predicting an unobserved motion.
use morph::experimental::{
    bend::CloudMotion,
    evidence::{Verdict, decide},
};

const AB: [usize; 2] = [0, 1];
const AC: [usize; 2] = [0, 2];
const BC: [usize; 2] = [1, 2];
const PAIRS: [[usize; 2]; 3] = [AB, AC, BC];
type Step = [i32; 3];
const AB_ONLY: Step = [1, 1, 2];
const BC_ONLY: Step = [2, 1, 1];
const CAP: Step = [2, 2, 2];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Scope {
    pub(super) tick: u64,
    pub(super) labels: [usize; 2],
}

#[derive(Clone, Copy)]
pub(super) struct Reply<T> {
    pub(super) scope: Scope,
    pub(super) value: T,
}

impl<T> Reply<T> {
    pub(super) fn for_scope(self, scope: Scope) -> Option<T> {
        (self.scope == scope).then_some(self.value)
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Bill {
    equality: u32,
    individual: u32,
    entries: u32,
}

impl Bill {
    fn read_cost(&self) -> u32 {
        self.equality + 4 * self.individual
    }

    fn cost(&self, switch: u32, extra: u32) -> u32 {
        self.read_cost() + self.entries * switch + extra
    }
}

struct Ports {
    hidden: Step,
    tick: u64,
    equality_limit: u32,
    individual_limit: u32,
    bill: Bill,
}

impl Ports {
    fn equality(&mut self, labels: [usize; 2]) -> Reply<bool> {
        assert!(self.bill.individual == 0 && self.bill.equality < self.equality_limit);
        self.bill.equality += 1;
        let [a, b] = labels;
        Reply {
            scope: Scope {
                tick: self.tick,
                labels,
            },
            value: self.hidden[a] == self.hidden[b],
        }
    }

    fn read(&mut self, label: usize) -> Option<i32> {
        if self.bill.individual == self.individual_limit {
            return None;
        }
        self.bill.individual += 1;
        Some(self.hidden[label])
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Reading {
    equality: Option<bool>,
    step: Option<Step>,
}

fn acquire(
    ports: &mut Ports,
    candidates: impl IntoIterator<Item = [usize; 2]>,
    mut deliver: impl FnMut(Reply<bool>) -> Option<Reply<bool>>,
) -> Reading {
    let mut equality = None;
    let mut reuse = None;
    for labels in candidates {
        equality = deliver(ports.equality(labels)).and_then(|r| {
            r.for_scope(Scope {
                tick: ports.tick,
                labels,
            })
        });
        if equality == Some(true) {
            reuse = Some(labels);
            break;
        }
    }
    let mut step = [0; 3];
    for label in 0..3 {
        if let Some([from, to]) = reuse
            && label == to
        {
            step[to] = step[from];
        } else if let Some(value) = ports.read(label) {
            step[label] = value;
        } else {
            return Reading {
                equality,
                step: None,
            };
        }
    }
    Reading {
        equality,
        step: Some(step),
    }
}

pub(super) fn unique_pair(step: Step) -> Option<[usize; 2]> {
    let mut equal = PAIRS.into_iter().filter(|&[a, b]| step[a] == step[b]);
    let pair = equal.next()?;
    equal.next().is_none().then_some(pair)
}

// Same causal rule in ordinary scalar code, on the reconstructed values.
fn scalar_pair([a, b, c]: Step) -> Option<[usize; 2]> {
    if a == b && b != c {
        Some(AB)
    } else if a == c && a != b {
        Some(AC)
    } else if b == c && b != a {
        Some(BC)
    } else {
        None
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Saved {
    x: Step,
    previous: Option<(u64, [usize; 2])>,
    // A labelled endpoint owed at the end of the pending unit leg.
    owed: Option<(usize, i32)>,
}

impl Saved {
    fn probe(self, tick: u64) -> Option<[usize; 2]> {
        self.previous
            .filter(|&(observed, _)| observed + 1 == tick)
            .map(|(_, pair)| pair)
    }

    fn advance(&mut self, tick: u64, reading: Reading, select: fn(Step) -> Option<[usize; 2]>) {
        self.previous = reading.step.and_then(select).map(|pair| (tick, pair));
        if let Some(step) = reading.step {
            assert!(step.into_iter().zip(CAP).all(|(d, cap)| d.abs() <= cap));
            if let Some((label, end)) = self.owed
                && self.x[label] + step[label] != end
            {
                return;
            }
            for (x, d) in self.x.iter_mut().zip(step) {
                *x += d;
            }
            self.owed = None;
        }
    }
}

fn ports(hidden: Step, tick: u64) -> Ports {
    Ports {
        hidden,
        tick,
        equality_limit: 1,
        individual_limit: 3,
        bill: Bill::default(),
    }
}

fn replay(
    trace: &[Step],
    select: fn(Step) -> Option<[usize; 2]>,
    query: impl Fn(Saved, u64) -> Option<[usize; 2]>,
) -> Bill {
    let mut saved = Saved::default();
    let mut x = [0; 3];
    let mut last = None;
    let mut bill = Bill::default();
    for (tick, &hidden) in (0..).zip(trace) {
        let probe = query(saved, tick); // Before exposing the current row to any port.
        let mut ports = ports(hidden, tick);
        let reading = acquire(&mut ports, probe, Some);
        assert_eq!(reading.step, Some(hidden));
        saved.advance(tick, reading, select);
        x = std::array::from_fn(|i| x[i] + hidden[i]);
        assert_eq!(saved.x, x);
        bill.equality += ports.bill.equality;
        bill.individual += ports.bill.individual;
        bill.entries += u32::from(probe.is_some() && probe != last);
        last = probe;
    }
    bill
}

#[test]
fn a_saved_pair_changes_the_bill_not_the_motion() {
    let changed: [Step; 12] = std::array::from_fn(|i| {
        if (4..8).contains(&i) {
            BC_ONLY
        } else {
            AB_ONLY
        }
    });
    let stable = [AB_ONLY; 12];
    let mut held_out = [[0, 1, 2]; 12];
    held_out[0] = AB_ONLY;
    for (trace, expected) in [
        (changed, [119, 124, 144]),
        (stable, [111, 108, 144]),
        (held_out, [145, 152, 144]),
    ] {
        let adaptive = replay(&trace, unique_pair, Saved::probe);
        assert_eq!(adaptive, replay(&trace, scalar_pair, Saved::probe));
        let fixed = PAIRS.map(|pair| replay(&trace, scalar_pair, |_, _| Some(pair)));
        let direct = replay(&trace, scalar_pair, |_, _| None);
        let best = fixed.iter().min_by_key(|b| b.read_cost()).unwrap();
        assert_eq!(
            [adaptive.read_cost(), best.read_cost(), direct.read_cost()],
            expected
        );
        if trace == changed {
            assert_eq!(fixed.map(|b| b.read_cost()), [124, 156, 140]);
            let best = replay(&trace, scalar_pair, |_, _| Some(AB));
            for s in 0..=5 {
                for h in 0..=5 {
                    assert_eq!(adaptive.cost(s, h) < best.cost(s, 0), 2 * s + h < 5);
                }
            }
        }
    }

    let mut chain = 0;
    for (tick, hidden) in (0..).zip(changed) {
        let mut ports = Ports {
            equality_limit: 2,
            ..ports(hidden, tick)
        };
        assert_eq!(acquire(&mut ports, [AB, BC], Some).step, Some(hidden));
        chain += ports.bill.read_cost();
    }
    assert_eq!(chain, 112);
}

fn check_unusable_reply(live: Saved, restored: Saved) {
    let expected = Saved {
        previous: None,
        ..live
    };
    for deliver in [
        (|_: Reply<bool>| None) as fn(Reply<bool>) -> Option<Reply<bool>>,
        |mut r| {
            r.scope.tick -= 1;
            r.value = true;
            Some(r)
        },
        |mut r| {
            r.scope.labels = BC;
            r.value = true;
            Some(r)
        },
    ] {
        // With time for direct reads, an unusable reply does not block recovery.
        assert_eq!(
            acquire(&mut ports(BC_ONLY, 4), restored.probe(4), deliver),
            Reading {
                equality: None,
                step: Some(BC_ONLY)
            }
        );
        for mut stopped in [live, restored] {
            let mut short = Ports {
                individual_limit: 2,
                ..ports(BC_ONLY, 4)
            };
            let reading = acquire(&mut short, stopped.probe(4), deliver);
            assert_eq!(
                reading,
                Reading {
                    equality: None,
                    step: None
                }
            );
            stopped.advance(4, reading, unique_pair);
            assert_eq!(stopped, expected);
        }
    }
}

#[test]
fn restart_keeps_the_probe_choice_but_still_checks_the_reply() {
    let advance = |saved: &mut Saved, tick, hidden| {
        let probe = saved.probe(tick);
        let mut ports = ports(hidden, tick);
        let reading = acquire(&mut ports, probe, Some);
        assert_eq!(reading.step, Some(hidden));
        let equality = reading.equality;
        saved.advance(tick, reading, unique_pair);
        (probe, equality, ports.bill.read_cost())
    };
    let mut live = Saved::default();
    for tick in 0..4 {
        advance(&mut live, tick, AB_ONLY);
    }
    let owed = Some((0, 6));
    live.owed = owed;
    let mut restored = Saved {
        x: live.x,
        previous: live.previous,
        owed: live.owed,
    };

    // The next leg owes A an endpoint distinct from its checkpoint position.
    // Both tape alternatives are within the cap; only one satisfies that debt.
    let checkpoint = [4, 4, 8];
    for (hidden, expected_x, expected_owed) in
        [(AB_ONLY, checkpoint, owed), (BC_ONLY, [6, 5, 9], None)]
    {
        let mut uninterrupted = live;
        let mut resumed = restored;
        advance(&mut uninterrupted, 4, hidden);
        advance(&mut resumed, 4, hidden);
        let mut direct = live;
        let reading = acquire(&mut ports(hidden, 4), None, Some);
        assert_eq!(reading.step, Some(hidden));
        direct.advance(4, reading, scalar_pair);
        assert_eq!((direct.x, direct.owed), (expected_x, expected_owed));
        assert_eq!(resumed, direct);
        assert_eq!(uninterrupted, direct);
    }

    check_unusable_reply(live, restored);
    for (tick, hidden, expected) in [
        (4, BC_ONLY, (Some(AB), Some(false), 13)),
        (5, BC_ONLY, (Some(BC), Some(true), 9)),
        (6, AB_ONLY, (Some(BC), Some(false), 13)),
        (7, AB_ONLY, (Some(AB), Some(true), 9)),
    ] {
        assert_eq!(advance(&mut live, tick, hidden), expected);
        assert_eq!(advance(&mut restored, tick, hidden), expected);
        assert_eq!(restored, live);
    }
    assert_eq!(restored.x, [10, 8, 14]);
    assert_eq!(restored.owed, None);

    for (history, expected) in [
        ([AB_ONLY, BC_ONLY], (Some(BC), Some(false), 13)),
        ([BC_ONLY, AB_ONLY], (Some(AB), Some(true), 9)),
    ] {
        let mut saved = Saved::default();
        for (tick, hidden) in (0..).zip(history) {
            advance(&mut saved, tick, hidden);
        }
        assert_eq!(saved.x, [3, 2, 3]);
        assert_eq!(advance(&mut saved, 2, AB_ONLY), expected);
    }

    assert_eq!(restored.probe(9), None); // An unobserved tick is not wear-in.
    for hidden in [[1; 3], [0, 1, 2]] {
        advance(&mut restored, 8, hidden);
        assert_eq!(restored.probe(9), None);
    }

    let mut short = Ports {
        individual_limit: 2,
        ..ports(BC_ONLY, 8)
    };
    assert_eq!(
        acquire(&mut short, Some(AB), Some),
        Reading {
            equality: Some(false),
            step: None
        }
    );
    let mut short = Ports {
        individual_limit: 2,
        ..ports(AB_ONLY, 8)
    };
    assert_eq!(
        acquire(&mut short, Some(AB), Some),
        Reading {
            equality: Some(true),
            step: Some(AB_ONLY)
        }
    );
}

#[test]
fn equal_centroid_cannot_discharge_a_capped_endpoint() {
    // Coordinates in sixteenths, quarter-second remaining. Both histories
    // reach the same centroid at every time on the first straight leg.
    let starts = [[13, 11], [14, 10]];
    let owed = [16, 16];
    let cap = [5, 5]; // Max travel in the last quarter, also in sixteenths.
    let scope = Scope {
        tick: 3,
        labels: AB,
    };
    let signed_offset = |[a, b]: [i32; 2]| a - b;
    let remaining = |start: [i32; 2]| std::array::from_fn::<_, 2, _>(|i| owed[i] - start[i]);
    let action_mask = starts.iter().enumerate().fold(0, |mask, (i, &start)| {
        mask | (u64::from(
            remaining(start)
                .into_iter()
                .zip(cap)
                .all(|(d, lim)| d.abs() <= lim),
        ) << i)
    });
    let resolve = |reply: Option<Reply<i32>>, port_available: bool| {
        let gap = reply.and_then(|r| r.for_scope(scope));
        let possible = starts.iter().enumerate().fold(0, |mask, (i, &start)| {
            mask | (u64::from(gap.is_none_or(|gap| signed_offset(start) == gap)) << i)
        });
        decide(
            possible,
            action_mask,
            port_available.then_some(0b01),
            scope.tick,
            scope.tick,
        )
    };
    assert_eq!(resolve(None, false), Verdict::Insufficient);
    assert_eq!(resolve(None, true), Verdict::Buy);
    for bad in [
        Scope { tick: 2, ..scope },
        Scope {
            labels: AC,
            ..scope
        },
    ] {
        assert_eq!(
            resolve(
                Some(Reply {
                    scope: bad,
                    value: 2
                }),
                false
            ),
            Verdict::Insufficient
        );
    }
    for (start, expected_action) in starts.into_iter().zip([[9, 25], [4, 36]]) {
        assert_eq!(start.iter().sum::<i32>(), 24);
        assert!(start.iter().all(|&x| x <= 3 * cap[0]));
        let lengths = remaining(start);
        let feasible = start == [13, 11];
        let tap = Reply {
            scope,
            value: signed_offset(start),
        };
        assert_eq!(resolve(Some(tap), false), Verdict::Action(feasible));

        // Measure direct placement on separate tracks. Constant speed
        // attains each endpoint-distance bound over the whole quarter.
        let marks = [0, 1].map(|i| {
            (
                [f64::from(start[i]), i as f64, 0.],
                [f64::from(owed[i]), i as f64, 0.],
                1.,
            )
        });
        let trip = CloudMotion::new(&marks).unwrap();
        for (i, (mid, (p, q, _))) in trip.at(0.5).unwrap().zip(marks).enumerate() {
            assert_eq!(mid, [(p[0] + q[0]) / 2., p[1], 0.]);
            assert_eq!(
                (2. * (mid[0] - p[0])).powi(2),
                f64::from(expected_action[i])
            );
        }
        let action = lengths.map(|d| d * d); // Numerators over 64 for a quarter second.
        let mean_twice: i32 = action.iter().sum();
        assert_eq!(action, expected_action);
        assert_eq!(mean_twice, if feasible { 34 } else { 40 }); // Mean has denominator 128.
    }
}
