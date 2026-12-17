//! Leech deep-hole contact diagrams (Shimada, Table 3.1). Each type has
//! at most one family of A cycles. Equal cycles take sorted edge counts.
use Arm::*;

enum Arm {
    A(usize),
    D(usize),
    E(usize),
}

type Diagram = &'static [(Arm, usize)];
const TYPES: [(&str, Diagram); 23] = [
    ("D24", &[(D(24), 1)]),
    ("3E8", &[(E(8), 3)]),
    ("D16E8", &[(D(16), 1), (E(8), 1)]),
    ("A24", &[(A(24), 1)]),
    ("2D12", &[(D(12), 2)]),
    ("A17E7", &[(A(17), 1), (E(7), 1)]),
    ("D10+2E7", &[(D(10), 1), (E(7), 2)]),
    ("A15D9", &[(A(15), 1), (D(9), 1)]),
    ("3D8", &[(D(8), 3)]),
    ("2A12", &[(A(12), 2)]),
    ("4E6", &[(E(6), 4)]),
    ("A11D7E6", &[(A(11), 1), (D(7), 1), (E(6), 1)]),
    ("4D6", &[(D(6), 4)]),
    ("2A9D6", &[(A(9), 2), (D(6), 1)]),
    ("3A8", &[(A(8), 3)]),
    ("2A7+2D5", &[(A(7), 2), (D(5), 2)]),
    ("4A6", &[(A(6), 4)]),
    ("6D4", &[(D(4), 6)]),
    ("4A5D4", &[(A(5), 4), (D(4), 1)]),
    ("6A4", &[(A(4), 6)]),
    ("8A3", &[(A(3), 8)]),
    ("12A2", &[(A(2), 12)]),
    ("24A1", &[(A(1), 24)]),
];

pub(super) fn orders(mut visit: impl FnMut(&'static str, &[usize])) {
    for (name, diagram) in TYPES {
        let Some((A(rank), count)) = diagram.first() else {
            visit(name, &[]);
            continue;
        };
        let mut q = vec![1; *count];
        loop {
            visit(name, &q);
            let Some(i) = q.iter().rposition(|&x| x < rank.div_ceil(2)) else {
                break;
            };
            let next = q[i] + 1;
            q[i..].fill(next);
        }
    }
}

/// One register for the outside mirror at index zero, then one per contact.
/// The order of a cycle is 0..q followed by the rest in descending order.
pub(super) fn readings<const N: usize>(name: &str, q: &[usize]) -> [i128; N] {
    run(name, q, -1)
}

#[path = "clock/low.rs"]
mod low;

fn run<const N: usize>(name: &str, q: &[usize], mask: i128) -> [i128; N] {
    let (_, diagram) = TYPES.into_iter().find(|&(t, _)| name == t).unwrap();
    let mut neighbors = vec![Vec::new()];
    let mut order = vec![0];
    let mut counts = q.iter();
    for (arm, copies) in diagram {
        let &(A(r) | D(r) | E(r)) = arm;
        for _ in 0..*copies {
            let base = neighbors.len();
            neighbors.resize_with(base + r + 1, Vec::new);
            let mut edge = |i: usize, j: usize| {
                neighbors[base + i].push(base + j);
                neighbors[base + j].push(base + i);
            };
            let tip = match arm {
                A(_) => {
                    let &cut = counts.next().unwrap();
                    assert!((1..=r).contains(&cut));
                    for i in 0..=r {
                        edge(i, (i + 1) % (r + 1)); // double edge for A1
                    }
                    order.extend(base..base + cut);
                    order.extend((base + cut..=base + r).rev());
                    0
                }
                D(_) => {
                    edge(0, 2);
                    edge(1, 2);
                    for i in 2..r - 2 {
                        edge(i, i + 1);
                    }
                    edge(r - 2, r - 1);
                    edge(r - 2, r);
                    order.extend(base..=base + r);
                    0
                }
                E(_) => {
                    let lengths = match r {
                        6 => [2, 2, 2],
                        7 => [3, 1, 3],
                        8 => [2, 1, 5],
                        _ => unreachable!(),
                    };
                    let mut next = 0;
                    for length in lengths {
                        let mut prev = 0;
                        for _ in 0..length {
                            next += 1;
                            edge(prev, next);
                            prev = next;
                        }
                    }
                    order.extend(base..=base + r);
                    next // mark-one tip of a longest branch
                }
            };
            neighbors[0].push(base + tip);
            neighbors[base + tip].push(0);
        }
    }
    assert!(counts.next().is_none());
    assert_eq!(order.len(), 25 + neighbors[0].len());
    let mut x = vec![0i128; order.len()];
    std::array::from_fn(|_| {
        for &i in &order {
            let start = i128::from(i == 0).checked_sub(x[i]).unwrap();
            x[i] = neighbors[i]
                .iter()
                .try_fold(start, |s, &j| s.checked_add(x[j]))
                .unwrap()
                & mask;
        }
        x[0]
    })
}
