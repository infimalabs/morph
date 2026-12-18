//! Unit-capacity residual flow, with signed use of each acquisition.
use super::{CORRECTION_PATHS, Cost, Leg, NODES};

type Labels = [Option<Cost>; NODES];
type Predecessors = [Option<(usize, Leg)>; NODES];

#[derive(Clone, Copy)]
pub(super) struct Edge {
    pub ends: (usize, usize),
    pub fee: u32,
}

impl Edge {
    fn cost(self, sign: i8) -> Cost {
        let sign = i64::from(sign);
        (i64::from(self.fee) * sign, sign)
    }
}

// An unused receipt has a paid arc in both directions. An occupied receipt
// only has its canceling arc (cheaper than buying it in the other direction).
fn residual(edges: &[Edge], used: &[i8], from: usize) -> (Labels, Predecessors) {
    let mut labels = [None; NODES];
    let mut predecessor = [None; NODES];
    labels[from] = Some((0, 0));
    for _ in 1..NODES {
        let mut changed = false;
        for (id, (&edge, &occupied)) in edges.iter().zip(used).enumerate() {
            let (a, b) = edge.ends;
            for (sign, from, to) in [(1, a, b), (-1, b, a)] {
                if occupied == sign {
                    continue;
                }
                let Some((fee, packets)) = labels[from] else {
                    continue;
                };
                let price = edge.cost(if occupied == 0 { 1 } else { -1 });
                let next = (fee + price.0, packets + price.1);
                if labels[to].is_none_or(|old| next < old) {
                    labels[to] = Some(next);
                    predecessor[to] = Some((from, Leg { id, sign }));
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    (labels, predecessor)
}

pub(super) fn augment(edges: &[Edge], used: &mut [i8], (from, to): (usize, usize)) -> bool {
    let (labels, predecessor) = residual(edges, used, from);
    if labels[to].is_none() {
        return false;
    }
    let mut at = to;
    while at != from {
        let (prior, leg) = predecessor[at].expect("a reached vertex has a residual predecessor");
        used[leg.id] += leg.sign;
        at = prior;
    }
    true
}

fn consume_path(
    edges: &[Edge],
    used: &mut [i8],
    at: usize,
    to: usize,
    path: &mut Vec<Leg>,
) -> bool {
    if at == to {
        return true;
    }
    for (id, edge) in edges.iter().enumerate() {
        let sign = used[id];
        let next = match sign {
            1 if edge.ends.0 == at => edge.ends.1,
            -1 if edge.ends.1 == at => edge.ends.0,
            _ => continue,
        };
        used[id] = 0;
        path.push(Leg { id, sign });
        if consume_path(edges, used, next, to, path) {
            return true;
        }
        path.pop();
        used[id] = sign;
    }
    false
}

pub(super) fn plan(edges: &[Edge], ends: (usize, usize)) -> Option<[Vec<Leg>; CORRECTION_PATHS]> {
    let mut used = vec![0; edges.len()];
    for _ in 0..CORRECTION_PATHS {
        if !augment(edges, &mut used, ends) {
            return None;
        }
    }
    let paths = std::array::from_fn(|_| {
        let mut path = Vec::new();
        assert!(consume_path(edges, &mut used, ends.0, ends.1, &mut path));
        path
    });
    debug_assert!(
        used.iter().all(|&flow| flow == 0),
        "positive-cost cycles cannot be optimal"
    );
    Some(paths)
}
