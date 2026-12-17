//! The front projection always shows the partition. Opening the joints
//! separates levels and arrival times; closing them joins orthogonal chords.

use super::{Tree, width};
use crate::scene::marks::{Vector, point, strip};
use crate::scene::{PALETTE, Scene};
use std::fmt::Write;

// The open tree spans x = ±0.5, levels −0.35..0.26 and ticks 0..40.
const OPEN: [f32; 6] = [-0.59, -0.51, -1.12, 0.59, 0.51, 1.12];

#[derive(Clone, Copy)]
struct Segment {
    ends: [Vector; 2],
    parent: usize,
}

impl Segment {
    // For parent D and first fraction f, take fD + sqrt(f(1-f)) |D| N.
    // N is normal to D and the address axis. The two children sum to D,
    // are perpendicular, and keep their x projections as squared lengths.
    fn split(self, branch: char) -> Vector {
        let [a, b] = self.ends;
        let [x, y, z] = std::array::from_fn(|i| b[i] - a[i]);
        let r = y.hypot(z);
        let f = width(if branch == 'S' { 2 } else { 1 });
        let [ny, nz] = if r != 0. {
            [-z / r, y / r]
        } else {
            // The root has a free normal. S then S yields B,C,A. Choose
            // the long root's joint at A+B, so L then S yields A,B,C
            // with the very same vectors, not just the same lengths.
            let (sin, cos) = std::f64::consts::FRAC_PI_6.sin_cos();
            if branch == 'S' {
                [cos, sin]
            } else {
                let q = width(3);
                let h = width(2).sqrt();
                let scale = q.hypot(h);
                [(-q * cos - h * sin) / scale, (-q * sin + h * cos) / scale]
            }
        };
        let lift = (f * (1. - f)).sqrt() * x.hypot(r);
        [
            a[0] + f * x,
            a[1] + f * y + lift * ny,
            a[2] + f * z + lift * nz,
        ]
    }
}

pub(crate) struct Board {
    pub tree: Tree,
    chords: Vec<Segment>,
    bounds: [f32; 6],
    height: f64,
    flat_squares: f64,
    pub selected: usize,
    pub centers: Vec<Vector>,
}

impl Board {
    pub fn parse(word: &str) -> Result<Self, &'static str> {
        Tree::parse(word).map(Self::new)
    }

    pub fn new(tree: Tree) -> Self {
        let root = Segment {
            ends: [[-0.5, 0., 0.], [0.5, 0., 0.]],
            parent: 0,
        };
        // A full binary subtree with n leaves occupies 2n-1 preorder slots.
        let mut chords = vec![root; tree.nodes().len()];
        let mut bounds = OPEN;
        let mut height = 1;
        for (i, node) in tree.nodes().iter().enumerate() {
            height = height.max(node.depth);
            if node.branch == '.' {
                continue;
            }
            let [a, b] = chords[i].ends;
            let joint = chords[i].split(node.branch);
            // Each endpoint moves on a segment from the open tree to a
            // joint or a root end. Fit the entire sweep once, not each pose.
            for (k, value) in joint.into_iter().enumerate().skip(1) {
                bounds[k] = bounds[k].min(value as f32 - 0.06);
                bounds[k + 3] = bounds[k + 3].max(value as f32 + 0.06);
            }
            let left = &tree.nodes()[i + 1];
            let right = i + 2 * (left.end - left.first);
            chords[i + 1] = Segment {
                ends: [a, joint],
                parent: i,
            };
            chords[right] = Segment {
                ends: [joint, b],
                parent: i,
            };
        }
        // One tick at double speed discounts a squared width.
        let step = width(2);
        let flat_squares = tree
            .counts()
            .iter()
            .rev()
            .fold(0., |sum, &count| sum * step + count as f64);
        Self {
            centers: vec![[0.; 3]; chords.len()],
            tree,
            chords,
            bounds,
            height: height as f64,
            flat_squares,
            selected: 0,
        }
    }

    pub fn path(&self, mut i: usize) -> String {
        let mut path = String::from("root");
        let mut steps = [0; 8];
        while i != 0 {
            let parent = self.chords[i].parent;
            steps[self.tree.nodes()[i].depth - 1] = if i == parent + 1 { 1 } else { 2 };
            i = parent;
        }
        for side in steps.into_iter().take_while(|s| *s != 0) {
            path.push(if side == 1 { '↙' } else { '↘' });
        }
        path
    }

    pub fn edit(&mut self, branch: char) -> Result<String, &'static str> {
        let at = self.selected;
        let node = &self.tree.nodes()[at];
        let mut word: String = self.tree.nodes().iter().map(|n| n.branch).collect();
        if branch == '.' {
            word.replace_range(at..at + 2 * (node.end - node.first) - 1, ".");
        } else if node.branch == '.' {
            word.replace_range(at..=at, if branch == 'S' { "S.." } else { "L.." });
        } else {
            word.replace_range(at..=at, if branch == 'S' { "S" } else { "L" });
        }
        *self = Self::parse(&word)?;
        self.selected = at;
        Ok(word)
    }

    /// Sum of squared lengths and exact rank of the leaf displacements.
    pub fn draw(&mut self, scene: &mut Scene, fold: f64) -> (f64, usize) {
        let nodes = self.tree.nodes();
        scene.bounds = self.bounds;
        let owner = self.tree.probe();
        let gold = [1., 0.83, 0.32];
        let mut last = None;
        for (i, (n, chord)) in nodes.iter().zip(&self.chords).enumerate() {
            let level = if nodes.len() == 1 {
                0.
            } else {
                0.26 - 0.61 * n.depth as f64 / self.height
            };
            let [a, b] = chord.ends.map(|[x, y, z]| {
                [
                    x,
                    level + fold * (y - level),
                    fold * z - (1. - fold) * 0.025 * n.tick as f64,
                ]
            });
            let mid = std::array::from_fn(|k| (a[k] + b[k]) * 0.5);
            self.centers[i] = mid;
            let color = match n.branch {
                'S' => [0.31, 0.88, 0.86],
                'L' => [1., 0.56, 0.32],
                _ => PALETTE[n.tick % PALETTE.len()],
            };
            if i != 0 && fold < 1. {
                let faint = color.map(|v| v * (1. - fold as f32) * 0.66);
                strip(scene, [self.centers[chord.parent], mid], faint);
            }
            let weight = if self.selected == i { 1.4 } else { 0.72 };
            for p in [a, b] {
                point(scene, p, color, weight);
            }
            strip(scene, [a, b], color);
            if fold < 1. {
                let offset = 0.009 * (1. - fold);
                let edge = |[x, y, z]: Vector| [x, y - offset, z];
                strip(scene, [a, edge(a), edge(b), b], color);
            } else if n.branch != '.' {
                // Mark the right angle in the children's own plane. Its
                // projection need not look square from the current pose.
                let joint = self.chords[i + 1].ends[1];
                let [left, right]: [Vector; 2] = [a, b].map(|end| {
                    let along = 0.06 * ((b[0] - a[0]) / (end[0] - joint[0]).abs()).sqrt();
                    std::array::from_fn(|k| along * (end[k] - joint[k]))
                });
                let corner =
                    |u: f64, v: f64| std::array::from_fn(|k| joint[k] + u * left[k] + v * right[k]);
                let mark = [corner(1., 0.), corner(1., 1.), corner(0., 1.)];
                strip(scene, mark, color);
            }
            if (n.first..n.end).contains(&nodes[owner].first) {
                let t = (-1. / 6. - a[0]) / (b[0] - a[0]);
                let probe = std::array::from_fn(|k| a[k] + t * (b[k] - a[k]));
                if let Some(prev) = last {
                    strip(scene, [prev, probe], gold);
                }
                point(scene, probe, gold, if i == owner { 1.8 } else { 0.9 });
                last = Some(probe);
            }
        }
        scene.summary.extend(nodes.iter().map(|n| n.branch));
        let _ = writeln!(scene.summary, "\nLeaf ticks, left to right:");
        for node in nodes.iter().filter(|n| n.branch == '.') {
            let _ = write!(scene.summary, "{} ", node.tick);
        }
        let _ = write!(scene.summary, "\nEven minus odd: {}", self.tree.parity());
        // Child vectors sum to the parent. The first two forks each add
        // a new normal; a positive fold scales both without losing either.
        let rank = if fold == 0. { 1 } else { nodes[0].end.min(3) };
        // A full leaf of width m has squared length m. Folding scales
        // just its transverse part, whose squared length is m - m².
        let squares = self.flat_squares + fold * fold * (1. - self.flat_squares);
        (squares, rank)
    }
}

pub(crate) fn clear(scene: &mut Scene) {
    scene.clear();
    scene.summary.clear();
    scene.material.clear();
    scene.spacing = None;
    scene.watch.library = 0.;
    scene.bounds = OPEN;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::tree::DEFAULT;

    fn vector(s: Segment) -> Vector {
        std::array::from_fn(|i| s.ends[1][i] - s.ends[0][i])
    }

    fn dot(a: Vector, b: Vector) -> f64 {
        a.into_iter().zip(b).map(|(x, y)| x * y).sum()
    }

    #[test]
    fn same_three_steps_different_address() {
        let mut board = Board::parse("SS...").unwrap();
        let counts = board.tree.counts().to_vec();
        let [a, b, c] = [4, 2, 3].map(|i| vector(board.chords[i]));
        assert!(dot(a, b).abs() < 1e-14);
        assert!(dot(a, c).abs() < 1e-14);
        assert!(dot(b, c).abs() < 1e-14);
        assert_eq!(board.tree.nodes()[board.tree.probe()].tick, 5);
        assert_eq!(board.edit('L').unwrap(), "LS...");
        assert_eq!(board.tree.counts(), counts);
        assert_eq!(board.tree.nodes()[board.tree.probe()].tick, 3);
        for (i, expected) in [(2, a), (3, b), (4, c)] {
            let step = vector(board.chords[i]);
            for j in 0..3 {
                assert!((step[j] - expected[j]).abs() < 1e-14);
            }
        }
    }

    #[test]
    fn only_the_chosen_subtree_changes() {
        let mut board = Board::parse(DEFAULT).unwrap();
        board.selected = 1;
        assert_eq!(board.edit('L').unwrap(), "SL..S..");
        assert_eq!(board.edit('.').unwrap(), "S.S..");
        assert_eq!(board.edit('S').unwrap(), DEFAULT);
        for depth in 2..8 {
            board.selected = depth;
            board.edit('L').unwrap();
        }
        board.selected = 8;
        assert!(board.edit('S').is_err());
        assert_eq!(board.tree.nodes()[8].depth, 8);
        assert_eq!(board.path(8), "root↙↙↙↙↙↙↙↙");
        board.selected = 1;
        assert_eq!(board.edit('.').unwrap(), "S.S..");
        assert!(Board::parse("SS..").is_err());
        assert!(Board::parse("LS....").is_err());
    }

    #[test]
    fn an_outlying_joint_never_moves_the_camera() {
        let mut board = Board::parse("LLLLLLLL.........").unwrap();
        let mut scene = Scene::default();
        let mut frame = None;
        for fold in [0., 0.25, 0.75, 1., 0.95, 0.5, 0.] {
            clear(&mut scene);
            board.draw(&mut scene, fold);
            let bounds = scene.extent();
            assert_eq!(*frame.get_or_insert(bounds), bounds);
            for buffer in [&scene.points, &scene.lines] {
                for p in buffer.chunks_exact(crate::scene::STRIDE) {
                    for k in 0..3 {
                        assert!((bounds[k]..=bounds[k + 3]).contains(&p[k]));
                    }
                }
            }
        }
    }

    fn ticks(board: &Board) -> Vec<usize> {
        board
            .tree
            .nodes()
            .iter()
            .filter(|n| n.branch == '.')
            .map(|n| n.tick)
            .collect()
    }

    #[test]
    fn ordered_ticks_route_every_key_but_do_not_name_a_sibling() {
        let [mut a, mut b] = ["S.LS...", "LL..S.."].map(|word| Board::parse(word).unwrap());
        let probe = |b: &Board| b.tree.nodes()[b.tree.probe()].tick;
        assert_eq!(ticks(&a), [2, 6, 7, 8]);
        assert_eq!(ticks(&a), ticks(&b));
        assert_eq!([probe(&a), probe(&b)], [2, 2]);
        assert_eq!(a.tree.probe_cursor(), b.tree.probe_cursor());
        for board in [&mut a, &mut b] {
            let second = board.tree.nodes().iter().position(|n| n.tick == 6).unwrap();
            board.selected = board.chords[second].parent;
            board.edit('.').unwrap();
        }
        assert_eq!(ticks(&a), [2, 4, 8]);
        assert_eq!(ticks(&b), [1, 7, 8]);
        assert_eq!([probe(&a), probe(&b)], [2, 1]);
    }

    #[test]
    fn ordered_ticks_and_sibling_side_recover_each_leaf_pair_join() {
        use std::collections::HashSet;

        // Every possible join is the reverse of splitting one earlier leaf.
        let mut level = HashSet::from([String::from(".")]);
        for _ in 1..4 {
            let mut seen = HashSet::new();
            let mut next = HashSet::new();
            for word in level {
                let original = Board::parse(&word).unwrap();
                let before = ticks(&original);
                assert!(seen.insert(before)); // No tie below four leaves.
                for (j, (i, _)) in word.match_indices('.').enumerate() {
                    for fork in ["S..", "L.."] {
                        let mut split = word.clone();
                        split.replace_range(i..=i, fork);
                        let mut board = Board::parse(&split).unwrap();
                        next.insert(split);
                        let tape = ticks(&board);
                        board.selected = i;
                        assert_eq!(board.edit('.').unwrap(), word);
                        for (leaf, sibling_left) in [(j, false), (j + 1, true)] {
                            let at = leaf - usize::from(sibling_left);
                            let delay = match tape[at + 1] - tape[at] {
                                1 => 2,
                                4 => 1,
                                _ => panic!("not a sibling pair"),
                            };
                            let mut joined = tape.clone();
                            joined[at] -= delay;
                            joined.remove(at + 1);
                            assert_eq!(joined, ticks(&board));
                        }
                    }
                }
            }
            level = next;
        }
    }

    #[test]
    fn uniform_fold_moves_each_tip_at_constant_velocity() {
        use crate::scene::STRIDE;

        let mut board = Board::parse("S.LS...").unwrap();
        let mut scene = Scene::default();
        let [start, end] = [0., 1.].map(|t| {
            clear(&mut scene);
            board.draw(&mut scene, t);
            std::mem::take(&mut scene.points)
        });
        assert_ne!(start, end);
        assert_eq!(start.len(), end.len());
        for tick in 1..8 {
            let t = tick as f64 / 8.;
            clear(&mut scene);
            board.draw(&mut scene, t);
            assert_eq!(scene.points.len(), start.len());
            for i in (0..start.len()).step_by(STRIDE) {
                for k in i..i + 3 {
                    let expected = start[k] + (end[k] - start[k]) * t as f32;
                    assert!((scene.points[k] - expected).abs() < 1e-7);
                }
            }
        }
    }

    // Read directed strokes as submitted to the renderer, before projection.
    fn leaf_steps(scene: &Scene) -> Vec<Vector> {
        use crate::scene::STRIDE;

        scene
            .strips
            .iter()
            .filter(|s| s.len() == 2)
            .filter_map(|s| {
                let (a, b) = scene.lines[s.start * STRIDE..s.end * STRIDE].split_at(STRIDE);
                PALETTE
                    .iter()
                    .any(|ink| ink[..] == a[3..])
                    .then(|| std::array::from_fn(|i| f64::from(b[i]) - f64::from(a[i])))
            })
            .collect()
    }

    #[test]
    fn leaf_span_and_the_two_tick_fives_through_a_rank_drop() {
        for word in [
            ".", "S..", "L..", "SS...", "LS...", "S.L..", "L.S..", DEFAULT, "SLL....",
        ] {
            let mut board = Board::parse(word).unwrap();
            let mut scene = Scene::default();
            let mut full = None;
            for fold in [1., 0.5, 0.01, 0., 0.01, 0.5, 1.] {
                clear(&mut scene);
                let (_, rank) = board.draw(&mut scene, fold);
                let steps = leaf_steps(&scene);
                assert_eq!(steps.len(), board.tree.nodes()[0].end);
                let saved = full.get_or_insert_with(|| steps.clone());
                for (step, original) in steps.iter().zip(saved.iter()) {
                    assert_eq!(step[0], original[0]);
                    for k in 1..3 {
                        assert!((step[k] - fold * original[k]).abs() < 1e-7);
                    }
                }
                // The steps sum to the x axis. Check their span modulo x
                // using the transverse areas, not the number of leaves.
                let area = steps.iter().any(|a| {
                    steps
                        .iter()
                        .any(|b| (a[1] * b[2] - a[2] * b[1]).abs() > 1e-7)
                });
                let tilt = steps.iter().any(|v| v[1] != 0. || v[2] != 0.);
                assert_eq!(rank, 1 + usize::from(tilt) + usize::from(area));
                if word == DEFAULT {
                    let [left, right] = [steps[1], steps[2]];
                    for v in [left, right] {
                        assert!((v[0] - width(5)).abs() < 1e-7);
                    }
                    let [_, y, z] = vector(board.chords[1]);
                    assert_eq!(dot(left, [0., y, z]) > 0., fold > 0.);
                    assert_eq!(dot(right, [0., y, z]) < 0., fold > 0.);
                }
            }
        }
    }

    #[test]
    fn both_readings_match_each_address_through_the_fold() {
        let mut word = ".".to_owned();
        for _ in 0..8 {
            word = format!("L{word}{word}");
        }
        for word in [".", DEFAULT, "SS...", "LS...", "SL..SL...", &word] {
            let mut board = Board::parse(word).unwrap();
            let mut scene = Scene::default();
            for fold in [0., 0.01, 0.5, 1., 0.75, 0.] {
                clear(&mut scene);
                let (squares, _) = board.draw(&mut scene, fold);
                let measured: f64 = leaf_steps(&scene).iter().map(|&v| dot(v, v)).sum();
                assert!((measured - squares).abs() < 1e-6);
                let mut flat = 0.;
                let mut left = -0.5;
                let owner = board.tree.probe();
                for (i, node) in board.tree.nodes().iter().enumerate() {
                    let step = vector(board.chords[i]);
                    let mass = width(node.tick);
                    assert!((dot(step, step) - mass).abs() < 1e-14);
                    assert!((step[0] - mass).abs() < 1e-14);
                    let [x, y, z] = board.centers[i];
                    assert!(y.is_finite() && z.is_finite());
                    if fold == 0. {
                        assert_eq!(z, -0.025 * node.tick as f64);
                    }
                    if node.branch == '.' {
                        flat += mass * mass;
                        assert!((x - mass / 2. - left).abs() < 1e-13);
                        let key = -1. / 6.;
                        assert_eq!(i == owner, left <= key && key < left + mass);
                        left += mass;
                    }
                }
                assert!((left - 0.5).abs() < 1e-13);
                // Only the transverse components grow, linearly in fold.
                let expected = flat + fold * fold * (1. - flat);
                assert!((squares - expected).abs() < 1e-13);
            }
        }
    }
}
