//! One false report; offers and the issuer's credit stay intact.
use super::{Credit, cell_width, grid_share};

#[path = "balanced_tapes.rs"]
mod balanced_tapes;

const N: usize = 128;
const FIRST: usize = 16;
const ADVANCE: usize = 3 * N / FIRST;
const PAUSED: usize = 31;
const ADAPTIVE: usize = 11;
const SMALL: usize = 16;

#[derive(Clone, Copy)]
struct Reader {
    n: usize,
    offset: usize,
    live: u128,
    clean: u128,
}

impl Reader {
    fn new(n: usize) -> Self {
        let all = u128::MAX >> (128 - n);
        Self {
            n,
            offset: 0,
            live: all,
            clean: all,
        }
    }

    fn receive(&mut self, p: usize, report: bool) {
        let a = if p == 0 { 0 } else { u128::MAX << (self.n - p) };
        let matching = if report { a } else { !a };
        let shift = |bits| {
            let p = p % self.n;
            if p == 0 {
                bits
            } else {
                ((bits << p) | (bits >> (self.n - p))) & (u128::MAX >> (128 - self.n))
            }
        };
        self.live = shift(self.clean | (self.live & matching));
        self.clean = shift(self.clean & matching);
        self.offset = (self.offset + p) % self.n;
    }

    fn offer(self, remaining: usize) -> usize {
        // The common base of #clean cancels in the two reply weights.
        // Only after a live cell can the prefix weight change.
        let extra = remaining - 1;
        let total = extra * self.clean.count_ones() as usize
            + (self.live ^ self.clean).count_ones() as usize;
        let (mut cut, mut weight, mut best) = (0, 0, total);
        let mut pending = self.live;
        while pending != 0 {
            let x = pending.trailing_zeros() as usize;
            pending &= pending - 1;
            weight += if self.clean & (1 << x) != 0 { extra } else { 1 };
            let gap = total.abs_diff(2 * weight);
            if gap < best {
                (cut, best) = (x + 1, gap);
            }
        }
        self.n - cut
    }

    fn identified(self) -> usize {
        assert_eq!(self.live.count_ones(), 1);
        (self.live.trailing_zeros() as usize + self.n - self.offset) % self.n
    }
}

struct Issuer {
    word: [Credit; 2],
    original: [u64; 2],
    n: usize,
    opening: usize,
    sum: usize,
    paid_a: usize,
    grants: usize,
    lie_at: usize, // zero means no lie, otherwise one-based
}

impl Issuer {
    fn new(n: usize, opening: usize, lie_at: usize) -> Self {
        let width = cell_width(n);
        let original = [0, width - 1].map(|lo| opening as u64 * width + lo);
        Self {
            word: original.map(Credit::from_bits),
            original,
            n,
            opening,
            sum: 0,
            paid_a: 0,
            grants: 0,
            lie_at,
        }
    }

    fn grant(&mut self, p: usize) -> bool {
        let share = grid_share(self.n, p);
        let [(a, low), (b, high)] = self.word.map(|word| word.grant(1, share));
        self.word = [low, high];
        self.sum += p;
        self.grants += 1;
        self.paid_a += a as usize;
        // Independent cumulative divmod model on both edges of the opening cell.
        let (x, n) = (self.opening + self.sum, self.n);
        let width = cell_width(n);
        let base = (x % n) as u64 * width;
        assert_eq!(self.paid_a, x / n);
        assert_eq!(a, b);
        assert_eq!(self.word.map(Credit::bits), [base, base + (width - 1)]);
        (a == 1) ^ (self.grants == self.lie_at)
    }

    fn assert_returned(&self) {
        assert_eq!(self.word.map(Credit::bits), self.original);
    }
}

// The wrap gap contains cut zero. Every other gap is represented by the
// opening on its right. A closed circuit pays one A per ascent of these cuts.
fn circuit(out: &mut Vec<usize>, gaps: &[usize], a: usize) {
    let mut previous = 0;
    for &next in gaps[1..a].iter().chain(gaps[a..].iter().rev()).chain(&[0]) {
        out.push((previous + N - next) % N);
        previous = next;
    }
}

fn last_list(reader: Reader, returning: bool) -> Vec<usize> {
    let mut bits = reader.live;
    bits &= bits - 1;
    let mut gaps = vec![0];
    while bits != 0 {
        gaps.push(bits.trailing_zeros() as usize);
        bits &= bits - 1;
    }
    let c = reader.clean.count_ones();
    let mut list = Vec::with_capacity(FIRST);
    match (returning, c, gaps.len()) {
        (false, 8, 8) => {
            circuit(&mut list, &gaps, 8);
            circuit(&mut list, &gaps, 8);
        }
        (false, 0, 8 | 16) => circuit(&mut list, &gaps, gaps.len()),
        (true, 8, 8) => {
            circuit(&mut list, &gaps, 6);
            circuit(&mut list, &gaps, 7);
        }
        (true, 0, 16) => circuit(&mut list, &gaps, 13),
        (true, 0, 8) => {
            circuit(&mut list, &gaps, 7);
            list.extend([N; 6]);
        }
        shape => panic!("unexpected first-list survivors: {shape:?}"),
    }
    if !returning {
        list.pop();
    }
    list.resize(FIRST - usize::from(!returning), 0);
    list
}

#[test]
fn one_pause_identifies_every_opening_and_can_return_with_balanced_service() {
    for returning in [false, true] {
        let grants = PAUSED + usize::from(returning);
        for opening in 0..N {
            for lie in 0..=grants {
                let mut issuer = Issuer::new(N, opening, lie);
                let mut reader = Reader::new(N);
                for _ in 0..FIRST {
                    reader.receive(ADVANCE, issuer.grant(ADVANCE));
                }
                issuer.assert_returned();
                assert_eq!(issuer.paid_a, 3);
                for p in last_list(reader, returning) {
                    reader.receive(p, issuer.grant(p));
                }
                assert_eq!(issuer.grants, grants);
                assert_eq!(reader.identified(), opening);
                if returning {
                    issuer.assert_returned();
                    assert_eq!(issuer.paid_a, grants / 2);
                }
            }
        }
    }
}

#[test]
fn adaptive_reads_can_return_exact_credit_without_balancing_service() {
    for (n, reads, returning) in [(N, ADAPTIVE, false), (N, ADAPTIVE, true), (SMALL, 8, false)] {
        let mut actual_service = 0u16;
        for opening in 0..n {
            for lie in 0..=reads + usize::from(returning) {
                let mut issuer = Issuer::new(n, opening, lie);
                let mut reader = Reader::new(n);
                for remaining in (1..=reads).rev() {
                    // Preserve the fixed bill even after identification.
                    let p = if reader.live.count_ones() == 1 {
                        0
                    } else {
                        reader.offer(remaining)
                    };
                    reader.receive(p, issuer.grant(p));
                }
                assert_eq!(reader.identified(), opening);
                if returning {
                    issuer.grant((n - reader.offset) % n);
                    issuer.assert_returned();
                    assert_eq!(issuer.grants, reads + 1);
                    actual_service |= 1 << issuer.paid_a;
                }
            }
        }
        if returning {
            assert!(actual_service.count_ones() > 1);
        }
    }
}

#[test]
fn smaller_paused_budgets_fail_at_the_new_cut() {
    for returning in [false, true] {
        let budget = PAUSED - 1 + usize::from(returning);
        for first in 0..=budget {
            let later = budget - first;
            let run = ((later + usize::from(!returning)) / 2).max(1);
            assert_eq!((first + 1) * run >= N, first == FIRST - 1);
        }
        // New last cut: adjacent runs have 8 clean and 8 spent openings.
        let clean: [bool; 16] = std::array::from_fn(|i| i < 8);
        let degrees = std::array::from_fn::<_, 16, _>(|i| {
            1 + usize::from(clean[i]) + usize::from(clean[(i + 1) % 16])
        });
        assert_eq!(degrees.iter().sum::<usize>(), 32);
        assert_eq!(degrees.iter().filter(|&&d| d % 2 != 0).count(), 14);
    }
}

#[test]
fn the_sixteen_cell_sphere_bound_cannot_split_the_second_prefix() {
    let initial = Reader::new(SMALL);
    let weight = |reader: Reader, left| reader.live.count_ones() + left * reader.clean.count_ones();
    for p in 0..=SMALL {
        for report in [false, true] {
            let mut first = initial;
            first.receive(p, report);
            if p != SMALL / 2 {
                // A complementary reply has the opposite change in weight.
                assert_ne!(weight(first, 6), 64);
                continue;
            }
            assert_eq!(weight(first, 6), 64);
            for p in 0..=SMALL {
                let mut second = first;
                second.receive(p, false);
                assert_ne!(weight(second, 5), 32);
            }
        }
    }
}
