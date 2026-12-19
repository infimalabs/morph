#[path = "effort.rs"]
pub(super) mod effort;

use morph::{
    experimental::evidence::{Verdict, decide},
    paid_read::price_read,
};
use std::{
    collections::{BTreeMap, VecDeque},
    error::Error,
    io::{self, Write},
};

pub(super) type Tick = u64;
type Id = u64;
const OLD: Tick = 4;
const WAIT: Tick = 2;
const HISTORY: usize = 16;
const ABSTAIN: u64 = 4;
// On this finite calibration window one known mistake always costs more than
// withholding. This is a certainty-seeking desk, not a majority classifier.
const WRONG: u64 = ABSTAIN * HISTORY as u64 + 1;
const MISSING: usize = 2;

type Rows = [[u64; 2]; 3]; // Reply 0, reply 1, no timely reply × no-review, review.

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Tap {
    Age,
    Priority,
}

impl Tap {
    fn parse(word: &str) -> Result<Self, &'static str> {
        match word {
            "age" => Ok(Self::Age),
            "priority" => Ok(Self::Priority),
            _ => Err("expected age or priority"),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Age => "age",
            Self::Priority => "priority",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Coarse {
    count: usize,
    oldest_band: Tick,
}

type Key = (Coarse, Tap);

#[derive(Clone, Copy)]
pub(super) struct Job {
    pub(super) submitted: Tick,
    pub(super) urgent: bool,
}

impl Job {
    pub(super) fn old_at(self, at: Tick) -> bool {
        at.checked_sub(self.submitted).is_some_and(|age| age >= OLD)
    }
}

fn coarse(jobs: &BTreeMap<Id, Job>, at: Tick) -> Coarse {
    Coarse {
        count: jobs.len(),
        oldest_band: jobs.values().map(|j| at - j.submitted).max().unwrap_or(0) / 8,
    }
}

fn sample(jobs: &BTreeMap<Id, Job>, at: Tick, tap: Tap) -> u8 {
    u8::from(jobs.values().any(|j| match tap {
        Tap::Age => j.old_at(at),
        Tap::Priority => j.urgent,
    }))
}

// The referee sees actual jobs. Neither a tap nor the current truth enters the quote.
fn referee(jobs: &BTreeMap<Id, Job>, at: Tick) -> bool {
    jobs.values().any(|j| j.urgent && j.old_at(at))
}

fn supported([no, yes]: [u64; 2]) -> Option<bool> {
    let possible = u64::from(no != 0) | (u64::from(yes != 0) << 1);
    match decide(possible, 0b10, None, 0, 0) {
        Verdict::Action(review) => Some(review),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Plan {
    Answer(bool),
    Buy,
    NoSupport,
    NoUsefulReply,
    Fee,
    Denied,
}

fn quote(rows: Rows, fee: u64, authorized: bool) -> Plan {
    let total = [
        rows.iter().map(|r| r[0]).sum(),
        rows.iter().map(|r| r[1]).sum(),
    ];
    if let Some(answer) = supported(total) {
        return Plan::Answer(answer);
    }
    let mass = total[0] + total[1];
    if mass == 0 {
        return Plan::NoSupport;
    }
    if !authorized {
        return Plan::Denied;
    }
    if !rows[..MISSING].iter().any(|&r| supported(r).is_some()) {
        return Plan::NoUsefulReply;
    }
    let losses = rows.map(|[no, yes]| [WRONG * yes, WRONG * no, ABSTAIN * (no + yes)]);
    let value = price_read(&losses, mass, 0).expect("bounded calibration losses");
    // Missing never authorizes an action, even if failures in training were
    // correlated with the answer. Restore its abstention cost to the quote.
    let timeout = losses[MISSING];
    let informed = value.informed + timeout[2] - timeout.into_iter().min().unwrap();
    if u128::from(value.stop - informed) > u128::from(fee) * u128::from(mass) {
        Plan::Buy
    } else {
        Plan::Fee
    }
}

#[derive(Clone, Copy)]
struct Request {
    id: Id,
    at: Tick,
    deadline: Tick,
    key: Key,
    fee: u64,
    authorized: bool,
}

#[derive(Clone, Copy)]
struct Receipt {
    id: Id,
    sampled: Tick,
    arrival: Tick,
    value: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reading {
    Missing,
    Stale,
    Impossible,
    Value(u8),
    Conflict,
}

struct Pending {
    request: Request,
    plan: Plan,
    rows: Rows,
    reading: Reading,
    decision: Option<Option<bool>>,
}

#[derive(Clone, Copy)]
enum Message {
    Audit(Key, usize, bool),
    Issue(Request),
    Reply(Receipt),
    Close(Id),
    Settle { id: Id, at: Tick, truth: bool },
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Bill {
    requests: usize,
    reads: usize,
    fees: u128,
    loss: u128,
}

#[derive(Default)]
struct Desk {
    history: BTreeMap<Key, VecDeque<(usize, bool)>>,
    pending: BTreeMap<Id, Pending>,
    bill: Bill,
}

fn action(answer: Option<bool>) -> &'static str {
    match answer {
        Some(true) => "review",
        Some(false) => "no-review",
        None => "abstain",
    }
}

impl Desk {
    fn apply(&mut self, message: Message, out: &mut impl Write) -> io::Result<bool> {
        match message {
            Message::Audit(key, reply, truth) => {
                let h = self.history.entry(key).or_default();
                if h.len() == HISTORY {
                    h.pop_front();
                }
                h.push_back((reply, truth));
            }
            Message::Issue(request) => {
                let mut rows = [[0; 2]; 3];
                if let Some(history) = self.history.get(&request.key) {
                    for &(reply, truth) in history {
                        rows[reply][usize::from(truth)] += 1;
                    }
                }
                let (c, tap) = request.key;
                let plan = if c.count == 0 {
                    Plan::Answer(false)
                } else {
                    quote(rows, request.fee, request.authorized)
                };
                let buy = plan == Plan::Buy;
                if buy {
                    self.bill.reads += 1;
                    self.bill.fees += u128::from(request.fee);
                }
                writeln!(
                    out,
                    "issue {} at {} count={} oldest-band={} tap={} plan={plan:?} fee={}",
                    request.id,
                    request.at,
                    c.count,
                    c.oldest_band,
                    tap.name(),
                    if buy { request.fee } else { 0 }
                )?;
                self.pending.insert(
                    request.id,
                    Pending {
                        request,
                        plan,
                        rows,
                        reading: Reading::Missing,
                        decision: None,
                    },
                );
                return Ok(buy);
            }
            Message::Reply(receipt) => {
                let status = self.receive(receipt);
                writeln!(
                    out,
                    "reply {} sampled={} arrival={} outcome={} {status}",
                    receipt.id, receipt.sampled, receipt.arrival, receipt.value
                )?;
            }
            Message::Close(id) => {
                if let Some(p) = self.pending.get_mut(&id)
                    && p.decision.is_none()
                {
                    let answer = match (p.plan, p.reading) {
                        (Plan::Answer(value), _) => Some(value),
                        (Plan::Buy, Reading::Value(v)) => supported(p.rows[usize::from(v)]),
                        _ => None,
                    };
                    p.decision = Some(answer);
                    write!(
                        out,
                        "decide {id} at {} {} evidence=",
                        p.request.deadline,
                        action(answer)
                    )?;
                    if p.plan == Plan::Buy {
                        writeln!(out, "{:?}", p.reading)?;
                    } else {
                        writeln!(out, "not-bought")?;
                    }
                }
            }
            Message::Settle { id, at, truth } => {
                let Some(p) = self.pending.remove(&id) else {
                    writeln!(out, "settle {id} ignored (already sealed)")?;
                    return Ok(false);
                };
                let answer = p.decision.expect("deadline closed before settlement");
                let loss = answer.map_or(ABSTAIN, |v| if v == truth { 0 } else { WRONG });
                self.bill.requests += 1;
                self.bill.loss += u128::from(loss);
                writeln!(
                    out,
                    "settle {id} at {at} {} direct={} loss={loss}",
                    action(answer),
                    action(Some(truth))
                )?;
            }
        }
        Ok(false)
    }

    fn receive(&mut self, reply: Receipt) -> &'static str {
        let Some(p) = self.pending.get_mut(&reply.id) else {
            return "not-open";
        };
        if p.plan != Plan::Buy {
            return "not-bought";
        }
        if reply.arrival > p.request.deadline {
            return "late";
        }
        if p.decision.is_some() {
            return "sealed";
        }
        let (reading, status) = if reply.sampled != p.request.at {
            (Reading::Stale, "stale")
        } else if reply.value >= 2 || p.rows[usize::from(reply.value)] == [0, 0] {
            (Reading::Impossible, "unsupported")
        } else {
            match p.reading {
                Reading::Value(v) if v == reply.value => return "duplicate",
                Reading::Value(_) | Reading::Conflict => (Reading::Conflict, "conflict"),
                _ => (Reading::Value(reply.value), "accepted"),
            }
        };
        if !matches!(p.reading, Reading::Value(_) | Reading::Conflict)
            || reading == Reading::Conflict
        {
            p.reading = reading;
        }
        status
    }
}

#[derive(Default)]
struct Day {
    arrivals: Vec<Message>,
    deadlines: Vec<Id>,
}

// The host owns time, transport and the referee's sealed answers. Replaying the
// desk journal reconstructs pending and billed state, but never calls this host.
#[derive(Default)]
struct Replay {
    desk: Desk,
    journal: Vec<Message>,
    jobs: BTreeMap<Id, Job>,
    truth: BTreeMap<Id, (Tick, bool)>,
    calendar: BTreeMap<Tick, Day>,
    at: Tick,
}

impl Replay {
    fn send(&mut self, message: Message, out: &mut impl Write) -> io::Result<bool> {
        self.journal.push(message);
        self.desk.apply(message, out)
    }

    fn advance(&mut self, at: Tick, out: &mut impl Write) -> io::Result<()> {
        while self
            .calendar
            .first_key_value()
            .is_some_and(|(&t, _)| t < at)
        {
            let (_, day) = self.calendar.pop_first().unwrap();
            for message in day.arrivals {
                self.send(message, out)?;
            }
            for id in day.deadlines {
                self.send(Message::Close(id), out)?;
            }
        }
        if let Some(day) = self.calendar.get_mut(&at) {
            for message in std::mem::take(&mut day.arrivals) {
                self.send(message, out)?;
            }
        }
        self.at = at;
        Ok(())
    }

    fn settle(&mut self, id: Id, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
        let &(deadline, truth) = self.truth.get(&id).ok_or("unknown request ID")?;
        if self.at < deadline {
            return Err("settlement precedes deadline".into());
        }
        self.send(Message::Close(id), out)?;
        self.send(
            Message::Settle {
                id,
                at: self.at,
                truth,
            },
            out,
        )?;
        Ok(())
    }

    fn line(&mut self, line: &str, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
        let mut fields = line.split_whitespace();
        let Some(command) = fields.next() else {
            return Ok(());
        };
        if command.starts_with('#') {
            return Ok(());
        }
        let mut word = || fields.next().ok_or("missing field");
        let at = word()?.parse::<Tick>()?;
        if at < self.at {
            return Err("time went backwards".into());
        }
        self.advance(at, out)?;
        match command {
            "submit" | "cancel" => self.job_event(command, &mut word)?,
            "audit" => self.audit(Tap::parse(word()?)?, delay(word()?)?)?,
            "ask" => self.ask(&mut word, out)?,
            "reply" => self.reply(&mut word, out)?,
            "settle" => self.settle(word()?.parse()?, out)?,
            "restart" => self.restart(out)?,
            _ => return Err("unknown queue command".into()),
        }
        if fields.next().is_some() {
            return Err("extra field".into());
        }
        Ok(())
    }

    fn job_event<'a>(
        &mut self,
        command: &str,
        word: &mut impl FnMut() -> Result<&'a str, &'static str>,
    ) -> Result<(), Box<dyn Error>> {
        let id = word()?.parse()?;
        if command == "cancel" {
            self.jobs.remove(&id).ok_or("job not queued")?;
        } else {
            let urgent = match word()? {
                "urgent" => true,
                "normal" => false,
                _ => return Err("expected urgent or normal".into()),
            };
            if self
                .jobs
                .insert(
                    id,
                    Job {
                        submitted: self.at,
                        urgent,
                    },
                )
                .is_some()
            {
                return Err("job already queued".into());
            }
        }
        Ok(())
    }

    fn audit(&mut self, tap: Tap, delay: Option<Tick>) -> Result<(), Box<dyn Error>> {
        // The audit tape describes independent inspections, not desk purchases.
        let at = self.at;
        let reading = if delay.is_some_and(|d| d <= WAIT) {
            usize::from(sample(&self.jobs, at, tap))
        } else {
            MISSING
        };
        let key = (coarse(&self.jobs, at), tap);
        let truth = referee(&self.jobs, at);
        self.calendar
            .entry(deadline(at)?)
            .or_default()
            .arrivals
            .push(Message::Audit(key, reading, truth));
        Ok(())
    }

    fn ask<'a>(
        &mut self,
        word: &mut impl FnMut() -> Result<&'a str, &'static str>,
        out: &mut impl Write,
    ) -> Result<(), Box<dyn Error>> {
        let at = self.at;
        let id = word()?.parse()?;
        let tap = Tap::parse(word()?)?;
        let fee = word()?.parse()?;
        let authorized = match word()? {
            "allow" => true,
            "deny" => false,
            _ => return Err("expected allow or deny".into()),
        };
        let arrival = delay(word()?)?
            .map(|d| at.checked_add(d).ok_or("arrival overflow"))
            .transpose()?;
        let deadline = deadline(at)?;
        if self.truth.contains_key(&id) {
            return Err("request ID already used".into());
        }
        let key = (coarse(&self.jobs, at), tap);
        let buy = self.send(
            Message::Issue(Request {
                id,
                at,
                deadline,
                key,
                fee,
                authorized,
            }),
            out,
        )?;
        self.truth.insert(id, (deadline, referee(&self.jobs, at)));
        self.calendar
            .entry(deadline)
            .or_default()
            .deadlines
            .push(id);
        if buy && let Some(arrival) = arrival {
            let value = sample(&self.jobs, at, tap);
            let message = Message::Reply(Receipt {
                id,
                sampled: at,
                arrival,
                value,
            });
            self.calendar
                .entry(arrival)
                .or_default()
                .arrivals
                .push(message);
        }
        Ok(())
    }

    fn reply<'a>(
        &mut self,
        word: &mut impl FnMut() -> Result<&'a str, &'static str>,
        out: &mut impl Write,
    ) -> Result<(), Box<dyn Error>> {
        let receipt = Receipt {
            id: word()?.parse()?,
            sampled: word()?.parse()?,
            arrival: self.at,
            value: word()?.parse()?,
        };
        self.send(Message::Reply(receipt), out)?;
        Ok(())
    }

    fn restart(&mut self, out: &mut impl Write) -> io::Result<()> {
        let mut rebuilt = Desk::default();
        for &message in &self.journal {
            rebuilt.apply(message, &mut io::sink())?;
        }
        self.desk = rebuilt;
        writeln!(out, "restart at {}", self.at)
    }
}

fn deadline(at: Tick) -> Result<Tick, &'static str> {
    at.checked_add(WAIT).ok_or("deadline overflow")
}

fn delay(word: &str) -> Result<Option<Tick>, std::num::ParseIntError> {
    if word == "-" {
        Ok(None)
    } else {
        word.parse().map(Some)
    }
}

fn run(input: &str, out: &mut impl Write) -> Result<Bill, Box<dyn Error>> {
    let mut host = Replay::default();
    for (line, text) in input.lines().enumerate() {
        host.line(text, out)
            .map_err(|error| format!("queue line {}: {error}", line + 1))?;
    }
    let end = host.calendar.last_key_value().map_or(host.at, |(&t, _)| t);
    host.advance(end, out)?;
    while let Some((&id, _)) = host.desk.pending.first_key_value() {
        host.settle(id, out)?;
    }
    let bill = host.desk.bill;
    writeln!(
        out,
        "desk: {} settled, {} paid attempts, fees={}, loss={}, bill={}",
        bill.requests,
        bill.reads,
        bill.fees,
        bill.loss,
        bill.fees + bill.loss
    )?;
    writeln!(
        out,
        "direct (all job stamps available): {} scans, no paid reads, loss=0",
        bill.requests
    )?;
    Ok(bill)
}

const DEMO: &str = "\
submit 0 101 urgent
audit 4 age 0
cancel 7 101
submit 7 102 urgent
audit 9 age 0
cancel 12 102
submit 12 103 urgent
ask 14 1 age 1 allow 1
cancel 15 103
submit 15 104 urgent
ask 19 2 age 1 allow 2
restart 19
reply 21 2 19 1
settle 21 2
settle 21 2
settle 22 1
ask 22 3 age 4 allow 0
ask 22 4 age 1 deny 0
cancel 23 104
submit 23 105 urgent
ask 24 5 age 1 allow -
reply 24 5 23 1
ask 24 6 age 1 allow 3
ask 24 7 age 1 allow -
ask 24 8 age 1 allow -
reply 25 8 24 2
ask 25 9 age 1 allow -
reply 26 9 25 0
reply 27 9 25 1
";

pub(super) fn cli(path: Option<&str>) -> Result<(), Box<dyn Error>> {
    let text = match path {
        Some("-") => std::io::read_to_string(io::stdin())?,
        Some(file) => std::fs::read_to_string(file)?,
        None => return run(DEMO, &mut io::stdout().lock()).map(|_| ()),
    };
    run(&text, &mut io::stdout().lock()).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(input: &str) -> (Bill, String) {
        let mut bytes = Vec::new();
        let bill = run(input, &mut bytes).unwrap();
        (bill, String::from_utf8(bytes).unwrap())
    }

    #[test]
    fn queue_replay_seals_actions_and_bills_attempts_through_restart() {
        let (bill, output) = replay(DEMO);
        assert_eq!(
            bill,
            Bill {
                requests: 9,
                reads: 7,
                fees: 7,
                loss: 28
            }
        );
        let (uninterrupted, trace) = replay(&DEMO.replace("restart 19\n", ""));
        assert_eq!(bill, uninterrupted);
        assert_eq!(output.replace("restart at 19\n", ""), trace);
        let (never_buy, _) = replay(&DEMO.replace(" allow ", " deny "));
        assert_eq!(
            never_buy,
            Bill {
                requests: 9,
                reads: 0,
                fees: 0,
                loss: 36
            }
        );
        for line in [
            "issue 1 at 14 count=1 oldest-band=0 tap=age plan=Buy fee=1",
            "issue 2 at 19 count=1 oldest-band=0 tap=age plan=Buy fee=1",
            "decide 1 at 16 no-review evidence=Value(0)",
            "decide 2 at 21 review evidence=Value(1)",
            "settle 2 at 21 review direct=review loss=0",
            "settle 2 ignored (already sealed)",
            "settle 1 at 22 no-review direct=no-review loss=0",
            "issue 3 at 22 count=1 oldest-band=0 tap=age plan=Fee fee=0",
            "issue 4 at 22 count=1 oldest-band=0 tap=age plan=Denied fee=0",
            "decide 5 at 26 abstain evidence=Stale",
            "reply 6 sampled=24 arrival=27 outcome=0 late",
            "decide 7 at 26 abstain evidence=Missing",
            "decide 8 at 26 abstain evidence=Impossible",
            "decide 9 at 27 abstain evidence=Conflict",
            "desk: 9 settled, 7 paid attempts, fees=7, loss=28, bill=35",
        ] {
            assert!(
                output.lines().any(|actual| actual == line),
                "{line}\n{output}"
            );
        }
        for id in [3, 4] {
            assert!(
                !output
                    .lines()
                    .any(|line| line.starts_with(&format!("reply {id} ")))
            );
        }
    }

    #[test]
    fn queue_quote_matches_literal_contingent_actions_including_timeout() {
        let actions = [None, Some(false), Some(true)];
        // Exhaust all count tables with 0, 1 or 2 of each reply/truth pair.
        for mut table in 0..729 {
            let rows: Rows = std::array::from_fn(|_| {
                std::array::from_fn(|_| {
                    let count = table % 3;
                    table /= 3;
                    count
                })
            });
            let mass: u64 = rows.iter().flatten().sum();
            let losses = |a: Option<bool>, r: [u64; 2]| {
                (0..2)
                    .map(|i| {
                        r[i] * match a {
                            None => ABSTAIN,
                            Some(v) if v == (i == 1) => 0,
                            Some(_) => WRONG,
                        }
                    })
                    .sum::<u64>()
            };
            let stop = actions
                .into_iter()
                .map(|a| rows.into_iter().map(|r| losses(a, r)).sum::<u64>())
                .min()
                .unwrap();
            let buy = actions
                .into_iter()
                .flat_map(|a| {
                    actions.map(|b| losses(a, rows[0]) + losses(b, rows[1]) + losses(None, rows[2]))
                })
                .min()
                .unwrap();
            for fee in 0..=4 {
                assert_eq!(
                    quote(rows, fee, true) == Plan::Buy,
                    buy + fee * mass < stop,
                    "{rows:?} at fee {fee}"
                );
            }
        }
    }

    #[test]
    fn queue_current_truth_is_not_training_and_priority_is_not_age() {
        let input = "\
submit 0 90 normal
submit 2 91 urgent
audit 4 priority 0
ask 4 1 priority 0 allow 0
ask 6 2 priority 0 allow 0
cancel 7 91
cancel 7 90
ask 7 3 priority 0 deny -
";
        let (bill, output) = replay(input);
        // Both taps may be positive without either individual job being
        // urgent AND old. At tick 6 the same priority read now hides an error.
        assert_eq!(
            bill,
            Bill {
                requests: 3,
                reads: 0,
                fees: 0,
                loss: ABSTAIN as u128 + WRONG as u128
            }
        );
        assert!(
            output.contains("issue 1 at 4 count=2 oldest-band=0 tap=priority plan=NoSupport fee=0")
        );
        assert!(output.contains("settle 2 at 9 no-review direct=review loss=65"));
        assert!(output.contains("settle 3 at 9 no-review direct=no-review loss=0"));
    }
}
