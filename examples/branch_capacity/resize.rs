//! Named jobs run only in installed crew slots. Commands and completions have epochs.
use morph::experimental::grants::{Group, Owner, repair};
use std::{io, path::Path};

#[cfg(test)]
#[path = "resize_tests.rs"]
mod tests;
#[path = "resize_trace.rs"]
mod trace;
#[path = "resize_undo.rs"]
mod undo;

const OPENING: [u64; 2] = [0, 2];
const CEILING: u64 = 2;
const FIRST_EPOCH: u64 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Crew {
    A,
    B,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Event {
    Job(u64, Crew, u32),
    Resize(u64, u64),
    Done(u64, u64),
    Restart(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Work {
    Waiting,
    Busy,
    Done,
}

#[derive(Debug, Eq, PartialEq)]
struct Job {
    id: u64,
    crew: Crew,
    units: u32,
    release: usize,
    work: Work,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Policy {
    Install,
    Drain,
}

#[derive(Debug, Eq, PartialEq)]
enum Note {
    Granted(u64, Crew),
    Deferred(u64),
    ResizeDeferred { total: u64, release: u64 },
    Installed([u64; 2]),
    Completed(u64, Crew, u32),
    Rejected(Event, &'static str),
    Restarted(u64),
}

#[derive(Default, Debug, Eq, PartialEq)]
struct Totals {
    moved: u64,
    added: u64,
    retired: u64,
    starts: usize,
    completed: usize,
    units: u64,
    job_wait: usize,
    resize_wait: usize,
}

struct Checkpoint {
    epoch: u64,
    installed: [u64; 2],
    target: Option<u64>,
    jobs: Vec<Job>,
    totals: Totals,
}

struct Desk {
    saved: Checkpoint,
    busy: [u64; 2],
    policy: Policy,
}

fn owners(installed: [u64; 2], busy: [u64; 2]) -> [Owner; 2] {
    std::array::from_fn(|i| Owner {
        assigned: installed[i],
        locked: busy[i],
        min: 0,
        max: CEILING,
    })
}

fn frozen(total: u64) -> Option<[u64; 2]> {
    let [a, b] = owners(OPENING, [0; 2]).map(|o| Group::of(&[o]).unwrap());
    let (left, right) = a.join(b).ok()?.path().split(a, b)?;
    Some([left.target(total)?, right.target(total)?])
}

impl Desk {
    fn new(policy: Policy) -> Self {
        Self::resume(
            Checkpoint {
                epoch: FIRST_EPOCH,
                installed: OPENING,
                target: None,
                jobs: Vec::new(),
                totals: Totals::default(),
            },
            policy,
        )
    }

    fn resume(saved: Checkpoint, policy: Policy) -> Self {
        let mut busy = [0; 2];
        for job in &saved.jobs {
            if job.work == Work::Busy {
                busy[job.crew as usize] += 1;
            }
        }
        Self {
            saved,
            busy,
            policy,
        }
    }

    fn next(&self) -> [bool; 2] {
        std::array::from_fn(|i| {
            self.saved.target.is_none() && self.busy[i] < self.saved.installed[i]
        })
    }

    fn install(&mut self, note: &mut impl FnMut(Note)) {
        let Some(total) = self.saved.target else {
            return;
        };
        let old = self.saved.installed.iter().sum::<u64>();
        let locked = self.busy.iter().sum::<u64>();
        let release = if self.policy == Policy::Drain && total < old {
            locked
        } else {
            locked.saturating_sub(total)
        };
        if release != 0 {
            note(Note::ResizeDeferred { total, release });
            return;
        }
        let old = self.saved.installed;
        let mut next = old;
        let moved = repair(&owners(old, self.busy), total, 0, Some(&mut next))
            .expect("checked capacity and live commitments");
        self.set_installed(next, moved, note);
        self.saved.target = None;
    }

    fn set_installed(&mut self, next: [u64; 2], moved: u64, note: &mut impl FnMut(Note)) {
        let old = self.saved.installed;
        self.saved.totals.moved += moved;
        for (a, b) in old.into_iter().zip(next) {
            self.saved.totals.added += b.saturating_sub(a);
            self.saved.totals.retired += a.saturating_sub(b);
        }
        self.saved.installed = next;
        note(Note::Installed(next));
    }

    fn admit(&mut self, now: usize, note: &mut impl FnMut(Note)) {
        self.admit_if(now, |_| true, note);
    }

    fn admit_if(
        &mut self,
        now: usize,
        mut allow: impl FnMut(&Job) -> bool,
        note: &mut impl FnMut(Note),
    ) {
        let next = self.next();
        let mut room = std::array::from_fn::<_, 2, _>(|i| {
            if next[i] {
                self.saved.installed[i] - self.busy[i]
            } else {
                0
            }
        });
        if room == [0; 2] {
            return;
        }
        for job in &mut self.saved.jobs {
            let i = job.crew as usize;
            if job.work != Work::Waiting || room[i] == 0 {
                continue;
            }
            if !allow(job) {
                room[i] = 0; // No bypass within this crew.
                continue;
            }
            job.work = Work::Busy;
            room[i] -= 1;
            self.busy[i] += 1;
            self.saved.totals.starts += 1;
            self.saved.totals.job_wait += now - job.release;
            note(Note::Granted(job.id, job.crew));
            if room == [0; 2] {
                break;
            }
        }
    }

    fn complete(&mut self, epoch: u64, id: u64) -> Option<Note> {
        if epoch != self.saved.epoch {
            return None;
        }
        let index = self.saved.jobs.binary_search_by_key(&id, |j| j.id).ok()?;
        let job = &mut self.saved.jobs[index];
        if job.work != Work::Busy {
            return None;
        }
        job.work = Work::Done;
        self.busy[job.crew as usize] -= 1;
        self.saved.totals.completed += 1;
        self.saved.totals.units += u64::from(job.units);
        Some(Note::Completed(job.id, job.crew, job.units))
    }

    fn step(mut self, now: usize, event: Event, mut note: impl FnMut(Note)) -> Self {
        self.saved.totals.resize_wait += usize::from(self.saved.target.is_some());
        match event {
            Event::Restart(epoch) if epoch > self.saved.epoch => {
                self.saved.epoch = epoch;
                note(Note::Restarted(epoch));
                return Self::resume(self.saved, self.policy);
            }
            Event::Restart(_) => note(Note::Rejected(event, "epoch must advance")),
            Event::Job(id, crew, units) => self.release(now, id, crew, units, &mut note),
            Event::Resize(epoch, total) if epoch == self.saved.epoch && total <= 2 * CEILING => {
                self.saved.target = Some(total);
                self.install(&mut note);
                self.admit(now, &mut note);
            }
            Event::Resize(_, _) => note(Note::Rejected(
                event,
                "stale epoch or supply outside crew bounds",
            )),
            Event::Done(epoch, id) => match self.complete(epoch, id) {
                Some(done) => {
                    note(done);
                    self.install(&mut note);
                    self.admit(now, &mut note);
                }
                None => note(Note::Rejected(event, "stale epoch or job not busy")),
            },
        }
        self
    }

    fn release(
        &mut self,
        now: usize,
        id: u64,
        crew: Crew,
        units: u32,
        note: &mut impl FnMut(Note),
    ) {
        if self.queue(now, id, crew, units, note) {
            self.admit(now, note);
            if self.saved.jobs.last().unwrap().work == Work::Waiting {
                note(Note::Deferred(id));
            }
        }
    }

    fn queue(
        &mut self,
        now: usize,
        id: u64,
        crew: Crew,
        units: u32,
        note: &mut impl FnMut(Note),
    ) -> bool {
        if units == 0 || self.saved.jobs.last().is_some_and(|last| last.id >= id) {
            note(Note::Rejected(
                Event::Job(id, crew, units),
                "nonpositive work or unordered job ID",
            ));
            return false;
        }
        self.saved.jobs.push(Job {
            id,
            crew,
            units,
            release: now,
            work: Work::Waiting,
        });
        true
    }
}

pub(super) fn run(mut args: impl Iterator<Item = String>) -> io::Result<()> {
    let first = args.next();
    let second = args.next();
    match (first.as_deref(), second.as_deref()) {
        (Some("--undo"), Some("--loan")) => {
            let path = args.next();
            if args.next().is_some() {
                return Err(io::Error::other("expected --resize --undo --loan [FILE|-]"));
            }
            undo::loan::run(path.as_deref())
        }
        (Some("--undo"), None) => {
            undo::run();
            Ok(())
        }
        (path, None) => trace::run(path.map(Path::new)),
        _ => Err(io::Error::other("expected at most one resize trace file")),
    }
}
