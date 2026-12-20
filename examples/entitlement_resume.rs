//! Keep the credit account and open charges together at a checkpoint.
//! The roster and denominator belong to the host, not to a physical grant.
use morph::credit::Reservations;
use morph::partition::Partition;
use std::num::NonZeroU64;

// All widths are quarters; the example allows demand changes, not a change
// of denominator or a relabeling of the two accounts.
const ROSTER: [&str; 2] = ["interactive", "batch"];
const TAPE: [(u64, u64, u64); 4] = [(1, 2, 1), (3, 1, 2), (0, 2, 0), (2, 1, 1)];
const GRID: u64 = 4;
type Book = Reservations<[u64; 2], 2>;

fn book() -> Book {
    Reservations::new(1, NonZeroU64::new(GRID).unwrap(), ROSTER.len(), [[0; 2]; 2]).unwrap()
}

fn shares(ends: &[u64]) -> Partition<'_> {
    Partition::from_ends(ends).unwrap()
}

#[derive(Clone)]
struct Checkpoint {
    roster: [&'static str; 2],
    next: usize,
    owed: [i64; 2],
    open: Book,
}

impl Checkpoint {
    fn new() -> Self {
        Self {
            roster: ROSTER,
            next: 0,
            owed: [0; 2],
            open: book(),
        }
    }

    fn resume(self, roster: [&str; 2]) -> Option<Self> {
        (self.roster == roster).then_some(self)
    }
}

fn main() {
    let mut state = Checkpoint::new();
    let mut ledger = [0_i128; 2];
    while state.next < TAPE.len() {
        let (first, reserve, cost) = TAPE[state.next];
        let ticket = state
            .open
            .issue(&mut state.owed, shares(&[first, GRID]), None, reserve)
            .unwrap();
        let picked = ticket.recipient();
        state.open.correct(&mut state.owed, ticket, cost).unwrap();
        let widths = [i128::from(first), i128::from(GRID - first)];
        let expected = usize::from(
            ledger[1] + i128::from(reserve) * widths[1]
                > ledger[0] + i128::from(reserve) * widths[0],
        );
        // Ordinary accounting books only actual cost, never the reservation.
        for i in 0..2 {
            ledger[i] += i128::from(cost) * widths[i];
        }
        ledger[expected] -= i128::from(GRID) * i128::from(cost);
        let after = state.owed;
        assert_eq!((picked, after.map(i128::from)), (expected, ledger));
        state.next += 1;
        println!(
            "turn {}: {} cost {cost}, quarter-unit balances {after:?}",
            state.next, ROSTER[picked]
        );
        if state.next == 1 {
            let saved = state.clone();
            assert!(saved.clone().resume([ROSTER[1], ROSTER[0]]).is_none());
            state = saved.resume(ROSTER).unwrap();
        }
    }
    resume_with_open_turns();
}

fn resume_with_open_turns() {
    let mut state = Checkpoint::new();
    let shared = shares(&[3, GRID]);
    let first = state.open.issue(&mut state.owed, shared, None, 1).unwrap();
    // Interactive is now asleep; batch can start before the first bill.
    let asleep = [false, true];
    let only_batch = shares(&[0, GRID]);
    let second = state
        .open
        .issue(&mut state.owed, only_batch, Some(&asleep), 2)
        .unwrap();
    assert_eq!([first.recipient(), second.recipient()], [0, 1]);
    state.next = 2;
    let saved = state.clone();
    // Restore the saved value, not an offer tape. Retain the two issued tickets
    // at their respective workers. Compare with the uninterrupted account.
    let mut restored = saved.resume(ROSTER).unwrap();
    for run in [&mut state, &mut restored] {
        assert_eq!((run.next, run.owed), (2, [-1, 1]));
        // Interactive's bill arrives while that account is still asleep.
        run.open.correct(&mut run.owed, first, 2).unwrap();
        assert_eq!(run.owed, [-2, 2]);
        // Interactive returns. The batch reservation remains live.
        let third = run.open.issue(&mut run.owed, shared, None, 1).unwrap();
        assert_eq!(third.recipient(), 1);
        assert_eq!(run.owed, [1, -1]);
        run.open.correct(&mut run.owed, second, 0).unwrap();
        run.open.correct(&mut run.owed, third, 1).unwrap();
    }
    assert_eq!((state.owed, state.open), (restored.owed, restored.open));
    println!(
        "open checkpoint: 2 starts before either bill (waiting: 1); {} balance and book bytes, no offers replayed; returned balances {:?}",
        size_of::<([i64; 2], Book)>(),
        restored.owed,
    );
}

#[test]
fn settled_and_open_checkpoints_replay() {
    main();
}
