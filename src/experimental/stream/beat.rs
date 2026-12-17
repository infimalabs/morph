use crate::experimental::unit_law::gcd;

/// One port at one tick. Neither absence nor silence is a hit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Departure {
    /// No measurement. Retain the forecast, if issued.
    Missing(Option<i64>),
    /// Measurement without a forecast.
    Silent(i64),
    /// Measured minus forecast. Zero is an observed hit.
    Difference(i128),
}

pub(super) fn difference(observed: i64, issued: i64) -> i128 {
    i128::from(observed) - i128::from(issued)
}

/// Compare simultaneous readings to forecasts issued **before** the tick.
/// No reader advances here. Keep the result even if later data change the
/// preferred forecast. A copy and a sum can both hold despite a joint miss.
/// Neither a shared sign nor a common factor identifies a cause.
///
/// ```
/// use morph::experimental::stream::Beat;
/// let beat = Beat::new(&[Some(3), Some(3), Some(6)], &[Some(5), Some(5), Some(10)]);
/// assert!(beat.support().eq([(0, 2), (1, 2), (2, 4)]));
/// assert_eq!(beat.common_factor(), Some(2));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Beat<const N: usize> {
    /// In the caller's port order, including missing and silent ports.
    pub ports: [Departure; N],
}

impl<const N: usize> Beat<N> {
    /// Pair by position. Subtraction is exact even at opposite `i64` limits.
    pub fn new(issued: &[Option<i64>; N], observed: &[Option<i64>; N]) -> Self {
        Self {
            ports: core::array::from_fn(|i| match (issued[i], observed[i]) {
                (forecast, None) => Departure::Missing(forecast),
                (None, Some(word)) => Departure::Silent(word),
                (Some(value), Some(word)) => Departure::Difference(difference(word, value)),
            }),
        }
    }

    /// Port index and signed difference for each measured miss.
    pub fn support(&self) -> impl Iterator<Item = (usize, i128)> + '_ {
        self.ports
            .iter()
            .enumerate()
            .filter_map(|(i, &port)| match port {
                Departure::Difference(x) if x != 0 => Some((i, x)),
                _ => None,
            })
    }

    /// Gcd of the absolute scored differences. Zero for only hits, `None`
    /// without a scored pair. Comparing sizes requires commensurate units.
    pub fn common_factor(&self) -> Option<u128> {
        self.ports
            .iter()
            .filter_map(|port| match port {
                Departure::Difference(x) => Some(x.unsigned_abs()),
                _ => None,
            })
            .reduce(gcd)
    }
}
