//! Bounded, simulated writes to the update itself; no access to a physical port.
use super::{LAWS, Law};

// Three driven ticks followed by one withheld, undriven tick. Test amplitudes
// and seeds are small signed counts; no rounding or clipping in the plant.
fn response(law: Law, mut state: [i64; 3], [u, v, w]: [i64; 3]) -> [i64; 4] {
    [u, v, w, 0].map(|input| {
        let next = law.next(state) + input;
        state = [state[1], state[2], next];
        next
    })
}

fn gap(input: [i64; 3]) -> i64 {
    let signals = LAWS.map(|law| response(law, [0; 3], input));
    let mut closest = i64::MAX;
    for (i, a) in signals.iter().enumerate() {
        for b in &signals[..i] {
            let distance = (0..3).map(|t| (a[t] - b[t]).abs()).max().unwrap();
            closest = closest.min(distance);
        }
    }
    closest
}

fn candidates(input: [i64; 3], seen: [i64; 3], error: i64) -> impl Iterator<Item = (Law, i64)> {
    LAWS.into_iter().filter_map(move |law| {
        let [a, b, c, withheld] = response(law, [0; 3], input);
        [a, b, c]
            .into_iter()
            .zip(seen)
            .all(|(x, y)| (x - y).abs() <= error)
            .then_some((law, withheld))
    })
}

pub(super) fn run() {
    let pulse = [3, 0, 0];
    assert_eq!([[0; 3], [1, -1, 1], pulse].map(gap), [0, 1, 3]);
    // The independent direct recurrence for reciprocal q=-1 gives [3,3,3,6].
    // Corrupt the first three reads; the fourth is not used for selection.
    assert!(candidates(pulse, [4, 2, 4], 1).eq([(Law::new(-1, true), 6)]));
    println!(
        "controlled port, 3 written counts: passive / alternating / impulse worst-pair gaps = 0 / 1 / 3; ±1 distinguishes all nine only for the impulse of these three. Read [4,2,4]: reciprocal q=-1, withheld 6 counts."
    );
    // Same unknown start for the driven and undriven runs: subtract to remove it.
    let law = Law::new(-1, true);
    let base = response(law, [4, -2, 1], [0; 3]);
    let driven = response(law, [4, -2, 1], [5, 0, 0]);
    assert_eq!(
        std::array::from_fn::<_, 4, _>(|i| driven[i] - base[i]),
        [5, 5, 5, 10]
    );
    println!(
        "paired replay from the same unknown state cancels it, but ±1 on each read means ±2 on the difference: a 5-count impulse separates; 4 can tie. Without reset or repeatability, this certificate does not apply."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separating_power_is_exactly_the_first_write() {
        for u in -3..=3 {
            for v in -3..=3 {
                for w in -3..=3 {
                    assert_eq!(gap([u, v, w]), i64::abs(u));
                    // Zero-state response from the signed polynomial, independent of Law::next.
                    for law in LAWS {
                        let (a, b) = if law.reciprocal {
                            (law.q, 0)
                        } else {
                            (0, -law.q)
                        };
                        let y = v - a * u;
                        let z = w - b * u - a * y;
                        assert_eq!(
                            response(law, [0; 3], [u, v, w]),
                            [u, y, z, u - b * y - a * z]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn noise_boxes_touch_at_twice_the_error() {
        for error in [1, 2] {
            let n = 2 * error;
            let tied = || candidates([n, 0, 0], [n, 0, error], error).map(|(law, _)| law);
            assert!(
                tied().any(|law| law == Law::new(0, false))
                    && tied().any(|law| law == Law::new(1, false))
            );
            let pulse = [n + 1, 0, 0];
            for law in LAWS {
                let [a, b, c, held] = response(law, [0; 3], pulse);
                for x in [-error, error] {
                    for y in [-error, error] {
                        for z in [-error, error] {
                            assert!(
                                candidates(pulse, [a + x, b + y, c + z], error).eq([(law, held)])
                            );
                        }
                    }
                }
            }
        }
        // Not knowing the starting state makes even the undriven holdout alias.
        assert_eq!(
            response(Law::new(0, false), [0, 0, 3], [3, 0, 0]),
            response(Law::new(1, false), [0; 3], [3, 0, 0])
        );
        assert_eq!(candidates([3, 0, 0], [12, 12, 12], 1).count(), 0);
    }
}
