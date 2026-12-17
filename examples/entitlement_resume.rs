//! CORE.RECIPE.ENTITLE: [`reserve`] a turn, then [`settle`] it once on the
//! same partition and recipient order. Publish the balance
//! and tape cursor only after both succeed. No live scheduler or database.
use morph::credit::{reserve, settle};
use morph::partition::Partition;

// All widths are quarters; the example allows demand changes, not a change
// of denominator or a relabeling of the two accounts.
const ROSTER: [&str; 2] = ["interactive", "batch"];
const TAPE: [(u64, u64, u64); 4] = [(1, 2, 1), (3, 1, 2), (0, 2, 0), (2, 1, 1)];

struct Checkpoint<'a> {
    roster: [&'a str; 2],
    next: usize,
    owed: [i64; 2],
}

impl Checkpoint<'_> {
    fn resume(&self, roster: [&str; 2]) -> Option<(usize, [i64; 2])> {
        (self.roster == roster).then_some((self.next, self.owed))
    }
}

fn offer(before: [i64; 2], first: u64, units: u64, cost: u64) -> Option<(usize, [i64; 2])> {
    let mut after = before;
    let ends = [first, 4];
    let shares = Partition::from_ends(&ends)?;
    let picked = reserve(&mut after, shares, units)?;
    settle(&mut after, shares, picked, units, cost)?;
    Some((picked, after))
}

fn main() {
    let mut state = (0, [0, 0]);
    let mut ledger = [0_i128; 2];
    while state.0 < TAPE.len() {
        let (first, reserve, cost) = TAPE[state.0];
        let (picked, after) = offer(state.1, first, reserve, cost).unwrap();
        let widths = [i128::from(first), i128::from(4 - first)];
        let expected = usize::from(
            ledger[1] + i128::from(reserve) * widths[1]
                > ledger[0] + i128::from(reserve) * widths[0],
        );
        // Ordinary accounting books only actual cost, never the reservation.
        for i in 0..2 {
            ledger[i] += i128::from(cost) * widths[i];
        }
        ledger[expected] -= 4 * i128::from(cost);
        assert_eq!((picked, after.map(i128::from)), (expected, ledger));
        state = (state.0 + 1, after);
        println!(
            "turn {}: {} cost {cost}, quarter-unit balances {after:?}",
            state.0, ROSTER[picked]
        );
        if state.0 == 1 {
            let saved = Checkpoint {
                roster: ROSTER,
                next: state.0,
                owed: state.1,
            };
            assert_eq!(saved.resume([ROSTER[1], ROSTER[0]]), None);
            state = saved.resume(ROSTER).unwrap();
        }
    }
}
