//! Invert a zero-phase mechanical word. Its two bounds suffice; no slope grid.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ratio(u128, u128);

impl Ratio {
    fn below(self, rhs: Self) -> bool {
        self.0 * rhs.1 < rhs.0 * self.1
    }

    fn bit(self, tick: u32) -> u128 {
        let k = u128::from(tick);
        k * self.0 / self.1 - (k - 1) * self.0 / self.1
    }
}

struct Prefix {
    lo: Ratio,
    hi: Ratio,
    hits: u32,
    ticks: u32,
}

impl Prefix {
    fn read(bits: &[bool]) -> Option<Self> {
        let ticks = u32::try_from(bits.len()).ok()?;
        let (mut lo, mut hi) = (Ratio(0, 1), Ratio(1, 1));
        let mut hits = 0;
        for (k, &bit) in (1..=ticks).zip(bits) {
            hits += u32::from(bit);
            let (s, k) = (u128::from(hits), u128::from(k));
            let (l, h) = (Ratio(s, k), Ratio(s + 1, k));
            if lo.below(l) {
                lo = l;
            }
            if h.below(hi) {
                hi = h;
            }
            if !lo.below(hi) {
                return None;
            }
        }
        Some(Self {
            lo,
            hi,
            hits,
            ticks,
        })
    }

    // The first power-of-two grid meeting [lo,hi) gives its earliest birthday.
    // Width >= 1/ticks² for nonempty input, so u32 tick counts fit the products in u128.
    fn dyadic(&self) -> Ratio {
        let mut d = 1;
        loop {
            let first = Ratio((self.lo.0 * d).div_ceil(self.lo.1), d);
            if first.below(self.hi) {
                return first;
            }
            d *= 2;
        }
    }

    fn next(&self) -> Option<bool> {
        let split = Ratio(u128::from(self.hits) + 1, u128::from(self.ticks) + 1);
        if !self.lo.below(split) {
            Some(true)
        } else if !split.below(self.hi) {
            Some(false)
        } else {
            None
        }
    }
}

pub(super) fn compare() {
    let prefix = Prefix::read(&[false, false, true]).unwrap();
    let Ratio(p, q) = prefix.lo;
    let Ratio(h, k) = prefix.hi;
    let dyadic @ Ratio(a, b) = prefix.dyadic();
    let first = (1..=8)
        .find(|&t| prefix.lo.bit(t) != dyadic.bit(t))
        .unwrap();
    println!(
        "zero-phase 001: slope [{p}/{q},{h}/{k}); shortest period {q} at {p}/{q}, earliest dyadic {a}/{b}; first differing tick {first}; forced next bit {}",
        u8::from(prefix.next().expect("001 forces a fourth bit"))
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::credit::{Credit, Share};

    #[test]
    fn birthday_and_period_split_on_tick_eight() {
        let p = Prefix::read(&[false, false, true]).unwrap();
        assert_eq!(
            (p.lo, p.hi, p.dyadic()),
            (Ratio(1, 3), Ratio(1, 2), Ratio(3, 8))
        );
        let mut credit = Credit::from_bits(0);
        let share = Share::of(3, 5).unwrap();
        for t in 1..=8 {
            let (bit, next) = credit.grant(1, share);
            credit = next;
            assert_eq!(p.dyadic().bit(t), u128::from(bit));
            assert_eq!(p.lo.bit(t) != u128::from(bit), t == 8);
        }
        assert_eq!(p.next(), Some(false)); // upper endpoint 1/2 is excluded
    }

    #[test]
    fn agreement_of_two_labels_does_not_force_the_next_bit() {
        let p = Prefix::read(&[false, false, true, false]).unwrap();
        assert_eq!(p.next(), None);
        for (slope, fifth) in [(p.lo, 0), (p.dyadic(), 0), (Ratio(2, 5), 1)] {
            assert_eq!([1, 2, 3, 4].map(|t| slope.bit(t)), [0, 0, 1, 0]);
            assert_eq!(slope.bit(5), fifth);
        }
        assert!(Prefix::read(&[false, true, true, false, false]).is_none());
    }
}
