//! One bit per reusable rank, not per worker. No payload travels with a bit.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[must_use = "return the won ranks when finished"]
struct Receipt<'a> {
    occupied: &'a AtomicU64,
    won: u64,
}

impl Receipt<'_> {
    fn release(self) {
        self.occupied.fetch_and(!self.won, Relaxed);
    }
}

// The returned remainder is another request, not permission to use those ranks.
fn claim(occupied: &AtomicU64, request: u64) -> (Receipt<'_>, u64) {
    let old = occupied.fetch_or(request, Relaxed);
    let won = request & !old;
    (Receipt { occupied, won }, request & old)
}

fn requests([a, ab, total]: [u64; 3]) -> [u64; 2] {
    assert!(total <= u64::BITS.into());
    // Widen before shifting: a full word has an exclusive end of 64.
    let prefix = |end: u64| ((1_u128 << end) - 1) as u64;
    [prefix(ab), prefix(total) ^ prefix(a)]
}

fn circle([ab, bc]: [u64; 2]) -> [u64; 3] {
    [ab, bc, ab ^ bc] // C+A crosses rank zero.
}

// One simultaneous batch, no returns. Each reported rank belongs to one
// bidder who requested it. Missing ranks constrain nobody.
fn claim_order<const N: usize>(bids: [u64; N], reports: [u64; N]) -> Result<[usize; N], [u64; N]> {
    let mut pending = reports.iter().fold(0, |all, ranks| all | ranks);
    let mut order = std::array::from_fn(|i| i);
    for i in 0..N {
        let blocked = |id: usize| bids[id] & pending & !reports[id];
        let rest = &mut order[i..];
        let Some(next) = rest.iter().position(|&id| blocked(id) == 0) else {
            // Every remaining bidder needs another one first. Keep all the
            // contested ranks; intersect with reports[j] to see why j precedes id.
            return Err(std::array::from_fn(blocked));
        };
        rest.swap(0, next);
        pending &= !reports[rest[0]];
    }
    Ok(order)
}

fn replay(bids: [u64; 3], order: [usize; 3]) -> [u64; 3] {
    let word = AtomicU64::new(0);
    let receipts = order.map(|id| claim(&word, bids[id]).0);
    let mut won = [0; 3];
    for (id, receipt) in order.into_iter().zip(receipts) {
        won[id] = receipt.won;
        receipt.release();
    }
    won
}

pub(super) fn run(installed: [u64; 3]) {
    let [left, right] = requests(installed);
    let occupied = AtomicU64::new(0);
    let (first, _) = claim(&occupied, left);
    let (second, missed) = claim(&occupied, right);
    println!(
        "  rank 0 at right: left won {:010b}, right won {:010b}, right missed {missed:010b}",
        first.won, second.won
    );
    first.release();
    let (retry, rest) = claim(&occupied, missed);
    second.release();
    println!(
        "  after left returned: right retry won {:010b}, missed {rest:010b}; returning its first win leaves {:010b}",
        retry.won,
        occupied.load(Relaxed)
    );
    retry.release();

    let bids = circle([left, right]);
    let [a, b, c] = [left & !right, left & right, right & !left];
    let blocked = claim_order(bids, [a, b, c]).unwrap_err();
    let [x, y, z] = blocked.map(u64::trailing_zeros);
    println!(
        "  AB wins A, BC wins B, CA wins C: impossible. AB lost rank {x} to BC, BC lost {y} to CA, CA lost {z} to AB."
    );
    let order = claim_order(bids, [a, b, 0]).unwrap();
    let names = ["AB", "BC", "CA"];
    let [first, second, third] = order.map(|id| names[id]);
    let won = replay(bids, order);
    let winner = names[won.iter().position(|&ranks| ranks & c == c).unwrap()];
    println!("  Without the C report: {first} then {second} then {third} works; {winner} wins C.");
}

#[cfg(test)]
mod tests {
    use super::super::{PLASTIC, ends};
    use super::*;
    use std::ops::Range;
    use std::sync::Barrier;
    use std::thread;

    // Each attempt gets a distinct label, even when the same worker retries.
    struct Ledger([Option<u8>; 64]);

    impl Ledger {
        fn check(&self, occupied: &AtomicU64) {
            let bits = occupied.load(Relaxed);
            for (rank, owner) in self.0.iter().enumerate() {
                assert_eq!(bits >> rank & 1 != 0, owner.is_some(), "rank {rank}");
            }
        }

        fn take<'a>(
            &mut self,
            occupied: &'a AtomicU64,
            id: u8,
            request: u64,
            expected: Range<u64>,
        ) -> (Receipt<'a>, u64) {
            let (receipt, missed) = claim(occupied, request);
            for (rank, owner) in self.0.iter_mut().enumerate() {
                let wants = expected.contains(&(rank as u64));
                let wins = wants && owner.is_none();
                assert_eq!(receipt.won >> rank & 1 != 0, wins);
                assert_eq!(missed >> rank & 1 != 0, wants && !wins);
                if wins {
                    *owner = Some(id);
                }
            }
            self.check(occupied);
            (receipt, missed)
        }

        fn give_back(&mut self, id: u8, receipt: Receipt<'_>) {
            for owner in &mut self.0 {
                if *owner == Some(id) {
                    *owner = None;
                }
            }
            let occupied = receipt.occupied;
            receipt.release();
            self.check(occupied);
        }
    }

    #[test]
    fn retry_only_the_middle_and_return_each_win_separately() {
        for n in 0..=64 {
            let [a, ab, _] = ends(&PLASTIC, n);
            let bids = requests([a, ab, n]);
            let ranges = [0..ab, a..n];
            for i in 0..2 {
                let word = AtomicU64::new(0);
                let mut ledger = Ledger([None; 64]);
                let (first, _) = ledger.take(&word, 1, bids[i], ranges[i].clone());
                let j = 1 - i;
                let (second, missed) = ledger.take(&word, 2, bids[j], ranges[j].clone());
                let (early, still_busy) = ledger.take(&word, 3, missed, a..ab);
                ledger.give_back(3, early);
                let stale = first.won;
                ledger.give_back(1, first);
                let (retry, _) = ledger.take(&word, 4, still_busy, a..ab);
                ledger.give_back(2, second);
                if a < ab {
                    // Either wrong clear would erase the entire later win.
                    let live = word.load(Relaxed);
                    assert_ne!(live, 0);
                    assert_eq!(live & !bids[j], 0);
                    assert_eq!(live & !stale, 0);
                }
                ledger.give_back(4, retry);
            }
        }
    }

    #[test]
    fn losing_the_whole_word_confers_no_release_rights() {
        let word = AtomicU64::new(0);
        let mut ledger = Ledger([None; 64]);
        let (owner, _) = ledger.take(&word, 1, u64::MAX, 0..64);
        let (loser, _) = ledger.take(&word, 2, u64::MAX, 0..64);
        ledger.give_back(2, loser);
        ledger.give_back(1, owner);
    }

    #[test]
    fn crossing_rank_zero_still_takes_one_claim() {
        let installed = ends(&PLASTIC, 10);
        let partition = morph::partition::Partition::from_ends(&installed).unwrap();
        let bids = circle(requests(installed));
        for i in 0..3 {
            for j in [(i + 1) % 3, (i + 2) % 3] {
                let k = 3 - i - j;
                let word = AtomicU64::new(0);
                let (first, _) = claim(&word, bids[i]);
                let (second, _) = claim(&word, bids[j]);
                let (third, retry) = claim(&word, bids[k]);
                assert_eq!(third.won, 0);
                third.release();
                for rank in 0..partition.total() {
                    let cell = partition.locate(rank).unwrap().0;
                    let taken_first = cell == i || cell == (i + 1) % 3;
                    assert_eq!(first.won >> rank & 1 != 0, taken_first);
                    assert_eq!(second.won >> rank & 1 != 0, !taken_first);
                    assert_eq!(retry >> rank & 1 != 0, cell == k || cell == (k + 1) % 3);
                }
                first.release();
                second.release();
            }
        }
    }

    #[test]
    fn partial_reports_match_all_orders_of_three_bids_on_three_ranks() {
        let orders = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        for layout in 0_u64..512 {
            let bids: [u64; 3] = std::array::from_fn(|i| (layout >> (3 * i)) & 7);
            for labels in 0_usize..64 {
                // Two bits per rank: a winner or 3 for unreported.
                let mut reports = [0; 3];
                for rank in 0..3 {
                    if let Some(mask) = reports.get_mut((labels >> (2 * rank)) & 3) {
                        *mask |= 1 << rank;
                    }
                }
                if (0..3).any(|i| reports[i] & !bids[i] != 0) {
                    continue;
                }
                let possible = orders.iter().any(|order| {
                    (0..3).all(|rank| {
                        let bit = 1 << rank;
                        let winner = reports.iter().position(|r| r & bit != 0);
                        winner.is_none()
                            || winner == order.iter().copied().find(|&i| bids[i] & bit != 0)
                    })
                });
                let result = claim_order(bids, reports);
                assert_eq!(result.is_ok(), possible, "{bids:?} {reports:?}");
                match result {
                    Ok(order) => {
                        assert!(orders.contains(&order));
                        let won = replay(bids, order);
                        assert!((0..3).all(|i| reports[i] & !won[i] == 0));
                    }
                    Err(blocked) => {
                        // Each named rank points to another blocked actor.
                        assert_ne!(blocked, [0; 3]);
                        for (i, &ranks) in blocked.iter().enumerate() {
                            assert_eq!(ranks & !bids[i], 0);
                            for rank in 0..3 {
                                if ranks & (1 << rank) != 0 {
                                    let j =
                                        reports.iter().position(|r| r & (1 << rank) != 0).unwrap();
                                    assert_ne!(i, j);
                                    assert_ne!(blocked[j], 0);
                                }
                            }
                        }
                        // Only 101 skips a rank on this line.
                        if !bids.contains(&0b101) {
                            assert!((0..3).any(|i| (0..i).any(|j| {
                                blocked[i] & reports[j] != 0 && blocked[j] & reports[i] != 0
                            })));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn two_of_eight_whole_cell_awards_close_a_cycle_across_the_seam() {
        let [ab, bc] = requests(ends(&PLASTIC, 10));
        let bids = circle([ab, bc]);
        let cells = [ab & !bc, ab & bc, bc & !ab];
        for choices in 0..8 {
            let mut reports = [0; 3];
            for (i, cell) in cells.into_iter().enumerate() {
                let winner = if choices & (1 << i) == 0 {
                    i
                } else {
                    (i + 2) % 3
                };
                reports[winner] |= cell;
            }
            let result = claim_order(bids, reports);
            if choices != 0 && choices != 7 {
                assert_eq!(replay(bids, result.unwrap()), reports);
                continue;
            }
            let blocked = result.unwrap_err();
            for i in 0..3 {
                let j = (i + 1) % 3;
                assert_ne!(blocked[i] & reports[j] != 0, blocked[j] & reports[i] != 0);
                let mut partial = reports;
                let missing = std::mem::take(&mut partial[i]);
                let won = replay(bids, claim_order(bids, partial).unwrap());
                assert!((0..3).all(|k| partial[k] & !won[k] == 0));
                assert_eq!(won[i] & missing, 0);
            }
        }
    }

    #[test]
    fn both_flanks_proceed_and_one_worker_wins_the_entire_middle() {
        let [left, right] = requests(ends(&PLASTIC, 64));
        let word = AtomicU64::new(0);
        let start = Barrier::new(2);
        let race = |request| {
            start.wait();
            claim(&word, request)
        };
        let ((l, lm), (r, rm)) = thread::scope(|s| {
            let other = s.spawn(|| race(right));
            (race(left), other.join().unwrap())
        });
        assert_eq!(l.won | r.won, u64::MAX);
        assert_eq!(l.won & r.won, 0);
        let middle = left & right;
        assert!((lm, rm) == (0, middle) || (lm, rm) == (middle, 0));
        assert_eq!((l.won, r.won), (left ^ lm, right ^ rm));
        l.release();
        assert_eq!(word.load(Relaxed), r.won);
        r.release();
        assert_eq!(word.load(Relaxed), 0);
    }
}
