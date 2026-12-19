//! The deadline sensor and the sender can compete for the same slot.
use morph::credit::{Credit, Share};
use std::collections::VecDeque;

#[path = "dispatch_paired.rs"]
mod paired;

pub(super) fn guarded() -> Result<(), &'static str> {
    paired::guarded()
}

pub(super) fn rejoin() {
    paired::rejoin_demo();
}
#[path = "dispatch_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "dispatch_tests.rs"]
mod tests;

const ACK: usize = 2;
const ROUND: usize = 6;
const MISS: usize = 12;
const FEE: usize = 2;
const A: usize = 0;
const B: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Job {
    id: usize,
    lane: usize,
    express: bool,
    submitted: usize,
    due: usize,
    payload: [u8; 2],
}

// A public express job, then two ordinary jobs with private deadlines.
fn burst(t: usize, b_first: bool) -> [Job; 3] {
    let deadlines = if b_first { [2, 5, 3] } else { [2, 3, 5] };
    std::array::from_fn(|i| {
        let id = 3 * (t / ROUND) + i;
        Job {
            id,
            lane: usize::from(i == 2),
            express: i == 0,
            submitted: t,
            due: t + deadlines[i],
            payload: [0x00ff_u16, 0x7e7d, 0xff00][i].to_le_bytes(),
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Fifo,
    Earliest,
    Half,
    Side,
    Shared,
}

enum SendSlot {
    Grant(Option<bool>),
    SpentOnRead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reply {
    sampled: usize,
    pair: [usize; 2],
    b_first: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Events {
    quote: Option<usize>,
    requested: bool,
    answer: Option<Reply>,
    applied: bool,
    sent: Option<Job>,
    accepted: Option<Job>,
    cancelled: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Desk {
    rule: Rule,
    credit: Credit,
    lanes: [VecDeque<Job>; 2],
    receiver: [Option<(usize, Job)>; ACK],
    pending: Option<Reply>,
    missed: bool,
}

impl Desk {
    fn new(rule: Rule) -> Self {
        Self {
            rule,
            credit: Credit::EVEN,
            lanes: Default::default(),
            receiver: [None; ACK],
            pending: None,
            missed: false,
        }
    }

    // Only a matching receiver slot can settle a send. A retry finds no job.
    fn accept(&mut self, now: usize, id: usize) -> Option<Job> {
        let slot = &mut self.receiver[now % ACK];
        let (_, job) = slot.filter(|(due, job)| *due == now && job.id == id)?;
        *slot = None;
        self.missed |= now > job.due;
        Some(job)
    }

    fn cancel(&mut self, id: usize) -> Option<usize> {
        for lane in &mut self.lanes {
            if let Some(i) = lane.iter().position(|job| job.id == id) {
                lane.remove(i);
                return Some(id);
            }
        }
        None
    }

    fn current(&self, now: usize, reply: Reply) -> bool {
        reply.sampled + 1 == now
            && self.lanes.iter().zip(reply.pair).all(|(lane, id)| {
                lane.iter()
                    .any(|job| job.id == id && job.submitted == reply.sampled)
            })
    }

    fn grant(&mut self, urgent_b: Option<bool>) -> Option<Job> {
        let first = |lane| {
            if lane == A {
                Share::ALL
            } else {
                Share::NOTHING
            }
        };
        let share = match (self.lanes[A].front(), self.lanes[B].front()) {
            (None, None) => return None,
            (Some(_), None) => first(A),
            (None, Some(_)) => first(B),
            (Some(a), Some(b)) => match self.rule {
                Rule::Fifo => first(usize::from((b.submitted, b.id) < (a.submitted, a.id))),
                Rule::Earliest => first(usize::from(b.due < a.due)),
                _ if let Some(b_first) = urgent_b => first(usize::from(b_first)),
                _ if a.express => first(A),
                _ => Share::of(1, 1).unwrap(),
            },
        };
        let (a, next) = self.credit.grant(1, share);
        self.credit = next;
        self.lanes[usize::from(a == 0)].pop_front()
    }

    fn receive(&mut self, now: usize) -> Option<Job> {
        let (_, job) = self.receiver[now % ACK]?;
        self.accept(now, job.id)
    }

    fn turn<T>(
        &mut self,
        now: usize,
        arrivals: &[Job],
        choose: impl FnOnce(&mut Self, Option<Job>) -> (SendSlot, T),
    ) -> (Option<Job>, Option<Job>, T) {
        let delivered = self.receive(now);
        for &job in arrivals {
            self.lanes[job.lane].push_back(job);
        }
        let (slot, observation) = choose(self, delivered);
        let sent = match slot {
            SendSlot::Grant(priority) => {
                let job = self.grant(priority);
                self.receiver[now % ACK] = job.map(|job| (now + ACK, job));
                job
            }
            SendSlot::SpentOnRead => None,
        };
        (delivered, sent, observation)
    }

    fn step(&mut self, now: usize, arrivals: &[Job], cancel: Option<usize>) -> Events {
        let (accepted, sent, mut events) = self.turn(now, arrivals, |desk, _| {
            let cancelled = cancel.and_then(|id| desk.cancel(id));
            let answer = desk.pending.take();
            let usable = answer.filter(|&reply| desk.current(now, reply));
            let mut events = Events {
                answer,
                cancelled,
                applied: usable.is_some(),
                ..Events::default()
            };

            let mut slot = SendSlot::Grant(usable.map(|reply| reply.b_first));
            if let [_, a, b] = arrivals {
                let quote = usize::from(std::mem::take(&mut desk.missed)) * MISS;
                events.quote = Some(quote);
                if matches!(desk.rule, Rule::Side | Rule::Shared) && quote > FEE {
                    events.requested = true;
                    desk.pending = Some(Reply {
                        sampled: now,
                        pair: [a.id, b.id],
                        b_first: b.due < a.due,
                    });
                    if desk.rule == Rule::Shared {
                        slot = SendSlot::SpentOnRead;
                    }
                }
            }
            (slot, events)
        });
        events.accepted = accepted;
        events.sent = sent;
        events
    }
}

pub(super) fn demo() {
    replay::demo();
}
