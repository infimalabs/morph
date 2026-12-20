use super::model::{Check, Move, Route, Rules, TIMEOUT, View, Work, advise};
use super::oracle;
use super::receipt::{Journal, Reply, Scope};

const TICKS: u8 = 2;
const PURSE: u64 = 5;
const HARD_BYTES: usize = 32;
type File = [String; 2];

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Stop,
    Single,
    Adaptive,
    Ordered,
    Direct,
}

#[derive(Clone, Copy)]
pub enum Change {
    None,
    Missing,
    LateVeto,
    Substitute,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Result {
    Wait,
    Veto,
    Stale,
    Committed,
}

#[derive(Debug)]
pub struct Run {
    pub file: File,
    pub result: Result,
    pub path: Vec<Move>,
    pub fees: u64,
    pub loss: u64,
    pub work: Work,
    pub verify: u64,
    pub compositions: u64,
    pub shared_checks: u64,
    pub retries: u64,
}

pub fn scope(world: usize) -> Scope {
    Scope {
        base: ["header\n", "footer\n"],
        proposals: ["red\n", "blue\n"],
        sections: [world / 4, world / 2 % 2],
        roster: [3, 7],
        epoch: 1,
    }
}

pub fn base(scope: Scope) -> File {
    scope.base.map(str::to_owned)
}

fn compose(scope: Scope) -> File {
    let mut next = base(scope);
    for (section, row) in scope.sections.into_iter().zip(scope.proposals) {
        next[section].push_str(row);
    }
    next
}

fn location(file: &File, row: &str) -> usize {
    file.iter()
        .position(|s| s.lines().any(|line| line == row.trim_end()))
        .unwrap()
}

// The common report concerns the base, not the unknown assignments. Each
// pending edit also requires its own clearance, keyed by its exact scope.
#[derive(Clone, Copy, PartialEq, Eq)]
struct BaseReport {
    image: [&'static str; 2],
    roster: [u8; 2],
    epoch: u8,
}

fn base_report(scope: Scope) -> BaseReport {
    BaseReport {
        image: scope.base,
        roster: scope.roster,
        epoch: scope.epoch,
    }
}

#[derive(Clone, Copy)]
struct EditReport {
    scope: Scope,
    slot: usize,
    clear: bool,
}

fn admit(
    frozen: Scope,
    current: Scope,
    shared: BaseReport,
    reports: &[Option<EditReport>; 2],
    verify: &mut u64,
) -> Result {
    *verify += 1;
    if frozen != current {
        return Result::Stale;
    }
    let mut wait = false;
    for (slot, report) in reports.iter().enumerate() {
        *verify += 2;
        if shared != base_report(current) {
            wait = true;
        }
        match report {
            Some(row) if row.scope == current && row.slot == slot => {
                if !row.clear {
                    return Result::Veto;
                }
            }
            _ => wait = true,
        }
    }
    if wait {
        Result::Wait
    } else {
        Result::Committed
    }
}

pub fn run(world: usize, rules: Rules, mode: Mode, change: Change, restart: bool) -> Run {
    let frozen = scope(world);
    let mut current = frozen;
    let mut journal = Journal::open(1, frozen, View::start(TICKS, PURSE), rules);
    let mut pending_preview = None;
    let mut run = Run {
        file: base(current),
        result: Result::Wait,
        path: Vec::new(),
        fees: 0,
        loss: 0,
        work: Work::default(),
        verify: 0,
        compositions: 0,
        shared_checks: 0,
        retries: 0,
    };
    let mut now = 0;
    let route = loop {
        let image = journal.save();
        let view = image.view_at(now);
        let pick = |depth, work: &mut Work| advise(view, rules, depth, work).1;
        let action = match mode {
            Mode::Stop => Move::Stop(Route::Wait),
            Mode::Single => pick(u8::from(now == 0), &mut run.work),
            Mode::Adaptive => pick(view.ticks, &mut run.work),
            Mode::Ordered => view
                .ordered(rules)
                .map_or_else(|| pick(0, &mut run.work), Move::Buy),
            Mode::Direct if now == 0 && view.offered(Check::Both, rules) => Move::Buy(Check::Both),
            Mode::Direct => pick(0, &mut run.work),
        };
        run.path.push(action);
        let check = match action {
            Move::Stop(route) => break route,
            Move::Buy(check) => check,
        };
        let issued = journal.issue(image, current, check, now).unwrap();
        let saved = journal.save();
        let receiver = if restart {
            journal.restore(saved, current, rules).unwrap()
        } else {
            saved
        };
        let row = if check == Check::Both {
            let next = compose(frozen);
            let pair =
                2 * location(&next, frozen.proposals[0]) + location(&next, frozen.proposals[1]);
            pending_preview = Some(next);
            run.compositions += 1;
            pair
        } else {
            oracle::reply(world, check, rules)
        };
        now += 1;
        let reply = (row != TIMEOUT).then_some(Reply(issued, row));
        journal.receive(receiver, current, reply, now).unwrap();
    };
    run.fees = journal.paid();
    run.verify = journal.verifications;
    run.loss = super::model::loss(world, route);
    if route == Route::Wait {
        return run;
    }

    let shared = base_report(frozen);
    // One supplied result on the unchanged base is a prerequisite of both
    // edits. The replay runs that check once and bills both scope comparisons.
    assert!(shared.image.iter().all(|block| block.ends_with('\n')));
    run.shared_checks += 1;
    let mut reports = [0, 1].map(|slot| {
        Some(EditReport {
            scope: frozen,
            slot,
            clear: true,
        })
    });
    match change {
        Change::None => {}
        Change::Missing => reports[1] = None,
        Change::LateVeto => reports[1].as_mut().unwrap().clear = false,
        Change::Substitute => current.proposals[1] = "pink\n",
    }
    run.result = admit(frozen, current, shared, &reports, &mut run.verify);
    if run.result != Result::Committed {
        // Missing reports and stale edits are not a successful preparation.
        return run;
    }
    let next = pending_preview.unwrap_or_else(|| {
        run.compositions += 1;
        if route == Route::Serial {
            compose(current)
        } else {
            let [first, second] = current.sections;
            let [a, b] = current.proposals;
            let mut prepared_second = current.base[second].to_owned();
            prepared_second.push_str(b);
            let mut file = base(current);
            file[first].push_str(a);
            if file[second] == current.base[second] {
                file[second] = prepared_second;
            } else {
                run.retries += 1;
                file[second].push_str(b);
            }
            file
        }
    });
    run.verify += 1;
    if next.iter().map(String::len).sum::<usize>() > HARD_BYTES {
        run.result = Result::Veto;
    } else {
        run.file = next;
    }
    run
}
