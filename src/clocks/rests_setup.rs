use super::{LIMIT, MOST, Rests, Step, grid, rests_room, turn_steps, window_basis, window_width};
#[cfg(test)]
use super::{MOST_CELLS, dot};
use std::vec::Vec;

struct RestGrid<const D: usize> {
    power: [f64; D],
    forms: [[i64; D]; D],
    scale: [f64; D],
    inset: [i128; D],
    bound: [i128; D],
}

fn rest_grid<const D: usize>(rests: [f64; D], width: f64) -> Option<RestGrid<D>> {
    // `power[r][k]` is rest `r` to the power `k`.
    let power: [[f64; D]; D] = rests.map(|t| {
        let mut next = 1.0;
        core::array::from_fn(|_| {
            let was = next;
            next *= t;
            was
        })
    });
    let (mut forms, mut scale) = ([[0_i64; D]; D], [0.0; D]);
    let (mut inset, mut bound) = ([0_i128; D], [0_i128; D]);
    for r in 1..D {
        let form = core::array::from_fn(|k| match k {
            0 => 0.0,
            k => power[r][k] - power[0][k],
        });
        let below = if r == D - 1 {
            0.0
        } else {
            width.min(1.0) / 2.0
        };
        (forms[r], scale[r]) = grid(form, below)?;
        let wide = (width * scale[r]).ceil();
        if !(forms[r][1] != 0 && wide < LIMIT) {
            return None;
        }
        (inset[r], bound[r]) = ((below * scale[r]) as i128, wide as i128);
    }
    Some(RestGrid {
        power: power[0],
        forms,
        scale,
        inset,
        bound,
    })
}

fn reading_weights<const D: usize>(rests: [f64; D]) -> [[f64; D]; D] {
    // `share[k][r]` is what reading `r` adds to coefficient `k`: the
    // coefficient of `xᵏ` in the polynomial that is one at rest `r` and
    // zero at every other rest.
    let mut share = [[0.0; D]; D];
    for r in 0..D {
        let mut poly = [0.0; D];
        poly[0] = 1.0;
        for (degree, s) in (0..D).filter(|&s| s != r).enumerate() {
            for k in (0..=degree + 1).rev() {
                let lower = if k > 0 { poly[k - 1] } else { 0.0 };
                poly[k] = (lower - rests[s] * poly[k]) / (rests[r] - rests[s]);
            }
        }
        for (row, value) in share.iter_mut().zip(poly) {
            row[r] = value;
        }
    }
    share
}

// The range of each coefficient over the whole numbers whose turn
// is within half a unit of zero, whose reaches are each within the
// window's width of zero, and whose climb is from zero to `depth`.
fn coefficient_range<const D: usize>(
    share: &[[f64; D]; D],
    width: f64,
    depth: f64,
) -> Option<([i64; D], [i64; D])> {
    let (mut from, mut to) = ([0_i64; D], [0_i64; D]);
    for k in 1..D {
        let (mut least, mut most) = (0.0, 0.0);
        for (r, weight) in share[k].iter().enumerate() {
            let (a, b) = match r {
                0 => (-0.5, 0.5),
                r if r == D - 1 => (-0.5, depth + 0.5),
                _ => (-width - 0.5, width + 0.5),
            };
            let (x, y) = (weight * a, weight * b);
            least += x.min(y);
            most += x.max(y);
        }
        if !(least.abs() < MOST && most.abs() < MOST) {
            return None;
        }
        (from[k], to[k]) = (least.floor() as i64 - 1, most.ceil() as i64 + 1);
    }
    Some((from, to))
}

struct WalkStart<const D: usize> {
    steps: Vec<Step<D>>,
    first: [i64; D],
}

fn cover_window<const D: usize>(
    mut found: Vec<window_basis::Candidate<D>>,
    bound: [i128; D],
    inset: [i128; D],
) -> Option<WalkStart<D>> {
    found.sort_unstable();
    // The places of the window, measured from its edge, that no
    // step yet fits from.
    let mut left = Vec::from([([0_i128; D], bound)]);
    let mut steps = Vec::new();
    let mut first = [0; D];
    for (key, step) in found {
        // Every predecessor of the origin on climb zero is the
        // negative of a candidate here, in reverse order.
        if key[0] == 0 && (1..D - 1).all(|r| (0..bound[r]).contains(&(inset[r] - key[r]))) {
            first = step.map(|a| -a);
        }
        let low = core::array::from_fn(|r| (-key[r]).max(0));
        let high = core::array::from_fn(|r| bound[r].min(bound[r] - key[r]));
        if cut(&mut left, low, high) {
            let mut adds = key;
            (adds[0], adds[D - 1]) = (0, key[0]);
            steps.push((step, adds));
        }
        if left.is_empty() {
            break;
        }
    }
    left.is_empty().then_some(WalkStart { steps, first })
}

impl<const D: usize> Rests<D> {
    pub(super) fn prepare<const REFERENCE: bool>(rests: [f64; D], count: u64) -> Option<Self> {
        if D < 2 {
            return None;
        }
        let room = rests_room(rests);
        let width = window_width(room, count, D - 1);
        if !(room > 0.0 && width > 0.0 && width < f64::INFINITY) {
            return None;
        }
        let RestGrid {
            power,
            forms,
            scale,
            inset,
            bound,
        } = rest_grid(rests, width)?;
        let share = reading_weights(rests);
        let range = |depth| coefficient_range(&share, width, depth);
        // Every step that can serve has each reach within the window's
        // width of zero. List those in order of climb, deeper until the
        // places each fits from cover the window.
        let mut depth = 4.0 * room / width.powi(D as i32 - 2);
        #[cfg(test)]
        let mut candidates = 0;
        for _ in 0..64 {
            let deep = depth * scale[D - 1];
            if !(0.0..LIMIT).contains(&deep) {
                return None;
            }
            let deep = deep as i128;
            let list = || window_basis::candidates(&forms, bound, deep, width * scale[D - 1]);
            #[cfg(test)]
            let list = || {
                if REFERENCE {
                    scanned_candidates(&forms, bound, deep, range(depth)?)
                } else {
                    list()
                }
            };
            let (found, _examined) = list()?;
            #[cfg(test)]
            {
                candidates += _examined;
            }
            if let Some(WalkStart { steps, first }) = cover_window(found, bound, inset) {
                // No coefficient outgrows its range before the last dot.
                range(4.0 * width + depth)?;
                return Some(Self {
                    power,
                    turn: turn_steps(rests),
                    forms,
                    scale,
                    inset,
                    bound,
                    width,
                    steps,
                    #[cfg(test)]
                    candidates,
                    whole: first,
                    dealt: 0,
                    count,
                });
            }
            depth *= 2.0;
        }
        None
    }
}

/// Original exact power-basis enumeration, independent of basis reduction.
#[cfg(test)]
fn scanned_candidates<const D: usize>(
    forms: &[[i64; D]; D],
    bound: [i128; D],
    deep: i128,
    (from, to): ([i64; D], [i64; D]),
) -> Option<(Vec<window_basis::Candidate<D>>, usize)> {
    let cells: f64 = (2..D).map(|k| (to[k] - from[k] + 1) as f64).product();
    if cells > MOST_CELLS {
        return None;
    }
    // Climb first, so that the order of the keys is the order of
    // climb, equal climbs by reach.
    let mut found: Vec<([i128; D], [i64; D])> = Vec::new();
    let mut whole = from;
    'cells: loop {
        // The first coefficients the reaches and the climb allow,
        // given the later ones.
        whole[1] = 0;
        let (mut first, mut last) = (i128::from(from[1]), i128::from(to[1]));
        for r in 1..D {
            let rest = dot(forms[r], whole);
            let slope = i128::from(forms[r][1]);
            let (low, high) = if r == D - 1 {
                (0, deep)
            } else {
                (1 - bound[r], bound[r] - 1)
            };
            let (low, high) = if slope > 0 {
                (low - rest, high - rest)
            } else {
                (rest - high, rest - low)
            };
            first = first.max(-(-low).div_euclid(slope.abs()));
            last = last.min(high.div_euclid(slope.abs()));
        }
        for a in first..=last {
            whole[1] = a as i64;
            let key = core::array::from_fn(|r| match r {
                0 => dot(forms[D - 1], whole),
                r if r == D - 1 => 0,
                r => dot(forms[r], whole),
            });
            if key > [0; D] {
                found.push((key, whole));
            }
        }
        let mut k = 2;
        loop {
            if k >= D {
                break 'cells;
            }
            if whole[k] < to[k] {
                whole[k] += 1;
                break;
            }
            whole[k] = from[k];
            k += 1;
        }
    }
    Some((found, cells as usize))
}

/// Take the box from `low` to `high` out of each box of `left`, on sides
/// `1..D − 1`; whether that took anything.
fn cut<const D: usize>(
    left: &mut Vec<([i128; D], [i128; D])>,
    low: [i128; D],
    high: [i128; D],
) -> bool {
    let mut took = false;
    let mut kept = Vec::new();
    for (mut from, mut to) in left.drain(..) {
        if (1..D - 1).any(|r| from[r].max(low[r]) >= to[r].min(high[r])) {
            kept.push((from, to));
            continue;
        }
        took = true;
        for r in 1..D - 1 {
            if from[r] < low[r] {
                let mut below = to;
                below[r] = low[r];
                kept.push((from, below));
                from[r] = low[r];
            }
            if high[r] < to[r] {
                let mut above = from;
                above[r] = high[r];
                kept.push((above, to));
                to[r] = high[r];
            }
        }
    }
    *left = kept;
    took
}
