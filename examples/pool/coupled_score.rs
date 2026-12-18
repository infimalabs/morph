use super::*;

const LEG: usize = 8;
const DEADLINE: usize = 6;
const LATE: usize = 32;
const OPEN: usize = 3;
pub(super) const ARMS: [Rule; 6] = [
    Rule::Fixed,
    Rule::Size,
    Rule::Split,
    Rule::Both,
    Rule::Gated,
    Rule::Reactive,
];

#[derive(Clone, Copy, Debug)]
pub(super) enum Trace {
    Reverse,
    Quiet,
    Starve,
    Single,
}

pub(super) fn fixture(trace: Trace) -> Tape {
    let mut tape = Tape {
        jobs: Vec::new(),
        rates: vec![LIMIT as u64; 3 * LEG],
        single: matches!(trace, Trace::Single),
    };
    for t in 0..tape.rates.len() {
        if matches!(trace, Trace::Starve) && t >= LEG {
            tape.rates[t] = 0;
        }
        let dominant = usize::from((LEG..2 * LEG).contains(&t));
        let count = match trace {
            Trace::Quiet => usize::from(t.is_multiple_of(4)),
            Trace::Single => 1,
            _ => 2,
        };
        for i in 0..count {
            let queue = if tape.single { 0 } else { dominant };
            tape.jobs.push(Job {
                queue,
                eligible: !matches!(trace, Trace::Starve) || t != 0 || i != 0,
                deadline: t + DEADLINE,
                call: Call {
                    released: t,
                    cost: 1 + i as u64,
                    duration: 1 + (i + queue) % 2,
                },
            });
        }
    }
    tape
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Bill {
    pub misses: [usize; 2],
    pub wait: [usize; 2],
    pub refused: usize,
    pub blocked: usize,
    pub stranded: usize,
    pub worker_ticks: usize,
    pub busy: usize,
    pub decisions: usize,
    pub moves: usize,
    pub safe: bool,
    pub loss: usize,
}

// Independent event replay. No worker state or issued-count lookup is
// used to decide which ID finishes or how much funding becomes available.
pub(super) fn score(tape: &Tape, run: &Run) -> Bill {
    let mut bill = Bill::default();
    let mut seen = vec![false; tape.jobs.len()];
    let mut jobs = [None::<(usize, usize)>; LIMIT];
    let mut bank = 0;
    let mut spent = 0;
    let mut live = START;
    let mut last = [None; 2];
    let mut timely = [false; 2];
    for (t, step) in run.ticks.iter().enumerate() {
        for slot in &mut jobs {
            if let Some((id, end)) = *slot
                && end == t
            {
                let j = &tape.jobs[id];
                bank -= j.call.cost;
                spent += j.call.cost;
                timely[j.queue] |= end <= j.deadline;
                bill.misses[j.queue] += usize::from(end > j.deadline);
                *slot = None;
            }
        }
        bank = (bank + tape.rates.get(t).copied().unwrap_or(0)).min(tape.load().burst);
        assert_eq!(bank, step.bank);
        let mut started = [0; 2];
        for (slot, id) in jobs.iter_mut().zip(step.starts) {
            let Some(id) = id else { continue };
            let j = &tape.jobs[id];
            assert!(slot.is_none() && !seen[id] && j.eligible && j.call.released <= t);
            let q = j.queue;
            assert!(last[q].is_none_or(|prev| prev < id));
            last[q] = Some(id);
            bill.wait[q] = bill.wait[q].max(t - j.call.released);
            started[q] += 1;
            seen[id] = true;
            *slot = Some((id, t + j.call.duration));
        }
        let expected = jobs.map(|slot| slot.map(|(id, end)| (end, tape.jobs[id].call.cost)));
        assert_eq!(expected, step.running);
        assert_eq!(started, step.report.served);
        let busy = jobs.iter().flatten().count();
        assert!(busy + step.warm <= step.live && step.live <= LIMIT);
        assert_eq!(busy as u64 * RESERVE, step.reserved);
        assert!(step.reserved <= bank);
        bill.busy += busy;
        bill.worker_ticks += step.live;
        bill.stranded += step.stranded;
        bill.moves += OPEN * step.live.saturating_sub(live) + live.saturating_sub(step.live);
        live = step.live;
    }
    assert!(jobs.iter().all(Option::is_none));
    assert_eq!(spent, run.pool.row.spent);
    for (id, j) in tape.jobs.iter().enumerate() {
        if !j.eligible {
            bill.refused += 1;
        } else if !seen[id] {
            assert!(bank < RESERVE);
            bill.blocked += 1;
            bill.misses[j.queue] += 1;
        }
    }
    assert_eq!(
        run.pool.row.completed + bill.blocked + bill.refused,
        tape.jobs.len()
    );
    bill.safe = tape.jobs.iter().all(|j| !j.eligible || timely[j.queue]);
    bill.decisions = run.desk.decisions;
    bill.moves += live + run.desk.revisions;
    bill.loss = spent as usize
        + bill.worker_ticks
        + bill.busy
        + run.pool.row.waits
        + bill.decisions
        + bill.moves
        + LATE * bill.misses.iter().sum::<usize>();
    bill
}

pub(super) fn demo() {
    use Trace::*;
    for (trace, offset) in [
        (Reverse, 0),
        (Reverse, 1),
        (Quiet, 0),
        (Starve, 0),
        (Single, 0),
    ] {
        let tape = fixture(trace);
        println!(
            "{trace:?}, split offset {offset}; safe requires timely service on each eligible branch"
        );
        let mut fixed: Vec<Tick> = Vec::new();
        let costs = ARMS.map(|rule| {
            let mut run = Run::new(&tape, rule);
            run.finish(&tape, offset);
            let bill = score(&tape, &run);
            println!("  {rule:?} {bill:?}");
            if let Some((old, new)) = fixed
                .iter()
                .zip(&run.ticks)
                .find(|(a, b)| a.target != b.target || a.report.units != b.report.units)
            {
                println!(
                    "    first vs Fixed at {}: target {} -> {}, slots {:?} -> {:?}",
                    new.report.tick, old.target, new.target, old.report.units, new.report.units
                );
            }
            if rule == Rule::Fixed {
                fixed = run.ticks;
            }
            bill.loss as i64
        });
        let [base, size, split, both, gated, reactive] = costs;
        println!(
            "  loss deltas vs fixed: size {} split {} both {}; interaction {}; vs both: gated {} reactive {}",
            size - base,
            split - base,
            both - base,
            both - size - split + base,
            gated - both,
            reactive - both
        );
    }
}
