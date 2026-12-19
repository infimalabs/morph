//! Install rebuilt plans; independently move one unit at a time in leaf order.
use super::{Group, Owner};

// Postorder: the subtree ending at node i occupies first..=i.
#[derive(Clone)]
struct Node {
    first: usize,
    children: Option<(usize, usize)>,
    min: u64,
    max: u64,
    summary: Group,
    installed: u64,
    scanned: u64,
}

#[derive(Clone, Default)]
struct Tree(Vec<Node>);

fn leaf_group(assigned: u64, min: u64, max: u64) -> Group {
    Group::of(&[Owner {
        assigned,
        min,
        max,
        locked: 0,
    }])
    .unwrap()
}

impl Tree {
    fn leaf(&mut self, assigned: u64, min: u64, max: u64) -> usize {
        assert!((min..=max).contains(&assigned));
        let id = self.0.len();
        self.0.push(Node {
            first: id,
            children: None,
            min,
            max,
            summary: leaf_group(assigned, min, max),
            installed: assigned,
            scanned: assigned,
        });
        id
    }

    fn fork(&mut self, left: usize, right: usize, min: u64, max: u64) -> usize {
        let id = self.0.len();
        assert_eq!(left + 1, self.0[right].first);
        assert_eq!(right + 1, id);
        let installed = self.0[left].installed + self.0[right].installed;
        assert!((min..=max).contains(&installed));
        self.0.push(Node {
            first: self.0[left].first,
            children: Some((left, right)),
            min,
            max,
            summary: self.join(left, right, min, max),
            installed,
            scanned: installed,
        });
        id
    }

    fn join(&self, left: usize, right: usize, min: u64, max: u64) -> Group {
        self.0[left]
            .summary
            .join(self.0[right].summary)
            .unwrap()
            .restrict(min, max)
            .unwrap()
    }

    fn scan(&mut self, target: u64) {
        let old = self.0.last().unwrap().scanned;
        let grow = target > old;
        for _ in 0..target.abs_diff(old) {
            let leaf = (0..self.0.len())
                .find(|&i| {
                    self.0[i].children.is_none()
                        && self.0[i..].iter().all(|n| {
                            n.first > i
                                || if grow {
                                    n.scanned < n.max
                                } else {
                                    n.scanned > n.min
                                }
                        })
                })
                .expect("some eligible leaf for each unit");
            for n in &mut self.0[leaf..] {
                if n.first <= leaf {
                    if grow {
                        n.scanned += 1;
                    } else {
                        n.scanned -= 1;
                    }
                }
            }
        }
    }

    fn install(&mut self, target: u64) {
        self.scan(target);
        self.0.last_mut().unwrap().installed = target;
        for i in (0..self.0.len()).rev() {
            let node = &self.0[i];
            assert_eq!(node.installed, node.scanned);
            // The literal scan uses only issues OR only retirements.
            assert_eq!(node.summary.minimum(node.installed), Ok(0));
            if let Some((l, r)) = node.children {
                let (a, b) = self.0[l]
                    .summary
                    .split(self.0[r].summary, node.installed)
                    .unwrap();
                self.0[l].installed = a;
                self.0[r].installed = b;
            }
        }
        // Prepare the next split from the actual installed counts.
        for i in 0..self.0.len() {
            let n = &self.0[i];
            self.0[i].summary = match n.children {
                None => leaf_group(n.installed, n.min, n.max),
                Some((l, r)) => self.join(l, r, n.min, n.max),
            };
        }
    }

    fn leaves(&self) -> impl Iterator<Item = u64> + '_ {
        self.0
            .iter()
            .filter(|n| n.children.is_none())
            .map(|n| n.installed)
    }

    // First k for which lap k+1 ends with exactly lap k's leaf counts.
    fn stable_lap(&mut self, depth: usize, tape: &[u64]) -> usize {
        let mut previous: Vec<_> = self.leaves().collect();
        let limit = depth / 2 + 1;
        let mut first = None;
        for lap in 0..=limit {
            for &target in tape {
                self.install(target);
            }
            if self.leaves().eq(previous.iter().copied()) {
                first.get_or_insert(lap);
            } else {
                assert!(first.is_none());
                previous.clear();
                previous.extend(self.leaves());
            }
        }
        first.expect("periodic by the depth bound")
    }
}

#[test]
fn a_group_cap_breaks_return_to_the_same_peak() {
    let mut tree = Tree::default();
    let a = tree.leaf(0, 0, 2);
    let b = tree.leaf(2, 0, 2);
    let ab = tree.fork(a, b, 0, 2);
    let c = tree.leaf(0, 0, 2);
    tree.fork(ab, c, 0, 4);
    for (total, expected) in [(3, [0, 2, 1]), (2, [0, 1, 1]), (3, [1, 1, 1])] {
        tree.install(total);
        assert!(tree.leaves().eq(expected));
    }
}

#[test]
fn every_small_balanced_tape_matches_a_literal_leaf_scan() {
    for word in 0..3_u64.pow(4) {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| word / 3_u64.pow(i) % 3);
        let old = a + b + c + d;
        if !(1..=3).contains(&(a + b)) || c + d > 2 || old < 2 {
            continue;
        }
        let mut tree = Tree::default();
        let a = tree.leaf(a, 0, 2);
        let b = tree.leaf(b, 0, 2);
        let ab = tree.fork(a, b, 1, 3);
        let c = tree.leaf(c, 0, 2);
        let d = tree.leaf(d, 0, 2);
        let cd = tree.fork(c, d, 0, 2);
        tree.fork(ab, cd, 2, 5);
        for code in 0..4_u64.pow(3) {
            let [x, y, z] = [0, 1, 2].map(|i| 2 + code / 4_u64.pow(i) % 4);
            // Includes constant, repeated-extremum and interrupted excursions.
            tree.clone().stable_lap(2, &[x, y, z, x, old]);
        }
    }
}

#[test]
fn the_left_spine_needs_the_last_allowed_lap() {
    const MAX_DEPTH: usize = 16;
    let x = |j| match j {
        0 => 1,
        _ if j % 2 == 0 => 2,
        _ => 0,
    };
    for depth in 1..=MAX_DEPTH {
        let mut tree = Tree::default();
        let mut spine = tree.leaf(x(depth), 0, 2);
        for j in (0..depth).rev() {
            let right = tree.leaf(2 + x(j) - x(j + 1), 0, 4);
            let base = 2 * (depth - j) as u64;
            spine = tree.fork(spine, right, base, base + 2);
        }
        let low = 2 * depth as u64;
        let first = tree.stable_lap(depth, &[low + 2, low, low + 1]);
        assert_eq!(first, depth / 2 + 1, "depth {depth}");
    }
}
