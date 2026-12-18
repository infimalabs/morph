//! A fixed priority quote, with effort controlled by delayed review labels.
use super::{Coarse, Id, Job, OLD, Tap, coarse, price_read, referee, sample, supported};
use morph::credit::{Credit, Share};
use std::collections::BTreeMap;

const PHASE: usize = 8;
const N: usize = 3 * PHASE;
const LIMIT: usize = N / 2;
const FEE: u64 = 1;
const SWITCH: u64 = 2;
const MISS: u64 = 8;
const EXTRA: u64 = 2;
const PREFIX: &[u8] = b"...+";
const RETURN: &[u8; N] = b"........++++++++........";

// One snapshot per request. An urgent job can be too young for review.
fn snapshot(id: usize, event: u8) -> (u64, BTreeMap<Id, Job>) {
    let at = id as u64 * 8;
    let age = if event == b'?' { OLD - 1 } else { OLD };
    let job = Job {
        submitted: at - age,
        urgent: event != b'.',
    };
    (at, BTreeMap::from([(id as Id, job)]))
}

struct Quote {
    key: Coarse,
    rows: [[u64; 2]; 2],
    buy: bool,
}

impl Quote {
    // Historical, fully audited, timely replies. Never manufacture a joint
    // observation by joining an unbought tap to an independent label.
    fn train(prefix: &[u8]) -> Self {
        let mut rows = [[0; 2]; 2];
        let key = Coarse {
            count: 1,
            oldest_band: 0,
        };
        for (i, &event) in prefix.iter().enumerate() {
            let (at, jobs) = snapshot(i + 1, event);
            assert_eq!(coarse(&jobs, at), key);
            let bit = sample(&jobs, at, Tap::Priority);
            rows[bit as usize][referee(&jobs, at) as usize] += 1;
        }
        let loss = rows.map(|[no, yes]| [MISS * yes, EXTRA * no]);
        let buy = price_read(&loss, prefix.len() as u64, FEE).unwrap().buy;
        Self { key, rows, buy }
    }

    fn useful(&self, observed: Coarse) -> bool {
        let [a, b] = self.rows;
        observed == self.key && supported([a[0] + b[0], a[1] + b[1]]).is_none() && self.buy
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Off,
    Prefix,
    Patrol,
    Tune,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Labels {
    All,
    Audits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Controller {
    arm: Arm,
    latest: Option<(usize, bool)>,
    previous: Option<u64>,
    credit: Credit,
    remaining: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Order {
    effort: u64, // quarters
    probe: bool,
    switch: bool,
}

impl Controller {
    fn new(arm: Arm) -> Self {
        Self {
            arm,
            latest: None,
            previous: None,
            credit: Credit::EVEN,
            remaining: LIMIT,
        }
    }

    fn accept(&mut self, id: usize, truth: bool) {
        // A delayed receipt settles its own job but cannot supersede a newer one.
        if self.latest.is_none_or(|(last, _)| last < id) {
            self.latest = Some((id, truth));
        }
    }

    fn issue(&mut self, useful: bool) -> Order {
        let effort = match self.arm {
            Arm::Off => 0,
            Arm::Prefix => 4 * u64::from(useful),
            Arm::Tune if self.latest.is_some_and(|(_, urgent)| urgent) => 4,
            Arm::Patrol | Arm::Tune => 1,
        };
        let switch = self.previous.replace(effort).is_some_and(|e| e != effort);
        let mut probe = false;
        if useful && self.remaining != 0 {
            let (grant, next) = self.credit.grant(1, Share::of(effort, 4 - effort).unwrap());
            self.credit = next;
            probe = grant != 0;
            self.remaining -= grant as usize;
        }
        Order {
            effort,
            probe,
            switch,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Score {
    settled: usize,
    misses: u64,
    extra: u64,
    probes: u64,
    switches: u64,
    last_error: usize,
}

impl Score {
    fn decision(self) -> u64 {
        self.misses * MISS + self.extra * EXTRA
    }
    fn bill(self) -> u64 {
        self.decision() + self.probes * FEE + self.switches * SWITCH
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pending {
    order: Order,
    review: bool,
    truth: bool, // referee only, until delivery if permitted
}

fn due(id: usize) -> usize {
    id + if id.is_multiple_of(2) { 1 } else { 3 }
}

// The host keeps pending labels and scores isolated from the controller.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stream {
    desk: Controller,
    labels: Labels,
    next: usize,
    pending: BTreeMap<(usize, usize), Pending>,
    phases: [Score; 3],
}

impl Stream {
    fn new(arm: Arm, labels: Labels) -> Self {
        Self {
            desk: Controller::new(arm),
            labels,
            next: 1,
            pending: BTreeMap::new(),
            phases: [Score::default(); 3],
        }
    }

    fn settle(&mut self, now: usize, log: bool) {
        while let Some((&key, _)) = self.pending.first_key_value() {
            if key.0 > now {
                break;
            }
            self.receive(key.1, key.0, log);
        }
    }

    fn receive(&mut self, id: usize, arrived: usize, log: bool) {
        // The pending entry is spent once, even if redelivery has a new timestamp.
        let Some(Pending {
            order,
            review,
            truth,
        }) = self.pending.remove(&(due(id), id))
        else {
            return;
        };
        let phase = &mut self.phases[(id - 1) / PHASE];
        phase.settled += 1;
        phase.probes += u64::from(order.probe);
        phase.switches += u64::from(order.switch);
        phase.misses += u64::from(!review && truth);
        phase.extra += u64::from(review && !truth);
        if review != truth {
            phase.last_error = phase.last_error.max((id - 1) % PHASE + 1);
        }
        if self.labels == Labels::All || order.probe {
            self.desk.accept(id, truth);
            if log {
                println!("  receipt {id} at {arrived} truth={truth}");
            }
        }
    }

    fn step(&mut self, quote: &Quote, event: u8, log: bool) -> Order {
        let id = self.next;
        self.settle(id, log);
        let (at, jobs) = snapshot(id, event);
        let order = self.desk.issue(quote.useful(coarse(&jobs, at)));
        let bit = order.probe.then(|| sample(&jobs, at, Tap::Priority));
        // The host defaults to no intervention without a usable positive.
        let timely = bit.filter(|_| event != b'x');
        let review = timely.and_then(|b| supported(quote.rows[b as usize])) == Some(true);
        if log {
            println!(
                "  request {id} {:?} {}/4 probe={} timely={timely:?} review={review} latest={:?}",
                self.desk.arm, order.effort, order.probe, self.desk.latest
            );
        }
        let truth = referee(&jobs, at);
        self.pending.insert(
            (due(id), id),
            Pending {
                order,
                review,
                truth,
            },
        );
        self.next += 1;
        order
    }

    fn finish(&mut self, log: bool) -> u64 {
        self.settle(usize::MAX, log);
        self.phases.iter().map(|s| s.bill()).sum()
    }
}

fn compare(name: &str, tape: &[u8; N], trace: bool) {
    let quote = Quote::train(PREFIX);
    for labels in [Labels::All, Labels::Audits] {
        for arm in [Arm::Off, Arm::Prefix, Arm::Patrol, Arm::Tune] {
            let log = trace && arm == Arm::Tune;
            println!("{name} {labels:?} {arm:?}");
            let mut stream = Stream::new(arm, labels);
            for &event in tape {
                stream.step(&quote, event, log);
            }
            let total = stream.finish(log);
            for (i, s) in stream.phases.iter().enumerate() {
                let delay = (s.last_error + 2 <= PHASE).then_some(s.last_error);
                println!(
                    "  phase {} delay={delay:?} misses={} unnecessary={} decision={} probes={} fees={} switches={} bill={}",
                    i + 1,
                    s.misses,
                    s.extra,
                    s.decision(),
                    s.probes,
                    s.probes * FEE,
                    s.switches * SWITCH,
                    s.bill()
                );
            }
            println!("  drained={total}");
        }
    }
}

fn shuffled() -> [u8; N] {
    // Five is coprime to the tape length: this is a permutation, not resampling.
    std::array::from_fn(|i| RETURN[(5 * i) % N])
}

pub(crate) fn run(tape: Option<&str>) -> Result<(), &'static str> {
    if let Some(tape) = tape {
        let tape: &[u8; N] = tape
            .as_bytes()
            .try_into()
            .map_err(|_| "expected 24 requests")?;
        if !tape.iter().all(|e| b".+?x".contains(e)) {
            return Err("use . + ? or x");
        }
        compare("caller", tape, true);
    } else {
        compare("steady", &[b'.'; N], false);
        compare("shift", b"........++++++++++++++++", false);
        compare("return", RETURN, true);
        compare("shuffled", &shuffled(), false);
    }
    Ok(())
}

#[cfg(test)]
#[path = "effort_tests.rs"]
mod tests;
