//! A single grid for the whole marked clock. The floor records the tick by
//! its two residues; a post measures the signed reading in fixed units.

use super::marks::{Vector, point, strip};
use super::{Scene, gaps::Puzzle};
use std::fmt::Write;

pub(crate) const RANGE: i16 = 2;
pub(crate) const UNIT: f64 = 0.27;

#[derive(Clone, Copy)]
pub(crate) struct Pull {
    pub anchor: usize,
    pub step: i16,
    origin: i16,
}

impl Pull {
    pub fn target(self, delta: i16) -> i16 {
        (self.origin + self.step * delta).clamp(-RANGE, RANGE)
    }
}

pub(crate) struct Board {
    pub puzzle: Puzzle,
    pub selected: Option<usize>,
    pub active: Option<usize>,
    // Tick, proposed height, actual reading. A past trade is not a pin.
    pub receipt: Option<(usize, i64, i64)>,
}

fn ticks(mask: u16) -> impl Iterator<Item = usize> {
    (0..15).filter(move |t| mask & (1 << t) != 0)
}

impl Default for Board {
    fn default() -> Self {
        Self::new(Puzzle::default())
    }
}

impl Board {
    fn new(puzzle: Puzzle) -> Self {
        Self {
            active: ticks(puzzle.free()).next(),
            puzzle,
            selected: None,
            receipt: None,
        }
    }

    pub fn pins(&self, t: usize) -> bool {
        self.puzzle.pins() & (1 << t) != 0
    }

    pub fn anchors(&self) -> impl Iterator<Item = usize> + use<> {
        ticks(self.puzzle.free())
    }

    pub fn preview(&self, t: usize) -> Option<u32> {
        let other = self.selected?;
        (self.pins(other) != self.pins(t))
            .then(|| Puzzle::freedoms(self.puzzle.pins() ^ (1 << other) ^ (1 << t)))
    }

    pub fn pull(&self, t: usize) -> Option<Pull> {
        // Shared edges follow the focused loop; a chord belongs only to its own.
        let anchor = self
            .active
            .into_iter()
            .chain(self.anchors())
            .find(|&a| self.puzzle.cycle(a) & (1 << t) != 0)?;
        let cycle = self.puzzle.cycle(anchor);
        let mut at = anchor;
        let mut step = 1;
        // Walk the simple cycle, alternating rows and columns. Every line
        // contains exactly one other moving tick; its change must cancel ours.
        while at != t {
            let modulus = if step == 1 { 3 } else { 5 };
            at = ticks(cycle)
                .find(|&i| i != at && i % modulus == at % modulus)
                .unwrap();
            step = -step;
        }
        Some(Pull {
            anchor,
            step,
            origin: self.puzzle.height(anchor) as i16,
        })
    }

    pub fn apply(&mut self, pull: Pull, delta: i16) {
        self.active = Some(pull.anchor);
        self.selected = None;
        self.receipt = None;
        self.puzzle.lift(pull.anchor, pull.target(delta));
    }

    pub fn pick(&mut self, t: usize) {
        if let Some(other) = self.selected {
            let (pin, gap) = if self.pins(t) { (t, other) } else { (other, t) };
            let predicted = self.puzzle.height(gap);
            if self.puzzle.trade(pin, gap) {
                self.receipt = Some((gap, predicted, self.puzzle.height(gap)));
                self.active = self.anchors().next();
                self.selected = None;
                return;
            }
        }
        self.selected = (self.selected != Some(t)).then_some(t);
        if let Some(pull) = self.pull(t) {
            self.active = Some(pull.anchor);
        }
    }

    // Only the eight pin positions, free heights and focused loop are needed.
    // Derive all other heights again, including pins, rather than trusting a URL.
    pub fn encode(&self) -> String {
        let mut s = self.puzzle.pins().to_string();
        for t in self.anchors() {
            let _ = write!(s, ".{}", self.puzzle.height(t));
        }
        if let Some(t) = self.active {
            let _ = write!(s, ".{t}");
        }
        s
    }

    pub fn decode(s: &str) -> Option<Self> {
        if s.is_empty() {
            return Some(Self::default());
        }
        let mut parts = s.split('.');
        let mut board = Self::new(Puzzle::new(parts.next()?.parse().ok()?)?);
        for t in board.anchors() {
            let height = parts.next()?.parse().ok()?;
            if !(-RANGE..=RANGE).contains(&height) {
                return None;
            }
            board.puzzle.lift(t, height);
        }
        if board.active.is_some() {
            let focus: usize = parts.next()?.parse().ok()?;
            board.active = Some(board.anchors().find(|&t| t == focus)?);
        }
        parts.next().is_none().then_some(board)
    }

    pub fn tip(&self, t: usize) -> Vector {
        let [x, _, z] = foot(t);
        [x, self.puzzle.height(t) as f64 * UNIT, z]
    }

    pub fn cycle(&self) -> u16 {
        self.active.map_or(0, |t| self.puzzle.cycle(t))
    }

    pub fn draw(&self, scene: &mut Scene) {
        scene.clear();
        scene.watch.library = 0.;
        scene.spacing = None;
        scene.summary.clear();
        // At most two chords (seven distinct edges need at least six
        // vertices). Each can differ by three from its source value ±1 or 0.
        scene.bounds = [-2.45, -2.15, -1.65, 2.45, 2.15, 1.65];
        let grid = [0.25, 0.31, 0.38];
        for row in 0..3 {
            let z = foot(row)[2];
            strip(scene, [[-2.3, 0., z], [2.3, 0., z]], grid);
        }
        for col in 0..5 {
            let x = foot(col)[0];
            strip(scene, [[x, 0., -1.5], [x, 0., 1.5]], grid);
        }
        let cycle = self.cycle();
        let rise = [0.29, 0.93, 0.76];
        let fall = [1., 0.61, 0.25];
        let mut rising = 0;
        for t in 0..15 {
            let at = self.tip(t);
            let color = if self.pins(t) {
                [0.36, 0.72, 1.]
            } else if cycle & (1 << t) != 0 {
                if self.pull(t).unwrap().step == 1 {
                    rising |= 1 << t;
                    rise
                } else {
                    fall
                }
            } else {
                [0.66, 0.76, 0.83]
            };
            let base = foot(t);
            if self.puzzle.height(t) != 0 {
                strip(scene, [base, at], color);
                point(scene, base, color, 0.34);
            }
        }
        // Each segment joins a rise to a fall. Its midpoint is invariant:
        // keep that pivot visible as the segment rocks through it.
        for a in ticks(rising) {
            for b in ticks(cycle ^ rising) {
                let row = a % 3 == b % 3;
                if row || a % 5 == b % 5 {
                    let (p, q) = (self.tip(a), self.tip(b));
                    let pivot = std::array::from_fn(|i| (p[i] + q[i]) / 2.);
                    // The hinge runs across the row or column. Give each
                    // lever two rails so it stays visible over the floor grid.
                    let mut left = pivot;
                    let mut right = pivot;
                    let axis = if row { 2 } else { 0 };
                    left[axis] -= 0.04;
                    right[axis] += 0.04;
                    strip(scene, [left, p, right], rise);
                    strip(scene, [left, q, right], fall);
                    let ivory = [0.94, 0.92, 0.83];
                    strip(scene, [left, right], ivory);
                    point(scene, pivot, ivory, 0.7);
                }
            }
        }
        let label = if self.active.is_some() {
            "Compatible"
        } else {
            "Recovered"
        };
        let _ = writeln!(
            scene.summary,
            "{label} launch · doubled (1, i, j, k) in 1, φ"
        );
        let _ = writeln!(scene.summary, "{:?}", self.puzzle.state().doubled());
        let _ = writeln!(scene.summary, "Signed heights · row and column sums = 0");
        for row in 0..3 {
            for col in 0..5 {
                let t = (10 * row + 6 * col) % 15;
                let _ = write!(scene.summary, "{:4}", self.puzzle.height(t));
            }
            scene.summary.push('\n');
        }
    }
}

fn foot(t: usize) -> Vector {
    [(t % 5) as f64 - 2., 0., ((t % 3) as f64 - 1.) * 1.2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulling_a_shared_edge_keeps_the_other_loop_and_all_pivots_fixed() {
        let mut board = Board::default();
        assert!(board.pull(3).is_none());
        assert!(board.pull(4).is_none());
        for t in [2, 10, 5, 12] {
            board.pick(t);
        }
        let mut anchors = board.anchors();
        let (a, b) = (anchors.next().unwrap(), anchors.next().unwrap());
        let shared = ticks(board.puzzle.cycle(a) & board.puzzle.cycle(b))
            .next()
            .unwrap();
        for anchor in [a, b] {
            board.active = Some(anchor);
            let pull = board.pull(shared).unwrap();
            let prior = std::array::from_fn::<_, 15, _>(|t| board.puzzle.height(t));
            board.apply(pull, 1);
            assert_eq!(board.puzzle.height(shared), prior[shared] + 1);
            for i in 0..15 {
                if board.cycle() & (1 << i) == 0 {
                    assert_eq!(board.puzzle.height(i), prior[i]);
                    continue;
                }
                for j in ticks(board.cycle()).filter(|&j| j != i) {
                    if i % 3 == j % 3 || i % 5 == j % 5 {
                        assert_eq!(
                            board.puzzle.height(i) + board.puzzle.height(j),
                            prior[i] + prior[j]
                        );
                    }
                }
            }
            let restored = Board::decode(&board.encode()).unwrap();
            assert_eq!(restored.active, Some(anchor));
            assert_eq!(restored.puzzle.state(), board.puzzle.state());
        }
    }

    #[test]
    fn a_preview_predicts_freedom_not_the_new_reading() {
        for delta in [-1, 1] {
            let mut board = Board::default();
            let pull = board.pull(6).unwrap();
            board.apply(pull, delta);
            assert_eq!(board.puzzle.height(0), -i64::from(delta));
            board.pick(4);
            assert_eq!(board.preview(0), Some(0));
            assert_eq!(board.preview(3), Some(1));
            assert_eq!(board.preview(4), None);
            assert_eq!(board.receipt, None);
            board.pick(0);
            assert_eq!(board.receipt, Some((0, -i64::from(delta), 1)));
            assert_eq!(board.puzzle.free(), 0);
            board.pick(4);
            assert_eq!(board.preview(0), Some(1));
            board.pick(0);
            assert_eq!(board.puzzle.free(), 1);
        }
    }

    #[test]
    fn trade_in_either_order_and_replay_independent_loops() {
        let mut board = Board::default();
        board.pick(4);
        board.pick(0);
        assert_eq!(board.active, None);
        assert_eq!(
            Board::decode(&board.encode()).unwrap().puzzle.state(),
            board.puzzle.state()
        );
        board.pick(4);
        board.pick(0);
        assert_eq!(board.active, Some(0));
        // Replace two gaps by 10 and 12, making two loops with shared edges.
        for t in [2, 10, 5, 12] {
            board.pick(t);
        }
        assert_eq!(board.anchors().count(), 2);
        for (t, value) in board.anchors().zip([-2, 1]) {
            board.puzzle.lift(t, value);
            board.active = Some(t);
        }
        let restored = Board::decode(&board.encode()).unwrap();
        assert_eq!(restored.puzzle.state(), board.puzzle.state());
        assert_eq!(restored.cycle(), board.cycle());
        let mut scene = Scene::default();
        restored.draw(&mut scene);
        for t in 0..15 {
            let [x, y, z] = restored.tip(t);
            assert_eq!((x + 2.) as usize, t % 5);
            assert_eq!((z / 1.2 + 1.) as usize, t % 3);
            assert_eq!((y / 0.27).round() as i64, board.puzzle.height(t));
        }
    }
}
