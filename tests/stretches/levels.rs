use super::polynomial::{above, candidates, divide, evaluate, multiply, radius_law};
use super::salem::salem_law;
use super::splits::{UNREACHED, lacks_a_separating_integer, quartic_law};
use morph::experimental::star::{BranchTree, LevelRefusal, StretchTree};

fn interpolate(
    nodes: &[(i128, i128, i128)],
    q: &[i128],
    basis: &[i128],
    finish: &impl Fn(&[i128]) -> Option<StretchTree>,
) -> Option<StretchTree> {
    let Some((&(last, l, step), rest)) = nodes.split_first() else {
        return finish(q);
    };
    let (value, gap) = (evaluate(q, l), evaluate(basis, l));
    let next_basis = multiply(basis, &[-l, 1]);
    (0..=last).find_map(|m| {
        let delta = m * step - value;
        if delta % gap != 0 {
            return None;
        }
        let mut next = q.to_vec();
        for (c, &b) in next.iter_mut().zip(basis) {
            *c += (delta / gap) * b;
        }
        interpolate(rest, &next, &next_basis, finish)
    })
}

/// Decide the level route on any multiple of a real, simple hub law, keeping
/// the law's top root as the spectral radius. The replay's fixtures fit i128.
fn level_multiple(h: &[i128]) -> Option<StretchTree> {
    fn gcd(mut a: i128, mut b: i128) -> i128 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    }
    let degree = h.len() - 1;
    let roof = (1..)
        .find(|&b| above(h, b, 0) == 0 && evaluate(h, b) != 0)
        .unwrap();
    let mut levels: Vec<_> = (1..roof).filter(|&l| evaluate(h, l) != 0).collect();
    // A zero count pads the law with (y-l). On the padded law the count
    // at l must be divisible by |h(l)|/gcd(h(l), product of gaps).
    let choices = |l, levels: &[i128]| {
        let gaps = levels
            .iter()
            .filter(|&&j| j != l)
            .map(|j| l - j)
            .product::<i128>();
        let value = evaluate(h, l);
        let divisor = gcd(value, gaps);
        let step = value.abs() / divisor;
        (
            (l * (roof - l) - 1) / step,
            l,
            -gaps / divisor * value.signum(),
        )
    };
    loop {
        let kept: Vec<_> = levels
            .iter()
            .copied()
            .filter(|&l| choices(l, &levels).0 > 0)
            .collect();
        if kept.len() == levels.len() {
            break;
        }
        levels = kept;
    }
    if !(1..degree).all(|gap| levels.iter().any(|&l| above(h, l, 0) == gap)) {
        return None;
    }
    // q is monic. Its lower coefficients are determined by q at deg(q)
    // nodes. Take the nodes with fewest admissible values first.
    let n = levels.len() + 1 - degree;
    let mut nodes: Vec<_> = levels.iter().map(|&l| choices(l, &levels)).collect();
    nodes.sort_unstable();
    let mut q = vec![0; n + 1];
    q[n] = 1;
    interpolate(&nodes[..n], &q, &[1], &|q| {
        let mut law = multiply(h, q);
        let mut active = Vec::new();
        for &l in &levels {
            if evaluate(q, l) == 0 {
                law = divide(&law, &[-l, 1]).unwrap();
            } else {
                active.push(l);
            }
        }
        match StretchTree::from_levels(&law, &active) {
            Err(LevelRefusal::ArithmeticLimit) => panic!("arithmetic limit: {law:?}"),
            result => result.ok(),
        }
    })
}

#[test]
fn level_multiples_decide_the_twelve_quartics() {
    for (a, b, c) in UNREACHED {
        assert_eq!(level_multiple(&quartic_law(a, b, c)), None, "{a} {b} {c}");
    }
    // A proper multiple is necessary: a test restricted to h would miss it.
    let h = salem_law(-12, -20, -15);
    let tree = level_multiple(&h).unwrap();
    assert!(tree.groups().len() > h.len() - 2);
    assert!(
        BranchTree::from_edges(tree.edges())
            .unwrap()
            .carries(&h)
            .unwrap()
    );
}

#[test]
fn no_level_tree_carries_these_unreached_quartics() {
    // Two roots in one open unit interval rule out a level tree on the law
    // and on every multiple of it.
    let ruled_out: Vec<_> = UNREACHED
        .into_iter()
        .filter(|&(a, b, c)| lacks_a_separating_integer(a, b, c))
        .collect();
    let expected = [
        (17, 24, 10),
        (17, 48, 16),
        (17, 54, 16),
        (18, 50, 17),
        (18, 52, 17),
        (18, 62, 17),
    ];
    assert_eq!(ruled_out, expected);
    // (18,46,17) and (17,42,16) pass that test. Each law is −1 at 5 and
    // positive at 24/5 and 26/5, so two roots lie within 1/5 of 5; the root
    // counts put the third between w and w + 1 and the top one between
    // w + 2 and w + 3. The page's argument rules out their level trees.
    let straddled = [
        (
            (18, 46, 17),
            [6889, -3568, 628, -43, 1],
            (-1, 4441, 961),
            15,
        ),
        (
            (17, 42, 16),
            [5929, -3156, 574, -41, 1],
            (-1, 1081, 3121),
            14,
        ),
    ];
    for ((a, b, c), law, values, w) in straddled {
        let h = quartic_law(a, b, c);
        assert_eq!(h, law);
        let scaled = |p: i128, q: i128| -> i128 {
            (0..5)
                .map(|k| h[k] * p.pow(k as u32) * q.pow(4 - k as u32))
                .sum()
        };
        assert_eq!((scaled(5, 1), scaled(24, 5), scaled(26, 5)), values);
        let roots_above = [4, w, w + 1, w + 2, w + 3].map(|e| above(&h, e, 0));
        assert_eq!(roots_above, [4, 2, 1, 1, 0], "{a} {b} {c}");
    }
}

/// Whether the hub counts rule out every level tree with the top root of
/// the irreducible, real-rooted `h`. On a level tree with law h·q the counts
/// satisfy Σ m_l / h(l) = 0, so a value h(l) coprime to the values at all
/// other levels divides m_l. A level lies between the two highest roots.
/// Each integer there must have such a value, and one no smaller than the
/// count the center row allows just above the top root.
fn counts_exceed_the_center(h: &[i128]) -> bool {
    let roof = (1..).find(|&y| above(h, y, 0) == 0).unwrap();
    let gcd = |mut a: i128, mut b: i128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    (1..roof).filter(|&l| above(h, l, 0) == 1).all(|l| {
        let value = evaluate(h, l);
        (1..roof).all(|j| j == l || gcd(value, evaluate(h, j)) == 1)
            && value.abs() >= (roof - 1) * (roof - l)
    })
}

#[test]
fn no_level_tree_carries_seventeen_forty_nine_fifteen() {
    // The identity on a library tree whose law is a proper multiple: three
    // levels on (y³ − 18y² + 37y − 1)(y − 6) give 6/9 − 15/25 − 23/345 = 0.
    // Against l and l² the same terms sum to −1 and to the center's degree
    // less the cubic's trace, 11 − 18.
    let g = salem_law(-12, -20, -15);
    assert_eq!(g, [-1, 37, -18, 1]);
    let tree = StretchTree::from_levels(&multiply(&g, &[-6, 1]), &[2, 3, 8]).unwrap();
    assert_eq!(tree.groups(), [(2, 6), (3, 15), (8, 23)]);
    let values = [2, 3, 8].map(|l| evaluate(&g, l));
    assert_eq!(values, [9, -25, -345]);
    let moment = |k: u32| -> i128 {
        (0..3)
            .map(|i| {
                let (level, count) = tree.groups()[i];
                let others = values[(i + 1) % 3] * values[(i + 2) % 3];
                (level as i128).pow(k) * count as i128 * others
            })
            .sum()
    };
    let cleared: i128 = values.iter().product();
    assert_eq!(tree.center_degree(), 11);
    assert_eq!(
        [moment(0), moment(1), moment(2)],
        [0, -cleared, (11 - 18) * cleared]
    );
    // (17,49,15) has roots in (5,6), (6,7), (12,13) and (15,16), so every
    // level is at most 15 and one of 13, 14, 15 is a level.
    let h = quartic_law(17, 49, 15);
    assert_eq!(h, [6889, -3316, 565, -40, 1]);
    let roots_above = [5, 6, 7, 12, 13, 15, 16].map(|e| above(&h, e, 0));
    assert_eq!(roots_above, [4, 3, 2, 2, 1, 1, 0]);
    // There the law is −53, −139 and −101, each coprime to its values at the
    // other integers from 1 to 15, so it divides that level's count. The
    // center row at 16 allows fewer than 45, 30 and 15 hubs.
    assert_eq!([13, 14, 15].map(|l| evaluate(&h, l)), [-53, -139, -101]);
    assert!(counts_exceed_the_center(&h));
    // The test fires on no law that has a level tree.
    let list = candidates(20);
    assert_eq!(list.len(), 83);
    let fires = |&(t, s): &(i128, i128)| counts_exceed_the_center(&radius_law(t, s));
    assert!(!list.iter().any(fires));
}

/// Whether a level tree has this quartic hub law at three levels, or its
/// multiple by y − r at four, with every level and r below `bound`.
pub(super) fn has_level_tree(h: &[i128], bound: i128) -> bool {
    let built = |law: &[i128], levels: &[i128]| match StretchTree::from_levels(law, levels) {
        Err(LevelRefusal::ArithmeticLimit) => panic!("{law:?} {levels:?}"),
        found => found.is_ok(),
    };
    (1..bound).any(|l1| {
        (l1 + 1..bound).any(|l2| {
            (l2 + 1..bound).any(|l3| {
                built(h, &[l1, l2, l3])
                    || (l3 + 1..bound).any(|l4| {
                        (0..bound).any(|r| built(&multiply(h, &[-r, 1]), &[l1, l2, l3, l4]))
                    })
            })
        })
    })
}
