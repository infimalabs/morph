use super::{COPIES, Journal, REPLIES, Run, Votes, bit, candidates};
use std::collections::BTreeMap;

const MAX_WIDTH: usize = 3;
const MAX_LAG: usize = 6;
const A: usize = 0;
const B: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Position {
    // Zero eliminates an opening; otherwise one plus its remaining allowance.
    live: [u8; 1 << MAX_WIDTH],
    pending: [Option<usize>; MAX_LAG],
    slots: usize,
}

impl Position {
    fn new(width: usize, faults: u8, slots: usize) -> Self {
        let mut live = [0; 1 << MAX_WIDTH];
        live[..1 << width].fill(faults + 1);
        Self {
            live,
            pending: [None; MAX_LAG],
            slots,
        }
    }

    fn settle(mut self, coordinate: usize, reply: bool) -> Self {
        for (opening, left) in self.live.iter_mut().enumerate() {
            if bit(opening, coordinate) != reply {
                *left = left.saturating_sub(1);
            }
        }
        self
    }
}

// No scheduling formula or pair-distance shortcut: try each issue, then
// branch on the oldest delivery, including the final drain. An idle during
// issue can be simulated by ignoring the extra report.
fn wins(state: Position, width: usize, lag: usize, memo: &mut BTreeMap<Position, bool>) -> bool {
    if state.live.iter().filter(|&&n| n > 0).nth(1).is_none() {
        return true;
    }
    if state.slots == 0 && state.pending.iter().all(Option::is_none) {
        return false;
    }
    if let Some(&result) = memo.get(&state) {
        return result;
    }
    let draining = state.slots == 0;
    let choices = if draining { 1 } else { width };
    let result = (0..choices).any(|coordinate| {
        let mut next = state;
        let mut due = (!draining).then_some(coordinate);
        for entry in next.pending[..lag].iter_mut().rev() {
            core::mem::swap(entry, &mut due);
        }
        next.slots = state.slots.saturating_sub(1);
        match due {
            None => wins(next, width, lag, memo),
            Some(i) => REPLIES
                .into_iter()
                .all(|reply| wins(next.settle(i, reply), width, lag, memo)),
        }
    });
    memo.insert(state, result);
    result
}

fn check_deadline(width: usize, faults: u8, lag: usize, limit: usize) {
    let mut memo = BTreeMap::new();
    let mut solves = |slots| wins(Position::new(width, faults, slots), width, lag, &mut memo);
    assert!(!solves(limit - 1), "width={width}, lag={lag}, T={limit}");
    assert!(solves(limit), "width={width}, lag={lag}, T={limit}");
}

fn one_lie(width: usize, lag: usize) -> usize {
    let preset = COPIES * width;
    (1..=width).fold(preset, |best, r| {
        best.min((preset - r).max(2 * r + lag + 1))
    })
}

#[test]
fn noisy_coordinate_pipeline_can_redirect_the_final_slot() {
    for width in 1..=MAX_WIDTH {
        for lag in 0..=MAX_LAG {
            check_deadline(width, 1, lag, one_lie(width, lag));
        }
    }
    let width = 3;
    let lag = 2;
    let preset = COPIES * width;
    let barrier = 2 * width + lag + 1;
    assert_eq!(
        [one_lie(width, lag), preset, barrier].map(|t| t + lag),
        [9, 11, 11]
    );
    assert_eq!(one_lie(width, 6), preset);
}

#[test]
fn noisy_coordinate_same_visible_vote_needs_the_pending_order() {
    let mut state = Position::new(2, 1, 2).settle(A, false);
    state.pending[..2].copy_from_slice(&[Some(A), Some(B)]);
    let mut memo = BTreeMap::new();
    assert!(wins(state, 2, 2, &mut memo));
    state.pending.swap(0, 1);
    assert!(!wins(state, 2, 2, &mut memo));
    state.slots += 1;
    assert!(wins(state, 2, 2, &mut memo));
}

#[test]
fn noisy_coordinate_prices_only_timely_pending_votes() {
    // A=0, B=01 under two lies. One more A and B are already in flight.
    let prefix = [(A, false), (B, false), (B, true)];
    let settled = |faults| {
        let mut votes = Votes::new(faults);
        for (i, value) in prefix {
            votes.settle(i, value);
        }
        votes
    };
    assert_eq!(settled(0).last_batch([0, 0]), None);
    let votes = settled(2);
    let [a, b] = votes.last_batch([1, 1]).unwrap();
    assert_eq!([a, b], [1, 2]);
    for (reply, next) in [(false, [0, 2]), (true, [1, 0])] {
        let mut delivered = votes;
        delivered.settle(A, reply);
        assert_eq!(delivered.last_batch([0, 1]), Some(next));
    }
    let state = prefix
        .into_iter()
        .fold(Position::new(2, 2, 0), |s, (i, b)| s.settle(i, b));
    // Drain every possible reply sequence, without any further choice.
    let mut memo = BTreeMap::new();
    for (x, y, exact) in [(a, b, true), (a - 1, b, false), (a, b - 1, false)] {
        let mut state = state;
        state.pending.fill(None);
        state.pending[..1 + x].fill(Some(A));
        state.pending[1 + x..2 + x + y].fill(Some(B));
        assert_eq!(wins(state, 2, MAX_LAG, &mut memo), exact);
    }
}

const LAG: usize = 4;
const FIRST_A: usize = 4;
const FIRST_B: usize = 5;
const PREFIX: usize = FIRST_A + FIRST_B;
const FAULTS: u8 = 3;
const ISSUES: usize = PREFIX + FAULTS as usize;

fn three_lies(opening: usize, flips: usize) -> Journal {
    let mut run = Run::new(opening, flips);
    let mut orders = [FIRST_A, FIRST_B];
    for slot in 0..ISSUES {
        if slot == PREFIX {
            let delivered = run.delivered(slot);
            // The remaining B receipts are timely but their values are still private.
            orders = Votes::from_receipts(FAULTS.into(), delivered)
                .last_batch([0, PREFIX - delivered.len()])
                .unwrap();
        }
        let Some(coordinate) = orders.iter().position(|&n| n > 0) else {
            break;
        };
        orders[coordinate] -= 1;
        run.issue(coordinate, LAG);
    }
    run.journal
}

#[test]
fn noisy_coordinate_split_does_not_exhaust_three_lies() {
    check_deadline(2, FAULTS, LAG, ISSUES);
    for opening in 0..4 {
        for flips in (0..1_usize << ISSUES).filter(|f| f.count_ones() <= u32::from(FAULTS)) {
            let journal = three_lies(opening, flips);
            let redirect = flips & ((1 << FIRST_A) - 1) != 0;
            assert_eq!(journal.len(), if redirect { ISSUES } else { ISSUES - 1 });
            assert_eq!(
                journal.iter().filter(|r| r.coordinate == A).count(),
                if redirect { 7 } else { 4 }
            );
            assert!(candidates(2, &journal, FAULTS.into()).eq([opening]));
        }
    }
    // The fourth A and the first two redirected reads lie. With the last
    // receipt still in flight, either A fits the six delivered votes.
    let late = three_lies(0, (1 << (FIRST_A - 1)) | (0b11 << PREFIX));
    let early = late.partition_point(|r| r.ready < ISSUES + LAG);
    assert!(candidates(2, &late[..early], FAULTS.into()).eq([0, 1]));
    assert!(candidates(2, &late, FAULTS.into()).eq([0]));
}
