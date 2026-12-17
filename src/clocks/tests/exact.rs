//! The dealers' decisions replayed in whole numbers for the heptagon's ring
//! itself, where the dealers hold its rests rounded to binary64; and what a
//! unit of the ring does to an address, its readings and its norm.
//! `docs/research/phase/rounding.md` reads the figures printed here.
use super::{HEPTAGON, Rests};
use crate::clocks::{
    HEPTAGON_LAW, HEPTAGON_STEPS, around, dot, forms, grid, law_steps, prepare, rests_room, room,
    turn_share, turn_steps,
};
use std::println;

#[cfg(feature = "experimental")]
mod midpoints;

/// `c₀ + c₁t + c₂t²` in the heptagon's ring, `t` its greatest rest.
type Ring = [i128; 3];

/// The heptagon's rests greatest first: `t`, then `t² − 2` and `1 − t − t²`
/// as doubling the angle carries it.
const SEVEN: [Ring; 3] = [[0, 1, 0], [-2, 0, 1], [1, -1, -1]];
/// The 14-gon's rests greatest first: the heptagon's negated.
const FOURTEEN: [Ring; 3] = [[-1, 1, 1], [2, 0, -1], [0, -1, 0]];

fn sum(a: Ring, b: Ring) -> Ring {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scaled(a: Ring, by: i128) -> Ring {
    a.map(|c| c * by)
}

fn less(a: Ring, b: Ring) -> Ring {
    sum(a, scaled(b, -1))
}

/// A product, reduced by `t³ = 1 + 2t − t²` and `t⁴ = −1 − t + 3t²`.
fn times(a: Ring, b: Ring) -> Ring {
    let mut p = [0_i128; 5];
    for (i, x) in a.into_iter().enumerate() {
        for (j, y) in b.into_iter().enumerate() {
            p[i + j] += x * y;
        }
    }
    [
        p[0] + p[3] - p[4],
        p[1] + 2 * p[3] - p[4],
        p[2] - p[3] + 3 * p[4],
    ]
}

/// The whole number with these coefficients read at the rest `u`.
fn at(a: [i64; 3], u: Ring) -> Ring {
    let [a0, a1, a2] = a.map(i128::from);
    sum(sum([a0, 0, 0], scaled(u, a1)), scaled(times(u, u), a2))
}

/// Reading `r` less the first: a reach for the middle rest, the climb for
/// the last.
fn across(rests: [Ring; 3], r: usize, a: [i64; 3]) -> Ring {
    less(at(a, rests[r]), at(a, rests[0]))
}

/// A ring number in binary64, for the readings no decision rests on.
fn value(z: Ring) -> f64 {
    let t = HEPTAGON[0];
    (z[2] as f64).mul_add(t * t, (z[1] as f64).mul_add(t, z[0] as f64))
}

/// A turn's place on the `2⁶⁴` circle before its cut to a share: each
/// coefficient times its step.
fn place<const N: usize>(steps: [u64; N], whole: [i64; N]) -> u64 {
    steps.iter().zip(whole).fold(0, |sum, (step, c)| {
        sum.wrapping_add(step.wrapping_mul(c as u64))
    })
}

const PLACES: u32 = 60;
const ONE: i128 = 1 << PLACES;
/// The places of the circle the ring's own turn is bounded on, and one
/// turn of it.
const CIRCLE: u32 = 100;
const WHOLE: i128 = 1 << CIRCLE;

/// Whole bounds, in units of `2⁻⁶⁰`, on the heptagon's greatest rest, on its
/// square and on the width of the window that holds `count` whole numbers;
/// and in units of `2⁻¹⁰⁰` on what that rest and its square each leave
/// past a whole number.
struct Exact {
    rest: [i128; 2],
    square: [i128; 2],
    width: [i128; 2],
    part: [[i128; 2]; 2],
}

/// Bounds on a whole number times a bounded one.
fn span(c: i128, [low, high]: [i128; 2]) -> [i128; 2] {
    if c < 0 {
        [c * high, c * low]
    } else {
        [c * low, c * high]
    }
}

/// Bounds, in units of `2⁻¹⁰⁰`, on `f = t − 1` and on `t² − 1 = 2f + f²`.
/// The law at `1 + f` is `f³ + 4f² + 3f − 1`; by Horner at `x · 2⁻¹⁰⁰` with
/// each product floored the true value is at least what comes out and less
/// than two units more.
fn parts() -> [[i128; 2]; 2] {
    let floored = |a: u128, b: u128| {
        let (low, high) = a.carrying_mul(b, 0);
        high << (128 - CIRCLE) | low >> CIRCLE
    };
    let one = 1_u128 << CIRCLE;
    let law = |x: u128| floored(floored(x + 4 * one, x) + 3 * one, x) as i128 - WHOLE;
    let (mut low, mut high) = (0, one / 2);
    while high - low > 1 {
        let middle = u128::midpoint(low, high);
        match law(middle) {
            value if value <= -2 => low = middle,
            value if value >= 0 => high = middle,
            _ => break,
        }
    }
    assert!(law(low) <= -2 && law(high) >= 0 && high - low <= 4);
    let square = [floored(low, low), floored(high, high) + 1];
    [
        [low as i128, high as i128],
        [
            (2 * low + square[0]) as i128,
            (2 * high + square[1]) as i128,
        ],
    ]
}

impl Exact {
    fn new(count: u64) -> Self {
        // The law by Horner at `x · 2⁻⁶⁰` with each product floored. For
        // `x` from one to two the true value is at least this and less than
        // three units more.
        let law = |x: i128| {
            let second = (((x + ONE) * x) >> PLACES) - 2 * ONE;
            ((second * x) >> PLACES) - ONE
        };
        let (mut low, mut high) = (ONE, 2 * ONE);
        while high - low > 1 {
            let middle = i128::midpoint(low, high);
            match law(middle) {
                value if value <= -3 => low = middle,
                value if value >= 1 => high = middle,
                // The law rises more than five units to a unit here.
                _ => {
                    (low, high) = (middle - 4, middle + 4);
                    break;
                }
            }
        }
        assert!(law(low) <= -3 && law(high) >= 1 && high - low <= 8);
        // Leave 104 places for the square of the 52-place root.
        let area = 7 * u128::from(count);
        assert!(area <= u128::MAX >> 104);
        let root = (area << 104).isqrt() as i128;
        Self {
            rest: [low, high],
            square: [(low * low) >> PLACES, ((high * high) >> PLACES) + 1],
            width: [root << 8, (root + 1) << 8],
            part: parts(),
        }
    }

    /// Bounds on a ring number at the greatest rest.
    fn bounds(&self, z: Ring) -> [i128; 2] {
        let (one, two) = (span(z[1], self.rest), span(z[2], self.square));
        [z[0] * ONE + one[0] + two[0], z[0] * ONE + one[1] + two[1]]
    }

    /// Bounds on a ring number's turn at the greatest rest, in units of
    /// `2⁻¹⁰⁰`: the lower one on the circle, the upper as far past it as
    /// the bounds are apart.
    fn turn(&self, z: Ring) -> [i128; 2] {
        let (one, two) = (span(z[1], self.part[0]), span(z[2], self.part[1]));
        let low = (one[0] + two[0]).rem_euclid(WHOLE);
        [low, low + one[1] + two[1] - one[0] - two[0]]
    }

    /// Bounds on a reach measured from the window's lower edge, half a unit
    /// below zero.
    fn inset(&self, reach: Ring) -> [i128; 2] {
        self.bounds(reach).map(|bound| bound + ONE / 2)
    }

    /// Bounds on a reading less the window's width.
    fn past(&self, [low, high]: [i128; 2]) -> [i128; 2] {
        [low - self.width[1], high - self.width[0]]
    }
}

/// Decisions of one kind: how many the dealer made, how many the ring
/// decides the other way, how many its bounds leave open, and how near
/// zero the nearest decided quantity came, in units of `2⁻⁶⁰`.
#[derive(Clone, Copy, Debug)]
struct Tally {
    asked: u64,
    differ: u64,
    open: u64,
    nearest: i128,
}

impl Tally {
    const NONE: Self = Self {
        asked: 0,
        differ: 0,
        open: 0,
        nearest: i128::MAX,
    };

    /// The dealer says whether the quantity within these bounds is below
    /// zero.
    fn below(&mut self, dealt: bool, [low, high]: [i128; 2]) {
        self.asked += 1;
        if low <= 0 && high >= 0 {
            self.open += 1;
            return;
        }
        self.differ += u64::from(dealt != (high < 0));
        self.nearest = self.nearest.min(low.abs().min(high.abs()));
    }

    /// The dealer names a whole number the bounds place between these two.
    fn whole(&mut self, dealt: i128, [low, high]: [i128; 2]) {
        self.asked += 1;
        if low == high {
            self.differ += u64::from(dealt != low);
        } else {
            self.open += 1;
        }
    }

    fn settled(&self) -> bool {
        self.asked > 0 && self.differ == 0 && self.open == 0
    }
}

/// What a replay of one dealer at one count found.
#[derive(Clone, Copy, Debug)]
struct Replay {
    /// Is a reach inside the window?
    edge: Tally,
    /// On which side of the seam is a turn?
    seam: Tally,
    /// Turn shares that are not the ring's own 53 places, and the farthest
    /// any is from them, in units of the last place around the circle.
    apart: u64,
    farthest: i128,
    /// The worst distance of a dealt reach from the ring's, in units of
    /// `2⁻⁶⁰`, and of a dealt turn before its cut to 53 places, in units of
    /// `2⁻¹⁰⁰`.
    reach_off: i128,
    turn_off: i128,
    /// Heights the dealer had to hold below one, and heights whose grid
    /// reading does not fit 63 bits.
    held: u64,
    wide: u64,
    /// The largest sum of the sizes of a dot's two coefficients.
    most: i64,
}

impl Replay {
    const NONE: Self = Self {
        edge: Tally::NONE,
        seam: Tally::NONE,
        apart: 0,
        farthest: 0,
        reach_off: 0,
        turn_off: 0,
        held: 0,
        wide: 0,
        most: 0,
    };

    /// A dealt reach on its grid against bounds on the ring's.
    fn reach(&mut self, grid: i128, scale: f64, [low, high]: [i128; 2]) {
        let dealt = grid * (ONE as f64 / scale) as i128;
        let off = (dealt - low).abs().max((dealt - high).abs());
        self.reach_off = self.reach_off.max(off);
    }

    /// A dealt turn, as its place on the `2⁶⁴` circle and the share shown,
    /// against bounds on the ring's.
    fn turn(&mut self, place: u64, share: f64, [low, high]: [i128; 2]) {
        let dealt = (share * (1_u64 << 53) as f64) as i128;
        assert_eq!(dealt, i128::from(place >> 11));
        let around = |gap: i128, turn: i128| {
            let gap = gap.rem_euclid(turn);
            gap.min(turn - gap)
        };
        let fine = i128::from(place) << (CIRCLE - 64);
        let off = around(fine - low, WHOLE).max(around(fine - high, WHOLE));
        self.turn_off = self.turn_off.max(off);
        // The ring's own 53 places, where its bounds agree on them.
        let own = [low, high].map(|bound| bound.rem_euclid(WHOLE) >> (CIRCLE - 53));
        self.seam.asked += 1;
        if own[0] != own[1] {
            self.seam.open += 1;
            return;
        }
        // The dealer's side of the seam: its turn is within half a turn of
        // the ring's, unless one of them wrapped and the other did not.
        self.seam.differ += u64::from((dealt - own[0]).abs() > 1 << 52);
        let gap = around(dealt - own[0], 1 << 53);
        self.apart += u64::from(gap != 0);
        self.farthest = self.farthest.max(gap);
    }

    fn height(&mut self, across: i128, scale: f64, width: f64) {
        self.held += u64::from(across as f64 / (scale * width) >= 1.0);
        self.wide += u64::from(i64::try_from(across).is_err());
    }
}

/// Certify the resulting steps, not the floating choices of search basis.
/// A mixed-sign combination of the two steps reaches at least one width;
/// every possible successor therefore uses only forward copies.
fn check_basis(exact: &Exact, rests: [Ring; 3], right: [i64; 3], left: [i64; 3]) {
    let forward = across(rests, 1, right);
    let back = scaled(across(rests, 1, left), -1);
    for magnitude in [forward, back] {
        let bounds = exact.bounds(magnitude);
        assert!(bounds[0] > 0 && exact.past(bounds)[1] < 0, "{bounds:?}");
    }
    assert!(exact.past(exact.bounds(sum(forward, back)))[0] > 0);
    for step in [right, left] {
        assert!(exact.bounds(across(rests, 2, step))[0] > 0);
    }
    assert_eq!((right[1] * left[2] - right[2] * left[1]).abs(), 1);
}

/// The crystal's own dealer at `count` dots, each of its decisions put to
/// the ring.
fn crystal(count: u64) -> Replay {
    let exact = Exact::new(count);
    let (mut walk, climb, _) = prepare(forms(), count, None).unwrap();
    let whole = |[i, j]: [i64; 2]| [0, i, j];
    let reach = |pair| across(SEVEN, 1, whole(pair));
    assert_eq!(walk.pair, [0; 2]);
    let [right, left] = walk.steps;
    check_basis(&exact, SEVEN, whole(right), whole(left));
    assert_eq!(dot(climb, right).signum() + dot(climb, left).signum(), 2);

    let mut replay = Replay::NONE;
    for _ in 0..count {
        let pair = walk.pair;
        let ahead = |step: [i64; 2]| [pair[0] + step[0], pair[1] + step[1]];
        let on_grid = dot(walk.reach, pair);
        let fits = on_grid + walk.offset + dot(walk.reach, right) < walk.bound;
        let beyond = exact.past(exact.inset(reach(ahead(right))));
        replay.edge.below(fits, beyond);
        if !fits {
            let short = on_grid + walk.offset + dot(walk.reach, left) < 0;
            replay.edge.below(short, exact.inset(reach(ahead(left))));
        }
        replay.reach(on_grid, walk.scale, exact.bounds(reach(pair)));
        let first = exact.turn(at(whole(pair), SEVEN[0]));
        replay.turn(place(walk.turn, pair), turn_share(walk.turn, pair), first);
        let (_, across) = walk.advance();
        replay.height(across, walk.scale, walk.width);
        replay.most = replay.most.max(pair[0].abs() + pair[1].abs());
    }
    replay
}

/// The walk at a law's rests at `count` dots, each step it tries put to the
/// ring.
fn walk(binary: [f64; 3], rests: [Ring; 3], count: u64) -> Replay {
    let exact = Exact::new(count);
    let mut walk = Rests::new(binary, count).unwrap();
    assert_eq!(walk.whole, [0; 3]);
    let &[(a, da), (b, db), (both, _)] = walk.steps.as_slice() else {
        panic!("unexpected steps: {:?}", walk.steps);
    };
    assert_eq!(both, core::array::from_fn(|k| a[k] + b[k]));
    let (right, left) = if da[1] > db[1] { (a, b) } else { (b, a) };
    check_basis(&exact, rests, right, left);
    // The walk additionally promises least climb first.
    let climbs = walk.steps.iter().map(|(step, _)| across(rests, 2, *step));
    let mut last = [0; 3];
    for climb in climbs {
        assert!(exact.bounds(less(climb, last))[0] > 0);
        last = climb;
    }

    let mut replay = Replay::NONE;
    for _ in 0..count {
        let whole = walk.whole;
        let on_grid = dot(walk.forms[1], whole);
        for (step, adds) in &walk.steps {
            let next = core::array::from_fn(|k| whole[k] + step[k]);
            let dealt = on_grid + walk.inset[1] + adds[1];
            let from_edge = exact.inset(across(rests, 1, next));
            replay.edge.below(dealt < 0, from_edge);
            replay
                .edge
                .below(dealt < walk.bound[1], exact.past(from_edge));
            if (0..walk.bound[1]).contains(&dealt) {
                break;
            }
        }
        replay.reach(
            on_grid,
            walk.scale[1],
            exact.bounds(across(rests, 1, whole)),
        );
        replay.turn(
            place(walk.turn, whole),
            walk.turn(whole),
            exact.turn(at(whole, rests[0])),
        );
        let (_, across) = walk.advance();
        replay.height(across[1], walk.scale[1], walk.width);
        replay.most = replay.most.max(whole[1].abs() + whole[2].abs());
    }
    replay
}

/// The crystal's window of `size`: is each climb below the width?
fn crystal_window(size: u64) -> Tally {
    let exact = Exact::new(size);
    let (mut walk, climb, scale) = prepare(forms(), size, Some(7.0)).unwrap();
    assert_eq!(walk.pair, [0; 2]);
    let [right, left] = walk.steps.map(|[i, j]| [0, i, j]);
    check_basis(&exact, SEVEN, right, left);
    let bound = (walk.width * scale).ceil() as i128;
    let mut deep = Tally::NONE;
    loop {
        let [i, j] = walk.pair;
        let inside = dot(climb, walk.pair) < bound;
        deep.below(
            inside,
            exact.past(exact.bounds(across(SEVEN, 2, [0, i, j]))),
        );
        if !inside {
            return deep;
        }
        walk.advance();
    }
}

/// A law's window of `size` at its rests: is each climb below the width,
/// and which whole number brings the first reading nearest zero?
fn rests_window(binary: [f64; 3], rests: [Ring; 3], size: u64) -> [Tally; 2] {
    let exact = Exact::new(size);
    let mut walk = Rests::new(binary, size).unwrap();
    let (mut deep, mut constant) = (Tally::NONE, Tally::NONE);
    loop {
        let whole = walk.whole;
        let inside = dot(walk.forms[2], whole) + walk.inset[2] < walk.bound[2];
        deep.below(inside, exact.past(exact.bounds(across(rests, 2, whole))));
        if !inside {
            return [deep, constant];
        }
        let nearest = exact
            .bounds(at(whole, rests[0]))
            .map(|bound| -(bound + ONE / 2).div_euclid(ONE));
        constant.whole(
            -(walk.reading(whole).round() as i128),
            [nearest[1], nearest[0]],
        );
        walk.advance();
    }
}

fn fourteen() -> [f64; 3] {
    [-HEPTAGON[2], -HEPTAGON[1], -HEPTAGON[0]]
}

/// Units of `2⁻⁶⁰` as a number.
fn units(count: i128) -> f64 {
    count as f64 / ONE as f64
}

fn every_decision_agrees(count: u64) {
    let deals = [
        ("crystal", crystal(count)),
        ("seven at rests", walk(HEPTAGON, SEVEN, count)),
        ("fourteen at rests", walk(fourteen(), FOURTEEN, count)),
    ];
    for (name, replay) in deals {
        let Replay { edge, seam, .. } = replay;
        println!(
            "{name}, {count}: edge {} asked, {} differ, {} open, nearest {:.3e}; \
             reach off {:.3e}; seam {} differ, {} open; turn off {:.3e}, \
             {} shares apart, farthest {}; held {}; wide {}; most {}",
            edge.asked,
            edge.differ,
            edge.open,
            units(edge.nearest),
            units(replay.reach_off),
            seam.differ,
            seam.open,
            replay.turn_off as f64 / WHOLE as f64,
            replay.apart,
            replay.farthest,
            replay.held,
            replay.wide,
            replay.most,
        );
        assert!(edge.settled() && seam.settled(), "{name} {count}");
        assert!(edge.nearest > replay.reach_off, "{name} {count}");
        assert_eq!(replay.held, 0, "{name} {count}");
        // Each step is within `2⁻⁶⁵ + 2⁻⁷⁰` of the law's, so a turn is
        // within that times the sizes of its coefficients before its cut,
        // and within one unit of the ring's last place after.
        let step = (WHOLE >> 65) + (WHOLE >> 70);
        assert!(replay.turn_off <= i128::from(replay.most) * step);
        assert!(replay.farthest <= 1, "{name} {count}");
    }
    let [seven, fourteen] = [(HEPTAGON, SEVEN), (fourteen(), FOURTEEN)]
        .map(|(binary, rests)| rests_window(binary, rests, count));
    let windows = [
        ("crystal window, climb", crystal_window(count)),
        ("seven window, climb", seven[0]),
        ("seven window, constant", seven[1]),
        ("fourteen window, climb", fourteen[0]),
        ("fourteen window, constant", fourteen[1]),
    ];
    for (name, tally) in windows {
        println!(
            "{name}, {count}: {} asked, {} differ, {} open",
            tally.asked, tally.differ, tally.open
        );
        assert!(tally.settled(), "{name} {count}");
    }
}

#[test]
fn every_decision_agrees_with_the_ring_at_small_counts() {
    for count in [1, 7, 100, 4_096] {
        every_decision_agrees(count);
    }
}

#[test]
#[ignore = "measurement: cargo test --release --lib every_decision_agrees_with_the_ring_to_1_048_576 -- --ignored --nocapture"]
fn every_decision_agrees_with_the_ring_to_1_048_576() {
    for count in [100_000, 1 << 20] {
        every_decision_agrees(count);
    }
}

#[test]
fn final_slot_can_need_the_order_guard_before_rank_loses_a_bit() {
    let n = (1_u64 << 52) + 2;
    assert_eq!((n - 1) as f64 + 0.5, n as f64);
    assert_eq!(crate::turn::order(n - 1, n), 1.0_f64.next_down());
}

#[test]
fn what_the_dealers_fix_once_is_exact_for_both_laws() {
    // The ring's rests are the laws' and the binary64 rests are theirs.
    let cube = |x: Ring| times(x, times(x, x));
    for (rests, binary, [a, b, c]) in [
        (SEVEN, HEPTAGON, [1, -2, -1]),
        (FOURTEEN, fourteen(), [-1, -2, 1_i128]),
    ] {
        for (rest, near) in rests.into_iter().zip(binary) {
            let law = sum(
                sum(cube(rest), scaled(times(rest, rest), a)),
                sum(scaled(rest, b), [c, 0, 0]),
            );
            assert_eq!(law, [0; 3]);
            assert!((value(rest) - near).abs() < 1e-14);
        }
        // The room is the root of the law's discriminant, a whole number
        // of its coefficients, and the dealers hold it exactly.
        let discriminant =
            18 * a * b * c - 4 * a * a * a * c + a * a * b * b - 4 * b * b * b - 27 * c * c;
        assert_eq!(discriminant, 49);
        assert_eq!(rests_room(binary), 7.0);
        // Each step of the turn is the nearest of `2⁶⁴` to its power of
        // the law's rest, whichever dealer takes it: all that the ring's
        // bounds hold lies within half a place of it.
        let walk = Rests::new(binary, 4_096).unwrap();
        let mut power = [1, 0, 0];
        for &step in &walk.turn {
            let [low, high] = Exact::new(1).turn(power);
            let fine = i128::from(step) << (CIRCLE - 64);
            let half = 1 << (CIRCLE - 65);
            assert!(high - half <= fine && fine <= low + half, "{step:x}");
            power = times(power, rests[0]);
        }
        // Half a unit is whole on the reach's grid.
        assert_eq!(2 * walk.inset[1], walk.scale[1] as i128);
        println!(
            "{binary:?}: reach grid 2^{}, climb grid 2^{}",
            walk.scale[1].log2(),
            walk.scale[2].log2()
        );
        assert_eq!(walk.inset[2], 0);
    }
    assert_eq!(room(forms()), 7.0);
    // The crystal's grids hold its binary64 forms with nothing rounded.
    let [_, reach, climb] = forms();
    assert!(grid(reach, 0.5).is_some() && grid(climb, 0.0).is_some());
    let seven = Rests::new(HEPTAGON, 4_096).unwrap();
    let (strip, ..) = prepare(forms(), 4_096, None).unwrap();
    assert_eq!(strip.turn, seven.turn[1..]);
    for count in [1, 4_096, 1 << 20] {
        let exact = Exact::new(count);
        let (walk, ..) = prepare(forms(), count, None).unwrap();
        assert_eq!(2 * walk.offset, walk.scale as i128);
        assert_eq!(walk.scale, 2_f64.powi(52));
        // The window's far edge on the grid is within 2⁻⁴⁰ of the ring's.
        let edge = walk.bound * (ONE as f64 / walk.scale) as i128;
        let off = exact.past([edge, edge]);
        println!(
            "{count}: far edge off by {:.3e} to {:.3e}",
            units(off[0]),
            units(off[1])
        );
        assert!(off.iter().all(|bound| bound.abs() < ONE >> 40), "{off:?}");
    }
}

/// A whole number's norm: the product of its three readings, a whole
/// number.
fn norm(z: [i64; 3]) -> i128 {
    let [first, second, third] = SEVEN.map(|rest| at(z, rest));
    let [norm, 0, 0] = times(first, times(second, third)) else {
        panic!("the norm of {z:?} is not whole");
    };
    norm
}

#[test]
fn a_unit_moves_an_address_by_whole_numbers_and_shears_the_dealers_readings() {
    let narrow = |z: Ring| z.map(|c| i64::try_from(c).unwrap());
    let logs = |z: [i64; 3]| SEVEN.map(|rest| value(at(z, rest)).abs().ln());
    // `t` and `1 + t`, and what multiplying by each does to coefficients.
    let units = [
        ([0, 1, 0], [[0, 0, 1], [1, 0, 2], [0, 1, -1]], 1),
        ([1, 1, 0], [[1, 0, 1], [1, 1, 2], [0, 1, 0]], -1),
    ];
    for (unit, table, sign) in units {
        let [a, b, c] = table.map(|row: [i128; 3]| row);
        let determinant = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
            + a[2] * (b[0] * c[1] - b[1] * c[0]);
        assert_eq!((norm(unit), determinant), (sign, sign));
        let stretch = logs(unit);
        assert!(stretch.iter().sum::<f64>().abs() < 1e-14);
        let read = SEVEN.map(|rest| at(unit, rest));
        for z in (0..343_i64).map(|n| [n % 7 - 3, n / 7 % 7 - 3, n / 49 - 3]) {
            let moved = narrow(times(at(unit, SEVEN[0]), at(z, SEVEN[0])));
            // The address moves by the table.
            let by_table = table.map(|row| dot(narrow(row), z));
            assert_eq!(moved.map(i128::from), by_table);
            // Each reading is scaled by the unit's own reading there.
            for (rest, scale) in SEVEN.into_iter().zip(read) {
                assert_eq!(at(moved, rest), times(scale, at(z, rest)));
            }
            // The norm keeps its size, and its sign with the unit's.
            assert_eq!(norm(moved), sign * norm(z));
            assert_eq!(norm(z) == 0, z == [0; 3]);
            // Reach and climb take a share of the first reading: a shear.
            for r in 1..3 {
                let sheared = sum(
                    times(read[r], across(SEVEN, r, z)),
                    times(less(read[r], read[0]), at(z, SEVEN[0])),
                );
                assert_eq!(across(SEVEN, r, moved), sheared);
            }
            // One more whole turn is the same dot, and a different one
            // after the unit.
            let turned = [z[0] + 1, z[1], z[2]];
            let after = narrow(times(at(unit, SEVEN[0]), at(turned, SEVEN[0])));
            assert_eq!(across(SEVEN, 1, turned), across(SEVEN, 1, z));
            assert_eq!(
                less(across(SEVEN, 1, after), across(SEVEN, 1, moved)),
                less(read[1], read[0])
            );
            assert_ne!(less(read[1], read[0]), [0; 3]);
            // In logarithms the unit is one shift, the same for every
            // whole number.
            if z != [0; 3] {
                let (from, to) = (logs(z), logs(moved));
                for k in 0..3 {
                    assert!((to[k] - from[k] - stretch[k]).abs() < 1e-9, "{z:?}");
                }
            }
        }
    }
    // The two shifts are independent: the area they span.
    let [first, second] = units.map(|(unit, ..)| logs(unit));
    let area = (first[0] * second[1] - first[1] * second[0]).abs();
    println!("shifts {first:.6?} {second:.6?}, area {area:.6}");
    assert!((area - 0.525_454_682).abs() < 1e-9);
}

#[test]
fn a_turn_takes_its_law_s_steps_only_where_the_first_rest_names_the_law_s() {
    // The heptagon's are worked out as the crate compiles, and are what
    // its law gives when a deal asks.
    assert_eq!(law_steps(HEPTAGON_LAW, HEPTAGON[0]), Some(HEPTAGON_STEPS));
    assert_eq!(turn_steps(HEPTAGON), HEPTAGON_STEPS);
    // The fourteen's law is the heptagon's with its rests negated.
    let steps = law_steps([1, -2, -1], fourteen()[0]);
    assert_eq!(steps, Some(turn_steps(fourteen())));
    let powers = |rest: f64| [1.0, rest, rest * rest].map(around);
    assert_ne!(turn_steps(HEPTAGON), powers(HEPTAGON[0]));
    // One place off the nearest binary64 names no rest of the law, in
    // either direction: the turn keeps that number's own powers.
    for rest in [HEPTAGON[0].next_up(), HEPTAGON[0].next_down()] {
        assert_eq!(law_steps(HEPTAGON_LAW, rest), None);
        let rests = [rest, HEPTAGON[1], HEPTAGON[2]];
        assert_eq!(turn_steps(rests), powers(rest));
    }
    // Rests of no whole law keep theirs too, as do two that are not a
    // law's whole set.
    assert_eq!(turn_steps([1.25, -0.5, -1.75]), powers(1.25));
    assert_eq!(
        turn_steps([HEPTAGON[0], HEPTAGON[1]]),
        powers(HEPTAGON[0])[..2]
    );
}

#[test]
fn a_law_s_step_is_within_its_bound_and_can_be_the_farther_of_two_places() {
    // The rests of `x² − bx + c` sum to the whole `b`, so the greater one
    // turns by one less the smaller, `s`. It names its law's, and the walk
    // handed both rests takes that law's steps.
    let (b, c) = (60_020_683_i64, 243_676_i64);
    let rest = 60_020_682.995_940_134;
    let steps = law_steps([c, -b], rest).expect("the greater rest names its law's");
    assert_eq!(turn_steps([rest, b as f64 - rest]), steps);
    // The law at `q · 2⁻⁷⁰`, times `2¹⁴⁰`: positive below `s`, negative
    // from there to the greater rest.
    let law = |q: i128| {
        let (b, c) = (i128::from(b), i128::from(c));
        q * q - ((b * q - (c << 70)) << 70)
    };
    // `s` where the turn is this many of `2⁻⁷⁰`.
    let short = |turn: i128| (1 << 70) - turn;
    let place = i128::from(steps[1]) << 6;
    // The turn is under the middle of the step taken and the place below
    // it, so that place is the nearer; and it is over that middle less
    // `2⁻⁷⁰`, so the step taken is within `2⁻⁶⁵ + 2⁻⁷⁰` of it.
    assert!(law(short(place - 32)) > 0);
    assert!(law(short(place - 33)) < 0);
}
