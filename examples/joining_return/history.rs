//! Connected split histories, not merely equal integer totals. All caps are finite.
use std::collections::{BTreeMap, BTreeSet};

const PLASTIC: &[(u8, u8)] = &[(2, 3), (1, 5)];
const GOLDEN: &[(u8, u8)] = &[(1, 2)];
type Piece = (u16, u8); // binary address (0 = forget identity), exponent
type State = Vec<Piece>;
type Move = (Piece, usize);
#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    chord: Option<usize>,
}
struct Graph {
    ids: BTreeMap<State, usize>,
    states: Vec<State>,
    edges: Vec<BTreeMap<Move, Edge>>,
    chords: usize,
    paths: Vec<u128>,
}

fn build(rules: &[(u8, u8)], limit: u8, ordered: bool, cap: usize) -> Result<Graph, usize> {
    let root = vec![(u16::from(ordered), 0)];
    let mut states = vec![root.clone()];
    let mut ids = BTreeMap::from([(root, 0)]);
    let mut edges = Vec::new();
    let mut paths = vec![1];
    let mut chords = 0;
    while edges.len() < states.len() {
        let i = edges.len();
        let ways = paths[i];
        let mut out = BTreeMap::new();
        for j in 0..states[i].len() {
            let piece @ (address, k) = states[i][j];
            if j > 0 && states[i][j - 1] == piece {
                continue;
            }
            for (r, &(a, b)) in rules.iter().enumerate() {
                if k + b > limit {
                    continue;
                }
                let mut next = states[i].clone();
                next.splice(
                    j..=j,
                    [
                        (address * 2, k + a),
                        (address * 2 + u16::from(ordered), k + b),
                    ],
                );
                if !ordered {
                    next.sort_unstable();
                }
                let edge = if let Some(&to) = ids.get(&next) {
                    chords += 1;
                    Edge {
                        to,
                        chord: Some(chords - 1),
                    }
                } else {
                    if states.len() == cap {
                        return Err(cap);
                    }
                    let to = states.len();
                    ids.insert(next.clone(), to);
                    states.push(next);
                    paths.push(0);
                    Edge { to, chord: None }
                };
                paths[edge.to] += ways;
                out.insert((piece, r), edge);
            }
        }
        edges.push(out);
    }
    Ok(Graph {
        ids,
        states,
        edges,
        chords,
        paths,
    })
}

type Row = BTreeMap<usize, i64>;
fn add(row: &mut Row, col: usize, x: i64) {
    let v = row.entry(col).or_default();
    *v += x;
    if *v == 0 {
        row.remove(&col);
    }
}
// Contract the BFS tree. A chord's coefficient is its fundamental-cycle coordinate.
// Unit pivots in distinct columns give Smith factors 1 by integral elimination.
// Refuse a nonunit pivot: a prime-field rank would not certify the quotient.
fn faces(g: &Graph, diamond: bool) -> (usize, usize) {
    let mut pivots = BTreeMap::<usize, Row>::new();
    let mut count = 0;
    for (state, out) in g.states.iter().zip(&g.edges) {
        let moves: Vec<_> = out.iter().collect();
        for (i, &(&m, &e)) in moves.iter().enumerate() {
            for &(&n, &f) in &moves[i + 1..] {
                let mut square = |after_e: Move, after_f: Move| {
                    let a = g.edges[e.to][&after_e];
                    let b = g.edges[f.to][&after_f];
                    assert_eq!(a.to, b.to);
                    count += 1;
                    let mut row = Row::new();
                    for (edge, sign) in [(e, 1), (a, 1), (f, -1), (b, -1)] {
                        if let Some(j) = edge.chord {
                            add(&mut row, j, sign);
                        }
                    }
                    while let Some((&col, &v)) = row.last_key_value() {
                        if let Some(p) = pivots.get(&col) {
                            for (&j, &c) in p {
                                add(&mut row, j, -v * c);
                            }
                        } else {
                            assert_eq!(v.abs(), 1, "nonunit: no Smith verdict");
                            for x in row.values_mut() {
                                *x *= v;
                            }
                            pivots.insert(col, row);
                            break;
                        }
                    }
                };
                if m.0 != n.0 || state.iter().filter(|p| **p == m.0).count() >= 2 {
                    square(n, m);
                }
                if diamond && m.0 == n.0 {
                    let ((addr, k), r) = m;
                    assert_eq!((addr, r, n.1), (0, 0, 1));
                    // Split each first child by the short rule; only the multisets agree.
                    square(((0, k + 2), 0), ((0, k + 1), 0));
                }
            }
        }
    }
    (count, pivots.len())
}

// Scale charge by root^K. Every power now has nonnegative integer coefficients
// in 1,x[,x²]; their sum is a strictly positive coin weight. Enumerating this
// scalar superset then comparing the full coordinates uses no rewrite paths.
fn powers(degree: usize, k: usize) -> Vec<[i32; 3]> {
    let mut p = Vec::<[i32; 3]>::new();
    for j in 0..=k {
        p.push(if j < degree {
            std::array::from_fn(|i| i32::from(i == j))
        } else {
            std::array::from_fn(|i| p[j - degree][i] + p[j - degree + 1][i])
        });
    }
    p.reverse();
    p
}
fn partitions(
    weights: &[i32],
    k: usize,
    rem: i32,
    pieces: &mut State,
    visit: &mut impl FnMut(&State),
) {
    if rem == 0 {
        visit(pieces);
        return;
    }
    for j in k..weights.len() {
        if weights[j] <= rem {
            pieces.push((0, j as u8));
            partitions(weights, j, rem - weights[j], pieces, visit);
            pieces.pop();
        }
    }
}
fn charge(p: &[[i32; 3]], s: &State) -> [i32; 3] {
    std::array::from_fn(|i| s.iter().map(|&(_, k)| p[usize::from(k)][i]).sum())
}
fn all_exact(degree: usize, k: u8) -> BTreeSet<State> {
    let p = powers(degree, usize::from(k));
    let w: Vec<_> = p.iter().map(|c| c.iter().sum()).collect();
    let mut exact = BTreeSet::new();
    partitions(&w, 0, w[0], &mut vec![], &mut |s| {
        if charge(&p, s) == p[0] {
            exact.insert(s.clone());
        }
    });
    exact
}
fn padovan_control() {
    let mut pad = vec![1, 1, 1];
    for j in 3..=20 {
        pad.push(pad[j - 2] + pad[j - 3]);
    }
    let w: Vec<_> = (0..=12).map(|k| pad[20 - k]).collect();
    let p = powers(3, 12);
    let mut by_charge = BTreeMap::<_, usize>::new();
    partitions(&w, 1, 200, &mut vec![], &mut |s| {
        *by_charge.entry(charge(&p, s)).or_default() += 1
    });
    let witness = vec![(0, 1), (0, 7), (0, 12), (0, 12), (0, 12)];
    assert_eq!(
        witness.iter().map(|&(_, k)| w[k as usize]).sum::<i32>(),
        w[0]
    );
    assert_eq!(
        (w[0], p[0], charge(&p, &witness)),
        (200, [5, 9, 7], [8, 8, 6])
    );
    assert_eq!(
        (
            by_charge.values().sum::<usize>(),
            by_charge[&p[0]],
            by_charge.len()
        ),
        (3112, 692, 28)
    );
}

#[cfg_attr(test, test)]
pub(super) fn report() {
    const CAP: usize = 1200;
    for (rules, k, ordered, vertices, cycles, face_count) in [
        (PLASTIC, 10, false, 89, 194, 393),
        (PLASTIC, 12, false, 693, 2461, 6715),
        (GOLDEN, 7, false, 134, 162, 214),
        (PLASTIC, 7, true, 21, 5, 5),
    ] {
        let g = build(rules, k, ordered, CAP).unwrap();
        let plastic = rules == PLASTIC;
        assert_eq!((g.states.len(), g.chords), (vertices, cycles));
        assert_eq!(faces(&g, plastic && !ordered), (face_count, cycles));
        if ordered {
            // Same ordered leaf identities, but distinct values on the left/right ends.
            for exps in [[4, 5, 3], [3, 4, 5]] {
                let s = [4, 5, 3].into_iter().zip(exps).collect::<State>();
                assert!(g.ids.contains_key(&s));
            }
        } else {
            let exact = all_exact(if plastic { 3 } else { 2 }, k);
            assert!(g.states.iter().all(|s| exact.contains(s)));
            let missing: Vec<_> = exact.iter().filter(|s| !g.ids.contains_key(*s)).collect();
            if plastic {
                assert!(missing.is_empty());
            } else {
                assert_eq!(missing.len(), 5);
                let first = vec![(0, 3), (0, 3), (0, 3), (0, 3), (0, 6)];
                assert_eq!(missing.iter().min_by_key(|s| (s.len(), *s)), Some(&&first));
                // Every absent endpoint is nevertheless one split from root's weak component.
                for s in missing {
                    assert!((0..s.len()).any(|j| {
                        let (_, x) = s[j];
                        if x + 2 > k {
                            return false;
                        }
                        let mut child = s.clone();
                        child.splice(j..=j, [(0, x + 1), (0, x + 2)]);
                        child.sort_unstable();
                        g.ids.contains_key(&child)
                    }));
                }
            }
        }
        println!(
            "{} K={k} ordered={ordered}: {vertices} reachable, {cycles} chord generators, {face_count} faces, integral H1=0, {} forward paths incl. empty",
            if plastic { "plastic" } else { "golden" },
            g.paths.iter().sum::<u128>()
        );
    }
    let at_five = build(PLASTIC, 5, false, CAP).unwrap();
    assert_eq!(
        (
            at_five.chords,
            faces(&at_five, false),
            faces(&at_five, true)
        ),
        (1, (0, 0), (1, 1))
    );
    assert_eq!(build(PLASTIC, 14, false, CAP).err(), Some(CAP));
    padovan_control();
    println!(
        "Padovan 200: 692 of 3112 nontrivial integer splits have exact charge one; K=14 refused before vertex 1201"
    );
}
