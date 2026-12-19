//! Detect an upward crossing at sample s by tick s + 1. A scan sees one tick only.
use super::{Chart, HALF, Reading, equal_bands};

const LIMIT: u64 = 3;
const DEADLINE: usize = 1;
const SPACING: usize = 3;
const LATE_SLOT: usize = 27;
const SCAN: usize = 3;
const FALLBACK: usize = 4;
const FALSE: usize = 8;
const MISSED: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Every,
    Fixed,
    SinceSwitch,
    Safe,
    Empirical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sample {
    tick: usize,
    x: u64,
}

impl Sample {
    // The next side change may be an exit. We need that side too, to
    // distinguish a later re-entry from uninterrupted occupancy.
    fn change(self, speed: u64) -> usize {
        let distance = if self.x > HALF {
            self.x - HALF
        } else {
            HALF + 1 - self.x
        };
        self.tick + distance.div_ceil(speed) as usize
    }

    fn entry(self, speed: u64) -> usize {
        self.change(speed) + usize::from(self.x > HALF)
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Bill {
    scans: usize,
    travel: u64,
    audits: usize,
    changes: usize,
    late: usize,
    fallback: usize,
    hits: usize,
    false_alarms: usize,
    misses: usize,
}

impl Bill {
    fn total(&self) -> u64 {
        self.travel
            + (SCAN * self.scans
                + self.audits
                + self.changes
                + self.late
                + FALLBACK * self.fallback
                + FALSE * self.false_alarms
                + MISSED * self.misses) as u64
    }

    fn score(&mut self, event: bool, alarm: bool) {
        self.hits += usize::from(event && alarm);
        self.false_alarms += usize::from(!event && alarm);
        self.misses += usize::from(event && !alarm);
    }
}

struct Monitor {
    rule: Rule,
    last: Sample,
    switched: usize,
    speed: u64,
    next: usize,
}

impl Monitor {
    fn receive(&mut self, chart: &Chart<'_>, read: Reading, audit: Option<u64>, bill: &mut Bill) {
        let x = chart.support(&read.code[..read.depth]).unwrap().start;
        if (self.last.x > HALF) != (x > HALF) {
            self.switched = read.sampled;
        }
        self.last = Sample {
            tick: read.sampled,
            x,
        };
        if let Some(step) = audit {
            let speed = step.clamp(1, LIMIT);
            bill.changes += usize::from(speed != self.speed);
            self.speed = speed;
        }
    }

    fn schedule(&self, now: usize) -> usize {
        let sample = self.last;
        let next = match self.rule {
            Rule::Every => sample.tick + 1,
            Rule::Fixed => sample.tick + SPACING,
            Rule::SinceSwitch if sample.tick - self.switched < SPACING => sample.tick + 1,
            Rule::SinceSwitch => sample.tick + SPACING,
            Rule::Safe | Rule::Empirical => sample.change(self.speed),
        };
        next.max(now)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Decision {
    due: usize,
    last: Sample,
    speed: u64,
    next: usize,
    intervene: bool,
    fallback: bool,
}

// At sample s, order before handling receipts due at s+1. A late
// receipt settles before the newer one at that following deadline.
fn replay(xs: &[u64], rule: Rule, late: Option<usize>, mut emit: impl FnMut(Decision)) -> Bill {
    let ends = equal_bands();
    let chart = ends.view();
    assert!(xs.windows(2).all(|p| p[0].abs_diff(p[1]) <= LIMIT));
    let mut bill = Bill::default();
    let mut monitor = Monitor {
        rule,
        last: Sample { tick: 0, x: HALF }, // Overwritten by the mandatory opening.
        switched: 0,
        speed: LIMIT,
        next: 0,
    };
    let mut previous_order = xs[0];
    let mut delayed = None;
    for (sampled, &x) in xs.iter().enumerate() {
        let due = sampled + DEADLINE;
        let order = (sampled == monitor.next).then(|| {
            bill.travel += x.abs_diff(previous_order);
            previous_order = x;
            bill.scans += 1;
            let audit = (sampled != 0 && rule == Rule::Empirical).then(|| {
                bill.audits += 1;
                xs[sampled - 1].abs_diff(x)
            });
            let read = Reading {
                sampled,
                arrival: due + usize::from(sampled != 0 && late == Some(sampled)),
                code: chart.encode(x).unwrap(),
                depth: 3,
            };
            (read, audit)
        });
        if let Some((read, audit)) = delayed.take() {
            monitor.receive(&chart, read, audit, &mut bill);
        }
        let mut intervene = false;
        if let Some((read, audit)) = order {
            let earliest = monitor.last.entry(LIMIT);
            let fallback;
            if read.arrival > due {
                delayed = Some((read, audit));
                bill.late += 1;
                fallback = earliest <= sampled;
                intervene = fallback;
                monitor.next = due;
            } else {
                let was_high = monitor.last.x > HALF;
                monitor.receive(&chart, read, audit, &mut bill);
                intervene = monitor.last.x > HALF && earliest <= sampled;
                fallback = intervene && (earliest < sampled || was_high);
                monitor.next = monitor.schedule(due);
            }
            bill.fallback += usize::from(fallback);
            emit(Decision {
                due,
                last: monitor.last,
                speed: monitor.speed,
                next: monitor.next,
                intervene,
                fallback,
            });
        }
        if sampled > 0 {
            bill.score(xs[sampled - 1] <= HALF && x > HALF, intervene);
        }
    }
    if let Some((read, audit)) = delayed {
        monitor.receive(&chart, read, audit, &mut bill);
    }
    bill
}

fn motion() -> Vec<u64> {
    let mut xs = vec![HALF - 12; 8];
    xs.extend(HALF - 11..=HALF);
    xs.extend([1, 0, -1, 2, -1, -4, -1, 2, -1, -4].map(|dx| HALF.checked_add_signed(dx).unwrap()));
    xs
}

pub(crate) fn run(mode: &str) -> Result<(), &'static str> {
    let chosen = match mode {
        "safe" => Rule::Safe,
        "empirical" => Rule::Empirical,
        _ => return Err("choose safe or empirical"),
    };
    println!(
        "Entry: <= {HALF} to > {HALF}; deadline +{DEADLINE}, speed bound {LIMIT}. Empirical skips can miss. Prices: scan {SCAN}, travel/audit/change/late 1, fallback {FALLBACK}, false {FALSE}, miss {MISSED}."
    );
    let path = motion();
    for (name, xs) in [("quiet", &path[..8]), ("reversal", path.as_slice())] {
        for rule in [Rule::Every, Rule::Fixed, Rule::SinceSwitch, chosen] {
            let bill = replay(xs, rule, Some(LATE_SLOT), |d| {
                if rule == chosen {
                    println!("{name} {rule:?} {d:?}");
                }
            });
            println!("{name} {rule:?} {bill:?} total={}", bill.total());
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "schedule_tests.rs"]
mod tests;
