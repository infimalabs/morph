//! The orientation of three supplied binary64 points, without snapping.

use core::cmp::Ordering::{self, Equal, Greater, Less};

type Site = [f64; 2];

/// The six products of the turn of `p`, `q` and `r`, each with whether it
/// counts against.
pub(in crate::experimental::fill) fn products<T: Copy>(
    p: [T; 2],
    q: [T; 2],
    r: [T; 2],
) -> [(bool, [T; 2]); 6] {
    [
        (false, [q[0], r[1]]),
        (false, [r[0], p[1]]),
        (false, [p[0], q[1]]),
        (true, [q[1], r[0]]),
        (true, [r[1], p[0]]),
        (true, [p[1], q[0]]),
    ]
}

/// A float as its sign, a whole count below `2⁵³` and the power of two it
/// counts in.
fn counted(x: f64) -> (bool, u64, i32) {
    let bits = x.to_bits();
    let (raw, low) = ((bits >> 52 & 0x7ff) as i32, bits & ((1 << 52) - 1));
    if raw == 0 {
        (bits >> 63 == 1, low, -1074)
    } else {
        (bits >> 63 == 1, low | 1 << 52, raw - 1075)
    }
}

/// The bits of the piles compared at once.
const WINDOW: i32 = 120;

/// The turn on the dots as given, and how many windows it took. Each
/// product is a whole count below `2¹⁰⁶` times a power of two. A window
/// is 120 bits of both piles at one height: what the six counts hold
/// there is added for or against, below `2¹²³` in size. Below the window
/// each count still holds less than one of the window's last bit, so the
/// piles differ by the window's figure and less than the number of
/// counts left on either side. Past that the sign is known; short of it
/// the figure, under six, is owed to the next window down. With nothing
/// owed the next window starts at the highest bit left, and with nothing
/// left the piles are equal.
pub(in crate::experimental::fill) fn as_given(p: Site, q: Site, r: Site) -> (Ordering, u32) {
    let mut terms = [(0_u128, 0_i32, 0_i128); 6];
    let sites = products(p.map(counted), q.map(counted), r.map(counted));
    for (term, (against, [a, b])) in terms.iter_mut().zip(sites) {
        let way = if (a.0 != b.0) != against { -1 } else { 1 };
        *term = (u128::from(a.1) * u128::from(b.1), a.2 + b.2, way);
    }
    let (mut owed, mut top, mut windows) = (0_i128, 0_i32, 0);
    loop {
        if owed == 0 {
            let highest = (terms.iter().filter(|term| term.0 != 0))
                .map(|term| term.1 + 128 - term.0.leading_zeros() as i32)
                .max();
            let Some(highest) = highest else {
                return (Equal, windows);
            };
            top = highest;
        }
        windows += 1;
        let low = top - WINDOW;
        let mut apart = owed << WINDOW;
        let mut left = [0_i128; 2];
        for (count, power, way) in &mut terms {
            if *count == 0 {
                continue;
            }
            let shift = *power - low;
            let part = if shift >= 0 {
                core::mem::take(count) << shift
            } else if shift > -128 {
                let part = *count >> -shift;
                *count &= (1 << -shift) - 1;
                part
            } else {
                0
            };
            apart += *way * part as i128;
            left[usize::from(*way < 0)] += i128::from(*count != 0);
        }
        if left == [0, 0] {
            return (apart.cmp(&0), windows);
        }
        if apart >= left[1] {
            return (Greater, windows);
        }
        if -apart >= left[0] {
            return (Less, windows);
        }
        (owed, top) = (apart, low);
    }
}

/// Same filter as the upright component in `Hull::lower`, for flat sites.
#[cfg(test)]
pub(in crate::experimental::fill) fn uncertain([p, q, r]: [Site; 3]) -> bool {
    let [a, b] = [q[0] - p[0], q[1] - p[1]];
    let [c, d] = [r[0] - p[0], r[1] - p[1]];
    !super::certain_turn(a * d - b * c, a.abs() * d.abs() + b.abs() * c.abs())
}

/// The same addressed rows and indices, with no hull construction in
/// either inner loop. Each reader returns an orientation, not a quotient.
#[cfg(test)]
pub(in crate::experimental::fill) fn compare(
    turns: &[[Site; 3]],
    visit: impl FnOnce(&dyn Fn(usize) -> f64, &dyn Fn(usize) -> f64),
) {
    use super::{Hull, Spot};
    let points: std::vec::Vec<_> = turns
        .iter()
        .flatten()
        .map(|&[x, y]| Spot::new([x, 0.0], [y, 0.0]))
        .collect();
    let hull = Hull::new(&points, false);
    let face = |i: usize| [3 * i, 3 * i + 1, 3 * i + 2];
    visit(
        &|i| hull.scaled_side(hull.turned(face(i)), points.len()),
        &|i| hull.side(face(i), points.len()),
    );
}
