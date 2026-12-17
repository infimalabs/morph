//! Four repeatable, independently variable integer counts. Fixed pilots before
//! an ideal unclipped quantizer. No feedback between exposures.
use super::{LAWS, Law};

pub(crate) const STEP: i64 = 8;

pub(crate) fn coarse(x: i64) -> i64 {
    STEP * (x + STEP / 2).div_euclid(STEP) // ties toward positive infinity
}

fn centered(k: i64) -> i64 {
    (k + 4).rem_euclid(8) - 4
}

fn pilots(law: Law) -> impl Iterator<Item = [i64; 4]> {
    let odd = law.q % 2 != 0;
    (0..8 + i64::from(odd)).map(move |k| {
        // For odd charges, use a near-permutation of sums. The first eight
        // fourth-word residues are 0,2,4,6,1,3,5,3; the extra burst supplies 7.
        let a = centered(k);
        let b = if odd {
            let p = match k {
                0..=3 => k,
                4..=6 => k + 1,
                7 => 4,
                _ => 7,
            };
            law.q * centered(p)
        } else {
            a
        };
        let mut p = [a, b, a, Law::new(law.q, false).next([a, b, a])];
        if law.reciprocal {
            p.reverse();
        }
        p
    })
}

fn expose(x: [i64; 4], p: [i64; 4]) -> [i64; 4] {
    core::array::from_fn(|i| coarse(x[i] + p[i]))
}

// Decoder only sees the coarse codes and the scheduled offsets. A reported
// code c says c-p-4 <= x <= c-p+3. Intersect observations rather than average.
fn recover(shots: impl Iterator<Item = ([i64; 4], [i64; 4])>) -> Option<[i64; 4]> {
    let (mut low, mut high) = ([i64::MIN; 4], [i64::MAX; 4]);
    for (p, c) in shots {
        for i in 0..4 {
            let left = c[i] - p[i] - STEP / 2;
            low[i] = low[i].max(left);
            high[i] = high[i].min(left + STEP - 1);
        }
    }
    (low == high).then_some(low)
}

pub(super) fn run() {
    let x = [-17, 9, 0, -7]; // plastic contrast = 1, invisible to a single lawful subtraction
    for law in LAWS {
        assert_eq!(recover(pilots(law).map(|p| (p, expose(x, p)))), Some(x));
    }
    assert_eq!(
        recover((0..8).map(|k| {
            let p = [centered(k); 4];
            (p, expose(x, p))
        })),
        Some(x)
    );
    println!(
        "repeatable four-tick frame, 8-count quantizer: exact contrast needs 8 fixed exposures unrestricted or with even charge, 9 with odd charge, in either direction. Plastic contrast 1 recovered on {x:?}."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legal_shots_cover_every_threshold_and_signed_residue() {
        for law in LAWS {
            let mut phases = [0u8; 4];
            for p in pilots(law) {
                assert_eq!(law.next([p[0], p[1], p[2]]), p[3]);
                for i in 0..4 {
                    phases[i] |= 1u8 << p[i].rem_euclid(STEP);
                }
            }
            assert_eq!(phases, [255; 4]);
            assert_eq!(pilots(law).count(), 8 + usize::from(law.q % 2 != 0));
            for packed in 0..4096 {
                let x = core::array::from_fn(|i| ((packed >> (3 * i)) & 7) + [-24, 8, -8, 32][i]);
                assert_eq!(recover(pilots(law).map(|p| (p, expose(x, p)))), Some(x));
            }
        }
    }

    #[test]
    fn eight_near_complete_plastic_pilots_still_alias_one_contrast() {
        let law = Law::new(1, false);
        let a = [0, 0, 0, 4];
        let b = [0, 0, 0, 5];
        let mut bank = pilots(law);
        for p in bank.by_ref().take(8) {
            assert_eq!(expose(a, p), expose(b, p));
        }
        let ninth = bank.next().unwrap();
        assert_ne!(expose(a, ninth), expose(b, ninth));
        assert_eq!(
            recover(pilots(law).take(8).map(|p| (p, expose(a, p)))),
            None
        );
    }
}
