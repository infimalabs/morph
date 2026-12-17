//! Compare installed clock counts on three labeled, paid pulse ports.
use super::{
    Bank, Candidate, Law, MAX_PERIOD, Pulse, Receipt, Refusal, Score, WINDOW, pulse, pulses,
};
use std::collections::VecDeque;

const PORTS: usize = 3;
const EDGES: [usize; 5] = [32, 72, 112, 156, 196];
const END: usize = 236;
const CONFIRM: usize = 2;
type Reads = [Option<u8>; PORTS];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Timing {
    Quiet,
    Pulse(Pulse),
}

impl Timing {
    fn at(self, tick: usize) -> u8 {
        match self {
            Self::Quiet => 0,
            Self::Pulse(p) => p.at(tick),
        }
    }
}

struct Port {
    bank: Bank,
    receipts: VecDeque<Receipt>,
    kept: Option<Timing>,
    usable: bool,
    proposal: Option<(Timing, usize)>,
    zero_run: usize,
    scans: usize,
}

impl Port {
    fn new() -> Self {
        let bank = Bank::from_candidates(
            std::iter::once(Law::Quiet)
                .chain(pulses().map(|pulse| Law::Shared(pulse, 1)))
                .map(|law| Candidate { law, misses: 0 })
                .collect(),
        );
        Self {
            bank,
            receipts: VecDeque::with_capacity(WINDOW),
            kept: None,
            usable: false,
            proposal: None,
            zero_run: 0,
            scans: 0,
        }
    }

    fn observe(&mut self, tick: usize, value: Option<u8>) -> Option<Timing> {
        let Some(count) = value else {
            self.zero_run = 0;
            self.proposal = None;
            return None;
        };
        self.zero_run = if count == 0 {
            (self.zero_run + 1).min(WINDOW)
        } else {
            0
        };
        let receipt = Receipt { tick, count };
        let evicted = (self.receipts.len() == WINDOW).then(|| self.receipts.pop_front().unwrap());
        self.bank.receive(receipt, evicted);
        self.receipts.push_back(receipt);
        if self.kept.is_some_and(|old| old.at(tick) != count) {
            self.usable = false;
        }
        let mut agreed = None;
        for c in &self.bank.candidates {
            self.scans += 1;
            if c.misses != 0 {
                continue;
            }
            let law = match c.law {
                Law::Quiet => Timing::Quiet,
                Law::Shared(p, 1) => Timing::Pulse(p),
                _ => unreachable!("one binary port"),
            };
            if agreed.replace(law).is_some() {
                agreed = None;
                break;
            }
        }
        let candidate = agreed.filter(|&law| law != Timing::Quiet || self.zero_run == WINDOW);
        let Some(law) = candidate else {
            self.proposal = None;
            return None;
        };
        if self.kept == Some(law) && self.usable {
            self.proposal = None;
            return None;
        }
        let confirm = self
            .proposal
            .filter(|&(old, _)| old == law)
            .map_or(1, |(_, n)| n + 1);
        if confirm != CONFIRM {
            self.proposal = Some((law, confirm));
            return None;
        }
        self.proposal = None;
        self.usable = true;
        (self.kept.replace(law) != Some(law)).then_some(law)
    }
}

#[derive(Clone, Copy, Debug)]
enum Rule {
    Shared,
    FixedThree,
    Adaptive,
}

struct Clocks {
    rule: Rule,
    ports: [Port; PORTS],
    phase_work: usize,
    route_work: usize,
}

impl Clocks {
    fn new(rule: Rule) -> Self {
        Self {
            rule,
            ports: std::array::from_fn(|_| Port::new()),
            phase_work: 0,
            route_work: 0,
        }
    }

    fn issue(&mut self, tick: usize) -> Reads {
        let mut shared = None;
        let mut residues = [None; MAX_PERIOD + 1];
        self.ports.each_ref().map(|port| {
            if !port.usable {
                return None;
            }
            let Timing::Pulse(Pulse { period, phase }) = port.kept? else {
                return Some(0);
            };
            self.route_work += usize::from(!matches!(self.rule, Rule::FixedThree));
            let residue = match self.rule {
                Rule::Shared if *shared.get_or_insert(period) != period => return None,
                Rule::Shared | Rule::Adaptive => *residues[period].get_or_insert_with(|| {
                    self.phase_work += 1;
                    tick % period
                }),
                Rule::FixedThree => {
                    self.phase_work += 1;
                    tick % period
                }
            };
            Some(u8::from(residue == phase))
        })
    }

    fn installed(&self) -> usize {
        let mut represented = [false; MAX_PERIOD + 1];
        let mut count = 0;
        for port in &self.ports {
            if let Some(Timing::Pulse(p)) = port.kept {
                count +=
                    usize::from(!represented[p.period] || matches!(self.rule, Rule::FixedThree));
                represented[p.period] = true;
            }
        }
        if matches!(self.rule, Rule::Shared) {
            count.min(1)
        } else {
            count
        }
    }

    fn observe(&mut self, tick: usize, reads: Reads) -> [Option<Timing>; PORTS] {
        std::array::from_fn(|i| self.ports[i].observe(tick, reads[i]))
    }
}

#[derive(Clone, Copy, Debug)]
enum Tape {
    Mixed,
    Hidden(bool),
}

impl Tape {
    fn actual(self, tick: usize) -> [u8; PORTS] {
        let [start, separate, grow, contract, recouple] = EDGES;
        let first = pulse(3, 0).at(tick);
        match self {
            Self::Mixed if tick < start => [0; PORTS],
            Self::Mixed => [
                first,
                if (separate..recouple).contains(&tick) {
                    pulse(4, 1).at(tick)
                } else {
                    pulse(3, usize::from(tick < recouple)).at(tick)
                },
                if (grow..contract).contains(&tick) {
                    pulse(5, 2).at(tick)
                } else {
                    0
                },
            ],
            Self::Hidden(active) => [
                first,
                pulse(3, 1).at(tick),
                u8::from(active) * pulse(4, 1).at(tick),
            ],
        }
    }

    fn read(self, tick: usize, actual: [u8; PORTS]) -> Reads {
        let mut observed = actual.map(Some);
        if match self {
            Self::Mixed => (136..144).contains(&tick),
            Self::Hidden(_) => !tick.is_multiple_of(2),
        } {
            observed[2] = None;
        }
        observed
    }
}

// One fixed invertible output chart. The paid channels are the marked ports;
// target loss is priced in the recomposed, sensor-visible coordinates.
fn whole([a, b, c]: [u8; PORTS]) -> [u8; PORTS] {
    [a + b, b + c, c]
}

fn support_rank(recent: &VecDeque<[u8; PORTS]>) -> Option<usize> {
    let origin = recent.front()?.map(i16::from);
    let mut direction: Option<[i16; PORTS]> = None;
    let mut normal: Option<[i16; PORTS]> = None;
    for word in recent.iter().skip(1) {
        let [x, y, z] = std::array::from_fn(|i| i16::from(word[i]) - origin[i]);
        if let Some([a, b, c]) = normal {
            if a * x + b * y + c * z != 0 {
                return Some(3);
            }
        } else if let Some([a, b, c]) = direction {
            let cross = [b * z - c * y, c * x - a * z, a * y - b * x];
            if cross != [0; 3] {
                normal = Some(cross);
            }
        } else if [x, y, z] != [0; 3] {
            direction = Some([x, y, z]);
        }
    }
    Some(if normal.is_some() {
        2
    } else {
        usize::from(direction.is_some())
    })
}

fn identification_work(arm: &Clocks) -> usize {
    arm.ports.iter().map(|p| p.bank.checks + p.scans).sum()
}

fn replay(tape: Tape, rule: Rule) {
    let mut arm = Clocks::new(rule);
    let mut score: [Score; PORTS] = std::array::from_fn(|_| Score::default());
    let (mut issued, mut refused, mut reads) = (0, 0, 0);
    let mut complete = VecDeque::with_capacity(WINDOW);
    let mut last = [0; PORTS];
    println!("{tape:?} {rule:?}:");
    for tick in 0..END {
        let forecasts = arm.issue(tick);
        let actual = tape.actual(tick);
        let prediction = match forecasts {
            [Some(a), Some(b), Some(c)] => {
                issued += 1;
                Ok(whole([a, b, c]))
            }
            _ => {
                refused += 1;
                Err(Refusal::Alias)
            }
        };
        let target = whole(actual);
        for (i, s) in score.iter_mut().enumerate() {
            s.mark(prediction.map(|word| word[i]), target[i], last[i]);
        }
        let observed = tape.read(tick, actual);
        reads += observed.iter().flatten().count();
        if let [Some(a), Some(b), Some(c)] = observed {
            last = whole([a, b, c]);
            if complete.len() == WINDOW {
                complete.pop_front();
            }
            complete.push_back(last);
        } else {
            complete.clear();
        }
        let settled = arm.observe(tick, observed);
        if matches!(rule, Rule::Adaptive) && settled.iter().any(Option::is_some) {
            let edge_lag = if matches!(tape, Tape::Mixed) {
                EDGES
                    .into_iter()
                    .rev()
                    .find(|&edge| edge <= tick)
                    .map(|edge| tick - edge)
            } else {
                None
            };
            println!(
                "  after tick {tick}: changes={settled:?}; clocks={}, affine support rank={:?}, carrier rank={PORTS}, most recent fixture edge lag={edge_lag:?}, confirmed on {CONFIRM} new receipts per change; cumulative fit and identification visits {}",
                arm.installed(),
                support_rank(&complete),
                identification_work(&arm)
            );
        }
    }
    let fit_work = identification_work(&arm);
    let totals = |metric: fn(&Score) -> usize| score.iter().map(metric).sum::<usize>();
    println!(
        "  {issued} issued, {refused} refused, issued loss {}, filled loss {}, {reads}/{} reads, fit and identification visits {fit_work}, route visits {}, phase remainders {}, installed clocks {}, retained cap {} fit receipts and {WINDOW} complete rank receipts",
        totals(|s| s.issued_loss),
        totals(|s| s.filled_loss),
        END * PORTS,
        arm.route_work,
        arm.phase_work,
        arm.installed(),
        WINDOW * PORTS
    );
}

pub(crate) fn run() {
    println!(
        "Three attempts per physical tick; missing is unobserved. Same per-port bank and retention for every policy. Continued clocks use completed receipts only; all ticks price the same recomposed vector before new receipts."
    );
    for tape in [Tape::Mixed, Tape::Hidden(false), Tape::Hidden(true)] {
        for rule in [Rule::Shared, Rule::FixedThree, Rule::Adaptive] {
            replay(tape, rule);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_grows_holds_through_occlusion_and_retires_after_receipts() {
        let mut adaptive = Clocks::new(Rule::Adaptive);
        let mut fixed = Clocks::new(Rule::FixedThree);
        let tape = Tape::Mixed;
        let mut counts = [0; END];
        for (tick, clocks) in counts.iter_mut().enumerate() {
            assert_eq!(adaptive.issue(tick), fixed.issue(tick));
            let reads = tape.read(tick, tape.actual(tick));
            assert_eq!(adaptive.observe(tick, reads), fixed.observe(tick, reads));
            *clocks = adaptive.installed();
        }
        assert_eq!(
            [30, 64, 108, 134, 145, 155, 160, 193, 235].map(|t| counts[t]),
            [0, 1, 2, 3, 3, 3, 3, 2, 1]
        );
        assert!(adaptive.phase_work < fixed.phase_work);
    }

    #[test]
    fn quiet_and_an_unseen_pulse_do_not_identify_a_third_clock() {
        let tapes = [Tape::Hidden(false), Tape::Hidden(true)];
        let mut arms = tapes.map(|_| Clocks::new(Rule::Adaptive));
        for tick in 0..END {
            assert_eq!(arms[0].issue(tick), arms[1].issue(tick));
            let reads = tapes.map(|t| t.read(tick, t.actual(tick)));
            assert_eq!(reads[0], reads[1]);
            assert_eq!(
                arms[0].observe(tick, reads[0]),
                arms[1].observe(tick, reads[1])
            );
        }
        for arm in &arms {
            assert_eq!(arm.installed(), 1);
            assert_eq!(arm.ports[2].kept, None);
        }
    }
}
