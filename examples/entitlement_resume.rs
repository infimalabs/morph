//! Keep the credit account and open charges together at a checkpoint.
//! The roster and denominator belong to the host, not to a physical grant.
use morph::credit::Reservations;
use morph::partition::Partition;
use std::num::NonZeroU64;

#[path = "entitlement_resume/accounting.rs"]
mod accounting;
#[path = "entitlement_resume/image.rs"]
mod image;
#[path = "entitlement_resume/replay.rs"]
mod replay;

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

fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => {
            settled();
            replay::run(true);
        }
        [name, generation, approved] => {
            if let Err(error) = replay::serve(
                name.to_str().unwrap(),
                generation.to_str().unwrap().parse().unwrap(),
                std::path::Path::new(approved),
            ) {
                eprintln!("checkpoint refused: {error:?}");
                return std::process::ExitCode::FAILURE;
            }
        }
        _ => panic!("expected no arguments or CALLER GENERATION APPROVED_IMAGE"),
    }
    std::process::ExitCode::SUCCESS
}

fn settled() {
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
}

#[test]
fn settled_and_open_checkpoints_replay() {
    settled();
    replay::run(false);
}
