use super::{Error, MAX_DEGREE, lasting};
use crate::experimental::{
    bridge::{Smith, smith},
    rank::next_word,
};
use std::vec::Vec;

#[cfg(test)]
mod tests;

/// Integer span of the scheduled windows of ports with the same least law.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Joint {
    /// On the original clock, oldest coefficient first.
    pub law: Vec<i64>,
    /// One row per port per scheduled start. `image_index()` is the product
    /// of the Smith factors; `image_gain()` is just the largest. At deficient
    /// rank this index is relative to the saturation, not the whole space.
    pub image: Smith,
    /// A port whose scheduled windows generate exactly this lattice. Refusal
    /// to find one in budget is not evidence that none exists.
    pub source: Result<Vec<i64>, Error>,
}

/// Price the integer information in one or more complete, equally long runs.
/// Supply the original tapes. For order `d` take windows of `d` consecutive
/// words **starting** at 0, `stride`, ..., `(d-1)*stride`. This is a schedule
/// of observations of a state, not a fit to a scalar decimation. No tap at
/// an intervening start participates. By Cayley–Hamilton for the integer
/// shift `T^stride`, every later scheduled row under the law is already in
/// this span. A shorter schedule may have a larger index or smaller rank.
///
/// As in [`super::read`], require `2*order + 1` words for the initial fit.
/// `Ok(None)` means no common nonconstant-order stretch covers all the tapes.
/// A zero stride, incomplete schedule or malformed input gives `Error::Shape`.
/// Arithmetic exhaustion refuses the affected calculation, not the law.
///
/// First try the original ports as generators. Then try up to `trials`
/// extra seeds by increasing maximum absolute coordinate, in units of the
/// first Smith factor. Every lattice vector has this common divisor. Each
/// successful port is long enough to read again at the original order limit
/// and to check all scheduled rows. The generator is only determined up to
/// a unit of the scheduled action. It does not identify a physical source.
///
/// ```
/// use morph::experimental::ports::joint;
/// let a = [2, 4, 2, 4, 2];
/// let b = [3, 6, 3, 6, 3];
/// let both = joint(&[&a, &b], 2, 1, 16).unwrap().unwrap();
/// assert_eq!(both.image.factors(), [1, 3]);
/// let source = both.source.unwrap();
/// assert_eq!(source[2..], source[..3]);
/// ```
pub fn joint(
    ports: &[&[i64]],
    order: usize,
    stride: usize,
    trials: usize,
) -> Result<Option<Joint>, Error> {
    let len = ports.first().ok_or(Error::Shape)?.len();
    if !(1..=MAX_DEGREE).contains(&order)
        || stride == 0
        || len < 2 * order + 1
        || ports.iter().any(|p| p.len() != len)
    {
        return Err(Error::Shape);
    }
    let mut law = Vec::new();
    for port in ports {
        let Some((fit, end)) = lasting(port, order)? else {
            return Ok(None);
        };
        if end != len || fit.len() == 1 || (!law.is_empty() && law != fit) {
            return Ok(None);
        }
        law = fit;
    }
    let d = law.len() - 1;
    if (len - d) / stride < d - 1 {
        return Err(Error::Shape);
    }
    let rows: Vec<_> = ports
        .iter()
        .flat_map(|p| p.windows(d).step_by(stride).take(d))
        .collect();
    let image = smith(d, &rows).ok_or(Error::Refused)?;
    let index = image.image_index().ok_or(Error::Refused)?;
    let length = (2 * order + 1).max(d + (d - 1) * stride);
    let source = generator(&law, &rows, stride, length, &image, index, trials);
    Ok(Some(Joint { law, image, source }))
}

fn generator(
    law: &[i64],
    rows: &[&[i64]],
    stride: usize,
    length: usize,
    image: &Smith,
    index: i128,
    trials: usize,
) -> Result<Vec<i64>, Error> {
    let d = law.len() - 1;
    // In nested row lattices, equal rank and equal saturation index force
    // equality. Equal Smith factors alone, without inclusion, would not.
    let same_size = |matrix: &[&[i64]]| -> Result<bool, Error> {
        let form = smith(d, matrix).ok_or(Error::Refused)?;
        Ok(form.rank() == image.rank() && form.image_index().ok_or(Error::Refused)? == index)
    };
    let mut port = Vec::with_capacity(length);
    let extend = |port: &mut Vec<i64>| -> Result<(), Error> {
        while port.len() < length {
            port.push(next_word(law, port).ok_or(Error::Refused)?);
        }
        Ok(())
    };
    for orbit in rows.chunks_exact(d) {
        if rows.len() == d || same_size(orbit)? {
            port.extend_from_slice(orbit[0]);
            extend(&mut port)?;
            return Ok(port);
        }
    }
    let unit = i64::try_from(image.factors()[0]).map_err(|_| Error::Refused)?;
    let mut radius = unit;
    port.resize(d, -radius);
    for _ in 0..trials {
        extend(&mut port)?;
        let mut orbit = [&[][..]; MAX_DEGREE];
        for (slot, window) in orbit[..d].iter_mut().zip(port.windows(d).step_by(stride)) {
            *slot = window;
        }
        // Membership of the seed suffices: the stack is closed under T^stride.
        if same_size(&orbit[..d])? {
            let mut augmented = Vec::with_capacity(rows.len() + 1);
            augmented.extend_from_slice(rows);
            augmented.push(&port[..d]);
            if same_size(&augmented)? {
                return Ok(port);
            }
        }
        port.truncate(d);
        // Advance in the shell, skipping the interior of earlier cubes.
        let Some(i) = port.iter().rposition(|&x| x < radius) else {
            radius = radius.checked_add(unit).ok_or(Error::Refused)?;
            port.fill(-radius);
            continue;
        };
        port[i] += unit;
        port[i + 1..].fill(-radius);
        if i == d - 1 && port[..i].iter().all(|x| x.abs() < radius) {
            port[i] = radius;
        }
    }
    Err(Error::Refused)
}
