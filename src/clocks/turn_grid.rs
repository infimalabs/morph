use super::HEPTAGON;

/// A binary64 number modulo one as a position on the `2⁶⁴` circle: exact
/// when the number has at most 64 binary places, else cut off there.
pub(super) fn around(x: f64) -> u64 {
    let bits = x.to_bits();
    let exponent = (bits >> 52 & 0x7ff) as i32;
    let digits = (bits & ((1 << 52) - 1)) | u64::from(exponent != 0) << 52;
    // `x` is `±digits · 2^(shift − 64)`.
    let position = match exponent.max(1) - 1011 {
        shift @ 0..=63 => digits << shift,
        shift @ -63..=-1 => digits >> -shift,
        _ => 0,
    };
    if x < 0.0 {
        position.wrapping_neg()
    } else {
        position
    }
}

/// Binary places below the point in the whole numbers a law is read in.
const PLACES: u32 = 96;

/// A binary64 number in units of `2⁻⁹⁶`. `None` where it is not a whole
/// number of them below `2¹²⁶`.
const fn fine(x: f64) -> Option<i128> {
    const MOST: f64 = (1_u128 << 126) as f64;
    let units = x * (1_u128 << PLACES) as f64;
    let whole = units as i128;
    if -MOST < units && units < MOST && whole as f64 == units {
        Some(whole)
    } else {
        None
    }
}

/// The product of two numbers in units of `2⁻⁹⁶`, cut toward zero: within
/// one unit of it. `None` past `2¹²⁷` units.
const fn times(a: i128, b: i128) -> Option<i128> {
    const LOW: u128 = u64::MAX as u128;
    let (x, y) = (a.unsigned_abs(), b.unsigned_abs());
    let low = (x & LOW) * (y & LOW);
    let first = (x >> 64) * (y & LOW) + (low >> 64);
    let second = (x & LOW) * (y >> 64) + (first & LOW);
    let high = (x >> 64) * (y >> 64) + (first >> 64) + (second >> 64);
    let low = second << 64 | low & LOW;
    if high >> (PLACES - 1) != 0 {
        return None;
    }
    let size = (high << (128 - PLACES) | low >> PLACES) as i128;
    Some(if (a < 0) != (b < 0) { -size } else { size })
}

/// A monic law at `x`, both in units of `2⁻⁹⁶`: its coefficients below the
/// leading one are `law`, from the constant up, each below `2³⁰` in size.
const fn law_at<const D: usize>(law: [i64; D], x: i128) -> Option<i128> {
    let (mut sum, mut k) = (1 << PLACES, D);
    while k > 0 {
        k -= 1;
        let Some(product) = times(sum, x) else {
            return None;
        };
        let Some(next) = product.checked_add((law[k] as i128) << PLACES) else {
            return None;
        };
        sum = next;
    }
    Some(sum)
}

/// The steps of a law's turn around the `2⁶⁴` circle, read from the law's
/// whole coefficients and not from a rounded rest: step `k` is within
/// `2⁻⁶⁵ + 2⁻⁷⁰` of a turn of power `k` of the law's rest that `rest`
/// names. It is the place nearest a reading of that power held within
/// `2⁻⁷⁰` of a turn: the place nearest the power itself unless the power
/// lies that close to the middle of two places, where it may be either.
///
/// One step of Newton's rule from `rest` finds the law's own rest, which
/// is then held between two numbers where the law, read in whole numbers
/// of `2⁻⁹⁶`, takes opposite signs. `None` unless both of those round to
/// `rest` itself: a number that is not the binary64 nearest a rest of the
/// law names none. `None` too where a power is not held that closely.
pub(super) const fn law_steps<const D: usize>(law: [i64; D], rest: f64) -> Option<[u64; D]> {
    let gap = {
        let (down, up) = (rest - rest.next_down(), rest.next_up() - rest);
        if down < up { down } else { up }
    };
    let (Some(x), Some(half)) = (fine(rest), fine(gap / 2.0)) else {
        return None;
    };
    let Some(value) = law_at(law, x) else {
        return None;
    };
    let (mut slope, mut k) = (D as f64, D);
    while k > 1 {
        k -= 1;
        slope = slope * rest + k as f64 * law[k] as f64;
    }
    let shift = value as f64 / slope;
    if !(-(half as f64) < shift && shift < half as f64) {
        return None;
    }
    // Newton's rule leaves the square of the shift, the rounding of the
    // slope and what `law_at` lost: hold the rest that far either side and
    // more.
    let shift = shift as i128;
    let (near, margin) = (x - shift, (shift.abs() >> 44) + (1 << 8));
    if shift.abs() + margin >= half {
        return None;
    }
    // A reading is within `loss` units of what `law_at` gives: each product
    // is cut by under one, and the next multiplies that by under `size`.
    let size = (x.abs() >> PLACES) + 2;
    let (mut loss, mut k) = (0_i128, 1);
    while k < D {
        loss = loss.saturating_mul(size).saturating_add(1);
        k += 1;
    }
    let (Some(low), Some(high)) = (law_at(law, near - margin), law_at(law, near + margin)) else {
        return None;
    };
    if !(low < -loss && high > loss || low > loss && high < -loss) {
        return None;
    }
    // Power `k` of `near` is within `off` units of the rest's.
    let (mut power, mut off, mut k) = (near, margin, 1);
    let mut steps = [0; D];
    while k < D {
        if off > 1 << 26 {
            return None;
        }
        steps[k] = (((power >> (PLACES - 65)) + 1) >> 1) as u64;
        k += 1;
        if k < D {
            let held = ((power.abs() >> PLACES) + 2).saturating_mul(margin);
            off = off.saturating_mul(size).saturating_add(held + 1);
            power = match times(power, near) {
                Some(power) => power,
                None => return None,
            };
        }
    }
    Some(steps)
}

/// The heptagon's law `x³ + x² − 2x − 1` below its leading one, from the
/// constant up.
pub(super) const HEPTAGON_LAW: [i64; 3] = [-1, -2, 1];

/// The heptagon's turn as [`law_steps`] reads it from that law: each step
/// the place nearest its power of the greatest rest.
pub(super) const HEPTAGON_STEPS: [u64; 3] = match law_steps(HEPTAGON_LAW, HEPTAGON[0]) {
    Some(steps) => steps,
    None => panic!("the heptagon's greatest rest names its law's"),
};

/// The steps of the turn at these rests: the law's own by [`law_steps`]
/// where the rests' sums of products round to whole coefficients whose law
/// the first rest names, else that rest's binary64 powers, each cut at 64
/// places. The heptagon's own are worked out as the crate compiles.
// Run once a deal. Only the comparison with the heptagon's rests is built
// into its caller; the rest stays out of line to keep the walk's setup small.
#[inline]
pub(super) fn turn_steps<const D: usize>(rests: [f64; D]) -> [u64; D] {
    if rests.as_slice() == HEPTAGON {
        return core::array::from_fn(|k| HEPTAGON_STEPS[k]);
    }
    law_or_binary_steps(rests)
}

/// [`turn_steps`] for rests other than the heptagon's.
#[inline(never)]
fn law_or_binary_steps<const D: usize>(rests: [f64; D]) -> [u64; D] {
    let Some(&first) = rests.first() else {
        return [0; D];
    };
    // The coefficients below the leading one, from the constant up.
    let mut law = [0.0_f64; D];
    for (n, rest) in rests.into_iter().enumerate() {
        law[n] = if n > 0 { law[n - 1] } else { 0.0 } - rest;
        for k in (1..n).rev() {
            law[k] = law[k - 1] - rest * law[k];
        }
        if n > 0 {
            law[0] *= -rest;
        }
    }
    let whole = law.map(|c| c.round_ties_even() as i64);
    law.iter()
        .all(|c| c.abs() < (1_u64 << 30) as f64)
        .then(|| law_steps(whole, first))
        .flatten()
        .unwrap_or_else(|| {
            let mut power = 1.0;
            rests.map(|_| {
                let step = around(power);
                power *= first;
                step
            })
        })
}

/// The turn of a whole number as a share on `[0, 1)`: each coefficient
/// times its step, summed around the `2⁶⁴` circle. The whole turns drop
/// out as they form, so none builds up to cost the sum its last places.
pub(super) fn turn_share<const N: usize>(steps: [u64; N], whole: [i64; N]) -> f64 {
    let mut sum = 0_u64;
    for (step, &a) in steps.iter().zip(&whole) {
        sum = sum.wrapping_add(step.wrapping_mul(a as u64));
    }
    crate::turn::share(sum)
}
