use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Slot {
    Off,
    Idle,
    Job(u64, u32),
}

struct Rack {
    slots: [[Slot; 2]; 2],
    epoch: u64,
    requested: Option<u64>,
    waiting: Vec<(u64, Crew, u32)>,
    finished: Vec<u64>,
}

impl Rack {
    fn resize(&mut self, drain: bool) {
        let Some(target) = self.requested else { return };
        let slots = self.slots.iter().flatten();
        let active = slots.clone().filter(|&&s| s != Slot::Off).count() as u64;
        let running = slots.filter(|s| matches!(s, Slot::Job(_, _))).count() as u64;
        if target < running || (drain && target < active && running != 0) {
            return;
        }
        let (before, after) = if target < active {
            (Slot::Idle, Slot::Off)
        } else {
            (Slot::Off, Slot::Idle)
        };
        for slot in self
            .slots
            .iter_mut()
            .flatten()
            .filter(|s| **s == before)
            .take(active.abs_diff(target) as usize)
        {
            *slot = after;
        }
        self.requested = None;
    }

    fn apply(&mut self, event: Event, drain: bool) -> Vec<Note> {
        let mut moves = Vec::new();
        match event {
            Event::Job(id, crew, units) => self.waiting.push((id, crew, units)),
            Event::Resize(epoch, n) if epoch == self.epoch => {
                self.requested = Some(n);
                self.resize(drain);
            }
            Event::Restart(epoch) => self.epoch = epoch,
            Event::Done(epoch, id) if epoch == self.epoch => {
                for (i, crew) in [Crew::A, Crew::B].into_iter().enumerate() {
                    for slot in &mut self.slots[i] {
                        if let Slot::Job(who, units) = *slot
                            && who == id
                        {
                            *slot = Slot::Idle;
                            self.finished.push(id);
                            moves.push(Note::Completed(id, crew, units));
                        }
                    }
                }
                if !moves.is_empty() {
                    self.resize(drain);
                }
            }
            _ => {}
        }
        if self.requested.is_none() {
            self.waiting.retain(|&(id, crew, units)| {
                let Some(slot) = self.slots[crew as usize]
                    .iter_mut()
                    .find(|s| **s == Slot::Idle)
                else {
                    return true;
                };
                *slot = Slot::Job(id, units);
                moves.push(Note::Granted(id, crew));
                false
            });
        }
        moves
    }
}

#[test]
fn live_resize_matches_direct_per_slot_identity_on_both_paths() {
    let events = trace::read(trace::DEMO.as_bytes()).unwrap();
    for policy in [Policy::Install, Policy::Drain] {
        let mut desk = Desk::new(policy);
        let mut rack = Rack {
            slots: [[Slot::Off; 2], [Slot::Idle; 2]],
            epoch: 1,
            requested: None,
            waiting: Vec::new(),
            finished: Vec::new(),
        };
        for (now, event) in events.iter().copied().enumerate() {
            let mut notes = Vec::new();
            desk = desk.step(now, event, |note| notes.push(note));
            let direct = rack.apply(event, policy == Policy::Drain);
            let moves: Vec<_> = notes
                .iter()
                .filter(|note| matches!(note, Note::Granted(..) | Note::Completed(..)))
                .collect();
            assert!(moves.into_iter().eq(&direct), "{now}: {event:?}");
            assert_eq!(desk.saved.target, rack.requested);
            assert_eq!(
                desk.next(),
                rack.slots
                    .map(|s| rack.requested.is_none() && s.contains(&Slot::Idle))
            );
            assert_eq!(
                desk.saved.installed,
                rack.slots
                    .map(|s| s.iter().filter(|&&slot| slot != Slot::Off).count() as u64)
            );
            if now == 3 {
                let release = if policy == Policy::Drain { 2 } else { 1 };
                assert_eq!(notes, [Note::ResizeDeferred { total: 1, release }]);
                assert_eq!(desk.saved.installed, OPENING);
            } else if now == 4 {
                assert_eq!(notes, [Note::Restarted(2)]);
                assert_eq!(desk.busy, [0, 2]);
            } else if matches!(now, 5 | 6 | 9) {
                assert!(matches!(notes.as_slice(), [Note::Rejected(..)]));
            } else if now == 8 && policy == Policy::Install {
                assert_eq!(
                    notes,
                    [Note::Completed(1, Crew::B, 5), Note::Installed([0, 1])]
                );
                assert_eq!(desk.saved.installed, desk.busy); // Equality with a remaining live job.
            }
        }
        assert_eq!(rack.finished, [1, 2, 4, 3]);
        assert_eq!(rack.waiting, [(6, Crew::B, 6)]);
        assert_eq!(desk.saved.installed, [1, 1]);
        assert_eq!(frozen(2), Some([0, 2]));
        assert_eq!(
            desk.saved.totals,
            Totals {
                moved: 0,
                added: 1,
                retired: 1,
                starts: 5,
                completed: 4,
                units: 17,
                job_wait: 12,
                resize_wait: if policy == Policy::Drain { 7 } else { 5 },
            }
        );
    }
}

#[test]
fn live_resize_does_not_unlock_on_refused_or_premature_receipts() {
    let trace = [
        Event::Job(1, Crew::A, 3),
        Event::Done(1, 1),
        Event::Resize(1, 5),
        Event::Resize(1, 3),
    ];
    let mut desk = Desk::new(Policy::Install);
    let mut notes = Vec::new();
    for (now, event) in trace.into_iter().enumerate() {
        desk = desk.step(now, event, |note| notes.push(note));
    }
    assert_eq!(
        notes,
        [
            Note::Deferred(1),
            Note::Rejected(trace[1], "stale epoch or job not busy"),
            Note::Rejected(trace[2], "stale epoch or supply outside crew bounds"),
            Note::Installed([1, 2]),
            Note::Granted(1, Crew::A),
        ]
    );
    assert_eq!(desk.busy, [1, 0]);
    assert_eq!(desk.saved.totals.completed, 0);
}

#[test]
fn resize_trace_accepts_comments_and_refuses_malformed_rows_before_replay() {
    let events =
        trace::read(&b"# release\n\njob 7 A 9 # first\nrestart 2\ndone 2 7\nresize 2 0\n"[..])
            .unwrap();
    assert_eq!(
        events,
        [
            Event::Job(7, Crew::A, 9),
            Event::Restart(2),
            Event::Done(2, 7),
            Event::Resize(2, 0)
        ]
    );
    for malformed in [
        "job 1 C 2",
        "done 1",
        "restart 2 3",
        "resize -1 0",
        "resize 1 0 extra",
    ] {
        assert!(trace::read(malformed.as_bytes()).is_err(), "{malformed}");
    }
}
