//! Decode a four-word seed of (S − s)F_q, on its declared clock.
#[derive(Debug, PartialEq, Eq)]
enum Split {
    // scale*a_t = moving_t + side*s^t. Keep scale signed to match F_q(s).
    Moving {
        seed: [i128; 3],
        side: i128,
        scale: i128,
    },
    Golden {
        seed: [i128; 2],
        intercept: i128,
        slope: i128,
    },
    Phases {
        seed: [i128; 3],
        lap_change: i128,
    },
}

fn split(q: i32, s: i8, words: [i64; 4]) -> Split {
    let [a, b, c, d] = words.map(i128::from);
    let (q, s) = (i128::from(q), i128::from(s));
    let residual = d - q * b - a;
    let divisor = s - q * s - 1; // s³ = s
    if divisor != 0 {
        let (side, scale) = if residual % divisor == 0 {
            (residual / divisor, 1)
        } else {
            (residual, divisor)
        };
        return Split::Moving {
            seed: [scale * a - side, scale * b - s * side, scale * c - side],
            side,
            scale,
        };
    }
    if s == 1 {
        return Split::Phases {
            seed: [a, b, c],
            lap_change: residual,
        };
    }
    // G(S)a = (g + slope*t)(−1)^t. Undo G on that two-word shear.
    let g = c - b - a;
    let slope = -(d - c - b) - g;
    let intercept = g - 3 * slope;
    Split::Golden {
        seed: [a - intercept, b + intercept + slope],
        intercept,
        slope,
    }
}

pub(super) fn input(mut args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    const USAGE: &str = "expected Q SIGN A0 A1 A2 A3 (i32 charge, sign ±1, four i64 words)";
    let q = args.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?;
    let s = args
        .next()
        .and_then(|v| v.parse().ok())
        .filter(|s| matches!(s, -1 | 1))
        .ok_or(USAGE)?;
    let mut words = [0; 4];
    for w in &mut words {
        *w = args.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?;
    }
    if args.next().is_some() {
        return Err(USAGE);
    }
    match split(q, s, words) {
        Split::Moving { seed, side, scale } => {
            if scale == 1 {
                println!(
                    "integer split: F({q}) seeds {seed:?}; a[t] = moving[t] + ({side})*({s})^t"
                );
            } else {
                println!(
                    "no unscaled integer split: F({q}) numerator seeds {seed:?}; a[t] = (moving[t] + ({side})*({s})^t) / ({scale})"
                );
            }
        }
        Split::Golden {
            seed,
            intercept,
            slope,
        } => println!(
            "resonance: Fibonacci seeds {seed:?}; a[t] = golden[t] + ({intercept} + ({slope})*t)*(-1)^t"
        ),
        Split::Phases { seed, lap_change } => {
            println!("resonance: phase seeds {seed:?}; a[3*k+j] = seed[j] + k*({lap_change})")
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_closure_replays_every_basis_word_and_both_resonances() {
        use Split::*;
        for (q, s) in [(1, 1), (1, -1), (2, 1), (2, -1), (0, 1)] {
            for seed in [
                [1, 0, 0, 0],
                [0, 1, 0, 0],
                [0, 0, 1, 0],
                [0, 0, 0, 1],
                [2, 7, 3, 5],
            ] {
                let mut parts = split(q, s, seed);
                let mut raw = seed.map(i128::from);
                let (q, s) = (i128::from(q), i128::from(s));
                for t in 0..24 {
                    let sign = s.pow(t % 2);
                    let word = match &mut parts {
                        Moving {
                            seed: [a, b, c],
                            side,
                            scale,
                        } => {
                            let n = *a + *side * sign;
                            assert_eq!(n % *scale, 0);
                            (*a, *b, *c) = (*b, *c, *a + q * *b);
                            n / *scale
                        }
                        Golden {
                            seed: [a, b],
                            intercept,
                            slope,
                        } => {
                            let w = *a + (*intercept + *slope * i128::from(t)) * sign;
                            (*a, *b) = (*b, *a + *b);
                            w
                        }
                        Phases { seed, lap_change } => {
                            seed[(t % 3) as usize] + i128::from(t / 3) * *lap_change
                        }
                    };
                    let [a, b, c, d] = raw;
                    assert_eq!(a, word, "q={q} s={s} tick={t}");
                    raw = [b, c, d, s * d + q * c + (1 - s * q) * b - s * a];
                }
            }
        }
        assert_eq!(
            split(2, 1, [0, 0, 0, 1]),
            Moving {
                seed: [-1; 3],
                side: 1,
                scale: -2
            }
        );
        assert_eq!(
            split(0, 1, [0, 0, 0, 1]),
            Phases {
                seed: [0; 3],
                lap_change: 1
            }
        );
    }
}
