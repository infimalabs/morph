use morph::credit::{Credit, Share};
use std::collections::BTreeMap;

const WORD: u128 = 1 << 64;

#[derive(Clone, Copy)]
struct Policy {
    d: u128,
    offers: [u64; 2],
}

#[derive(Clone, Copy)]
struct Phase {
    active: usize,
    back: bool,
    rights: u64,
}

impl Phase {
    fn start(rights: u64) -> Self {
        Self {
            active: 0,
            back: false,
            rights,
        }
    }
}

// Sum floor((a*i+b)/m) for i=0..n. After removing whole multiples,
// exchange the roles of the slope and divisor (Euclid's algorithm).
fn floor_sum(mut n: u128, mut m: u128, mut a: u128, mut b: u128) -> u128 {
    let mut sum = 0;
    loop {
        sum += n * (n - 1) / 2 * (a / m) + n * (b / m);
        a %= m;
        b %= m;
        let top = a * n + b;
        if top < m {
            return sum;
        }
        (n, b) = (top / m, top % m);
        std::mem::swap(&mut a, &mut m);
    }
}

struct Cuts {
    d: u128,
    n: u128,
    step: u128,
    starts: [u128; 2],
}

impl Cuts {
    fn new(policy: Policy, phase: Phase) -> Self {
        let d = policy.d;
        let a = i128::from(policy.offers[phase.active]);
        let b = i128::from(policy.offers[1 - phase.active]);
        let delta = a - b;
        let step = (-delta).rem_euclid(d as i128) as u128;
        let g = if step == 0 {
            d
        } else {
            1 << step.trailing_zeros()
        };
        let period = d / g;
        let n = (u128::from(phase.rights) + 1).min(period);
        let origin = i128::from(phase.back) * a;
        let mut starts = std::array::from_fn(|back| {
            let first = (i128::from(phase.rights) + back as i128) / 2;
            (origin - back as i128 * a + delta * first).rem_euclid(d as i128) as u128
        });
        let step = if n == period {
            starts = starts.map(|s| s % g);
            g
        } else {
            step
        };
        Self { d, n, step, starts }
    }

    fn len(&self) -> u128 {
        2 * self.n
    }

    fn rank(&self, opening: u128) -> u128 {
        let end = opening + 1;
        let count = |start| {
            self.n + floor_sum(self.n, self.d, self.step, start)
                - floor_sum(self.n, self.d, self.step, start + self.d - end)
        };
        count(self.starts[0]) + count(self.starts[1]) - 1 // zero is always a cut
    }

    fn representative(&self, rank: u128) -> u128 {
        let (mut lo, mut hi) = (0, self.d - 1);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.rank(mid) < rank {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

impl Policy {
    fn step(self, mut phase: Phase, opening: u128, switch: bool) -> (u64, u128, Phase) {
        if switch {
            phase.rights -= 1;
            phase.active ^= 1;
        }
        let a = u128::from(self.offers[phase.active]);
        let (a, b) = if phase.back {
            (self.d - a, a)
        } else {
            (a, self.d - a)
        };
        let share = Share::of(a as u64, b as u64).unwrap();
        let scale = WORD / self.d;
        let (paid, word) = Credit::from_bits((opening * scale) as u64).grant(1, share);
        phase.back = !phase.back;
        (paid, u128::from(word.bits()) / scale, phase)
    }
}

fn index(phase: Phase, word: u128, d: u128) -> usize {
    let block = (2 * phase.rights as usize + phase.active) * 2 + usize::from(phase.back);
    block * d as usize + word as usize
}

fn phases(s: u64) -> impl Iterator<Item = Phase> {
    (0..=s).flat_map(|rights| {
        (0..2).flat_map(move |active| {
            [false, true].map(|back| Phase {
                active,
                back,
                rights,
            })
        })
    })
}

fn allowed(phase: Phase, pair_boundary: bool) -> bool {
    phase.rights > 0 && (!pair_boundary || !phase.back)
}

// Independent oracle: enumerate the native transition table, then refine
// its output equivalence, never inspecting a prefix cut.
fn refine(policy: Policy, s: u64, pair_boundary: bool) -> Vec<usize> {
    let mut table = Vec::new();
    for phase in phases(s) {
        for word in 0..policy.d {
            let edge = |switch| {
                let (paid, next, public) = policy.step(phase, word, switch);
                (paid, index(public, next, policy.d))
            };
            table.push([
                Some(edge(false)),
                allowed(phase, pair_boundary).then(|| edge(true)),
            ]);
        }
    }
    let mut classes = vec![0; table.len()];
    loop {
        let mut labels = BTreeMap::new();
        let next: Vec<_> = table
            .iter()
            .enumerate()
            .map(|(i, edges)| {
                let signature = (
                    classes[i],
                    edges.map(|edge| edge.map(|(p, j)| (p, classes[j]))),
                );
                let fresh = labels.len();
                *labels.entry(signature).or_insert(fresh)
            })
            .collect();
        if next == classes {
            return classes;
        }
        classes = next;
    }
}

#[test]
fn switch_budget_matches_every_small_native_transition() {
    for d in [4, 8, 16] {
        for p in (1..d).step_by(2) {
            for q in (1..d).step_by(2) {
                let policy = Policy {
                    d: u128::from(d),
                    offers: [p, q],
                };
                let s = d / 2;
                let classes = refine(policy, s, false);
                for phase in phases(s) {
                    let cuts = Cuts::new(policy, phase);
                    let row = |x| classes[index(phase, x, policy.d)];
                    for x in 0..policy.d {
                        let rank = cuts.rank(x);
                        for y in 0..x {
                            assert_eq!(rank == cuts.rank(y), row(x) == row(y));
                        }
                        let saved = cuts.representative(rank);
                        assert!(saved <= x);
                        assert_eq!(row(saved), row(x));
                        for switch in [false, true] {
                            if switch && !allowed(phase, false) {
                                continue;
                            }
                            let (pay_x, next_x, next_phase) = policy.step(phase, x, switch);
                            let (pay_saved, next_saved, _) = policy.step(phase, saved, switch);
                            let next_cuts = Cuts::new(policy, next_phase);
                            assert_eq!(pay_x, pay_saved);
                            assert_eq!(next_cuts.rank(next_x), next_cuts.rank(next_saved));
                        }
                    }
                    assert_eq!(cuts.rank(policy.d - 1) + 1, cuts.len());
                }
            }
        }
    }
}

#[test]
fn switch_budget_needs_mid_pair_rights_to_separate_new_openings() {
    let policy = Policy {
        d: 8,
        offers: [1, 3],
    };
    assert_eq!(
        [0, 1, 2, 3].map(|s| Cuts::new(policy, Phase::start(s)).len()),
        [2, 4, 6, 8]
    );
    let grants = |mut word, mut phase, switches: [bool; 2]| {
        switches.map(|switch| {
            let (paid, next, public) = policy.step(phase, word, switch);
            (word, phase) = (next, public);
            paid
        })
    };
    assert_eq!(
        [1, 2].map(|x| grants(x, Phase::start(0), [false; 2])),
        [[0, 1]; 2]
    );
    assert_eq!(
        [1, 2].map(|x| grants(x, Phase::start(1), [false, true])),
        [[0, 0], [0, 1]]
    );
    for (offers, expected) in [([1, 3], 3), ([1, 1], 2)] {
        let policy = Policy { d: 8, offers };
        let labels = refine(policy, 6, true);
        for phase in phases(6) {
            let mut row = (0..8)
                .map(|x| labels[index(phase, x, 8)])
                .collect::<Vec<_>>();
            row.sort_unstable();
            row.dedup();
            let count = if phase.rights == 0 { 2 } else { expected };
            assert_eq!(row.len(), count);
        }
    }
}

#[test]
fn switch_budget_counts_and_restores_at_full_word_saturation() {
    let policy = Policy {
        d: WORD,
        offers: [1, 3],
    };
    let period = 1_u64 << 63;
    let almost = Cuts::new(policy, Phase::start(period - 2));
    assert_eq!(almost.len(), WORD - 2);
    assert_eq!(almost.rank(WORD - 1), WORD - 3);
    for phase in [
        Phase::start(period - 1),
        Phase {
            active: 1,
            back: true,
            rights: u64::MAX,
        },
    ] {
        let cuts = Cuts::new(policy, phase);
        assert_eq!(cuts.len(), WORD);
        for x in [0, 1, WORD / 2, WORD - 2, WORD - 1] {
            assert_eq!(cuts.rank(x), x);
            assert_eq!(cuts.representative(x), x);
        }
    }
    let same = Policy {
        d: WORD,
        offers: [1, 1],
    };
    assert_eq!(Cuts::new(same, Phase::start(u64::MAX)).len(), 2);
}
