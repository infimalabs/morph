use super::{BANDS, Chart, Ends, N};
use morph::paid_read::price_read;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

#[path = "route.rs"]
pub(super) mod route;
#[path = "schedule.rs"]
pub(super) mod schedule;

const LAST: usize = 2;
const ACTIONS: [Action; 3] = [Action::Hold, Action::Clear, Action::Alarm];
const HOLD: u64 = 4;
const WRONG: u64 = 16;
const HALF: u64 = N / 2;
const OPENING: u64 = HALF - 1;
const QUIET: Carriage = Carriage([OPENING, OPENING - 2, OPENING - 4]);
const CROSSING: Carriage = Carriage([OPENING, OPENING + 2, OPENING + 4]);

fn equal_bands() -> Ends {
    Ends::new(HALF, [[0.5; BANDS / 2]; 2])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Hold,
    Clear,
    Alarm,
}

fn loss(action: Action, crossing: bool) -> u64 {
    match action {
        Action::Hold => HOLD,
        Action::Alarm if crossing => 0,
        Action::Clear if !crossing => 0,
        _ => WRONG,
    }
}

#[derive(Clone, Copy, Debug)]
struct Reading {
    sampled: usize,
    arrival: usize,
    code: [u8; 3],
    depth: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    Offset,
    NextHalf,
    NextBand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Probe {
    kind: Read,
    sampled: usize,
    arrival: usize,
    fee: u64,
    depth: usize,
}

impl Probe {
    fn for_issue(kind: Read, issue: usize, archived: usize, delay: usize) -> Self {
        let (sampled, arrival, fee, depth) = match kind {
            Read::Offset => (archived, issue, 2, 3),
            Read::NextHalf => (issue + 1, issue + 1 + delay, 1, 1),
            Read::NextBand => (issue + 1, issue + 1 + delay, 2, 2),
        };
        Self {
            kind,
            sampled,
            arrival,
            fee,
            depth,
        }
    }

    fn departed(self, issue: usize) -> bool {
        self.sampled < issue
    }

    fn label(self, chart: &Chart<'_>, x: u64) -> [u8; 3] {
        let mut code = chart.encode(x).unwrap();
        code[self.depth..].fill(0);
        code
    }
}

#[derive(Clone, Copy, Debug)]
enum Delivery {
    Departed,
    Late { sampled: usize, arrival: usize },
    Heard(Reading),
}

struct Carriage([u64; LAST + 1]);

impl Carriage {
    fn acquire(&self, chart: &Chart<'_>, probe: Probe, issue: usize, deadline: usize) -> Delivery {
        if probe.departed(issue) {
            Delivery::Departed
        } else if probe.arrival > deadline {
            Delivery::Late {
                sampled: probe.sampled,
                arrival: probe.arrival,
            }
        } else {
            Delivery::Heard(Reading {
                sampled: probe.sampled,
                arrival: probe.arrival,
                code: probe.label(chart, self.0[probe.sampled]),
                depth: probe.depth,
            })
        }
    }
}

struct Model<'a> {
    start: Range<u64>,
    velocities: &'a [i64],
    reverse_after: Option<usize>,
    window: Range<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Path {
    x: [u64; LAST + 1],
    v: i64,
}

fn track(chart: &Chart<'_>, model: &Model<'_>, receipts: &[Reading], by: usize) -> Vec<Path> {
    let mut paths = Vec::new();
    for x in model.start.clone() {
        for &v in model.velocities {
            paths.push(Path {
                x: [x; LAST + 1],
                v,
            });
        }
    }
    for t in 0..=LAST {
        for read in receipts
            .iter()
            .filter(|r| r.sampled == t && r.arrival <= by)
        {
            let band = chart.support(&read.code[..read.depth]);
            paths.retain(|p| band.as_ref().is_some_and(|b| b.contains(&p.x[t])));
        }
        if t == LAST {
            break;
        }
        let mut next = Vec::new();
        let reverse = model.reverse_after == Some(t);
        for p in paths {
            let direction = if reverse && p.v != 0 {
                &[1, -1][..]
            } else {
                &[1][..]
            };
            for sign in direction {
                let v = p.v * sign;
                if let Some(x) = p.x[t].checked_add_signed(v).filter(|&x| x < N) {
                    let mut q = p;
                    q.x[t + 1] = x;
                    q.v = v;
                    next.push(q);
                }
            }
        }
        paths = next;
    }
    paths
}

fn costs(model: &Model<'_>, path: &Path) -> [u64; 3] {
    ACTIONS.map(|act| loss(act, model.window.contains(&path.x[LAST])))
}

fn accumulate(total: &mut [u64; 3], row: [u64; 3]) {
    for (x, add) in total.iter_mut().zip(row) {
        *x += add;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Empty,
    Guaranteed(bool),
    Priced(Action),
}

impl Verdict {
    fn action(self) -> Action {
        match self {
            Self::Empty => Action::Hold,
            Self::Guaranteed(true) => Action::Alarm,
            Self::Guaranteed(false) => Action::Clear,
            Self::Priced(action) => action,
        }
    }
}

fn decide(model: &Model<'_>, paths: &[Path]) -> Verdict {
    let Some(first) = paths.first() else {
        return Verdict::Empty;
    };
    let crossing = model.window.contains(&first.x[LAST]);
    if paths
        .iter()
        .all(|p| model.window.contains(&p.x[LAST]) == crossing)
    {
        return Verdict::Guaranteed(crossing);
    }
    let total = paths.iter().fold([0; 3], |mut total, p| {
        accumulate(&mut total, costs(model, p));
        total
    });
    Verdict::Priced(ACTIONS[(0..3).min_by_key(|&i| total[i]).unwrap()])
}

fn pick(
    chart: &Chart<'_>,
    model: &Model<'_>,
    paths: &[Path],
    probes: [Probe; 3],
    issue: usize,
    deadline: usize,
) -> Option<Probe> {
    let mass = paths.len() as u64;
    let mut best = None;
    let mut saving = 0;
    for probe in probes {
        if probe.departed(issue) || probe.arrival > deadline || probe.sampled > LAST {
            continue;
        }
        let mut table = BTreeMap::<_, [u64; 3]>::new();
        for p in paths {
            accumulate(
                table
                    .entry(probe.label(chart, p.x[probe.sampled]))
                    .or_default(),
                costs(model, p),
            );
        }
        let rows = table.into_values().collect::<Vec<_>>();
        if let Some(value) = price_read(&rows, mass, probe.fee).filter(|v| v.buy) {
            let gain = value.stop - value.informed - probe.fee * mass;
            if gain > saving {
                saving = gain;
                best = Some(probe);
            }
        }
    }
    best
}

#[derive(Clone, Copy, Debug)]
enum Policy {
    Held,
    Fixed,
    Contingent,
}

struct Run {
    initial: BTreeSet<u64>,
    at_window: BTreeSet<u64>,
    probe: Option<Probe>,
    delivery: Option<Delivery>,
    verdict: Verdict,
    fee: u64,
}

struct Session<'a, 'm> {
    chart: &'a Chart<'a>,
    model: &'m Model<'m>,
    base: Reading,
    issue: usize,
    deadline: usize,
    delay: usize,
}

impl Session<'_, '_> {
    fn run(&self, plant: &Carriage, policy: Policy) -> Run {
        let chart = self.chart;
        let model = self.model;
        let initial = track(chart, model, &[self.base], self.issue);
        let probes = [Read::Offset, Read::NextHalf, Read::NextBand]
            .map(|k| Probe::for_issue(k, self.issue, self.base.sampled, self.delay));
        let probe = match policy {
            Policy::Held => None,
            Policy::Fixed => Some(probes[1]), // one half read on the next tick of each replay
            Policy::Contingent => pick(chart, model, &initial, probes, self.issue, self.deadline),
        };
        let delivery = probe.map(|p| plant.acquire(chart, p, self.issue, self.deadline));
        let updated = match delivery {
            Some(Delivery::Heard(receipt)) => {
                Some(track(chart, model, &[self.base, receipt], self.deadline))
            }
            _ => None,
        };
        let paths = updated.as_deref().unwrap_or(&initial);
        let fee = probe
            .filter(|_| !matches!(delivery, Some(Delivery::Departed)))
            .map_or(0, |p| p.fee);
        Run {
            initial: initial.iter().map(|p| p.x[self.issue]).collect(),
            at_window: paths.iter().map(|p| p.x[LAST]).collect(),
            probe,
            delivery,
            verdict: decide(model, paths),
            fee,
        }
    }

    fn print(&self, label: &str, plant: &Carriage) {
        let crossing = self.model.window.contains(&plant.0[LAST]);
        for policy in [Policy::Held, Policy::Fixed, Policy::Contingent] {
            let run = self.run(plant, policy);
            let arrival = match run.delivery {
                Some(Delivery::Late { sampled, arrival }) => {
                    format!("tick {sampled} arrives {arrival}: late")
                }
                Some(Delivery::Heard(r)) => format!(
                    "tick {} arrives {}: {:?}",
                    r.sampled,
                    r.arrival,
                    &r.code[..r.depth]
                ),
                Some(Delivery::Departed) => "departed sample".into(),
                None => "no purchase".into(),
            };
            println!(
                "{label} {policy:?}: at issue {:?}; {:?} / {arrival}; at window {:?}, {:?}; fee {}, settled loss {}",
                run.initial,
                run.probe.map(|p| p.kind),
                run.at_window,
                run.verdict,
                run.fee,
                run.fee + loss(run.verdict.action(), crossing)
            );
        }
        let (x, v) = (plant.0[0], plant.0[1] as i64 - plant.0[0] as i64);
        let direct = Model {
            start: x..x + 1,
            velocities: &[v],
            reverse_after: self.model.reverse_after,
            window: self.model.window.clone(),
        };
        println!(
            "{label} direct position+velocity at tick 0: {:?}",
            decide(&direct, &track(self.chart, &direct, &[], self.deadline))
        );
    }
}

fn base(chart: &Chart<'_>, x: u64, arrival: usize) -> Reading {
    Reading {
        sampled: 0,
        arrival,
        code: chart.encode(x).unwrap(),
        depth: 1,
    }
}

pub(super) fn demo() {
    let ends = equal_bands();
    let chart = ends.view();
    let mut model = Model {
        start: HALF - 2..HALF,
        velocities: &[-2, 2],
        reverse_after: None,
        window: HALF..HALF + 6,
    };
    let mut session = Session {
        chart: &chart,
        model: &model,
        base: base(&chart, OPENING, 0),
        issue: 0,
        deadline: 1,
        delay: 0,
    };
    println!(
        "Synthetic: decide position at tick {LAST} in {:?}; one optional read per trace, decide by tick {}.",
        model.window, session.deadline
    );
    session.print("quiet", &QUIET);
    session.print("crossing", &CROSSING);
    session.delay = 1;
    session.print("late crossing", &CROSSING);
    let archived = Probe::for_issue(Read::Offset, 1, 0, 0);
    let precise = Model {
        start: HALF - 2..HALF,
        velocities: &[2],
        reverse_after: None,
        window: OPENING + 4..OPENING + 5,
    };
    let session = Session {
        model: &precise,
        ..session
    };
    session.print("narrow window, future read late", &CROSSING);
    println!(
        "offset for tick 0 requested at tick 1: {:?}",
        CROSSING.acquire(&chart, archived, 1, 1)
    );
    model.reverse_after = Some(1);
    let session = Session {
        chart: &chart,
        model: &model,
        base: base(&chart, OPENING, 0),
        issue: 0,
        deadline: 1,
        delay: 0,
    };
    session.print("brief reversal", &Carriage([OPENING, OPENING + 2, OPENING]));
    session.print(
        "return from below",
        &Carriage([OPENING, OPENING - 2, OPENING]),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST_BAND_END: u64 = HALF + HALF / BANDS as u64;

    #[test]
    fn carriage_support_matches_independent_paths_and_keeps_gaps() {
        let ends = equal_bands();
        let chart = ends.view();
        for flip in [false, true] {
            let model = Model {
                start: OPENING..HALF,
                velocities: &[-2, 2],
                reverse_after: flip.then_some(1),
                window: HALF..OPENING + 4,
            };
            for half in [0, 1] {
                for arrival in [1, 2] {
                    let read = Reading {
                        sampled: 1,
                        arrival,
                        code: [half, 0, 0],
                        depth: 1,
                    };
                    let receipts = [base(&chart, OPENING, 0), read];
                    let expected = [-2_i64, 2]
                        .into_iter()
                        .flat_map(|v| {
                            [-2_i64, 2].into_iter().filter_map(move |w| {
                                let x = OPENING as i64;
                                let positions = [x, x + v, x + v + w].map(|p| p as u64);
                                ((v == w || flip)
                                    && (arrival > 1 || u8::from(positions[1] >= HALF) == half))
                                    .then_some(Path { x: positions, v: w })
                            })
                        })
                        .collect::<BTreeSet<_>>();
                    let paths = track(&chart, &model, &receipts, 1);
                    for lo in OPENING - 4..=OPENING + 4 {
                        for hi in lo + 1..=OPENING + 5 {
                            let query = Model {
                                start: model.start.clone(),
                                window: lo..hi,
                                ..model
                            };
                            let hits = expected
                                .iter()
                                .filter(|p| lo <= p.x[LAST] && p.x[LAST] < hi)
                                .count();
                            match decide(&query, &paths) {
                                Verdict::Guaranteed(b) => {
                                    assert_eq!(hits, if b { expected.len() } else { 0 })
                                }
                                Verdict::Priced(_) => assert!((1..expected.len()).contains(&hits)),
                                Verdict::Empty => assert!(expected.is_empty()),
                            }
                        }
                    }
                    let next_band = Reading {
                        code: [half, 0, 0],
                        depth: 2,
                        ..read
                    };
                    let band_paths = track(&chart, &model, &[receipts[0], next_band], 1);
                    let band_expected = expected
                        .iter()
                        .copied()
                        .filter(|p| {
                            arrival > 1 || (half == 1 && (HALF..FIRST_BAND_END).contains(&p.x[1]))
                        })
                        .collect::<BTreeSet<_>>();
                    assert_eq!(
                        band_paths.into_iter().collect::<BTreeSet<_>>(),
                        band_expected
                    );
                    assert_eq!(paths.iter().copied().collect::<BTreeSet<_>>(), expected);
                    assert_eq!(decide(&model, &paths), Verdict::Guaranteed(false)); // upper bound 2051 is excluded
                }
            }
            let only = track(&chart, &model, &[base(&chart, OPENING, 0)], 1);
            let positions = only.iter().map(|p| p.x[LAST]).collect::<BTreeSet<_>>();
            assert_eq!(
                positions,
                if flip {
                    BTreeSet::from([OPENING - 4, OPENING, OPENING + 4])
                } else {
                    BTreeSet::from([OPENING - 4, OPENING + 4])
                }
            );
            let wrong = Reading {
                code: [1, 0, 0],
                ..base(&chart, OPENING, 0)
            };
            assert_eq!(
                decide(&model, &track(&chart, &model, &[wrong], 1)),
                Verdict::Empty
            );
        }
    }

    #[test]
    fn carriage_prices_departure_and_deadline_before_buying() {
        let ends = equal_bands();
        let chart = ends.view();
        let model = Model {
            start: OPENING..HALF,
            velocities: &[-2, 2],
            reverse_after: None,
            window: HALF..OPENING + 5,
        };
        let mut session = Session {
            chart: &chart,
            model: &model,
            base: base(&chart, OPENING, 0),
            issue: 0,
            deadline: 1,
            delay: 0,
        };
        let (x, y) = (CROSSING, QUIET);
        assert_eq!(chart.encode(x.0[0]), chart.encode(y.0[0]));
        assert!(matches!(
            session.run(&x, Policy::Held).verdict,
            Verdict::Priced(Action::Hold)
        ));
        for (plant, answer) in [(&x, true), (&y, false)] {
            let run = session.run(plant, Policy::Contingent);
            assert_eq!(run.probe.unwrap().kind, Read::NextHalf);
            assert_eq!(run.verdict, Verdict::Guaranteed(answer));
        }
        session.delay = 1;
        assert!(session.run(&x, Policy::Contingent).probe.is_none());
        let fixed = session.run(&x, Policy::Fixed);
        assert!(matches!(
            fixed.delivery,
            Some(Delivery::Late {
                sampled: 1,
                arrival: 2
            })
        ));
        assert_eq!(
            (fixed.fee, fixed.verdict),
            (1, Verdict::Priced(Action::Hold))
        );
        assert!(matches!(
            x.acquire(&chart, Probe::for_issue(Read::Offset, 1, 0, 0), 1, 1),
            Delivery::Departed
        ));

        let precise = Model {
            start: HALF - 2..HALF,
            velocities: &[2],
            reverse_after: None,
            window: OPENING + 4..OPENING + 5,
        };
        let session = Session {
            chart: &chart,
            model: &precise,
            base: base(&chart, OPENING, 0),
            issue: 0,
            deadline: 1,
            delay: 1,
        };
        let run = session.run(&x, Policy::Contingent);
        assert_eq!(run.probe.unwrap().kind, Read::Offset);
        assert_eq!(run.verdict, Verdict::Guaranteed(true)); // lower bound 2051 is included

        let across_band = Model {
            start: FIRST_BAND_END - 1..FIRST_BAND_END,
            velocities: &[-2, 2],
            reverse_after: None,
            window: FIRST_BAND_END..FIRST_BAND_END + 4,
        };
        let session = Session {
            model: &across_band,
            base: base(&chart, FIRST_BAND_END - 1, 0),
            delay: 0,
            ..session
        };
        let plant = Carriage([FIRST_BAND_END - 1, FIRST_BAND_END + 1, FIRST_BAND_END + 3]);
        let fixed = session.run(&plant, Policy::Fixed);
        assert_eq!(fixed.verdict, Verdict::Priced(Action::Hold));
        let contingent = session.run(&plant, Policy::Contingent);
        assert_eq!(contingent.probe.unwrap().kind, Read::NextBand);
        assert_eq!(contingent.verdict, Verdict::Guaranteed(true));
    }
}
