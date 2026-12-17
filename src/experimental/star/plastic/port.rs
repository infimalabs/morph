use super::History;
use crate::experimental::{
    bridge::{Bases, Smith, smith_bases},
    cartan::Cartan,
};
use std::{vec, vec::Vec};

/// Refusal of a marked coordinate conversion. Only `NonUnique` certifies
/// that a state exists but its other coordinates cannot be recovered.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortError {
    UnsupportedPort,
    WrongLength,
    OutsideImage,
    NonUnique,
    ArithmeticLimit,
}

/// A scalar tap of the **ordered** native E8, E9 or E10 reflection lap.
/// Coordinate labels are those of [`Cartan::e_series`], not centre-first
/// star labels. The last reflection acts first. The first sample is taken
/// before the first lap. A port describes one fixed rung, not a rank change.
///
/// E8: every port is unimodular. E9: only the long tip (7) is injective.
/// E10: every port is injective; port 5 admits an index-nine sublattice of
/// recurrence windows. Zero residual alone need not put a tape in that image.
/// At a noninjective port even an infinite tape cannot distinguish states
/// that differ by a kernel vector: the characteristic law determines every
/// later and earlier word from the first `n`.
pub struct Port {
    observations: Vec<Vec<i128>>,
    image: Smith,
    bases: Bases,
}

fn dot(a: impl Iterator<Item = i128>, b: impl Iterator<Item = i128>) -> Result<i128, PortError> {
    a.zip(b)
        .try_fold(0i128, |sum, (x, y)| sum.checked_add(x.checked_mul(y)?))
        .ok_or(PortError::ArithmeticLimit)
}

impl Port {
    /// Prepare rows `e_port C^j` and the integral changes of basis of the
    /// first `rank` rows. The last row gives the redundant word of `History`.
    pub fn new(rank: usize, port: usize) -> Result<Self, PortError> {
        if !(8..=10).contains(&rank) || port >= rank {
            return Err(PortError::UnsupportedPort);
        }
        let c = Cartan::e_series(rank)
            .and_then(|a| a.coxeter_element())
            .ok_or(PortError::ArithmeticLimit)?;
        let mut row = vec![0; rank];
        row[port] = 1;
        let mut observations = Vec::with_capacity(rank + 1);
        for _ in 0..rank {
            let next = (0..rank)
                .map(|j| dot(row.iter().copied(), c.iter().map(|r| i128::from(r[j]))))
                .collect::<Result<Vec<_>, _>>()?;
            observations.push(row);
            row = next;
        }
        let (image, bases) =
            smith_bases(observations.clone(), rank).ok_or(PortError::ArithmeticLimit)?;
        observations.push(row);
        Ok(Self {
            observations,
            image,
            bases,
        })
    }

    /// Smith factors of the map to the first `rank` chronological readings.
    pub fn image(&self) -> &Smith {
        &self.image
    }

    /// A basis over the integers of the native states invisible at this tap.
    pub fn kernel(&self) -> &[Vec<i128>] {
        &self.bases.columns[self.image.rank()..]
    }

    /// Fill the caller's ring with readings of `state`. A refusal does not
    /// modify the supplied words.
    pub fn encode<'a>(
        &self,
        state: &[i64],
        words: &'a mut [i64],
    ) -> Result<History<'a>, PortError> {
        if state.len() != self.image.source_dim() || words.len() != self.observations.len() {
            return Err(PortError::WrongLength);
        }
        let mut tmp = [0; 11];
        for (word, row) in tmp.iter_mut().zip(&self.observations) {
            let value = dot(row.iter().copied(), state.iter().copied().map(i128::from))?;
            *word = i64::try_from(value).map_err(|_| PortError::ArithmeticLimit)?;
        }
        words.copy_from_slice(&tmp[..words.len()]);
        // Cayley–Hamilton: the observations have zero residual by construction.
        Ok(History { words, head: 0 })
    }

    /// Recover the native state at the oldest word, including after the ring
    /// has advanced or retreated. If `U O V = D`, solve `D z = U tape` and
    /// return `V z` only if integral and unique. The last word is already
    /// checked by `History` admission and determined by its predecessors.
    pub fn decode(&self, tape: &History<'_>) -> Result<Vec<i64>, PortError> {
        let (a, b) = tape.as_slices();
        if a.len() + b.len() != self.observations.len() {
            return Err(PortError::WrongLength);
        }
        let mut z = [0; 10];
        for (i, row) in self.bases.rows.iter().enumerate() {
            let t = dot(
                row.iter().copied(),
                a.iter().chain(b).copied().map(i128::from),
            )?;
            match self.image.factors().get(i) {
                Some(&d) if t % d == 0 => z[i] = t / d,
                None if t == 0 => (),
                _ => return Err(PortError::OutsideImage),
            }
        }
        if !self.kernel().is_empty() {
            return Err(PortError::NonUnique);
        }
        (0..self.image.source_dim())
            .map(|i| {
                let value = dot(self.bases.columns.iter().map(|c| c[i]), z.iter().copied())?;
                i64::try_from(value).map_err(|_| PortError::ArithmeticLimit)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
