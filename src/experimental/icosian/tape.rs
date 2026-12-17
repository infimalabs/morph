//! Restore missing [`Icosian::unit_reading`] values at known ticks, optionally
//! correcting one bad reading. Slots are ticks 0 through 14 of the same marked
//! clock, before any sign changes. Neither operation infers the clock or phase.

use super::Icosian;

/// A unique integer completion within the requested error budget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Repair {
    /// State at tick zero. Later states need not fit the stored range.
    pub state: Icosian,
    /// Completed readings in the original sign convention.
    pub readings: [i64; 15],
    /// Bad tick and observed minus restored reading, if corrected.
    pub error: Option<(usize, i128)>,
}

/// Why the tape could not be restored.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// More than one integer tape fits, before applying storage limits.
    Ambiguous,
    /// No integer tape fits within the requested error budget.
    Inconsistent,
    /// A unique tape exists but a reading or the initial state cannot be stored.
    OutOfRange,
}

/// Fill `None` slots assuming every supplied reading is exact. This detects
/// any one error if the gaps form disjoint stars on the three rows and five
/// columns (tick modulo 3 and modulo 5); otherwise damage can go unnoticed.
pub fn restore(tape: [Option<i64>; 15]) -> Result<Repair, Error> {
    decode(tape, false)
}

/// Fill `None` slots allowing at most one wrong `Some`. Any fourteen readings
/// suffice. With fewer, the answer depends on where the gaps and damage lie.
/// Multiple errors can imitate a single fault.
///
/// ```
/// use morph::experimental::icosian::{Icosian, tape};
/// let mut q = Icosian::ONE;
/// let mut y = std::array::from_fn(|_| {
///     let reading = q.unit_reading();
///     q = q.tick().unwrap();
///     Some(reading)
/// });
/// y[6] = None;
/// y[0] = Some(9);
/// let fixed = tape::correct(y).unwrap();
/// assert_eq!(fixed.error, Some((0, 7)));
/// assert_eq!(fixed.state, Icosian::ONE);
/// ```
pub fn correct(tape: [Option<i64>; 15]) -> Result<Repair, Error> {
    decode(tape, true)
}

fn ends(t: usize) -> (usize, usize) {
    (t % 3, 3 + t % 5)
}

fn signed(t: usize, y: i128) -> i128 {
    if t.is_multiple_of(2) { y } else { -y }
}

// Each omitted edge joins its endpoints. Within such a component an unknown
// flow can redistribute the observed imbalance but cannot change its sum.
fn decode(tape: [Option<i64>; 15], allow_error: bool) -> Result<Repair, Error> {
    let mut component: [usize; 8] = std::array::from_fn(|i| i);
    let mut cycle = false;
    let mut gaps = [0u16; 8];
    let mut balance = [0i128; 8];
    let mut readings = [0; 15];
    for (t, &sample) in tape.iter().enumerate() {
        let (r, c) = ends(t);
        if let Some(y) = sample {
            readings[t] = y;
            let z = signed(t, i128::from(y));
            balance[r] += z;
            balance[c] -= z;
        } else {
            gaps[r] |= 1 << t;
            gaps[c] |= 1 << t;
            let (a, b) = (component[r], component[c]);
            cycle |= a == b;
            for label in &mut component {
                if *label == b {
                    *label = a;
                }
            }
        }
    }

    let mut sums = [0i128; 8];
    for (label, value) in component.into_iter().zip(balance) {
        sums[label] += value;
    }
    let error = if allow_error {
        locate(&tape, component, sums)?
    } else if sums == [0; 8] {
        None
    } else {
        return Err(Error::Inconsistent);
    };
    // Consistency is settled. Only a cycle can now leave free integer flows.
    if cycle {
        return Err(Error::Ambiguous);
    }
    if let Some((t, delta)) = error {
        let (r, c) = ends(t);
        let z = signed(t, delta);
        balance[r] -= z;
        balance[c] += z;
        readings[t] = narrow(i128::from(readings[t]) - delta)?;
    }

    // A leaf has only one possible fill. Even with extreme input words,
    // each flow is a signed cut sum of at most fifteen corrected readings.
    while let Some(v) = gaps.iter().position(|mask| mask.is_power_of_two()) {
        let bit = gaps[v];
        let t = bit.trailing_zeros() as usize;
        let (r, c) = ends(t);
        let z = if v == r { -balance[r] } else { balance[c] };
        readings[t] = narrow(signed(t, z))?;
        balance[r] += z;
        balance[c] -= z;
        gaps[r] ^= bit;
        gaps[c] ^= bit;
    }
    debug_assert_eq!(balance, [0; 8]);
    let state = Icosian::from_unit_readings(std::array::from_fn(|i| readings[i]))
        .ok_or(Error::OutOfRange)?;
    Ok(Repair {
        state,
        readings,
        error,
    })
}

fn narrow(y: i128) -> Result<i64, Error> {
    i64::try_from(y).map_err(|_| Error::OutOfRange)
}

fn locate(
    tape: &[Option<i64>; 15],
    component: [usize; 8],
    sums: [i128; 8],
) -> Result<Option<(usize, i128)>, Error> {
    // A crossing fault has exactly two opposite nonzero component sums.
    // A fault inside a component is indistinguishable from a clean tape.
    let count = sums.iter().filter(|&&s| s != 0).count();
    if count > 2 {
        return Err(Error::Inconsistent);
    }
    let mut found = None;
    for (t, sample) in tape.iter().enumerate() {
        if sample.is_none() {
            continue;
        }
        let (r, c) = ends(t);
        let (a, b) = (component[r], component[c]);
        if a == b {
            if count == 0 {
                return Err(Error::Ambiguous);
            }
        } else if sums[a] != 0 && sums[b] != 0 {
            if found.is_some() {
                return Err(Error::Ambiguous);
            }
            found = Some((t, signed(t, sums[a])));
        }
    }
    if count != 0 && found.is_none() {
        return Err(Error::Inconsistent);
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
