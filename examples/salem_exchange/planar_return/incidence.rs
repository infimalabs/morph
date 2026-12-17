//! Simultaneous contacts, not just compatible pairs, in the first two return domains.
use super::*;
use std::collections::BTreeSet;

// In coordinates local to the marked cell, a neighbour is R_type + shift.
type Tile = (usize, [i128; 3]);
type Hood = (usize, Vec<Tile>);
type Mask = u32;
type Masks = BTreeSet<Mask>;

struct Step {
    next: usize,
    // For each finer tile: its unique coarser tile index and occurrence digit.
    parent: Vec<(usize, usize)>,
}

impl Step {
    fn lift(&self, mut mask: Mask) -> Mask {
        let mut out = 0;
        while mask != 0 {
            out |= 1 << self.parent[mask.trailing_zeros() as usize].0;
            mask &= mask - 1;
        }
        out
    }
}

struct Atlas {
    hoods: Vec<Hood>,
    steps: Vec<Vec<Step>>,
    live: BTreeSet<Contact>,
}

impl Atlas {
    fn new(parts: &Pieces) -> Self {
        let (roots, states, edges) = graph(parts);
        let mut live: BTreeSet<_> = states
            .iter()
            .zip(contact_weights(&edges))
            .filter(|(_, w)| *w > 0)
            .map(|(&s, _)| s)
            .collect();
        let mut hoods = Vec::new();
        for (i, children) in parts.iter().enumerate() {
            // A tile meets itself; any siblings not identical must be handled by
            // the overlap graph too. Check both nontrivial sibling orientations.
            live.insert(Contact(i, i, ZERO.0));
            for &(u, p) in children {
                for &(v, q) in children {
                    assert!((u, p) == (v, q) || live.contains(&Contact(u, v, ((q - p) * X_INV).0)));
                }
            }
            let mut hood = vec![(i, ZERO.0)];
            hood.extend(
                states[..roots]
                    .iter()
                    .filter(|s| s.0 == i && live.contains(s))
                    .map(|s| (s.1, s.2)),
            );
            hood.sort_unstable();
            hoods.push((i, hood));
        }
        let mut ids: BTreeMap<_, _> = hoods.iter().cloned().zip(0..).collect();
        let mut steps = Vec::new();
        while steps.len() < hoods.len() {
            let (i, tiles) = hoods[steps.len()].clone();
            let mut row = Vec::new();
            for &child in &parts[i] {
                let mut children = BTreeMap::new();
                for (idx, &(j, d)) in tiles.iter().enumerate() {
                    for (h, state) in child_contacts(child, Plastic(d), &parts[j]).enumerate() {
                        if live.contains(&state) {
                            assert!(children.insert((state.1, state.2), (idx, h)).is_none());
                        }
                    }
                }
                let hood = (child.0, children.keys().copied().collect());
                let next = *ids.entry(hood.clone()).or_insert_with(|| {
                    hoods.push(hood);
                    hoods.len() - 1
                });
                row.push(Step {
                    next,
                    parent: children.into_values().collect(),
                });
            }
            steps.push(row);
        }
        Self { hoods, steps, live }
    }

    // All subsets containing the marked tile whose members meet pairwise.
    fn cliques(&self, (i, tiles): &Hood) -> Masks {
        assert!(tiles.len() <= Mask::BITS as usize);
        let center = tiles.binary_search(&(*i, ZERO.0)).unwrap();
        let mut sets = vec![1 << center];
        for (k, &(j, d)) in tiles.iter().enumerate() {
            if k == center {
                continue;
            }
            let mut neighbours = 0;
            for (l, &(v, e)) in tiles.iter().enumerate() {
                if self
                    .live
                    .contains(&Contact(j, v, (Plastic(e) - Plastic(d)).0))
                {
                    neighbours |= 1 << l;
                }
            }
            for h in 0..sets.len() {
                let s = sets[h];
                if s & !neighbours == 0 {
                    sets.push(s | 1 << k);
                }
            }
        }
        sets.into_iter().collect()
    }

    fn lifts(&self, g: usize, sets: &[Masks]) -> Masks {
        self.steps[g]
            .iter()
            .flat_map(|step| sets[step.next].iter().map(|&s| step.lift(s)))
            .collect()
    }

    fn complete_stars(&self) -> Vec<Masks> {
        // Greatest fixed point: can ALL marked tiles follow nested children
        // forever? Pairwise contact alone is insufficient for triple points.
        let mut possible: Vec<_> = self.hoods.iter().map(|h| self.cliques(h)).collect();
        let maximal = |sets: &[Masks]| -> Vec<Masks> {
            sets.iter()
                .zip(&self.hoods)
                .map(|(st, (_, tiles))| {
                    st.iter()
                        .copied()
                        .filter(|&s| {
                            !(0..tiles.len())
                                .any(|j| s & (1 << j) == 0 && st.contains(&(s | 1 << j)))
                        })
                        .collect()
                })
                .collect()
        };
        let mut exact = loop {
            let max = maximal(&possible);
            let mut changed = false;
            for (g, st) in possible.iter_mut().enumerate() {
                let images = self.lifts(g, &max);
                let before = st.len();
                st.retain(|s| images.iter().any(|t| s & !t == 0));
                changed |= before != st.len();
            }
            if !changed {
                break max;
            }
        };
        // Maximal realizable intersections are exact. Lift them through all
        // finite prefixes; compactness separates an absent tile in finite depth.
        loop {
            let mut changed = false;
            for g in 0..exact.len() {
                let images = self.lifts(g, &exact);
                let before = exact[g].len();
                exact[g].extend(images);
                changed |= before != exact[g].len();
            }
            if !changed {
                return exact;
            }
        }
    }

    fn census(&self, depth: usize, stars: &[Masks]) -> BTreeSet<Vec<Address>> {
        let mut contacts = BTreeSet::new();
        for mut g in 0..3 {
            let mut labels: Vec<_> = self.hoods[g]
                .1
                .iter()
                .map(|&(i, [m, n, c])| {
                    assert_eq!(m + n, -c);
                    Address {
                        parent: [m, n],
                        root: i,
                        path: 0,
                    }
                })
                .collect();
            for _ in 0..depth {
                // First child is the unique zero-offset occurrence in each piece.
                let step = &self.steps[g][0];
                labels = step
                    .parent
                    .iter()
                    .map(|&(j, h)| Address {
                        path: 2 * labels[j].path + h,
                        ..labels[j]
                    })
                    .collect();
                g = step.next;
            }
            for &s in &stars[g] {
                if s.count_ones() > 1 {
                    let mut list: Vec<_> = labels
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| s & (1 << i) != 0)
                        .map(|(_, a)| *a)
                        .collect();
                    list.sort_unstable();
                    contacts.insert(list);
                }
            }
        }
        contacts
    }
}

#[derive(Clone, Copy, Ord, PartialOrd, Eq, PartialEq)]
struct Address {
    parent: [i128; 2],
    root: usize,
    path: usize,
}

// Membership of -d in R_j: pull it back through every possible child. An
// infinite bounded path is necessary and sufficient by contraction. Marking
// an active DFS vertex true detects a cycle; the real and complex bounds are
// the same finiteness argument as in the overlap graph.
fn member(j: usize, x: Plastic, parts: &Pieces, memo: &mut BTreeMap<Tile, bool>) -> bool {
    if !in_range(x) {
        return false;
    }
    let key = (j, x.0);
    if let Some(&answer) = memo.get(&key) {
        return answer;
    }
    memo.insert(key, true);
    let answer = parts[j]
        .iter()
        .any(|&(v, q)| member(v, (x - q) * X_INV, parts, memo));
    memo.insert(key, answer);
    answer
}

#[test]
fn twice_folded_incidence() {
    let parts = pieces();
    let atlas = Atlas::new(&parts);
    let stars = atlas.complete_stars();
    for (depth, expected) in [(1, [[2, 3], [241, 85]]), (2, [[4, 3], [218, 80]])] {
        let mut counts = [[0; 2]; 2];
        let mut junction = false;
        for list in atlas.census(depth, &stars) {
            let outside = list.iter().any(|a| a.parent != [0, 0]);
            let tie = list
                .iter()
                .filter(|a| a.parent == [0, 0] && a.path == 0)
                .count()
                > 1;
            counts[usize::from(outside)][usize::from(tie)] += 1;
            junction |= outside && list.iter().filter(|a| a.parent == [0, 0]).count() >= 2;
        }
        println!(
            "depth {depth}: [internal, exterior] by [one return piece, tied return pieces]: {counts:?}"
        );
        assert!(junction);
        assert_eq!(counts, expected);
    }

    let mut origin = Vec::new();
    let mut memo = BTreeMap::new();
    for m in -35..=35 {
        for n in -35..=35 {
            for j in 0..3 {
                if member(j, Plastic([-m, -n, m + n]), &parts, &mut memo) {
                    origin.push((m, n, j + 1));
                }
            }
        }
    }
    assert_eq!(
        origin,
        [
            (-1, 0, 2),
            (-1, 1, 2),
            (0, -1, 3),
            (0, 0, 1),
            (0, 0, 2),
            (0, 0, 3),
            (0, 1, 2),
            (1, 0, 1)
        ]
    );
    let lifts = [ONE, X, X * X];
    let expected: [&[usize]; 3] = [&[2], &[0, 1], &[1, 2]];
    for (i, word) in WORDS.iter().enumerate() {
        let mut zero_path = i;
        for _ in 0..3 {
            let (j, d) = parts[zero_path][0];
            assert_eq!(d, ZERO);
            zero_path = j;
        }
        assert_eq!(zero_path, i);
        let original: Vec<_> = word
            .iter()
            .flat_map(|&j| WORDS[j].iter().copied())
            .collect();
        assert_eq!(original, expected[i]);
        assert_eq!(word.len(), [1, 1, 2][i]);
        assert_eq!(
            original.iter().fold(ZERO, |sum, &j| sum + lifts[j]),
            X * X * lifts[i]
        );
    }
    assert_eq!(X * X * (lifts[1] - lifts[2]), ONE - X * X); // e₁, invisible on the torus
    let (_, [[a, b], [c, d]]) = plastic_frame();
    let det = a * d - b * c;
    assert_eq!(det * det, shrink(2));
}
