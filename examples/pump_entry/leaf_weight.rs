use super::exact::{Q, int};

// Intersect the current interval with g*x <= limit. Classify before dividing
// so every constructed ratio lies in [0,1] and no zero denominator is used.
fn restrict([lo, hi]: &mut [Q; 2], x: i128, limit: i128) -> bool {
    if x > 0 && (0..x).contains(&limit) {
        *hi = (*hi).min(Q::new(limit, x));
    } else if x < 0 && (x..0).contains(&limit) {
        *lo = (*lo).max(Q::new(-limit, -x));
    }
    limit >= x.min(0) && lo <= hi
}

fn feasible([a_lo, a_hi, b_lo, b_hi, x_lo, x_hi]: [i64; 6]) -> Option<[Q; 2]> {
    let [a_lo, a_hi, b_lo, b_hi, x_lo, x_hi] = [a_lo, a_hi, b_lo, b_hi, x_lo, x_hi].map(i128::from);
    let mut weight = [int(0), int(1)];
    (restrict(&mut weight, x_lo, a_hi + b_hi) && restrict(&mut weight, -x_hi, -(a_lo + b_lo)))
        .then_some(weight)
}

fn read(mut args: impl Iterator<Item = String>) -> Result<Option<[Q; 2]>, &'static str> {
    let usage = "expected ordered signed i64 bounds A_LO A_HI B_LO B_HI X_LO X_HI in a common unit";
    let mut taps = [0; 6];
    for word in &mut taps {
        *word = args.next().and_then(|s| s.parse().ok()).ok_or(usage)?;
    }
    if args.next().is_some() || taps.chunks_exact(2).any(|pair| pair[0] > pair[1]) {
        return Err(usage);
    }
    Ok(feasible(taps))
}

pub(super) fn run(args: impl Iterator<Item = String>) {
    match read(args) {
        Ok(None) => println!("incompatible: no weight fits these taps"),
        Ok(Some([lo, hi])) => {
            let (a, b) = lo.parts();
            let (c, d) = hi.parts();
            if lo == hi {
                println!("exact weight: {a}/{b}");
            } else if lo == int(0) && hi == int(1) {
                println!("uninformative: every weight in [0,1] fits");
            } else {
                println!("feasible weight: [{a}/{b},{c}/{d}]");
            }
        }
        Err(reason) => {
            eprintln!("--leaf-weight: {reason}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_weight_resolves_dark_and_signed_controls() {
        let half = Q::new(1, 2);
        let one = int(1);
        let zero = int(0);
        for (taps, weights) in [
            ([1, 1, 2, 2, 6, 6], Some([half, half])),
            ([1, 1, -4, -4, -6, -6], Some([half, half])),
            ([0, 0, -3, -3, -4, -2], Some([Q::new(3, 4), one])),
            ([0, 1, 2, 2, -2, 4], Some([half, one])),
            ([1, 1, -1, -1, 6, 6], Some([zero, zero])),
            ([1, 1, 5, 5, 6, 6], Some([one, one])),
            ([1, 1, -1, -1, 0, 0], Some([zero, one])),
            ([1, 1, 2, 2, 0, 0], None),
            ([0, 0, 3, 3, -6, -6], None),
            (
                [i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MIN, i64::MAX],
                None,
            ),
        ] {
            assert_eq!(feasible(taps), weights, "{taps:?}");
        }
    }

    #[test]
    fn leaf_weight_wider_measurements_never_lose_a_solution() {
        let spans = [[-1, -1], [-1, 0], [-1, 1], [0, 0], [0, 1], [1, 1]];
        for [a, b] in spans {
            for [c, d] in spans {
                for [e, f] in spans {
                    let taps = [a, b, c, d, e, f];
                    let Some([lo, hi]) = feasible(taps) else {
                        continue;
                    };
                    for i in 0..taps.len() {
                        let mut wider = taps;
                        wider[i] += if i % 2 == 0 { -1 } else { 1 };
                        let [wider_lo, wider_hi] = feasible(wider).unwrap();
                        assert!(wider_lo <= lo && hi <= wider_hi);
                    }
                }
            }
        }
    }
}
