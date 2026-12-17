//! Forecasting under partial identification on an OR port, with one optional marked read.
use super::{Forecast, Law, Pulse, Refusal, Score, pulse};

const PERIOD: usize = 4;
const MAX_AGE: usize = 16;
const GRANT_INTERVAL: usize = 12;
const OPTIONAL_GRANT: usize = 5;
const BIRTH: usize = 36;
const RETIRE: usize = 72;
const END: usize = 108;
const EVEN: Law = Law::Shared(pulse(2, 0), 1);
const MARK: Pulse = pulse(4, 2);
const TWO_EVENS: Law = Law::Pair(pulse(4, 0), MARK);
const ONE: Law = Law::Shared(pulse(4, 0), 1);
const TWO: Law = Law::Pair(pulse(4, 0), pulse(4, 1));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
enum Port {
    Aggregate,
    Mark,
}

impl Port {
    fn at(self, law: Law, tick: usize) -> u8 {
        match self {
            Self::Aggregate => u8::from(law.at(tick) != 0),
            Self::Mark => {
                let present = match law {
                    Law::Quiet => false,
                    Law::Shared(p, _) => p == MARK,
                    Law::Pair(a, b) => a == MARK || b == MARK,
                };
                u8::from(present) * MARK.at(tick)
            }
        }
    }

    fn price(self) -> usize {
        match self {
            Self::Aggregate => 1,
            Self::Mark => 2,
        }
    }
}

#[derive(Clone, Copy)]
struct Hypothesis {
    counts: u8,
    signals: [u8; 2],
}

impl Hypothesis {
    fn new(law: Law) -> Self {
        let count = match law {
            Law::Quiet => 0,
            Law::Shared(_, count) => count,
            Law::Pair(_, _) => 2,
        };
        Self {
            counts: 1 << count,
            signals: [Port::Aggregate, Port::Mark]
                .map(|port| (0..PERIOD).fold(0, |mask, t| mask | (port.at(law, t) << t))),
        }
    }
}

fn hypotheses() -> Vec<Hypothesis> {
    let pulses = [
        pulse(2, 0),
        pulse(2, 1),
        pulse(4, 0),
        pulse(4, 1),
        MARK,
        pulse(4, 3),
    ];
    std::iter::once(Law::Quiet)
        .chain(pulses.iter().enumerate().flat_map(|(i, &a)| {
            std::iter::once(Law::Shared(a, 1))
                .chain(pulses[i + 1..].iter().map(move |&b| Law::Pair(a, b)))
        }))
        .map(Hypothesis::new)
        .collect()
}

#[derive(Clone, Copy, Debug)]
enum Rule {
    One,
    Two,
    SetAggregate,
    SetMarked,
}

impl Rule {
    fn allows(self, h: &Hypothesis) -> bool {
        match self {
            Self::One => h.counts == 1 << 1,
            Self::Two => h.counts == 1 << 2,
            Self::SetAggregate | Self::SetMarked => true,
        }
    }
}

#[derive(Clone, Copy)]
struct Receipt {
    tick: usize,
    value: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Assessment {
    forecasts: [u8; 2], // bit 0 = no pulse admitted; bit 1 = pulse admitted
    counts: u8,
}

impl Assessment {
    fn forecast(self) -> Forecast {
        match self.forecasts[0] {
            0 => Err(Refusal::NoFit),
            1 => Ok(0),
            2 => Ok(1),
            _ => Err(Refusal::Alias),
        }
    }
}

struct Reader {
    candidates: Vec<Hypothesis>,
    history: [[Option<Receipt>; PERIOD]; 2],
    rule: Rule,
    credit: usize,
    visits: usize,
}

impl Reader {
    fn new(bank: &[Hypothesis], rule: Rule) -> Self {
        Self {
            candidates: bank.iter().copied().filter(|h| rule.allows(h)).collect(),
            history: [[None; PERIOD]; 2],
            rule,
            credit: 0,
            visits: 0,
        }
    }

    fn receive(&mut self, port: Port, tick: usize, value: u8) {
        self.history[port as usize][tick % PERIOD] = Some(Receipt { tick, value });
    }

    fn assess(&mut self, tick: usize) -> Assessment {
        if tick.is_multiple_of(GRANT_INTERVAL) {
            self.credit = OPTIONAL_GRANT;
        }
        // One retained receipt per residue/port. Stale observations are absent,
        // not zero; a newer observation of the same residue supersedes it.
        let masks = self.history.map(|reads| {
            let mut known = 0;
            let mut ones = 0;
            for (r, receipt) in reads.into_iter().enumerate() {
                if let Some(read) = receipt.filter(|read| tick - read.tick <= MAX_AGE) {
                    known |= 1 << r;
                    ones |= read.value << r;
                }
            }
            (known, ones)
        });
        let mut result = Assessment {
            forecasts: [0; 2],
            counts: 0,
        };
        self.visits += self.candidates.len();
        for h in &self.candidates {
            if h.signals
                .iter()
                .zip(masks)
                .any(|(&signal, (known, ones))| signal & known != ones)
            {
                continue;
            }
            result.counts |= h.counts;
            for (output, signal) in result.forecasts.iter_mut().zip(h.signals) {
                *output |= 1 << (signal >> (tick % PERIOD) & 1);
            }
        }
        result
    }

    fn buy(&mut self, tick: usize, assessment: Assessment) -> Option<(Port, bool)> {
        if tick.is_multiple_of(PERIOD) {
            return Some((Port::Aggregate, false));
        }
        let port = if assessment.forecasts[0] == 3 || assessment.counts == 0 {
            // Buy the cheaper off-residue read on disagreement or to regain fit.
            Port::Aggregate
        } else if matches!(self.rule, Rule::SetMarked)
            && assessment.counts.count_ones() > 1
            && assessment.forecasts[1] == 3
        {
            Port::Mark
        } else {
            return None;
        };
        self.credit = self.credit.checked_sub(port.price())?;
        Some((port, true))
    }
}

#[derive(Clone, Copy, Debug)]
enum Tape {
    BirthReturn,
    Alias(bool),
}

impl Tape {
    fn law(self, tick: usize) -> Law {
        match self {
            Self::BirthReturn if (BIRTH..RETIRE).contains(&tick) => TWO,
            Self::BirthReturn => ONE,
            Self::Alias(false) => EVEN,
            Self::Alias(true) => TWO_EVENS,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Decision {
    assessment: Assessment,
    read: Option<(Port, bool)>,
}

fn decide(reader: &mut Reader, tick: usize) -> Decision {
    let assessment = reader.assess(tick);
    let read = reader.buy(tick, assessment);
    Decision { assessment, read }
}

fn settle(reader: &mut Reader, tick: usize, decision: Decision, settled: Law) {
    if let Some((port, _)) = decision.read {
        reader.receive(port, tick, port.at(settled, tick));
    }
}

fn replay(bank: &[Hypothesis], tape: Tape, rule: Rule) {
    let mut reader = Reader::new(bank, rule);
    let mut score = Score::default();
    let mut fallback = 0;
    let mut reads = [0; 2];
    let mut paid = 0;
    let mut count_set = None;
    let mut confirmed = [None; 2];
    let mut streak = 0;
    let mut uncertain = 0;
    let mut calls = String::with_capacity(END);
    println!("{tape:?} {rule:?}:");
    for tick in 0..END {
        let decision = decide(&mut reader, tick);
        let a = decision.assessment;
        let forecast = a.forecast();
        // Log a run only on changes; ticks with no line inherit the last count set.
        if count_set.replace(a.counts) != Some(a.counts) {
            let counts: Vec<_> = (0..=2).filter(|n| a.counts & (1 << n) != 0).collect();
            println!("  t={tick} admissible counts {counts:?}; target {forecast:?}");
        }
        let law = tape.law(tick);
        let actual = Port::Aggregate.at(law, tick);
        score.mark(forecast, actual, fallback);
        calls.push(match forecast {
            Ok(0) => '0',
            Ok(_) => '1',
            Err(Refusal::Alias) => '?',
            Err(_) => '-',
        });
        uncertain += usize::from(a.counts.count_ones() > 1 && forecast.is_ok());
        if matches!(tape, Tape::BirthReturn) && tick >= BIRTH {
            let (epoch, start) = if tick < RETIRE {
                (0, BIRTH)
            } else {
                (1, RETIRE)
            };
            let exact = a.counts == (1 << (2 - epoch)) && forecast == Ok(actual);
            if tick == start || !exact {
                streak = 0;
            }
            if exact {
                streak += 1;
                if streak == PERIOD {
                    confirmed[epoch].get_or_insert(tick - start);
                }
            }
        }
        if let Some((port, _)) = decision.read {
            reads[port as usize] += 1;
            paid += port.price();
            if port == Port::Aggregate {
                fallback = actual;
            }
        }
        settle(&mut reader, tick, decision, law);
    }
    println!(
        "  targets={END} {score:?}; issued with ambiguous count={uncertain}; birth/retire confirmation delay={confirmed:?}"
    );
    println!("  calls (0/1, ? disagreement, - no fit): {calls}");
    println!(
        "  reads aggregate/mark={reads:?}, bill={paid} ({} optional), candidate visits={}, retained hypotheses={}, receipt slots={}",
        paid - END.div_ceil(PERIOD),
        reader.visits,
        reader.candidates.len(),
        2 * PERIOD
    );
}

pub(crate) fn run() {
    let bank = hypotheses();
    println!(
        "{} declared quiet/single/distinct-pair candidates, periods 2/4. Every four ticks buy an OR read; each {GRANT_INTERVAL} ticks grants {OPTIONAL_GRANT} additional units (OR=1, mark=2). Max residue receipt age {MAX_AGE}. Commit before reading; fill refusals using last paid OR (zero at cold start). Confirmation means four consecutive exact commitments with the true singleton count set, measured at the fourth tick.",
        bank.len()
    );
    for tape in [Tape::BirthReturn, Tape::Alias(false), Tape::Alias(true)] {
        for rule in [Rule::One, Rule::Two, Rule::SetAggregate, Rule::SetMarked] {
            replay(&bank, tape, rule);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consensus_exists_without_count_identification_even_with_every_or_read() {
        let bank = hypotheses();
        let (mut a, mut b) = (
            Reader::new(&bank, Rule::SetMarked),
            Reader::new(&bank, Rule::SetMarked),
        );
        for tick in 0..16 {
            assert_eq!(a.assess(tick), b.assess(tick));
            for (r, law) in [(&mut a, EVEN), (&mut b, TWO_EVENS)] {
                r.receive(Port::Aggregate, tick, Port::Aggregate.at(law, tick));
            }
        }
        assert_eq!(b.assess(16).counts, 0b110);
        assert_eq!(b.assess(16).forecast(), Ok(1));
        let d = decide(&mut b, 18);
        assert_eq!(d.read, Some((Port::Mark, true)));
        settle(&mut b, 18, d, TWO_EVENS);
        assert_eq!(b.assess(19).counts, 0b100);
        assert_eq!(a.assess(19).counts, 0b110);
    }

    #[test]
    fn ambiguous_target_only_narrows_after_paid_off_residue_receipt() {
        let mut r = Reader::new(&hypotheses(), Rule::SetMarked);
        let d = decide(&mut r, 0);
        settle(&mut r, 0, d, ONE);
        let d = decide(&mut r, 1);
        assert_eq!(d.assessment.forecast(), Err(Refusal::Alias));
        assert_eq!(d.read, Some((Port::Aggregate, true)));
        settle(&mut r, 1, d, ONE);
        let d = decide(&mut r, 5);
        assert_eq!(d.assessment.forecast(), Ok(0));
        assert_eq!(d.assessment.counts, 0b110);
        assert_eq!(r.assess(20).forecast(), Err(Refusal::Alias));
    }

    #[test]
    fn unannounced_change_cannot_revise_the_common_prefix_or_exceed_grant() {
        let bank = hypotheses();
        for rule in [Rule::One, Rule::Two, Rule::SetAggregate, Rule::SetMarked] {
            let mut a = Reader::new(&bank, rule);
            let mut b = Reader::new(&bank, rule);
            let mut paid = 0;
            for tick in 0..END {
                let x = decide(&mut a, tick);
                let y = decide(&mut b, tick);
                if tick <= BIRTH + 1 {
                    assert_eq!(x, y);
                }
                if tick.is_multiple_of(GRANT_INTERVAL) {
                    paid = 0;
                }
                if let Some((port, true)) = x.read {
                    paid += port.price();
                    assert!(paid <= OPTIONAL_GRANT);
                }
                settle(&mut a, tick, x, Tape::BirthReturn.law(tick));
                settle(&mut b, tick, y, ONE);
            }
        }
    }
}
