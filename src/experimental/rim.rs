//! Restack three integer bands from `ABC` to `CBA`, preserving each offset.
//! Run `cargo run --release --features experimental --example rim_return` to
//! compare literal exchanges with a final-rank shortcut on a certified rim.

/// An exchange on ranks `0..total` with two fixed interior cuts.
/// Every step is a permutation. Period six is a property of particular cuts,
/// not of the exchange in general.
///
/// ```
/// use morph::{experimental::rim::Rim, partition::Partition};
///
/// let rim = Rim::from_ends([40, 48, 64]).unwrap();
/// let sensor = Partition::from_ends(&[32, 64]).unwrap();
/// let image = rim.step(15).unwrap();
/// assert_eq!(image, 39);
/// assert_eq!(rim.inverse().step(image), Some(15));
/// // The coarse sensor reports the same cell for two different input marks.
/// assert_eq!(sensor.locate(image), Some((1, 7)));
/// assert_eq!(sensor.locate(rim.step(16).unwrap()), Some((1, 8)));
/// // Retain the offset to undo both operations.
/// let address = sensor.locate(image).unwrap();
/// assert_eq!(sensor.rank(address).and_then(|x| rim.inverse().step(x)), Some(15));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rim {
    ends: [u64; 3],
}

impl Rim {
    /// Accept strictly increasing exclusive ends `[first, second, total]`.
    /// Empty bands, including an empty first band, are refused.
    pub const fn from_ends(ends: [u64; 3]) -> Option<Self> {
        let [a, b, n] = ends;
        if 0 < a && a < b && b < n {
            Some(Self { ends })
        } else {
            None
        }
    }

    /// The two source cuts and total used for this exchange.
    pub const fn ends(self) -> [u64; 3] {
        self.ends
    }

    /// Translate a source rank into its destination rank, or `None` outside the rim.
    pub const fn step(self, rank: u64) -> Option<u64> {
        let [a, b, n] = self.ends;
        if rank < a {
            Some((n - a) + rank)
        } else if rank < b {
            Some((n - b) + (rank - a))
        } else if rank < n {
            Some(rank - b)
        } else {
            None
        }
    }

    /// Use the destination cuts as the source cuts to undo one step exactly.
    /// To undo a sequence of different rims, apply their inverses in reverse order.
    pub const fn inverse(self) -> Self {
        let [a, b, n] = self.ends;
        Self {
            ends: [n - b, n - a, n],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Rim;

    #[test]
    fn cut_edges_survive_a_change_and_rollback_at_full_width() {
        let n = u64::MAX;
        let first = Rim::from_ends([1, n - 1, n]).unwrap();
        let second = Rim::from_ends([n - 3, n - 2, n]).unwrap();
        for x in [0, 1, 2, n - 4, n - 3, n - 2, n - 1] {
            let y = second.step(first.step(x).unwrap()).unwrap();
            assert_eq!(
                first.inverse().step(second.inverse().step(y).unwrap()),
                Some(x)
            );
        }
        assert_eq!(second.inverse().step(n), None);
        assert_eq!(Rim::from_ends([0, 1, n]), None);
        assert_eq!(Rim::from_ends([1, 1, n]), None);
        assert_eq!(Rim::from_ends([1, n, n]), None);
    }
}
