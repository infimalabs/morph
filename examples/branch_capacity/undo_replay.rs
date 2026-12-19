use super::*;

const REQUEST: usize = 3;
const END: usize = 13;
const RESTART: usize = 4;
const STALE: usize = 5;
const DUPLICATE: usize = 7;
const RESTART_EPOCH: u64 = FIRST_EPOCH + 1;
const FIRST_A: u64 = 2;
const RELEASES: [(usize, u64, Crew, u32); 5] = [
    (0, 1, Crew::B, 8),
    (2, FIRST_A, Crew::A, 4),
    (REQUEST, 3, Crew::B, 2),
    (6, 4, Crew::A, 3),
    (DUPLICATE, 5, Crew::B, 3),
];

type Due = [Option<(usize, u64)>; (2 * CEILING) as usize];

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Entry {
    Host(Note),
    Undo([u64; 2], [u64; 2], Decision),
}

#[derive(Debug)]
pub(super) struct Bill {
    pub(super) peak: u64,
    pub(super) trough: u64,
    pub(super) temporary_ticks: usize,
    pub(super) restored: Option<usize>,
    pub(super) undo_cost: [u64; 3],
}

impl Bill {
    fn sample(&mut self, tick: usize, supply: u64, base: u64) {
        self.peak = self.peak.max(supply);
        self.trough = self.trough.min(supply);
        self.temporary_ticks += usize::from(supply != base && tick < END);
    }
}

pub(super) fn receipt(desk: &mut Desk, epoch: u64, id: u64) -> Note {
    desk.complete(epoch, id).unwrap_or(Note::Rejected(
        Event::Done(epoch, id),
        "stale epoch or job not busy",
    ))
}

fn due_now(desk: &mut Desk, due: &mut Due, tick: usize, emit: &mut impl FnMut(Note)) {
    for slot in due {
        if let Some((time, id)) = *slot
            && time == tick
        {
            // After handoff, the running crew reports to the current epoch.
            emit(receipt(desk, desk.saved.epoch, id));
            *slot = None;
        }
    }
}

fn admit(desk: &mut Desk, due: &mut Due, tick: usize, emit: &mut impl FnMut(Note)) {
    desk.admit(tick, &mut |note| {
        if let Note::Granted(id, _) = note {
            let (_, _, _, units) = RELEASES.iter().find(|release| release.1 == id).unwrap();
            *due.iter_mut().find(|slot| slot.is_none()).unwrap() =
                Some((tick + *units as usize, id));
        }
        emit(note);
    });
}

pub(super) fn paid(totals: &Totals) -> [u64; 3] {
    // A transfer changes one installed seat at each crew without changing supply.
    [
        totals.added - totals.moved,
        totals.retired - totals.moved,
        totals.moved,
    ]
}

pub(super) fn replay(arm: Arm, mut observe: impl FnMut(usize, Entry)) -> (Desk, Bill) {
    let mut desk = Desk::new(Policy::Install);
    let saved = desk.saved.installed;
    let base = saved.iter().sum();
    let mut due: Due = [None; (2 * CEILING) as usize];
    let mut bill = Bill {
        peak: base,
        trough: base,
        temporary_ticks: 0,
        restored: None,
        undo_cost: [0; 3],
    };
    observe(0, Entry::Undo(saved, desk.busy, arm.choose(&desk, saved)));

    let mut opening_cost = [0; 3];
    for tick in 0..=END {
        // Actual acknowledgments precede the next undo decision.
        desk = before_attempt(desk, &mut due, tick, |note| {
            observe(tick, Entry::Host(note))
        });
        if tick == REQUEST {
            opening_cost = paid(&desk.saved.totals);
        }
        if tick >= REQUEST && bill.restored.is_none() {
            let decision = arm.choose(&desk, saved);
            observe(tick, Entry::Undo(desk.saved.installed, desk.busy, decision));
            apply(&mut desk, decision, saved, |note| {
                observe(tick, Entry::Host(note))
            });
            if desk.saved.installed == saved {
                bill.restored = Some(tick);
            }
            bill.sample(tick, desk.saved.installed.iter().sum(), base);
        }
        let drain = arm == Arm::Drain && tick >= REQUEST && bill.restored.is_none();
        supply_jobs(&mut desk, &mut due, tick, drain, |note| {
            observe(tick, Entry::Host(note))
        });
    }
    let paid = paid(&desk.saved.totals);
    bill.undo_cost = std::array::from_fn(|i| paid[i] - opening_cost[i]);
    (desk, bill)
}

fn before_attempt(mut desk: Desk, due: &mut Due, tick: usize, mut emit: impl FnMut(Note)) -> Desk {
    due_now(&mut desk, due, tick, &mut emit);
    match tick {
        1 | 2 => {
            desk.saved.target = Some(tick as u64);
            desk.install(&mut emit);
            desk
        }
        RESTART => desk.step(tick, Event::Restart(RESTART_EPOCH), emit),
        STALE | DUPLICATE => {
            let epoch = if tick == STALE {
                FIRST_EPOCH
            } else {
                RESTART_EPOCH
            };
            emit(receipt(&mut desk, epoch, FIRST_A));
            desk
        }
        _ => desk,
    }
}

pub(super) fn apply(
    desk: &mut Desk,
    decision: Decision,
    saved: [u64; 2],
    mut emit: impl FnMut(Note),
) {
    match decision {
        Decision::Supply(total) => {
            desk.saved.target = Some(total);
            desk.install(&mut emit);
        }
        Decision::Transfer => install_transfer(desk, saved, &mut emit),
        _ => {}
    }
}

fn supply_jobs(
    desk: &mut Desk,
    due: &mut Due,
    tick: usize,
    drain: bool,
    mut emit: impl FnMut(Note),
) {
    let release = RELEASES.iter().find(|release| release.0 == tick);
    if let Some(&(_, id, crew, units)) = release {
        desk.queue(tick, id, crew, units, &mut emit);
    }
    if !drain {
        admit(desk, due, tick, &mut emit);
    }
    if let Some(&(_, id, _, _)) = release
        && desk.saved.jobs.last().unwrap().work == Work::Waiting
    {
        emit(Note::Deferred(id));
    }
}

pub(super) fn run() {
    println!("restore opening {OPENING:?} after shrink and regrowth; crew limits {CEILING} each");
    for arm in [Arm::Borrow, Arm::CapThree, Arm::Drain, Arm::Transfer] {
        println!("{arm:?}:");
        let (desk, bill) = replay(arm, |tick, entry| match entry {
            Entry::Host(note) => println!("  {tick}: {note:?}"),
            Entry::Undo(owners, locked, decision) => {
                println!("  {tick}: owners {owners:?}, pinned {locked:?}: {decision:?}");
            }
        });
        let [issued, retired, transfers] = bill.undo_cost;
        println!(
            "  restored={:?}, final {:?}; issued {issued}, retired {retired}, transfers {transfers}; band {}..={}, temporary ticks {}; start wait {}",
            bill.restored,
            desk.saved.installed,
            bill.trough,
            bill.peak,
            bill.temporary_ticks,
            desk.saved.totals.job_wait,
        );
        println!(
            "  completed IDs: {:?}",
            desk.saved
                .jobs
                .iter()
                .filter(|job| job.work == Work::Done)
                .map(|job| job.id)
                .collect::<Vec<_>>()
        );
        for job in desk.saved.jobs.iter().filter(|job| job.work != Work::Done) {
            println!(
                "  residual {} {:?} {:?}, released {}",
                job.id, job.crew, job.work, job.release
            );
        }
    }
}
