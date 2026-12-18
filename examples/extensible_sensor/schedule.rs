//! Detect an upward crossing at sample s by tick s + 1. A scan sees one tick only.
use super::{Chart, HALF, Reading, equal_bands};

const LIMIT: u64 = 3;
const TRANSIT: usize = 1;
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

    fn entry(self) -> usize {
        self.change(LIMIT) + usize::from(self.x > HALF)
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
            Rule::Safe | Rule::Empirical => sample.change(self.speed) + DEADLINE - TRANSIT,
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

// A late frame is still useful as the preceding side at the next deadline.
// Receive in sample order, never revise a past intervention.
fn replay(xs: &[u64], rule: Rule, late: Option<usize>, mut emit: impl FnMut(Decision)) -> Bill {
    let ends = equal_bands();
    let chart = ends.view();
    assert!(xs.windows(2).all(|p| p[0].abs_diff(p[1]) <= LIMIT));
    let mut bill = Bill {
        scans: 1,
        ..Bill::default()
    };
    // Mandatory on-time opening frame. No crossing is due at tick zero.
    let opening = chart.encode(xs[0]).unwrap();
    let mut monitor = Monitor {
        rule,
        last: Sample {
            tick: 0,
            x: chart.support(&opening).unwrap().start,
        },
        switched: 0,
        speed: LIMIT,
        next: 0,
    };
    monitor.next = monitor.schedule(TRANSIT);
    emit(Decision {
        due: TRANSIT,
        last: monitor.last,
        speed: monitor.speed,
        next: monitor.next,
        intervene: false,
        fallback: false,
    });
    let mut previous = xs[0];
    let mut flight: Option<(Reading, Option<u64>)> = None;
    let mut delayed = None;
    for now in TRANSIT..=xs.len() + TRANSIT {
        if let Some((read, audit)) = delayed.take() {
            monitor.receive(&chart, read, audit, &mut bill);
        }
        let old = monitor.last;
        let mut intervene = false;
        let mut fallback = false;
        if let Some((read, audit)) = flight.take() {
            if read.arrival > now {
                delayed = Some((read, audit));
                bill.late += 1;
                fallback = old.entry() <= read.sampled;
                intervene = fallback;
                monitor.next = now;
            } else {
                monitor.receive(&chart, read, audit, &mut bill);
                let current = monitor.last;
                if current.x > HALF && old.entry() <= current.tick {
                    intervene = true;
                    fallback = old.entry() < current.tick || old.x > HALF;
                }
                monitor.next = monitor.schedule(now);
            }
            bill.fallback += usize::from(fallback);
            emit(Decision {
                due: now,
                last: monitor.last,
                speed: monitor.speed,
                next: monitor.next,
                intervene,
                fallback,
            });
        }
        // Referee alone reads both ground-truth positions for every deadline,
        // including those with no acquisition at all.
        if now >= 2 && now <= xs.len() {
            bill.score(xs[now - 2] <= HALF && xs[now - 1] > HALF, intervene);
        }
        if now < xs.len() && now == monitor.next {
            let x = xs[now];
            bill.travel += x.abs_diff(previous);
            previous = x;
            bill.scans += 1;
            // Separate unsigned tachometer, sampled only when bought.
            let audit = (rule == Rule::Empirical).then(|| {
                bill.audits += 1;
                xs[now - 1].abs_diff(x)
            });
            let read = Reading {
                sampled: now,
                arrival: now + TRANSIT + usize::from(late == Some(now)),
                code: chart.encode(x).unwrap(),
                depth: 3,
            };
            flight = Some((read, audit));
        }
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
