use super::{Prepared, ShadowLaw};
use crate::turn::order;

/// Volume shares of the projected `dimension`-ball at the `count` ordered
/// midpoints used by the counted covers. `None` for a dimension outside the
/// domain of [`super::shadow`]; a count of zero gives an empty iterator.
///
/// In the interior, interpolate eight nearby quantiles in rank. The block
/// shrinks toward either tail, where a quantile can bend sharply. Read the
/// tips directly. Only the current polynomial is kept, independent of count.
/// Measured absolute error against the scalar inverse: below `1e-12` at
/// 32,768 midpoints for dimensions 1.01, 2, 2.5, 3.5, 4 and 33. The ordinary
/// ball returns the counted shares exactly.
#[must_use]
pub fn shadows(dimension: f64, count: u64) -> Option<impl Iterator<Item = f64>> {
    if !(dimension > 1.0 && dimension.is_finite()) {
        return None;
    }
    let law = (dimension != 3.0).then(|| ShadowLaw::new(dimension));
    let mut block = Block::default();
    let mut previous = 0.0;
    Some((0..count).map(move |i| {
        let Some(law) = law else {
            return order(i, count);
        };
        previous = block.at(law, count, i).map_or_else(
            || law.radius(order(i, count)).powi(3),
            |v| v.clamp(previous, 1.0),
        );
        previous
    }))
}

/// One interpolation polynomial on the interior of the ordered quantiles.
/// May skip ranks; callers solve directly where a block cannot be formed.
#[derive(Debug, Default)]
struct Block {
    start: u64,
    end: u64,
    inv_stride: f64,
    coefficients: [f64; 8],
}

impl Block {
    fn at(&mut self, law: ShadowLaw, count: u64, i: u64) -> Option<f64> {
        if i >= self.end {
            let stride = i.min(count - 1 - i) / 128;
            if stride < 2 || count > 1 << 53 {
                return None;
            }
            self.start = i;
            self.end = i + 7 * stride + 1;
            self.inv_stride = 1.0 / stride as f64;
            // Newton divided differences at nodes 0, 1, ..., 7.
            self.coefficients =
                core::array::from_fn(|j| law.radius(order(i + j as u64 * stride, count)).powi(3));
            for degree in 1..8 {
                for j in (degree..8).rev() {
                    self.coefficients[j] =
                        (self.coefficients[j] - self.coefficients[j - 1]) / degree as f64;
                }
            }
        }
        let x = (i - self.start) as f64 * self.inv_stride;
        let mut v = self.coefficients[7];
        for j in (0..7).rev() {
            v = self.coefficients[j] + (x - j as f64) * v;
        }
        Some(v)
    }
}

/// Successive placements on a prepared frame. Construct with [`Prepared::ordered`].
#[derive(Debug)]
pub struct Ordered<'a> {
    frame: &'a Prepared,
    slots: core::ops::Range<u64>,
    block: Block,
}

impl Prepared {
    /// Lay a counted cover one point at a time. [`Ordered::lay`] can reuse
    /// the shadow quantiles at counted midpoints; other inputs take the
    /// same path as [`Self::lay`]. Storage is independent of `count`.
    /// In a 32,768-point replay on ball-to-shadow frames through dimension
    /// four, the error per position coordinate is below `1e-10`; the
    /// stretch error is below `1e-9 * max(1, |stretch|)`. These are
    /// measured tolerances, not bounds on every composition.
    #[must_use]
    pub fn ordered(&self, count: u64) -> Ordered<'_> {
        Ordered {
            frame: self,
            slots: 0..count,
            block: Block::default(),
        }
    }
}

impl Ordered<'_> {
    /// Return this dot's position and stretch. Each call consumes a rank
    /// slot, including a refused placement. After the last slot, or if the
    /// third share is not this slot's order, `(slot + 1/2) / count`, use
    /// [`Prepared::lay`] without approximation. Use the original frame for
    /// unrelated probes.
    #[must_use]
    pub fn lay(&mut self, shares: &[f64]) -> Option<([f64; 3], f64)> {
        let slot = self.slots.next();
        let volume = match (self.frame.shadow, slot, shares.get(2)) {
            (Some((law, _)), Some(i), Some(&q)) if q == order(i, self.slots.end) => self
                .block
                .at(law, self.slots.end, i)
                .map(|v| v.clamp(0.0, 1.0)),
            _ => None,
        };
        self.frame.lay_with_volume(shares, volume)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::bend::{Bend, Chart, Form, shadow};

    #[test]
    fn ordered_placements_match_the_frame_and_fall_back_per_slot() {
        let n = 32768;
        let ball = Form::of(Chart::Ball);
        for form in [
            Form::of(Chart::Line),
            ball,
            ball.bent(Bend::Shadow, 0.5),
            Form::of(Chart::Shadow),
            Form::of(Chart::Square).bent(Bend::Cap, 0.5),
        ] {
            let frame = form.prepare().unwrap();
            let mut cursor = frame.ordered(n);
            for i in 0..n {
                let q = order(i, n);
                // Interleave skipped/reordered ranks, warped shares,
                // singular rim and refused inputs with counted midpoints.
                let z = match i % 11 {
                    0 => 1.0 - q,
                    1 => order((i + 1) % n, n),
                    2 => q * q,
                    3 => 1.0,
                    _ => q,
                };
                let row = [crate::cover::golden(i, n)[0], 0.7, z];
                let shares = if i % 19 == 0 { &row[..1] } else { &row };
                let want = frame.lay(shares);
                let got = cursor.lay(shares);
                if z != q || frame.shadow.is_none() || want.is_none() {
                    assert_eq!(got, want, "slot {i} {shares:?}");
                    continue;
                }
                let (p, s) = want.unwrap();
                let (at, stretch) = got.unwrap();
                for (a, b) in at.into_iter().zip(p) {
                    assert!((a - b).abs() < 1e-10, "{i}: {a} vs {b}");
                }
                assert!((stretch - s).abs() < 1e-9 * s.abs().max(1.0), "{i}: {s}");
            }
            for mut cursor in [cursor, frame.ordered(0)] {
                let shares = [0.1, 0.2, 0.3];
                assert_eq!(cursor.lay(&shares), frame.lay(&shares));
            }
        }
    }

    #[test]
    #[ignore = "full native placement timing; run in release with --ignored --nocapture"]
    fn time_ordered_placements() {
        use std::{hint::black_box, time::Instant};
        let count = 131072;
        let frame = Form::of(Chart::Ball)
            .bent(Bend::Shadow, 0.5)
            .prepare()
            .unwrap();
        let mut cursor = frame.ordered(count);
        let mut totals = [0.0; 2];
        for (path, total) in totals.iter_mut().enumerate() {
            let start = Instant::now();
            for i in 0..count {
                let shares = crate::cover::plastic(i, count);
                let (p, s) = black_box(if path == 0 {
                    frame.lay(&shares)
                } else {
                    cursor.lay(&shares)
                })
                .unwrap();
                *total += p.iter().sum::<f64>() + s;
            }
            std::println!(
                "d=3.5 n={count} ordered={}: {:?}",
                path == 1,
                start.elapsed()
            );
        }
        assert!((totals[0] - totals[1]).abs() < count as f64 * 1e-9);
    }

    #[test]
    fn ordered_shadows_agree_with_scalar_quantiles() {
        for d in [1.01, 2.0, 2.5, 3.0, 3.5, 4.0, 33.0] {
            for n in [0, 1, 32_768] {
                let mut values = shadows(d, n).unwrap();
                let mut previous = 0.0;
                for i in 0..n {
                    let v = values.next().unwrap();
                    let want = shadow(d, order(i, n)).unwrap();
                    assert!(
                        v >= previous && (v - want).abs() < 1e-12,
                        "d={d} i={i}: {v} vs {want}, last {previous}"
                    );
                    if d == 3.0 {
                        assert_eq!(v.to_bits(), want.to_bits());
                    }
                    previous = v;
                }
                assert_eq!(values.next(), None);
            }
        }
        for d in [1.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(shadows(d, 0).is_none());
        }
    }

    #[test]
    #[ignore = "native release timing; run with --ignored --nocapture"]
    fn time_ordered_shadows() {
        use std::{hint::black_box, time::Instant};
        let count = 131_072;
        for d in [2.5, 3.5] {
            let start = Instant::now();
            let reference = (0..count)
                .map(|i| shadow(d, order(i, count)).unwrap())
                .map(black_box)
                .sum::<f64>();
            let scalar = start.elapsed();
            let start = Instant::now();
            let actual = shadows(d, count).unwrap().map(black_box).sum::<f64>();
            let walked = start.elapsed();
            assert!((actual - reference).abs() < count as f64 * 1e-12);
            std::println!(
                "d={d} n={count}: scalar {scalar:?}, ordered {walked:?}, {:.1}x",
                scalar.as_secs_f64() / walked.as_secs_f64()
            );
        }
    }
}
