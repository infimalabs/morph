//! A different hypothesis from a free three-word seed: x[t] = A*r^t, A,r > 0.
use super::{LAWS, Law, stride};
use std::cmp::Ordering;

// Positive gain bound (n/d)^(1/h), h in 1..=3. After subtracting an i16
// reference, endpoints are <= 65536: cross products use at most 97 bits.
#[derive(Clone, Copy, Debug)]
struct Bound {
    n: i128,
    d: i128,
    h: u32,
}

impl Bound {
    fn cmp(self, b: Self) -> Ordering {
        (self.n.pow(b.h) * b.d.pow(self.h)).cmp(&(self.d.pow(b.h) * b.n.pow(self.h)))
    }

    // Compare this bound with the named positive root, not an arbitrary
    // conjugate of the h-tick operator. Reciprocal swaps n and d.
    fn against(self, law: Law) -> Ordering {
        let (n, d) = if law.reciprocal {
            (self.d, self.n)
        } else {
            (self.n, self.d)
        };
        let sign = if law.q == 0 {
            n.cmp(&d)
        } else if law.q == 2 && n <= d {
            Ordering::Less // phi^h > 1 even when another real root powers to 1.
        } else {
            let [s0, s1, s2, s3] =
                stride::row(Law::new(law.q, false), self.h as usize).map(i128::from);
            (s0 * d.pow(3) + s1 * n * d * d + s2 * n * n * d + s3 * n.pow(3)).cmp(&0)
        };
        if law.reciprocal { sign.reverse() } else { sign }
    }
}

// None: the scale model lacks a known zero, positive bands, or 2..4 ticks.
// lo > hi: valid readings, but not even an unnamed constant gain fits.
fn limits(words: &[i16], zero: Option<i16>, one: bool) -> Option<(Bound, Bound)> {
    let zero = i128::from(zero?);
    let e = i128::from(one);
    if !(2..=4).contains(&words.len()) || words.iter().any(|&w| i128::from(w) - zero <= e) {
        return None;
    }
    let at = |i: usize| i128::from(words[i]) - zero;
    let pair = |i: usize, j: usize| {
        let h = (j - i) as u32;
        (
            Bound {
                n: at(j) - e,
                d: at(i) + e,
                h,
            },
            Bound {
                n: at(j) + e,
                d: at(i) - e,
                h,
            },
        )
    };
    let (mut lo, mut hi) = pair(0, 1);
    for j in 2..words.len() {
        for i in 0..j {
            let (l, u) = pair(i, j);
            if l.cmp(lo).is_gt() {
                lo = l
            }
            if u.cmp(hi).is_lt() {
                hi = u
            }
        }
    }
    Some((lo, hi))
}

fn named((lo, hi): (Bound, Bound)) -> impl Iterator<Item = Law> {
    LAWS.into_iter()
        .filter(move |&l| !lo.against(l).is_gt() && !hi.against(l).is_lt())
}

pub(super) fn show(w: &[i16], one: bool) {
    if !(2..=4).contains(&w.len()) {
        println!("positive gain: needs two through four counts; no subwindow selected");
        return;
    }
    let Some((lo, hi)) = limits(w, Some(0), one) else {
        println!("positive gain: measurement bands must stay above the reference zero");
        return;
    };
    if lo.cmp(hi).is_gt() {
        println!("positive gain: no single constant gain fits all readings");
        return;
    }
    let names: Vec<_> = named((lo, hi)).map(Law::label).collect();
    println!(
        "positive gain {w:?} ±{}: ({}/{})^(1/{}) .. ({}/{})^(1/{}); named {names:?}",
        u8::from(one),
        lo.n,
        lo.d,
        lo.h,
        hi.n,
        hi.d,
        hi.h
    );
}

pub(super) fn run() {
    for (w, one) in [
        (&[10, 13][..], true),
        (&[10, 13, 18, 23], true),
        (&[23, 18, 13, 10], true),
        (&[4, 8, 16, 32], false),
    ] {
        show(w, one);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_amplitude_must_explain_every_tick() {
        let fits = |w: &[i16], one| named(limits(w, Some(0), one).unwrap()).collect::<Vec<_>>();
        assert_eq!(fits(&[10, 13], true).len(), 2);
        assert_eq!(fits(&[10, 13, 18, 23], true), [Law::new(1, false)]);
        assert_eq!(fits(&[23, 18, 13, 10], true), [Law::new(1, true)]);
        for w in [10_i16, 12, 14, 16].windows(2) {
            assert!(fits(w, true).contains(&Law::new(0, false)));
        }
        assert!(!fits(&[10, 12, 14, 16], true).contains(&Law::new(0, false)));
        assert_eq!(fits(&[10, 10, 10, 10], false), [Law::new(0, false)]);
        let (l, h) = limits(&[4, 8, 16, 32], Some(0), false).unwrap();
        assert_eq!(l.cmp(h), Ordering::Equal);
        assert!(named((l, h)).next().is_none());
        let (l, h) = limits(&[4, 8, 4], Some(0), false).unwrap();
        assert!(l.cmp(h).is_gt());
        assert!(limits(&[4, 8], None, false).is_none());
        assert!(limits(&[1, 2], Some(0), true).is_none());
        assert!(limits(&[1], Some(0), false).is_none());
        assert!(limits(&[1; 5], Some(0), false).is_none());
    }

    #[test]
    fn powered_sign_matches_isolated_one_tick_roots() {
        // Isolate the forward real roots in adjacent millionths once, directly
        // with x³-qx-1. Power those rational brackets, independent of stride.
        let d = 1_000_000_i128;
        for law in LAWS {
            let q = i128::from(law.q);
            let f = |x: i128| x.pow(3) - q * x * d * d - d.pow(3);
            let mut lo = 0;
            let mut hi = 3 * d;
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if f(mid) <= 0 { lo = mid } else { hi = mid }
            }
            for h in 1..=3 {
                for n in 1..=32 {
                    for den in 1..=32 {
                        let b = Bound { n, d: den, h };
                        let (u, v) = if law.reciprocal { (den, n) } else { (n, den) };
                        let val = u * d.pow(h);
                        let sign = if q == 0 {
                            u.cmp(&v)
                        } else if val < v * lo.pow(h) {
                            Ordering::Less
                        } else if val > v * hi.pow(h) {
                            Ordering::Greater
                        } else {
                            panic!("oracle bracket unresolved")
                        };
                        assert_eq!(
                            b.against(law),
                            if law.reciprocal { sign.reverse() } else { sign }
                        );
                    }
                }
            }
        }
    }
}
