//! The phase and the selected edge are public. Only the opening rank is saved.
use morph::credit::{Credit, Share};

const WORD: i128 = 1 << 64;
type Edges<'a, const V: usize> = [&'a [(usize, i128)]; V];

struct Counter<const V: usize> {
    potential: [i128; V],
    cuts: Vec<i128>,
    period: i128,
    states: i128,
}

impl<const V: usize> Counter<V> {
    fn new(d: i128, graph: Edges<'_, V>) -> Self {
        // Any directed paths out of phase zero suffice. The fixtures using
        // this constructor are strongly connected; the fork is referee-only.
        let mut paths = [None; V];
        paths[0] = Some(0);
        let mut work = vec![0];
        while let Some(i) = work.pop() {
            for &(j, w) in graph[i] {
                if paths[j].is_none() {
                    paths[j] = Some((paths[i].unwrap() + w) % d);
                    work.push(j);
                }
            }
        }
        let potential = paths.map(Option::unwrap);
        let mut period = d;
        for (i, edges) in graph.iter().enumerate() {
            for &(j, w) in *edges {
                let mut delta = (potential[i] + w - potential[j]).abs();
                while delta != 0 {
                    (period, delta) = (delta, period % delta);
                }
            }
        }
        let mut cuts = potential.map(|a| (-a).rem_euclid(period)).to_vec();
        cuts.sort_unstable();
        cuts.dedup();
        let states = cuts.len() as i128 * (d / period);
        Self {
            potential,
            cuts,
            period,
            states,
        }
    }

    // Index the last cut <= x in the periodic lift, including negative x.
    fn predecessor(&self, x: i128) -> i128 {
        let within = x.rem_euclid(self.period);
        x.div_euclid(self.period) * self.cuts.len() as i128
            + self.cuts.partition_point(|&cut| cut <= within) as i128
            - 1
    }

    fn rank(&self, phase: usize, word: i128) -> i128 {
        let origin = -self.potential[phase];
        self.predecessor(origin + word) - self.predecessor(origin)
    }

    fn grant(&self, saved: i128, increment: i128) -> (u64, i128) {
        let sum = saved + increment;
        ((sum / self.states) as u64, sum % self.states)
    }
}

// Independent full-state referee, only on small dyadic grids. Label each
// word by the earliest opening with the same winners and successor labels.
fn refine<const V: usize>(d: usize, graph: Edges<'_, V>) -> [Vec<usize>; V] {
    let scale = WORD / d as i128;
    let table = graph.map(|edges| {
        edges
            .iter()
            .map(|&(j, w)| {
                let share = Share::of(w as u64, d as u64 - w as u64).unwrap();
                let steps = (0..d)
                    .map(|b| {
                        let (win, next) =
                            Credit::from_bits((b as i128 * scale) as u64).grant(1, share);
                        (win, (i128::from(next.bits()) / scale) as usize)
                    })
                    .collect::<Vec<_>>();
                (j, steps)
            })
            .collect::<Vec<_>>()
    });
    let mut labels = std::array::from_fn(|_| vec![0; d]);
    let mut next = labels.clone();
    loop {
        for (i, edges) in table.iter().enumerate() {
            for b in 0..d {
                next[i][b] = (0..b)
                    .find(|&a| {
                        edges.iter().all(|(j, steps)| {
                            let (pa, ca) = steps[a];
                            let (pb, cb) = steps[b];
                            pa == pb && labels[*j][ca] == labels[*j][cb]
                        })
                    })
                    .unwrap_or(b);
            }
        }
        if next == labels {
            return labels;
        }
        std::mem::swap(&mut labels, &mut next);
    }
}

fn check<const V: usize>(d: i128, graph: Edges<'_, V>) -> i128 {
    let counter = Counter::new(d, graph);
    let classes = refine(d as usize, graph);
    for (i, edges) in graph.iter().enumerate() {
        let mut start = 0;
        let mut rank = 0;
        for b in 0..d {
            if counter.rank(i, b) != rank {
                rank += 1;
                start = b;
            }
            assert_eq!(counter.rank(i, b), rank);
            assert_eq!(classes[i][b as usize], start as usize);
        }
        assert_eq!(rank + 1, counter.states);
        for &(j, w) in *edges {
            let increment = counter.rank(j, w);
            for b in 0..d {
                let actual = counter.grant(counter.rank(i, b), increment);
                assert_eq!(actual, (((b + w) / d) as u64, counter.rank(j, (b + w) % d)));
            }
        }
    }
    counter.states
}

#[test]
fn phase_rank_matches_all_winners_and_successors() {
    for d in [2, 4, 8] {
        for a in 0..=d {
            for b in 0..=d {
                for c in 0..=d {
                    check(d, [&[(1, a), (2, b)], &[(0, d - a), (2, c)], &[(0, d - b)]]);
                }
            }
        }
    }
    // Two uneven periods: the root cuts within each eighth are 0,5,7.
    assert_eq!(
        check(16, [&[(1, 1), (2, 3)], &[(0, 15), (2, 10)], &[(0, 13)]]),
        6
    );
    assert_eq!(check(16, [&[(0, 0), (0, 4), (0, 12), (0, 16)]]), 4);
    let fork = refine(4, [&[(1, 1), (2, 2)], &[(1, 0)], &[(2, 0)]]);
    assert_eq!(fork, [vec![0, 0, 2, 3], vec![0; 4], vec![0; 4]]);
}

#[test]
fn phase_rank_alternating_thirds() {
    let out = Share::of(1, 2).unwrap();
    let p = out.numerator() as i128;
    let complement = Share::of((WORD - p) as u64, p as u64).unwrap();
    let independent = Share::of(2, 1).unwrap();
    assert_eq!(complement.numerator(), independent.numerator() + 1);
    let alternating =
        |back: Share| Counter::new(WORD, [&[(1, p)], &[(0, back.numerator() as i128)]]);
    let old = alternating(complement);
    let new = alternating(independent);
    assert_eq!((old.states, new.states), (2, WORD));
    assert_eq!(old.rank(0, 0), old.rank(0, 1));
    assert_ne!(new.rank(0, 0), new.rank(0, 1));

    let replay = |counter: &Counter<2>, back: Share, b: i128| {
        let mut credit = Credit::from_bits(b as u64);
        let mut rank = counter.rank(0, b);
        [(1, out), (0, back)].map(|(j, share)| {
            let increment = counter.rank(j, share.numerator() as i128);
            let (winner, next) = credit.grant(1, share);
            let step = counter.grant(rank, increment);
            assert_eq!(step, (winner, counter.rank(j, i128::from(next.bits()))));
            credit = next;
            rank = step.1;
            winner
        })
    };
    for b in [0, 1, WORD - p - 1, WORD - p, WORD - 1] {
        let first = u64::from(b >= WORD - p);
        assert_eq!(replay(&old, complement, b), [first, 1 - first]);
        assert_eq!(
            replay(&new, independent, b),
            [first, u64::from(b > 0) - first]
        );
    }
}
