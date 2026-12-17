//! Detect a known-time change, not a steady gain, on thirteen signed sample ticks.
use super::CHECK;

type Frame = [i64; 13];
// Peak one throughout the measured segment, with equal final swing (-1,+1).
const LAWFUL: Frame = [0, -1, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, 1];
const PULSES: Frame = [0, 0, 0, -1, 0, 0, 0, 0, 0, 0, 0, -1, 1];

// Small integer fixtures only. Project out every quartet background. The first
// two checks after the boundary see the two innovations through [1,0; -5,1].
fn innovations(x: &Frame) -> [i64; 2] {
    let residual = |t: usize| CHECK.iter().zip(&x[t..]).map(|(c, x)| c * x).sum::<i64>();
    let first = residual(0);
    [first, residual(1) - CHECK[10] * first]
}

fn capture(background: &[i64], p: &Frame, steady: i64, offset: i64, gain: i64) -> Frame {
    std::array::from_fn(|t| {
        background[t] + steady * p[t] + if t >= 11 { offset + gain * p[t] } else { 0 }
    })
}

pub(super) fn run(background: &[i64]) {
    for p in [LAWFUL, PULSES] {
        let observed = capture(background, &p, 7, -3, 4);
        let [u, v] = innovations(&observed);
        // Ordinary comparator: fit the pre-switch counts, forecast twice
        // without using either new reading, then subtract the predictions.
        let mut predicted = observed;
        for t in 11..13 {
            predicted[t] = -CHECK[..11]
                .iter()
                .zip(&predicted[t - 11..t])
                .map(|(c, x)| c * x)
                .sum::<i64>();
        }
        assert_eq!(
            [u, v],
            [observed[11] - predicted[11], observed[12] - predicted[12]]
        );
        assert_eq!(v - u, 4 * (p[12] - p[11]));
        if p == LAWFUL {
            assert_eq!(u + v, -6);
        }
    }
    println!(
        "Known switch after 11 baseline ticks: gain jump 4 with either drive; the five-pulse quartet drive also recovers offset -3. The three-pulse control leaves offset and steady gain confounded."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimum_exposure_cost_depends_on_the_question() {
        // Both signs of a full-scale swing are equivalent by negating the drive.
        let mut best = [usize::MAX; 2];
        for mut code in 0..3usize.pow(11) {
            let mut p = [0; 13];
            for x in &mut p[..11] {
                *x = (code % 3) as i64 - 1;
                code /= 3;
            }
            p[11..].copy_from_slice(&[-1, 1]);
            let [a, b] = innovations(&p);
            if a == b {
                let cost = p.iter().filter(|&&v| v != 0).count();
                best[0] = best[0].min(cost);
                if a == 0 {
                    best[1] = best[1].min(cost);
                }
            }
        }
        assert_eq!(best, [3, 5]);
        assert_eq!(innovations(&LAWFUL), [0, 0]);
        assert_eq!(innovations(&PULSES), [-2, -2]);
    }

    #[test]
    fn identical_observations_hide_offset_but_not_gain() {
        let zero = [0; 13];
        // Changing the control's steady gain by 1 and offset by 2 adds a
        // lawful tape. A change in the unknown background cancels it exactly.
        let difference = capture(&zero, &PULSES, 1, 2, 0);
        assert_eq!(innovations(&difference), [0, 0]);
        assert_eq!(
            capture(&difference.map(|x| -x), &PULSES, 1, 2, 4),
            capture(&zero, &PULSES, 0, 0, 4)
        );
        for level in [0, 1] {
            let p = [level; 13];
            assert_eq!(
                capture(&zero, &p, 3, 0, 2),
                capture(&zero, &p, 3, 2 * level, 0)
            );
        }
    }

    #[test]
    fn price_errors_on_the_raw_samples_not_the_two_correlated_checks() {
        let weights: Frame = std::array::from_fn(|t| {
            let [u, v] = innovations(&std::array::from_fn(|j| i64::from(j == t)));
            v - u
        });
        assert_eq!(weights.iter().map(|w| w * w).sum::<i64>(), 1788);
        let [u, v] = innovations(&weights.map(i64::signum));
        assert_eq!(v - u, 116);
        assert_eq!(weights.iter().map(|w| w.abs()).sum::<i64>(), 116);
    }
}
