//! Refine one frozen three-block chart from local receipts. All masses in the
//! fixture sum to at most 64; moments fit the recouple example's signed bounds.
use super::predict;

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn split_order(scale: i64, left: i64) -> i64 {
    scale / gcd(scale, left)
}

#[path = "phase_cover.rs"]
pub(crate) mod phase_cover;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Coarse {
    stamp: u64,
    masses: [i64; 3],
    phase: i64,
    details: [i64; 2], // ((AB)C), in boundary order
}

impl Coarse {
    fn freeze(stamp: u64, masses: [i64; 3], [a, b, c]: [i64; 3]) -> Self {
        let [ma, mb, mc] = masses;
        let total = a + b + c;
        Self {
            stamp,
            masses,
            phase: total.rem_euclid((ma + mb + mc) / gcd(gcd(ma, mb), mc)),
            details: [
                a - predict(a + b, ma, ma + mb),
                a + b - predict(total, ma + mb, ma + mb + mc),
            ],
        }
    }

    fn scale(self) -> i64 {
        let [a, b, c] = self.masses;
        gcd(gcd(a, b), c)
    }

    fn representative(self) -> [i64; 3] {
        let [ma, mb, mc] = self.masses;
        let ab = predict(self.phase, ma + mb, ma + mb + mc) + self.details[1];
        let a = predict(ab, ma, ma + mb) + self.details[0];
        [a, ab - a, self.phase - ab]
    }

    fn refine(self, receipts: &[Split]) -> Option<Fine> {
        let scale = self.scale();
        let coarse = self.representative();
        let mut splits = [None; 3];
        let mut needed = 1;
        let mut phase = Residue { k: 0, order: 1 };
        for &receipt in receipts {
            let [a, b] = receipt.masses;
            let slot = splits.get_mut(receipt.block)?;
            let m = self.masses[receipt.block];
            if receipt.stamp != self.stamp || a <= 0 || b <= 0 || a + b != m || slot.is_some() {
                return None;
            }
            *slot = Some(receipt);
            let order = split_order(scale, a);
            needed = needed / gcd(needed, order) * order;
            if let Some(bucket) = receipt.bucket {
                phase =
                    phase.merge(receipt.decode_bucket(scale, coarse[receipt.block], bucket)?)?;
            }
        }
        if phase.order != needed {
            return None;
        }
        let mut masses = Vec::with_capacity(3 + receipts.len());
        let mut moments = Vec::with_capacity(masses.capacity());
        for (i, split) in splits.into_iter().enumerate() {
            let m = self.masses[i];
            let u = coarse[i] + phase.k * (m / scale);
            if let Some(split) = split {
                let left = predict(u, split.masses[0], m) + split.detail;
                masses.extend(split.masses);
                moments.extend([left, u - left]);
            } else {
                masses.push(m);
                moments.push(u);
            }
        }
        Some(Fine {
            stamp: self.stamp,
            phase,
            masses,
            moments,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Split {
    stamp: u64,
    block: usize,
    masses: [i64; 2],
    detail: i64,
    bucket: Option<i64>,
}

impl Split {
    // Only the local moments and the public old mass gcd reach the encoder.
    fn read(
        stamp: u64,
        block: usize,
        scale: i64,
        masses: [i64; 2],
        [left, right]: [i64; 2],
    ) -> Self {
        let [a, b] = masses;
        let m = a + b;
        let u = left + right;
        let order = split_order(scale, a);
        Self {
            stamp,
            block,
            masses,
            detail: left - predict(u, a, m),
            bucket: (order > 1).then(|| (a * u).rem_euclid(m) / (m / order)),
        }
    }

    fn decode_bucket(self, scale: i64, moment: i64, bucket: i64) -> Option<Residue> {
        let [a, b] = self.masses;
        let m = a + b;
        let order = split_order(scale, a);
        let width = m / order;
        let base = (a * moment).rem_euclid(m) / width;
        let step = a / gcd(scale, a);
        let k = (0..order).find(|k| (base + k * step).rem_euclid(order) == bucket)?;
        Some(Residue { k, order })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Residue {
    k: i64,
    order: i64,
}

impl Residue {
    fn merge(self, other: Self) -> Option<Self> {
        let order = self.order / gcd(self.order, other.order) * other.order;
        // The lcm divides the old mass gcd (at most 64 in the fixture).
        let k = (self.k..order)
            .step_by(self.order as usize)
            .find(|k| k.rem_euclid(other.order) == other.k)?;
        Some(Self { k, order })
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Fine {
    stamp: u64,
    phase: Residue,
    masses: Vec<i64>,
    moments: Vec<i64>, // at the finest representative, not absolute moments
}

pub(super) fn report() {
    for [a, b, c, d] in [[-1, 0, 0, 0], [6, 5, 2, 2]] {
        let coarse = Coarse::freeze(1, [28, 20, 16], [a, b, c + d]);
        let local = Split::read(coarse.stamp, 2, coarse.scale(), [10, 6], [c, d]);
        let fine = coarse.refine(&[local]).unwrap();
        let [_, bc, _] = super::check::encode(
            fine.masses.try_into().unwrap(),
            fine.moments.as_slice().try_into().unwrap(),
            [[0, 1, 4], [1, 2, 3], [1, 3, 4]],
        );
        println!(
            "snapshot {}: coarse phase {}, child detail {}, local label {}/{}, fine phase {}, B|C detail {bc}",
            fine.stamp,
            coarse.phase,
            local.detail,
            local.bucket.unwrap(),
            fine.phase.order,
            fine.moments.iter().sum::<i64>(),
        );
    }
}

#[cfg(test)]
#[path = "refinement_tests.rs"]
mod tests;
