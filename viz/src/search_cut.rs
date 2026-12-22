use morph::search::{JointCut, joint_cut};

pub(crate) enum Comparison {
    Terminal,
    Unquoted,
    Priced {
        best: JointCut,
        pinned: Option<Pinned>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Pinned {
    pub left: u64,
    pub worst: u128,
    pub joint: bool,
}

pub(crate) fn compare(n: u64, pin: Option<u64>, prices: Option<[u64; 2]>) -> Comparison {
    if n < 2 {
        return Comparison::Terminal;
    }
    let Some([left, right]) = prices else {
        return Comparison::Unquoted;
    };
    let Some(best) = joint_cut(n, left, right) else {
        return Comparison::Unquoted;
    };
    let pinned = pin.filter(|&k| (1..n).contains(&k)).map(|k| {
        // The prices were accepted above, so only a singleton has no cut.
        let tail = |size| joint_cut(size, left, right).map_or(0, |plan| plan.worst);
        let a = tail(k);
        let b = if k == n - k { a } else { tail(n - k) };
        Pinned {
            left: k,
            worst: (u128::from(left) + a).max(u128::from(right) + b),
            joint: best.left.contains(&k),
        }
    });
    Comparison::Priced { best, pinned }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(n: u64, k: u64, prices: [u64; 2]) -> (JointCut, Pinned) {
        let Comparison::Priced {
            best,
            pinned: Some(pinned),
        } = compare(n, Some(k), Some(prices))
        else {
            panic!("expected a comparison for {n}, {k}, {prices:?}");
        };
        (best, pinned)
    }

    #[test]
    fn repricing_moves_the_cut_but_never_repins() {
        for (prices, range, worst, held, joint) in [
            ([2, 3], 2..=2, 6, 6, true),
            ([1, 2], 2..=3, 4, 4, true),
            ([2, 5], 3..=3, 9, 10, false),
            ([5, 2], 1..=1, 9, 10, false),
        ] {
            let (best, pin) = read(4, 2, prices);
            assert_eq!((best.left, best.worst), (range, worst));
            assert_eq!((pin.left, pin.worst, pin.joint), (2, held, joint));
        }
        assert!(matches!(compare(4, Some(2), None), Comparison::Unquoted));
        assert!(matches!(
            compare(2, Some(2), Some([2, 5])),
            Comparison::Priced { best, pinned: None } if best.left == (1..=1) && best.worst == 5
        ));
        assert!(matches!(compare(1, Some(2), None), Comparison::Terminal));
    }

    #[test]
    fn keeping_a_root_does_not_certify_the_child_or_every_equal_peak() {
        const LEFT_PRICE: u64 = 100;
        let tie = 2 * LEFT_PRICE;
        for (right, root, child) in [(tie + 1, 4..=4, 3..=3), (tie - 1, 3..=4, 2..=2)] {
            let (best, pin) = read(6, 4, [LEFT_PRICE, right]);
            assert_eq!(best.left, root);
            assert!(pin.joint);
            let (best, pin) = read(4, 3, [LEFT_PRICE, right]);
            assert_eq!(best.left, child);
            assert_eq!(
                (pin.joint, pin.worst - best.worst),
                (right > tie, u128::from(right < tie))
            );
        }
        let (best, pin) = read(6, 5, [LEFT_PRICE, tie]);
        let peak = 5 * u128::from(LEFT_PRICE);
        assert_eq!(
            (best.left, best.worst, pin.worst, pin.joint),
            (3..=4, peak, peak, false)
        );

        let (best, pin) = read(3, 1, [1, u64::MAX]);
        let dear = u128::from(u64::MAX);
        assert_eq!(best.worst, dear + 1);
        assert_eq!(pin.worst, 2 * dear);
    }
}
