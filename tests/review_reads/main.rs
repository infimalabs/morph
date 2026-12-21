//! Generated, isolated checkout caller. Reports are fixtures, not live authority.

mod batch;
mod model;
mod oracle;
mod receipt;

use batch::{Change, Mode, Result};
use model::{Check, Move, POSTED, Route, Rules, View, Work, advise};
use receipt::{Journal, Reply};

const OPEN: View = View::start(2, 5);
const LATE: Rules = Rules {
    half_late: true,
    ..POSTED
};
const CHEAP: Rules = Rules {
    fees: [1, 1, 1],
    ..POSTED
};
const WAIT: Move = Move::Stop(Route::Wait);
const FIRST: Move = Move::Buy(Check::First);
const SECOND: Move = Move::Buy(Check::Second);

#[test]
fn price_only_legal_nonanticipating_continuations() {
    let free = Rules {
        fees: [0, 1, 5],
        ..POSTED
    };
    let denied = Rules {
        separate: false,
        ..POSTED
    };
    let mut work = Work::default();
    let mut trees = 0;
    let mut realized_paths = 0;
    for rules in [POSTED, CHEAP, LATE, free, denied] {
        for deadline in 0..=2 {
            for purse in [0, 1, 2, 5] {
                let root = View::start(deadline, purse);
                for depth in 0..=2 {
                    let (want, count, paths) = oracle::best(root, rules, false, true, depth);
                    assert_eq!(advise(root, rules, depth, &mut work), want);
                    trees += count;
                    realized_paths += paths;
                }
            }
        }
        for row in [0, 1] {
            let next = OPEN.observe(Check::First, row, rules).unwrap();
            let (want, count, paths) = oracle::best(next, rules, true, false, 1);
            assert_eq!(advise(next, rules, 1, &mut work), want);
            trees += count;
            realized_paths += paths;
        }
    }
    let mut work = Work::default();
    assert_eq!(advise(OPEN, POSTED, 1, &mut work), (32, WAIT));
    assert_eq!(advise(OPEN, POSTED, 2, &mut work), (16, FIRST));
    assert_eq!(advise(OPEN, LATE, 2, &mut work), (32, WAIT));
    assert_eq!(advise(OPEN, free, 1, &mut work), (32, WAIT));
    assert_eq!(
        advise(OPEN, CHEAP, 2, &mut work),
        (8, Move::Buy(Check::Both))
    );
    let first_seen = OPEN.carry(Check::First, 0, POSTED).unwrap();
    let second_seen = OPEN.carry(Check::Second, 0, POSTED).unwrap();
    assert_eq!(advise(first_seen, POSTED, 0, &mut work), (16, WAIT));
    assert_eq!(advise(second_seen, POSTED, 0, &mut work), (16, WAIT));
    assert_eq!(advise(first_seen, POSTED, 1, &mut work), (4, SECOND));
    assert_eq!(advise(second_seen, POSTED, 1, &mut work), (4, FIRST));
    let duplicate_only = View::start(1, 0).carry(Check::First, 0, free).unwrap();
    assert_eq!(advise(duplicate_only, free, 1, &mut work), (16, WAIT));
    let denied_separate = OPEN.carry(Check::Both, 1, denied).unwrap();
    assert_eq!(advise(denied_separate, denied, 2, &mut work), (8, WAIT));
    eprintln!("oracle: {trees} complete trees, {realized_paths} realized paths");
}

#[test]
fn an_issued_attempt_can_finish_once_but_not_change_its_identity() {
    let scope = batch::scope(0);
    let mut host = Journal::open(30, scope, OPEN, POSTED);
    let initial = host.save();
    assert!(host.issue(initial, scope, Check::Second, 0).is_none());
    assert_eq!(
        advise(initial.view_at(1), POSTED, 1, &mut Work::default()).1,
        WAIT
    );
    let attempt = host.issue(initial, scope, Check::First, 0).unwrap();
    let pending = host.save();
    assert_eq!(host.paid(), 1);
    let changed = [
        receipt::Scope {
            base: ["HEADER\n", scope.base[1]],
            ..scope
        },
        receipt::Scope {
            roster: [3, 8],
            ..scope
        },
        receipt::Scope { epoch: 2, ..scope },
        receipt::Scope {
            proposals: ["tan\n", scope.proposals[1]],
            ..scope
        },
    ];
    for current in changed {
        assert!(host.restore(pending, current, POSTED).is_none());
        assert!(
            host.receive(pending, current, Some(Reply(attempt, 0)), 1)
                .is_none()
        );
        assert_eq!(host.paid(), 1);
    }
    assert!(host.restore(pending, scope, CHEAP).is_none());
    let mut fresh = Journal::open(31, scope, OPEN, POSTED);
    let fresh_attempt = fresh.issue(fresh.save(), scope, Check::First, 0).unwrap();
    assert!(
        fresh
            .receive(fresh.save(), scope, Some(Reply(attempt, 0)), 1)
            .is_none()
    );
    let want = fresh
        .receive(fresh.save(), scope, Some(Reply(fresh_attempt, 0)), 1)
        .unwrap();
    let restored = host.restore(pending, scope, POSTED).unwrap();
    assert!(host.issue(restored, scope, Check::First, 0).is_none());
    assert_eq!(
        host.receive(restored, scope, Some(Reply(attempt, 0)), 1),
        Some(want)
    );
    assert_eq!(advise(want, POSTED, 1, &mut Work::default()).1, SECOND);
    assert!(
        host.receive(restored, scope, Some(Reply(attempt, 0)), 1)
            .is_none()
    );
    assert!(host.issue(host.save(), scope, Check::Second, 2).is_none());
    assert_eq!((host.paid(), host.issued()), (1, 1));

    let late_start = OPEN.carry(Check::First, 0, LATE).unwrap();
    let mut host = Journal::open(32, scope, late_start, LATE);
    let ticket = host.issue(host.save(), scope, Check::Second, 0).unwrap();
    let pending = host.save();
    assert!(
        host.receive(pending, scope, Some(Reply(ticket, 3)), 0)
            .is_none()
    );
    assert!(host.receive(pending, scope, None, 0).is_none());
    let resumed = host.restore(pending, scope, LATE).unwrap();
    assert!(
        host.receive(resumed, scope, Some(Reply(ticket, 0)), 2)
            .is_none()
    );
    let timeout = host.receive(resumed, scope, None, 2).unwrap();
    assert_eq!(timeout.ticks, 0);
    assert_eq!(advise(timeout, LATE, 1, &mut Work::default()).1, WAIT);
    assert!(
        host.receive(host.save(), scope, Some(Reply(ticket, 0)), 2)
            .is_none()
    );
    assert_eq!((host.paid(), host.issued()), (1, 1));

    let mut host = Journal::open(33, scope, OPEN, POSTED);
    host.issue(host.save(), scope, Check::First, 0).unwrap();
    assert!(host.receive(host.save(), scope, None, 1).is_none());
    assert!(host.save().pending.is_none());
    assert!(host.issue(host.save(), scope, Check::First, 1).is_none());
    assert_eq!((host.paid(), host.issued()), (1, 1));

    let mut host = Journal::open(34, scope, late_start, LATE);
    host.issue(host.save(), scope, Check::Second, 0).unwrap();
    assert!(host.receive(host.save(), scope, None, 3).is_none());
    assert_eq!(host.save().view_at(3).ticks, 0);
    assert!(host.save().pending.is_none());
    assert_eq!((host.paid(), host.issued()), (1, 1));
}

#[test]
fn execute_ordered_edits_only_with_current_clearance() {
    const OUTPUTS: [[&str; 2]; 4] = [
        ["header\nred\nblue\n", "footer\n"],
        ["header\nred\n", "footer\nblue\n"],
        ["header\nblue\n", "footer\nred\n"],
        ["header\n", "footer\nred\nblue\n"],
    ];
    for world in OPEN.worlds() {
        for (mode, fee) in [(Mode::Adaptive, 2), (Mode::Ordered, 2), (Mode::Direct, 5)] {
            let plain = batch::run(world, POSTED, mode, Change::None, false);
            let restored = batch::run(world, POSTED, mode, Change::None, true);
            assert_eq!(restored.file, OUTPUTS[world / 2]);
            assert_eq!(restored.file, plain.file);
            assert_eq!(restored.path, plain.path);
            assert_eq!(restored.result, Result::Committed);
            assert_eq!((restored.fees, restored.loss), (fee, 0));
            assert_eq!(restored.compositions, 1);
            assert_eq!(restored.shared_checks, 1);
            assert_eq!(restored.retries, 0);
            if let Some(Move::Stop(route)) = restored.path.last() {
                assert_eq!(oracle::charge(world, *route), restored.loss);
            }
        }
        for mode in [Mode::Stop, Mode::Single] {
            let wait = batch::run(world, POSTED, mode, Change::None, false);
            assert_eq!(wait.path, [WAIT]);
            assert_eq!(wait.file, batch::base(batch::scope(world)));
            assert_eq!((wait.fees, wait.loss, wait.compositions), (0, 4, 0));
        }
    }
    for (change, want) in [
        (Change::Missing, Result::Wait),
        (Change::LateVeto, Result::Veto),
        (Change::Substitute, Result::Stale),
    ] {
        for mode in [Mode::Adaptive, Mode::Direct] {
            let run = batch::run(2, POSTED, mode, change, true);
            assert_eq!(run.result, want);
            assert_eq!(run.file, ["header\n", "footer\n"]);
        }
    }
    let adaptive = batch::run(2, POSTED, Mode::Adaptive, Change::None, false);
    let ordered = batch::run(2, POSTED, Mode::Ordered, Change::None, false);
    let cheap = batch::run(2, CHEAP, Mode::Direct, Change::None, false);
    let cheap_adaptive = batch::run(2, CHEAP, Mode::Adaptive, Change::None, false);
    assert_eq!(ordered.path, adaptive.path);
    assert!(ordered.work.loss_cells < adaptive.work.loss_cells);
    assert_eq!(cheap.file, cheap_adaptive.file);
    assert_eq!((cheap.fees, cheap_adaptive.fees), (1, 1));
    assert!(cheap.work.loss_cells < cheap_adaptive.work.loss_cells);
    eprintln!(
        "posted adaptive: {adaptive:?}\nposted ordered: {ordered:?}\ncheap direct: {cheap:?}\ncheap adaptive: {cheap_adaptive:?}"
    );
}
