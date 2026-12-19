//! A held queue: choose the second question with only the first delivered reply.
use super::queue::{Job, Tick};
use morph::{
    experimental::evidence::{Verdict, decide},
    paid_read::price_read,
};
use std::{
    collections::BTreeMap,
    error::Error,
    io::{self, Write},
};

#[path = "joint_input.rs"]
mod input;
#[path = "joint_margins.rs"]
mod margins;
#[path = "paired.rs"]
pub(super) mod paired;
#[cfg(test)]
#[path = "joint_tests.rs"]
mod tests;

const PORTS: usize = 3;
const MISTAKE: u64 = 8;
const ATTEMPTS: usize = 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Tap {
    Age,
    Priority,
    Direct,
}

impl Tap {
    const ALL: [Self; PORTS] = [Self::Age, Self::Priority, Self::Direct];

    fn name(self) -> &'static str {
        match self {
            Self::Age => "age",
            Self::Priority => "priority",
            Self::Direct => "direct",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Mark {
    Slot(Option<usize>),
    Review(bool),
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Reply {
    Fresh(Tick, Mark),
    Stale { arrival: Tick, sampled: Tick },
    Missing,
}

impl Reply {
    fn time(self, deadline: Tick) -> Tick {
        match self {
            Self::Fresh(at, _) | Self::Stale { arrival: at, .. } => at,
            Self::Missing => deadline,
        }
    }
}

type Delivery = Option<(Tick, Tick)>; // Delay after issue, sample epoch.

struct Snapshot {
    jobs: Vec<Job>,
    ports: [Delivery; PORTS],
}

impl Snapshot {
    fn eligible(&self, epoch: Tick) -> bool {
        self.jobs.iter().any(|j| j.urgent && j.old_at(epoch))
    }

    fn sample(&self, epoch: Tick, tap: Tap) -> Mark {
        match tap {
            Tap::Age => Mark::Slot(self.jobs.iter().position(|j| j.old_at(epoch))),
            Tap::Priority => Mark::Slot(self.jobs.iter().position(|j| j.urgent)),
            Tap::Direct => Mark::Review(self.eligible(epoch)),
        }
    }
}

#[derive(Clone, Copy)]
struct Clock {
    epoch: Tick,
    deadline: Tick,
}

impl Clock {
    fn receive(self, at: Tick, delivery: Delivery, sample: impl FnOnce() -> Mark) -> Reply {
        let Some((delay, sampled)) = delivery else {
            return Reply::Missing;
        };
        let Some(arrival) = at.checked_add(delay).filter(|&t| t <= self.deadline) else {
            return Reply::Missing;
        };
        if sampled == self.epoch {
            Reply::Fresh(arrival, sample())
        } else {
            Reply::Stale { arrival, sampled }
        }
    }
}

struct Shadow {
    count: usize,
    mass: u32,
    ports: [Delivery; PORTS],
    marks: [Mark; PORTS],
    truth: bool,
}

impl Shadow {
    fn new(snapshot: &Snapshot, epoch: Tick, mass: u32) -> Self {
        let marks = Tap::ALL.map(|tap| snapshot.sample(epoch, tap));
        Self {
            count: snapshot.jobs.len(),
            mass,
            ports: snapshot.ports,
            marks,
            truth: marks[Tap::Direct as usize] == Mark::Review(true),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Action {
    Stop(bool),
    Buy(Tap),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Quote {
    cost: u64, // Joint loss numerator; never normalize the individual branches.
    action: Action,
}

struct Desk {
    clock: Clock,
    fees: [Option<u16>; PORTS],
}

fn counts(worlds: &[&Shadow]) -> [u64; 2] {
    let mut mass = [0; 2];
    for w in worlds {
        mass[usize::from(w.truth)] += u64::from(w.mass);
    }
    mass
}

fn losses([no, yes]: [u64; 2]) -> [u64; 2] {
    [yes * MISTAKE, no * MISTAKE]
}

impl Desk {
    fn observe(&self, w: &Shadow, at: Tick, tap: Tap) -> Reply {
        let i = tap as usize;
        self.clock.receive(at, w.ports[i], || w.marks[i])
    }

    fn quote(
        &self,
        worlds: &[&Shadow],
        at: Tick,
        mut fees: [Option<u16>; PORTS],
        left: usize,
    ) -> Option<Quote> {
        let histogram = counts(worlds);
        let mass = histogram.into_iter().sum();
        if mass == 0 {
            return None;
        }
        let [no, yes] = losses(histogram);
        let mut best = Quote {
            cost: no.min(yes),
            action: Action::Stop(yes < no),
        };
        if left == 0 || best.cost == 0 || at == self.clock.deadline {
            return Some(best);
        }
        for tap in Tap::ALL {
            let i = tap as usize;
            let Some(fee) = fees[i].take() else { continue };
            let charge = u64::from(fee) * mass;
            if charge < best.cost {
                let cost = if left == 1 {
                    self.last_read(worlds, at, tap, mass, u64::from(fee))
                } else {
                    charge + self.contingent(worlds, at, tap, fees, left - 1)
                };
                if cost < best.cost {
                    best = Quote {
                        cost,
                        action: Action::Buy(tap),
                    };
                }
            }
            fees[i] = Some(fee);
        }
        Some(best)
    }

    fn last_read(&self, worlds: &[&Shadow], at: Tick, tap: Tap, mass: u64, fee: u64) -> u64 {
        let mut cells = BTreeMap::<_, [u64; 2]>::new();
        for w in worlds {
            cells.entry(self.observe(w, at, tap)).or_default()[usize::from(w.truth)] +=
                u64::from(w.mass);
        }
        let rows: Vec<_> = cells.into_values().map(losses).collect();
        price_read(&rows, mass, fee)
            .expect("mass and fees bounded by input format")
            .informed
            + fee * mass
    }

    fn contingent(
        &self,
        worlds: &[&Shadow],
        at: Tick,
        tap: Tap,
        fees: [Option<u16>; PORTS],
        left: usize,
    ) -> u64 {
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        for &w in worlds {
            groups.entry(self.observe(w, at, tap)).or_default().push(w);
        }
        groups
            .into_iter()
            .map(|(reply, worlds)| {
                self.quote(&worlds, reply.time(self.clock.deadline), fees, left)
                    .expect("nonempty positive-mass branch")
                    .cost
            })
            .sum()
    }
}

fn evidence<'a>(worlds: impl Iterator<Item = &'a Shadow>, seen: [Option<Mark>; PORTS]) -> Verdict {
    let mut support = 0;
    for w in worlds {
        if seen
            .iter()
            .zip(w.marks)
            .all(|(&got, native)| got.is_none_or(|mark| mark == native))
        {
            support |= 1 << usize::from(w.truth);
        }
    }
    // Timing and unusable receipts can price a gamble, not supply a field value.
    decide(support, 0b10, None, 0, 0)
}

struct Case {
    name: String,
    desk: Desk,
    training: Vec<Shadow>,
    trials: Vec<(String, Snapshot)>,
}

impl Case {
    fn play(&self, id: &str, actual: &Snapshot, out: &mut impl Write) -> io::Result<u64> {
        let desk = &self.desk;
        let clock = desk.clock;
        let count = actual.jobs.len();
        let comparable = || self.training.iter().filter(|w| w.count == count);
        let mut worlds: Vec<_> = comparable().collect();
        let mut fees = desk.fees;
        let mut now = clock.epoch;
        let mut charge = 0;
        let mut seen = [None; PORTS];
        let mass = counts(&worlds).into_iter().sum::<u64>();
        let [stop, one, mut plan] =
            [0, 1, ATTEMPTS].map(|left| desk.quote(&worlds, now, fees, left));
        let budgets = [stop, one, plan].map(|q| q.map(|q| q.cost));
        writeln!(
            out,
            "{}/{id} count={count} expected stop/one/plan={budgets:?} over mass={mass}",
            self.name
        )?;
        let mut left = ATTEMPTS;
        let decision = loop {
            let tap = match plan.map(|q| q.action) {
                Some(Action::Stop(value)) => break Some(value),
                None => break None,
                Some(Action::Buy(tap)) => tap,
            };
            let index = tap as usize;
            let fee = fees[index].take().expect("authorized unused port");
            charge += u64::from(fee);
            let reply = clock.receive(now, actual.ports[index], || actual.sample(clock.epoch, tap));
            writeln!(out, "  ask {} at {now} fee={fee} -> {reply:?}", tap.name())?;
            worlds.retain(|w| desk.observe(w, now, tap) == reply);
            if let Reply::Fresh(_, mark) = reply {
                seen[index] = Some(mark);
            }
            now = reply.time(clock.deadline);
            left -= 1;
            plan = desk.quote(&worlds, now, fees, left);
        };
        let truth = actual.eligible(clock.epoch);
        let loss = if decision == Some(truth) { 0 } else { MISTAKE };
        let verdict = evidence(comparable(), seen);
        writeln!(
            out,
            "  at {now}: choice={decision:?} evidence={verdict:?} direct={truth} fees={charge} loss={loss} bill={}",
            charge + loss
        )?;
        Ok(charge + loss)
    }
}

fn run(text: &str, out: &mut impl Write) -> Result<u128, Box<dyn Error>> {
    let mut total = 0;
    for case in input::read(text)? {
        for (id, trial) in &case.trials {
            total += u128::from(case.play(id, trial, out)?);
        }
    }
    writeln!(out, "total charged loss and fees: {total}")?;
    Ok(total)
}

pub(super) fn cli(path: Option<&str>) -> Result<(), Box<dyn Error>> {
    let mut out = io::stdout().lock();
    match path {
        None => {
            input::demo(&mut out)?;
            margins::demo(&mut out)?;
            Ok(())
        }
        Some("-") => run(&io::read_to_string(io::stdin())?, &mut out).map(|_| ()),
        Some(file) => run(&std::fs::read_to_string(file)?, &mut out).map(|_| ()),
    }
}
