use super::*;

pub(super) const OPENING: usize = 2;
pub(super) const BURSTS: [usize; 3] = [OPENING, 4, 4];
const PHASES: [&str; 3] = ["opening", "change", "return"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Score {
    pub hits: usize,
    pub wait: usize,
    pub reads: usize,
    pub messages: usize,
    pub sends: usize,
}

impl Score {
    pub fn bill(self) -> usize {
        (self.sends - self.hits) * MISS + self.wait + FEE * self.reads
    }
}

// The referee keeps literal input and wire records, not the desk's queues.
#[derive(Default)]
struct Ledger {
    waiting: Vec<Job>,
    flights: Vec<(usize, Job)>,
    read: Option<usize>,
    score: Score,
}

impl Ledger {
    fn check(&mut self, now: usize, arrivals: &[Job], event: Events, rule: Rule) {
        self.waiting.extend_from_slice(arrivals);
        if let Some(id) = event.cancelled {
            let i = self.waiting.iter().position(|j| j.id == id).unwrap();
            self.waiting.remove(i);
        }
        let accepted = self.flights.iter().position(|(sent, _)| sent + ACK == now);
        assert_eq!(event.accepted, accepted.map(|i| self.flights.remove(i).1));
        if let Some(job) = event.accepted {
            self.score.hits += usize::from(now <= job.due);
            self.score.messages += 1;
        }
        assert_eq!(event.answer.map(|r| r.sampled), self.read.take());
        self.score.messages += usize::from(event.answer.is_some());
        if event.requested {
            self.read = Some(now);
            self.score.reads += 1;
            self.score.messages += 1;
        }
        let displaced = rule == Rule::Shared && event.requested;
        assert_eq!(event.sent.is_some(), !displaced && !self.waiting.is_empty());
        if let Some(packet) = event.sent {
            let first = self
                .waiting
                .iter()
                .position(|j| j.lane == packet.lane)
                .unwrap();
            assert_eq!(self.waiting.remove(first), packet);
            self.flights.push((now, packet));
            assert!(self.flights.len() <= ACK);
            self.score.sends += 1;
            self.score.wait += now - packet.submitted;
            self.score.messages += 1;
        }
    }

    fn drained(&self) {
        assert!(self.flights.is_empty() && self.waiting.is_empty() && self.read.is_none());
    }
}

pub(super) fn play(rule: Rule, trace: bool) -> [Score; 3] {
    let mut desk = Desk::new(rule);
    let mut ledger = Ledger::default();
    let mut start = 0;
    std::array::from_fn(|phase| {
        for round in start..start + BURSTS[phase] {
            let t = ROUND * round;
            let jobs = burst(t, phase == 1);
            for now in t..t + ROUND {
                let arrivals: &[Job] = if now == t { &jobs } else { &[] };
                let event = desk.step(now, arrivals, None);
                ledger.check(now, arrivals, event, rule);
                if trace && phase == 1 && round < start + 2 {
                    if let Some(quote) = event.quote {
                        println!(
                            "t={now} input={:?} quote={quote} request={}",
                            jobs.map(|j| j.id),
                            event.requested
                        );
                    }
                    if let Some(answer) = event.answer {
                        println!("t={now} answer={answer:?} valid={}", event.applied);
                    }
                    if let Some(job) = event.sent {
                        println!(
                            "t={now} send={} lane={} bytes={:?} queued={:?} credit={}",
                            job.id,
                            job.lane,
                            job.payload,
                            desk.lanes.each_ref().map(VecDeque::len),
                            desk.credit.bits()
                        );
                    }
                    if let Some(job) = event.accepted {
                        println!("t={now} accepted={} due={}", job.id, job.due);
                    }
                }
            }
            ledger.drained();
        }
        start += BURSTS[phase];
        std::mem::take(&mut ledger.score)
    })
}

pub(super) fn demo() {
    println!("One service slot; ack after {ACK}; miss {MISS}, queued tick 1, read {FEE}");
    for rule in [
        Rule::Fifo,
        Rule::Earliest,
        Rule::Half,
        Rule::Side,
        Rule::Shared,
    ] {
        let scores = play(rule, rule == Rule::Side);
        for (phase, score) in PHASES.into_iter().zip(scores) {
            println!("{rule:?} {phase} {score:?} bill={}", score.bill());
        }
        println!(
            "{rule:?} total={}",
            scores.into_iter().map(Score::bill).sum::<usize>()
        );
    }
}
