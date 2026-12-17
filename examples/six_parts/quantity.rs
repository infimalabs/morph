use std::array;

/// Coefficients of φ^g ρ^p. Each ring operation checks its intermediates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Six(pub(crate) [[i128; 3]; 2]);

impl Six {
    pub(crate) fn whole(n: i128) -> Self {
        Six([[n, 0, 0], [0; 3]])
    }

    pub(crate) fn checked_golden(self) -> Option<Self> {
        let [a, b] = self.0;
        Some(Six([
            b,
            [
                a[0].checked_add(b[0])?,
                a[1].checked_add(b[1])?,
                a[2].checked_add(b[2])?,
            ],
        ]))
    }

    /// Sum over the two golden roots: a triple on `1, ρ, ρ²`.
    pub(crate) fn plastic_trace(self) -> [i128; 3] {
        array::from_fn(|p| self.0[0][p].strict_mul(2).strict_add(self.0[1][p]))
    }
}
