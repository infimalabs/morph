use super::super::live_rule::Measure;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::trials) enum Decision {
    Certified(u64),
    NeedCross,
    Unresolved,
}

/// Each marginal is a sum of squares over the same nonempty window. Counts
/// are nonnegative, so their cross sum B lies in [0, floor(sqrt(A*C))]. The
/// pooled square sum A+C+2B and the host's rounded RMS are nondecreasing in B.
/// Equal endpoint answers certify every feasible overlap, even though not
/// every integer inside the enclosure need be attainable.
///
/// The caller binds any supplied cross sum to this window and pair. A cross
/// sum outside the enclosure, an invalid divisor, or an intermediate product
/// or sum outside u128 is unresolved; none is treated as measured zero.
pub(in crate::trials) fn certify(
    [a, c]: [u128; 2],
    ticks: u128,
    ratio: (u64, u64),
    cross: Option<u128>,
) -> Decision {
    let (Some(base), Some(limit)) = (a.checked_add(c), a.checked_mul(c).map(u128::isqrt)) else {
        return Decision::Unresolved;
    };
    let workers =
        |b: u128| Measure::checked_rms_workers(base.checked_add(b.checked_mul(2)?)?, ticks, ratio);

    if let Some(b) = cross {
        return if b <= limit {
            workers(b).map_or(Decision::Unresolved, Decision::Certified)
        } else {
            Decision::Unresolved
        };
    }
    let Some(low) = Measure::checked_rms_workers(base, ticks, ratio) else {
        return Decision::Unresolved;
    };
    match limit {
        0 => Decision::Certified(low),
        _ => match workers(limit) {
            Some(high) if high == low => Decision::Certified(low),
            Some(_) => Decision::NeedCross,
            None => Decision::Unresolved,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Decision::*, certify};

    #[test]
    fn equal_marginals_can_require_different_reserves() {
        let mut x = [0u128; 240];
        x[0] = 24;
        for (offset, expected) in [(0, 3), (1, 2)] {
            let mut y = [0u128; 240];
            y[offset] = 24;
            let marginals = [x, y].map(|series| series.iter().map(|v| v * v).sum());
            let cross = x.iter().zip(y).map(|(x, y)| x * y).sum();
            assert_eq!(marginals, [576, 576]);
            assert_eq!(certify(marginals, 240, (1, 1), None), NeedCross);
            assert_eq!(
                certify(marginals, 240, (1, 1), Some(cross)),
                Certified(expected)
            );
        }
        assert_eq!(certify([576, 576], 240, (1, 1), Some(577)), Unresolved);
    }

    #[test]
    fn bounds_use_the_hosts_half_up_rounding() {
        for (sum, expected) in [(24, 2), (25, 3), (26, 3)] {
            assert_eq!(certify([sum, 0], 4, (1, 1), None), Certified(expected));
        }
        // A non-singleton enclosure also settles the answer when both ends
        // round the same way, including when the lower end is exactly 0.5.
        assert_eq!(certify([1, 1], 8, (1, 1), None), Certified(1));
        assert_eq!(certify([3, 0], 4, (1, 2), None), Certified(0));
        assert_eq!(certify([0, 0], 240, (1, 1), None), Certified(0));
    }

    #[test]
    fn arithmetic_refusals_do_not_return_a_reserve() {
        let max_count = (1u128 << 63) - 1;
        assert_eq!(
            certify([max_count * max_count, 0], 1, (1, 1), None),
            Certified(max_count as u64),
        );
        assert_eq!(certify([1u128 << 126, 0], 1, (1, 1), None), Unresolved);
        assert_eq!(certify([1u128 << 64; 2], 1, (1, 1), Some(0)), Unresolved);
        assert_eq!(certify([0, 0], 0, (1, 1), None), Unresolved);
        assert_eq!(certify([0, 0], 1, (1, 0), None), Unresolved);
    }
}
