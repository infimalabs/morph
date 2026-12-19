use super::{Verdict, decide, price_read};
use morph::paid_read::ReadValue;

#[cfg(test)]
#[path = "stamped_tests.rs"]
mod tests;

const SAMPLE: u64 = 17;
const EPOCH: u64 = 5;
const DEADLINE: u64 = 8;
const WRONG: u64 = 18;
const PASS: u64 = 4;
const MASS: u64 = 12;

// Bit 2*x+b represents the same pair in every report.
const SIGNAL: u64 = 0b1100;
const OFFSET: u64 = 0b1010;
const ALL: u64 = 0b1111;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Channel {
    Sum,
    Reference,
    Direct,
    Audit,
}

use Channel::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Bench,
    Meter,
    Inspector,
}

#[derive(Clone, Copy)]
struct Report {
    channel: Channel,
    value: u8,
    sample: u64,
    epoch: u64,
    source: Source,
    arrival: u64,
}

impl Channel {
    fn source(self) -> Source {
        match self {
            Sum | Reference => Source::Bench,
            Direct => Source::Meter,
            Audit => Source::Inspector,
        }
    }

    fn report(self, value: u8) -> Report {
        Report {
            channel: self,
            value,
            sample: SAMPLE,
            epoch: EPOCH,
            source: self.source(),
            arrival: DEADLINE,
        }
    }
}

impl Report {
    fn mask(self) -> u64 {
        match (self.channel, self.value) {
            (Sum, 0) => 0b0001,
            (Sum, 1) => 0b0110,
            (Sum, 2) => 0b1000,
            (Reference, 0) => ALL ^ OFFSET,
            (Reference, 1) => OFFSET,
            (Direct | Audit, 0) => ALL ^ SIGNAL,
            (Direct | Audit, 1) => SIGNAL,
            _ => 0,
        }
    }
}

fn support(reports: impl IntoIterator<Item = Report>, one_bad: bool) -> u64 {
    let mut sources = [ALL; 3];
    for r in reports {
        if r.sample == SAMPLE
            && r.epoch == EPOCH
            && r.source == r.channel.source()
            && r.arrival <= DEADLINE
        {
            sources[r.source as usize] &= r.mask();
        }
    }
    let [a, b, c] = sources;
    if one_bad {
        // At least two entire sources must fit the same world.
        (a & b) | (b & c) | (c & a)
    } else {
        a & b & c
    }
}

// Conditional on the honest opening x+b=1. Rows are reply 0, reply 1,
// timeout; masses in each row are for x=0 and x=1, not mask popcounts.
type Offer = (Channel, u64);

fn quote((channel, fee): Offer) -> ReadValue {
    let masses = match channel {
        Sum => [[0, 0], [6, 3], [2, 1]],
        Reference => [[0, 3], [6, 0], [2, 1]],
        Direct | Audit => [[6, 0], [0, 3], [2, 1]],
    };
    let costs = masses.map(|[low, high]| [high * WRONG, low * WRONG, (low + high) * PASS]);
    price_read(&costs, MASS, fee).unwrap()
}

// The caller lists only affordable, authorized follow-ups. A positive
// nominal quote is not a robustness guarantee.
fn choose(offers: &[Offer]) -> Option<Offer> {
    offers
        .iter()
        .copied()
        .filter_map(|offer| {
            let value = quote(offer);
            value
                .buy
                .then_some((value.informed + MASS * offer.1, offer))
        })
        .min_by_key(|&(price, _)| price)
        .map(|(_, offer)| offer)
}

#[derive(Debug)]
struct Outcome {
    worlds: u64,
    verdict: Verdict,
    action: Option<bool>,
    paid: u64,
}

impl Outcome {
    fn bill(&self, truth: bool) -> u64 {
        self.paid
            + match self.action {
                None => PASS,
                Some(x) if x == truth => 0,
                Some(_) => WRONG,
            }
    }
}

fn follow(
    offer: Option<Offer>,
    acquire: impl FnOnce(Channel) -> Option<Report>,
    one_bad: bool,
    may_act: bool,
) -> Outcome {
    let reply = offer.and_then(|(asked, _)| acquire(asked).filter(|r| r.channel == asked));
    let worlds = support(std::iter::once(Sum.report(1)).chain(reply), one_bad);
    let verdict = decide(worlds, SIGNAL, None, EPOCH, EPOCH);
    let action = match verdict {
        Verdict::Action(x) if may_act => Some(x),
        _ => None,
    };
    Outcome {
        worlds,
        verdict,
        action,
        paid: offer.map_or(0, |(_, fee)| fee),
    }
}

pub(super) fn demo() {
    println!("x+b=1; generated x=1, offset=0; abstain {PASS}, wrong {WRONG}");
    for offer in [
        None,
        Some((Sum, 1)),
        Some((Reference, 2)),
        Some((Direct, 1)),
    ] {
        let answer = follow(
            offer,
            |c| Some(c.report(u8::from(c != Reference))),
            false,
            true,
        );
        println!(
            "{offer:?} -> {:04b} {:?}, bill {}",
            answer.worlds,
            answer.verdict,
            answer.bill(true)
        );
    }
    let preferred = choose(&[(Sum, 0), (Reference, 2), (Direct, 1)]);
    let reference = choose(&[(Reference, 2)]);
    let timeout = follow(reference, |_| None, false, true);
    let fault = follow(reference, |_| Some(Reference.report(0)), true, true);
    println!(
        "best {preferred:?}; reference alone {reference:?}; fee tie {:?}",
        choose(&[(Reference, 3)])
    );
    println!(
        "reference timeout bill {}; one bad source {:?}",
        timeout.bill(true),
        fault.verdict
    );
    for check in [1, 0] {
        // The two primary reports cannot both be honest, spending the
        // fault allowance. Both remaining meters now have to agree.
        let reports = [
            Sum.report(1),
            Sum.report(2),
            Direct.report(1),
            Audit.report(check),
        ];
        let result = decide(support(reports, true), SIGNAL, None, EPOCH, EPOCH);
        println!("inconsistent bench; direct 1, audit {check}: {result:?}");
    }
}
