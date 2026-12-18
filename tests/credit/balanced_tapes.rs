//! Actual service and restoration are path constraints, not report counts.
use super::{Issuer, N, Reader};
use std::collections::HashMap;

const GRANTS: usize = 13;
const QUOTA: usize = GRANTS / 2;

fn choose(r: usize, k: usize) -> usize {
    if k > r {
        return 0;
    }
    (1..=k.min(r - k)).fold(1, |n, i| n * (r + 1 - i) / i)
}

// The bottom `miss` candidates get B. If fewer high spent candidates
// arrive, delete them at the top, keeping the split in the same place.
#[derive(Clone, Copy)]
struct Split {
    spent: usize,
    miss: usize,
}

type Layer = Vec<Vec<Split>>; // [clean A quota][clean count]; absent means impossible

fn extend(prev: &Layer, k: usize, c: usize) -> Option<Split> {
    let left = prev.len() - 1; // steps after this payment
    let honest = choose(left, k);
    let mut best = None;
    // Every clean cell gets B; divide the spent cells between both reports.
    if let Some(b) = prev[k].get(c)
        && honest >= c
    {
        best = Some(Split {
            spent: b.spent + honest - c,
            miss: c + b.spent,
        });
    }
    if k == 0 {
        return best;
    }
    // j clean and all spent get A. A reported B reflects the new low spent block.
    for (j, a) in prev[k - 1].iter().enumerate().take(c + 1).skip(1) {
        let miss = c - j;
        if let Some(b) = prev[left - k].get(miss)
            && b.spent >= j
            && a.spent >= miss
        {
            let spent = a.spent - miss;
            if best.is_none_or(|old| old.spent < spent) {
                best = Some(Split { spent, miss });
            }
        }
    }
    best
}

fn plans(limit: usize) -> Vec<Layer> {
    let mut layers = Vec::with_capacity(limit + 1);
    for r in 0..=limit {
        let mut layer = Vec::with_capacity(r + 1);
        for k in 0..r {
            let mut row = vec![Split {
                spent: choose(r, k + 1),
                miss: choose(r - 1, k + 1),
            }];
            while let Some(split) = extend(&layers[r - 1], k, row.len()) {
                row.push(split);
            }
            layer.push(row);
        }
        // k = r forces all A: no high spent, at most one clean. Includes r = 0.
        layer.push(vec![Split { spent: 0, miss: 0 }; 2]);
        layers.push(layer);
    }
    layers
}

fn offer(reader: Reader, remaining: usize, plans: &Layer) -> usize {
    let r = plans.len() - 1;
    let c = reader.clean.count_ones() as usize;
    let reversed = c != 0 && reader.live.trailing_zeros() < reader.clean.trailing_zeros();
    let (mut live, clean, due) = if reversed {
        (
            reader.live.reverse_bits(),
            reader.clean.reverse_bits(),
            r * N - remaining,
        )
    } else {
        (reader.live, reader.clean, remaining)
    };
    let need = |mask: u128| (due + mask.trailing_zeros() as usize) / N;
    let miss = if c == 0 {
        choose(r - 1, need(live))
    } else {
        let split = plans[need(clean)][c];
        assert!(live.count_ones() as usize <= c + split.spent);
        split.miss
    };
    // Cut just before the first A, clipping to what the remaining grants can pay.
    for _ in 0..miss.min(live.count_ones() as usize) {
        live &= live - 1;
    }
    let p = (N - live.trailing_zeros() as usize).clamp(due.saturating_sub((r - 1) * N), N.min(due));
    if reversed { N - p } else { p }
}

#[test]
fn balanced_return_restores_every_word_and_pays_six_of_thirteen() {
    let table = plans(GRANTS);
    for opening in 0..N {
        for lie in 0..=GRANTS {
            let mut issuer = Issuer::new(N, opening, lie);
            let mut reader = Reader::new(N);
            let mut remaining = QUOTA * N;
            for layer in table[1..].iter().rev() {
                let p = offer(reader, remaining, layer);
                reader.receive(p, issuer.grant(p));
                remaining -= p;
            }
            assert_eq!(reader.identified(), opening);
            assert_eq!(
                (remaining, issuer.grants, issuer.paid_a),
                (0, GRANTS, QUOTA)
            );
            issuer.assert_returned();
        }
    }
}

#[test]
fn balanced_capacity_beats_neither_order_nor_quota_by_counting_words() {
    let table = plans(GRANTS);
    for (r, k, exact, bound) in [(11, 5, 56, 66), (12, 6, 106, 132), (13, 6, 180, 214)] {
        assert_eq!(choose(r, k) / (1 + k.max(r - k)), bound);
        assert_eq!(table[r][k].len() - 1, exact);
    }
    for (r, layer) in table[..GRANTS].iter().enumerate() {
        for (k, row) in layer.iter().enumerate() {
            assert!(row.len() <= N, "{r} grants, {k} actual A wins");
        }
    }
}

// Independent small game. Try every legal numerator and physically advance
// each live residue for both reports. No reflection, order or capacity bounds.
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct Game {
    r: usize,
    due: usize,
    clean: usize,
    spent: usize,
}

impl Game {
    fn wins(self, n: usize, memo: &mut HashMap<Game, bool>) -> bool {
        if self.r == 0 {
            return self.due == 0 && (self.clean | self.spent).count_ones() <= 1;
        }
        if let Some(&answer) = memo.get(&self) {
            return answer;
        }
        let r = self.r - 1;
        let win = (0..=n).any(|p| {
            if p > self.due || self.due - p > r * n {
                return false;
            }
            let mut child = [Game {
                r,
                due: self.due - p,
                clean: 0,
                spent: 0,
            }; 2];
            for u in 0..n {
                let winner = (u + p) / n;
                let next = 1 << ((u + p) % n);
                if self.clean & (1 << u) != 0 {
                    child[winner].clean |= next;
                    child[1 - winner].spent |= next;
                } else if self.spent & (1 << u) != 0 {
                    child[winner].spent |= next;
                }
            }
            child.into_iter().all(|g| g.wins(n, memo))
        });
        memo.insert(self, win);
        win
    }
}

#[test]
fn balanced_plans_match_exhaustive_physical_grants() {
    let table = plans(7);
    for n in 1..=7 {
        let mut memo = HashMap::new();
        let all = (1 << n) - 1;
        for (r, layer) in table.iter().enumerate() {
            for (k, row) in layer.iter().enumerate() {
                let game = Game {
                    r,
                    due: k * n,
                    clean: all,
                    spent: 0,
                };
                assert_eq!(game.wins(n, &mut memo), n < row.len(), "{n} {r} {k}");
                let honest = Game {
                    clean: 0,
                    spent: all,
                    ..game
                };
                assert_eq!(honest.wins(n, &mut memo), n <= choose(r, k));
                // Move the entitlement boundary through every mixed population.
                if k < r {
                    for c in 1..n {
                        let clean = (1 << c) - 1;
                        let mixed = Game {
                            r,
                            due: k * n + n - c,
                            clean,
                            spent: all ^ clean,
                        };
                        assert_eq!(
                            mixed.wins(n, &mut memo),
                            row.get(c).is_some_and(|s| s.spent >= n - c)
                        );
                    }
                }
            }
        }
    }
}
