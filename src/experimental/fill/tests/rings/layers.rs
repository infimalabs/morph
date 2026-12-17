//! A third turn from inside the heptagon's ring. With the third turn `q` of
//! the first plus `r` of the second, less whole turns, every dot lies on
//! the wrapped plane `z = q·x + r·y` of the share cube. The layer of a dot
//! is read in whole numbers from its three turn words, checked against the
//! layer its exact steps give, and the layers are measured in the cube and
//! in the ball.

use super::super::bands::{ball, spacing};
use super::{THREE, Whole, first_turn, times};
use crate::experimental::bend::Chart;
use crate::experimental::fill::{BallRadii, closest_pair};
use crate::{clocks, cover, turn};
use std::{println, vec, vec::Vec};

type Point = [f64; 3];

/// Two turns of the ring and a third that is `q` of the first plus `r` of
/// the second less `whole` turns, each below one at the first rest, with
/// the step of each on the `2⁶⁴` circle. `slack` bounds how far each word
/// lies from its exact step, in units of the circle.
struct Relation {
    name: &'static str,
    q: i64,
    r: i64,
    whole: i64,
    turns: [Whole; 3],
    words: [u64; 3],
    slack: [f64; 3],
}

/// A whole number of the ring read at the rest `at`.
fn read([a, b, c]: Whole, at: usize) -> f64 {
    let t = clocks::HEPTAGON[at];
    (c as f64).mul_add(t, b as f64).mul_add(t, a as f64)
}

/// The product of a whole number's three readings: the determinant of
/// multiplying by it.
fn norm(x: Whole) -> i128 {
    let t = [0, 1, 0];
    let [a, b, c] = [x, times(x, t), times(x, times(t, t))].map(|row| row.map(i128::from));
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

/// The whole part of `i` times `turn` at the first rest, exact. A reading
/// within a millionth of a whole number is decided by the sign of the norm
/// of the difference: there its two other readings are `i` times the gap
/// between the turn's readings, far from zero, so their signs are certain.
fn whole_part(i: i64, turn: Whole) -> i64 {
    let scaled = turn.map(|c| i * c);
    let near = read(scaled, 0);
    let whole = near.round();
    if i == 0 || turn == [0; 3] || (near - whole).abs() > 1e-6 {
        return near.floor() as i64;
    }
    let over = [scaled[0] - whole as i64, scaled[1], scaled[2]];
    let others = read(over, 1) * read(over, 2);
    assert!(others.abs() > 1e-3 && norm(over) != 0);
    whole as i64 - i64::from((norm(over) > 0) != (others > 0.))
}

impl Relation {
    fn new(name: &'static str, [q, r]: [i64; 2], [first, second]: [Whole; 2]) -> Self {
        let sum: Whole = core::array::from_fn(|k| q * first[k] + r * second[k]);
        let whole = read(sum, 0).floor() as i64;
        let third = [sum[0] - whole, sum[1], sum[2]];
        Self {
            name,
            q,
            r,
            whole,
            turns: [first, second, third],
            words: [0; 3],
            slack: [1.; 3],
        }
    }

    /// The third word carried from the first two: `q` of one plus `r` of
    /// the other on the circle.
    fn carried(mut self, [a, b]: [u64; 2]) -> Self {
        let carry = (self.q as u64)
            .wrapping_mul(a)
            .wrapping_add((self.r as u64).wrapping_mul(b));
        self.words = [a, b, carry];
        self.slack[2] = (self.q.abs() + self.r.abs()) as f64;
        self
    }

    fn words(&self, i: u64) -> [u64; 3] {
        self.words.map(|step| i.wrapping_mul(step))
    }

    /// The layer of a dot from its three turn words: the whole number of
    /// turns nearest `q·x + r·y − z`.
    fn layer(&self, [x, y, z]: [u64; 3]) -> i64 {
        let sum =
            i128::from(self.q) * i128::from(x) + i128::from(self.r) * i128::from(y) - i128::from(z);
        ((sum + (1 << 63)) >> 64) as i64
    }

    /// The layer of dot `i` from its exact steps: `q·x + r·y − z` of its
    /// exact shares, a whole number.
    fn exact_layer(&self, i: i64) -> i64 {
        let [a, b, c] = self.turns.map(|turn| whole_part(i, turn));
        i * self.whole - self.q * a - self.r * b + c
    }

    /// What the stored words miss the relation by for each dot, in units of
    /// the circle.
    fn residue(&self) -> i64 {
        let [a, b, c] = self.words;
        (self.q as u64)
            .wrapping_mul(a)
            .wrapping_add((self.r as u64).wrapping_mul(b))
            .wrapping_sub(c) as i64
    }

    /// The count below which the words' layer is certainly the exact one.
    /// A word within `slack` of its exact step wraps where the exact turn
    /// does unless `i` turns come within `i·slack / 2⁶⁴` of a whole number.
    /// That difference has a whole norm of at least one and its other two
    /// readings are at most `i` times the gaps between the turn's readings
    /// plus a half, so it is at least one over their product. The residue
    /// must also stay under half a turn.
    fn certain(&self) -> u64 {
        let circle = 2_f64.powi(64);
        let wraps = |i: f64| {
            (self.turns.iter().zip(self.slack)).all(|(&turn, slack)| {
                let gap = |at| (read(turn, at) - read(turn, 0)).abs() * (1. + 1e-9);
                slack * i * gap(1).mul_add(i, 0.5) * gap(2).mul_add(i, 0.5) < circle
            })
        };
        let (mut low, mut high) = (1_u64, 1 << 40);
        while high - low > 1 {
            let middle = low + (high - low) / 2;
            if wraps(middle as f64) {
                low = middle;
            } else {
                high = middle;
            }
        }
        match self.residue().unsigned_abs() {
            0 => low,
            miss => low.min((1 << 63) / miss),
        }
    }

    /// First and last labels, including the origin even when it stands alone.
    fn labels(&self) -> core::ops::RangeInclusive<i64> {
        let first = self.q.min(0) + self.r.min(0);
        let past = self.q.max(0) + self.r.max(0);
        first..=0.max(past - 1)
    }

    fn lean(&self) -> f64 {
        ((self.q * self.q + self.r * self.r + 1) as f64).sqrt()
    }
}

/// The same-ring row of the three laws' first turns, then seven's own two
/// turns by powers with the third carried from them.
fn relations() -> Vec<Relation> {
    let [alpha, beta, gamma] = THREE.map(|law| first_turn(law).unwrap());
    let [a, b, c] = THREE.map(|[a, b, c]| cover::powers([c, b, a]).unwrap());
    let seven = [a.steps()[0], a.steps()[1]];
    let square = times(alpha, alpha);
    let mut laws = Relation::new("laws 1 -1", [1, -1], [alpha, beta]);
    laws.words = [seven[0], b.steps()[0], c.steps()[0]];
    assert_eq!(laws.turns[2], gamma);
    let mut all = vec![laws];
    for (name, pair) in [
        ("seven 1 1", [1, 1]),
        ("seven 2 1", [2, 1]),
        ("seven 3 2", [3, 2]),
        ("seven 18 18", [18, 18]),
    ] {
        all.push(Relation::new(name, pair, [alpha, square]).carried(seven));
    }
    for relation in &all {
        for (turn, word) in relation.turns.into_iter().zip(relation.words) {
            let exact = read(turn, 0);
            assert!((0.0..1.).contains(&exact));
            let shown = turn::share(word);
            assert!(
                (exact - shown).abs() < 1e-12,
                "{}: {exact} {shown}",
                relation.name
            );
        }
    }
    all
}

#[test]
fn the_origin_can_have_a_layer_to_itself() {
    let seven = cover::powers([-1, -2, 1]).unwrap();
    let alpha = first_turn(THREE[0]).unwrap();
    for (pair, labels) in [([-1, 0], -1..=0), ([-1, -1], -2..=0), ([0, 0], 0..=0)] {
        let relation = Relation::new("origin", pair, [alpha, times(alpha, alpha)])
            .carried([seven.steps()[0], seven.steps()[1]]);
        assert_eq!(relation.labels(), labels);
        let mut seen = vec![false; labels.clone().count()];
        for i in 0..256 {
            let layer = relation.layer(relation.words(i));
            assert_eq!(layer, relation.exact_layer(i as i64));
            assert_eq!(layer == 0, i == 0 || pair == [0, 0]);
            seen[(layer - labels.start()) as usize] = true;
        }
        assert!(seen.into_iter().all(|found| found));
    }
}

#[test]
fn a_dots_layer_is_read_from_its_three_turn_words() {
    let all = relations();
    assert_eq!(all.iter().map(Relation::residue).max(), Some(1));
    assert!(all[0].certain() > 1 << 20);
    for relation in &all {
        let labels = relation.labels();
        let mut counts = vec![0_usize; labels.clone().count()];
        for i in 0..1_u64 << 20 {
            let layer = relation.layer(relation.words(i));
            assert_eq!(
                layer,
                relation.exact_layer(i as i64),
                "{} {i}",
                relation.name
            );
            counts[usize::try_from(layer - labels.start()).unwrap()] += 1;
            let n = i + 1;
            if n == 16_384 || n == 1_048_576 {
                assert!(counts.iter().all(|&count| count > 0), "{}", relation.name);
                println!("{n} {} layers {labels:?}: {counts:?}", relation.name);
            }
        }
    }
}

/// Points of `[-1, 1]³` in boxes, to find the nearest of them that `keep`
/// admits.
struct Boxes<'a> {
    points: &'a [Point],
    side: f64,
    across: usize,
    start: Vec<u32>,
    sorted: Vec<u32>,
}

impl<'a> Boxes<'a> {
    fn new(points: &'a [Point], side: f64) -> Self {
        let across = ((2. / side).ceil() as usize).clamp(1, 200);
        let mut boxes = Self {
            points,
            side: 2. / across as f64,
            across,
            start: vec![0; across.pow(3) + 1],
            sorted: vec![0; points.len()],
        };
        for p in points {
            let k = boxes.home(boxes.cell(*p));
            boxes.start[k + 1] += 1;
        }
        for k in 0..across.pow(3) {
            boxes.start[k + 1] += boxes.start[k];
        }
        let mut next = boxes.start.clone();
        for (at, p) in points.iter().enumerate() {
            let k = boxes.home(boxes.cell(*p));
            boxes.sorted[next[k] as usize] = at as u32;
            next[k] += 1;
        }
        boxes
    }

    fn cell(&self, p: Point) -> [i64; 3] {
        p.map(|v| (((v + 1.) / self.side) as i64).clamp(0, self.across as i64 - 1))
    }

    fn home(&self, cell: [i64; 3]) -> usize {
        cell.iter().fold(0, |k, &c| k * self.across + c as usize)
    }

    /// The distance from `p` to the nearest point `keep` admits. A point in
    /// a box `ring` boxes off lies at least `ring − 1` sides away.
    fn nearest(&self, p: Point, keep: impl Fn(usize) -> bool) -> f64 {
        let centre = self.cell(p);
        let mut best = f64::INFINITY;
        let inside = |c: i64| (0..self.across as i64).contains(&c);
        for ring in 0..self.across as i64 {
            if best.sqrt() <= (ring - 1) as f64 * self.side {
                break;
            }
            for dx in -ring..=ring {
                for dy in -ring..=ring {
                    let edge = dx.abs().max(dy.abs()) == ring;
                    let step = if edge { 1 } else { (2 * ring).max(1) as usize };
                    for dz in (-ring..=ring).step_by(step) {
                        let cell = [centre[0] + dx, centre[1] + dy, centre[2] + dz];
                        if !cell.into_iter().all(inside) {
                            continue;
                        }
                        let k = self.home(cell);
                        for &at in &self.sorted[self.start[k] as usize..self.start[k + 1] as usize]
                        {
                            let q = self.points[at as usize];
                            let squared: f64 = (0..3).map(|k| (p[k] - q[k]).powi(2)).sum();
                            if squared < best && keep(at as usize) {
                                best = squared;
                            }
                        }
                    }
                }
            }
        }
        best.sqrt()
    }
}

/// The greatest of `far` near `start` and where, climbing by steps that
/// halve.
fn climb<const D: usize>(
    start: [f64; D],
    steps: [f64; D],
    far: impl Fn([f64; D]) -> f64,
) -> (f64, [f64; D]) {
    let (mut at, mut best, mut steps) = (start, far(start), steps);
    for _ in 0..40 {
        let mut moved = false;
        for way in 0..3_usize.pow(D as u32) {
            let next: [f64; D] = core::array::from_fn(|k| {
                at[k] + steps[k] * ((way / 3_usize.pow(k as u32) % 3) as f64 - 1.)
            });
            let found = far(next);
            if found > best {
                (at, best, moved) = (next, found, true);
            }
        }
        if !moved {
            steps = steps.map(|step| step / 2.);
        }
    }
    (best, at)
}

/// The largest few of `found`, greatest first.
fn keep_best<T: Copy>(best: &mut Vec<(f64, T)>, found: (f64, T)) {
    best.push(found);
    best.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    best.truncate(6);
}

#[test]
#[ignore = "measures the layers of five relations in the cube and the ball"]
fn layers_in_the_cube_and_the_ball() {
    let all = relations();
    for relation in &all {
        println!(
            "{}: {} layers, residue {} a dot, exact layer certain below {} dots",
            relation.name,
            relation.labels().count(),
            relation.residue(),
            relation.certain()
        );
    }
    for n in [16_384_usize, 1_048_576] {
        for relation in &all {
            print_layers(relation, n);
        }
    }
}

fn print_layers(relation: &Relation, n: usize) {
    let words: Vec<_> = (0..n as u64).map(|i| relation.words(i)).collect();
    let layers: Vec<_> = words.iter().map(|&w| relation.layer(w)).collect();
    let shares: Vec<Point> = words.iter().map(|w| w.map(turn::share)).collect();
    // The side of a square that holds one dot's share of the sheet,
    // in shares: the sheet over the unit square has area `lean`.
    let lean = relation.lean();
    let tile = (lean / n as f64).sqrt();
    for closes in [false, true] {
        let place = |shares: &[Point]| -> Vec<Point> {
            if closes {
                ball(shares)
            } else {
                shares
                    .iter()
                    .map(|p| Chart::Cube.place(p).unwrap())
                    .collect()
            }
        };
        let unit = if closes {
            spacing(n)
        } else {
            2. / (n as f64).cbrt()
        };
        let points = place(&shares);
        let [least, median] = sheet_gaps(relation, &shares, &points, closes, unit);
        let mut piece = Vec::new();
        let pair_within = relation
            .labels()
            .map(|layer| {
                piece.clear();
                piece.extend((0..n).filter(|&i| layers[i] == layer).map(|i| points[i]));
                closest_pair(&piece)
            })
            .fold(f64::INFINITY, f64::min);
        let (hole_within, [x, y, _], tip) =
            layer_hole(relation, &points, &layers, lean, tile, place);
        let pair = closest_pair(&points);
        let hole = if closes {
            BallRadii::new(&points).unwrap().largest(|| false).unwrap()
        } else {
            cube_hole(&points, lean)
        };
        println!(
            "{n} {} {}: gap least {:.3} median {:.3}; in a layer pair {:.4} hole {:.4} on layer {tip} at shares {x:.4} {y:.4}; whole pair {:.4} hole {:.3}",
            relation.name,
            if closes { "ball" } else { "cube" },
            least,
            median,
            pair_within / unit,
            hole_within / unit,
            pair / unit,
            hole / unit,
        );
        if !closes {
            println!(
                "{n} {} cube: planes {:.3} apart; in a layer's own spacing pair {:.3} hole {:.3}",
                relation.name,
                (n as f64).cbrt() / lean,
                pair_within / (2. * tile),
                hole_within / (2. * tile),
            );
        }
    }
}

fn sheet_gaps(
    relation: &Relation,
    shares: &[Point],
    points: &[Point],
    closes: bool,
    unit: f64,
) -> [f64; 2] {
    let (q, r) = (relation.q as f64, relation.r as f64);
    let n = shares.len();
    // Whole sheets between two shares, longitude taken the short way where it closes.
    let between = |from: &Point, to: &Point| {
        let mut dx = to[0] - from[0];
        if closes {
            dx -= dx.round();
        }
        (q * dx + r * (to[1] - from[1]) - (to[2] - from[2])).round() as i64
    };
    let mut gaps: Vec<f64> = (0..256)
        .map(|k| k * (n / 256))
        .map(|i| {
            let squared = (0..n)
                .filter(|&j| between(&shares[i], &shares[j]) != 0)
                .map(|j| (0..3).map(|k| (points[i][k] - points[j][k]).powi(2)).sum())
                .fold(f64::INFINITY, f64::min);
            squared.sqrt() / unit
        })
        .collect();
    gaps.sort_unstable_by(f64::total_cmp);
    [gaps[0], gaps[128]]
}

fn layer_hole(
    relation: &Relation,
    points: &[Point],
    layers: &[i64],
    lean: f64,
    tile: f64,
    place: impl Fn(&[Point]) -> Vec<Point>,
) -> (f64, Point, i64) {
    let (q, r) = (relation.q as f64, relation.r as f64);
    let along = [q, r].map(|v| v / q.hypot(r));
    // Places on the sheet a third of a tile apart each way,
    // each against the dots of its own layer.
    let fine = Boxes::new(points, 4. * 2. * tile);
    let on_sheet = |[u, v]: [f64; 2]| -> Option<(Point, i64)> {
        let [x, y] = [along[0] * u - along[1] * v, along[1] * u + along[0] * v];
        let lift = q * x + r * y;
        ((0.0..1.).contains(&x) && (0.0..1.).contains(&y))
            .then(|| ([x, y, lift - lift.floor()], lift.floor() as i64))
    };
    let far_within = |at: [f64; 2]| {
        on_sheet(at).map_or(0., |(share, layer)| {
            fine.nearest(place(&[share])[0], |j| layers[j] == layer)
        })
    };
    let steps = [tile / 3. / lean, tile / 3.];
    let reach = along[0].abs() + along[1].abs();
    let mut best = Vec::new();
    let mut row = Vec::new();
    let mut u = -reach;
    while u < reach {
        row.clear();
        let mut v = -reach;
        while v < reach {
            row.extend(on_sheet([u, v]).map(|found| (found, v)));
            v += steps[1];
        }
        let placed = place(&row.iter().map(|found| found.0.0).collect::<Vec<_>>());
        for (&((_, layer), v), p) in row.iter().zip(placed) {
            let far = fine.nearest(p, |j| layers[j] == layer);
            if best.last().is_none_or(|&(least, _)| far > least) || best.len() < 6 {
                keep_best(&mut best, (far, [u, v]));
            }
        }
        u += steps[0];
    }
    let (hole, at) = best
        .iter()
        .map(|&(_, at)| climb(at, steps, far_within))
        .fold((0., [0.; 2]), |a, b| if b.0 > a.0 { b } else { a });
    let (share, tip) = on_sheet(at).unwrap();
    (hole, share, tip)
}

fn cube_hole(points: &[Point], lean: f64) -> f64 {
    // Places through the cube a twelfth of the planes' gap apart,
    // and no more than 128 to a side.
    let gap = 2. / lean;
    let coarse = Boxes::new(points, gap / 16.);
    let step = (gap / 12.).max(2. / 128.);
    let far = |p: Point| {
        if p.iter().all(|v| v.abs() <= 1.) {
            coarse.nearest(p, |_| true)
        } else {
            0.
        }
    };
    let side = (2. / step).ceil() as usize;
    let at = |k: usize| (k as f64 + 0.5) * step - 1.;
    let mut best = Vec::new();
    for a in 0..side {
        for b in 0..side {
            for c in 0..side {
                let p = [at(a), at(b), at(c)];
                let found = far(p);
                if best.len() < 6 || best.last().is_some_and(|&(least, _)| found > least) {
                    keep_best(&mut best, (found, p));
                }
            }
        }
    }
    best.iter()
        .map(|&(_, p)| climb(p, [step; 3], far).0)
        .fold(0., f64::max)
}
