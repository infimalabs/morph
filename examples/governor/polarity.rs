//! Decide the sign of a stationary local response, not the cause of a change.
use super::{CAP, GOAL, Governor, NOTCH, partition};
use morph::line::{Band, Support, through_bands};

#[path = "polarity_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "polarity_tests.rs"]
mod tests;

pub(super) use replay::demo;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Sign {
    Up,
    Down,
    Uncertain,
    Conflict,
}

fn certify(rows: &[Band]) -> Sign {
    let horizontal =
        rows.iter().map(|r| r.bounds().0).max() <= rows.iter().map(|r| r.bounds().1).min();
    match through_bands(rows) {
        Support::Excluded => Sign::Conflict,
        // A vertical witness need not describe a function of active slots.
        Support::Vertical(_) if !horizontal => Sign::Conflict,
        Support::Through((_, a), (_, b)) if !horizontal => {
            // The feasible slope interval cannot cross zero.
            if b > a { Sign::Up } else { Sign::Down }
        }
        _ => Sign::Uncertain,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Reading {
    tick: usize,
    epoch: usize,
    active: i32,
    measured: i32,
}

impl Reading {
    fn band(self) -> Band {
        Band::new(self.active, self.measured - 1, self.measured + 1).unwrap()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Rule {
    Hold,
    Fixed(i32),
    Wait,
    Difference,
    Certified,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Decision {
    Hold,
    Track,
    Trial,
    Adjust(Sign),
}

struct Controller {
    rule: Rule,
    dial: Governor,
    epoch: usize,
    anchor: Option<Reading>,
    last: Option<usize>,
    effective: usize,
}

fn dial(k: i32) -> Governor {
    Governor {
        k,
        direction: 0,
        notch: NOTCH,
    }
}

impl Controller {
    fn new(rule: Rule) -> Self {
        Self {
            rule,
            dial: dial(0),
            epoch: 0,
            anchor: None,
            last: None,
            effective: 0,
        }
    }

    fn decide(
        &mut self,
        now: usize,
        epoch: usize,
        reply: Option<Reading>,
        authorized: bool,
    ) -> Decision {
        if self.epoch != epoch {
            self.anchor = None;
            self.epoch = epoch;
        }
        if !authorized || self.rule == Rule::Hold {
            return Decision::Hold;
        }
        if let Rule::Fixed(k) = self.rule {
            if k == self.dial.k {
                return Decision::Hold;
            }
            self.dial.k += (k - self.dial.k).signum();
            return Decision::Track;
        }
        let Some(r) = reply else {
            return Decision::Hold;
        };
        if r.tick + 1 != now
            || r.tick < self.effective
            || self.last == Some(r.tick)
            || r.epoch != epoch
        {
            return Decision::Hold;
        }
        self.last = Some(r.tick);
        let error = (GOAL / f64::from(r.measured)).ln();
        let before = self.dial.k;
        let decision = if self.rule == Rule::Wait {
            self.dial.tick(error);
            Decision::Track
        } else if let Some(a) = self.anchor {
            let sign = if self.rule == Rule::Difference {
                match (r.active - a.active) * (r.measured - a.measured) {
                    1.. => Sign::Up,
                    ..0 => Sign::Down,
                    0 => Sign::Uncertain,
                }
            } else {
                certify(&[a.band(), r.band()])
            };
            match sign {
                Sign::Up => self.dial.tick(error),
                Sign::Down => self.dial.tick(-error),
                _ => return Decision::Hold,
            }
            Decision::Adjust(sign)
        } else {
            if error.abs() <= super::DEAD {
                return Decision::Hold;
            }
            // One inward step at saturation, otherwise try the next higher notch.
            self.dial
                .tick(if r.active == CAP as i32 { -1.0 } else { 1.0 });
            Decision::Trial
        };
        if self.dial.k == before {
            return Decision::Hold;
        }
        self.effective = now + 1;
        self.anchor = Some(r);
        decision
    }
}
