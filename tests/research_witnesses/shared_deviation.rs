use std::array::from_fn;

#[path = "shared_deviation/sphere.rs"]
mod sphere;

struct Spread {
    mass: i128,
    variance: i128, // Numerator over mass squared.
}

impl Spread {
    fn from_totals<const N: usize>(totals: [i128; N], weights: [i128; N]) -> Self {
        // The symmetric squared ranges contribute once at each endpoint.
        let twice: i128 = totals.into_iter().zip(weights).map(|(s, w)| s * w).sum();
        Self {
            mass: weights.into_iter().sum(),
            variance: twice / 2,
        }
    }

    fn deviation(&self, total: i128) -> i128 {
        self.mass * total - self.variance
    }

    fn within(&self, total: i128, (num, den): (i128, i128)) -> bool {
        den * self.deviation(total) <= num * self.mass.pow(2)
    }
}

fn row_total<const N: usize>(row: [i128; N], weights: [i128; N]) -> i128 {
    row.into_iter().zip(weights).map(|(d, w)| d * w).sum()
}

fn squared<const D: usize>(a: [i128; D], b: [i128; D]) -> i128 {
    a.into_iter().zip(b).map(|(x, y)| (x - y).pow(2)).sum()
}

fn direct<const N: usize, const D: usize>(points: [[i128; D]; N], weights: [i128; N]) -> [i128; N] {
    let mass: i128 = weights.into_iter().sum();
    let center = from_fn(|j| points.iter().zip(weights).map(|(p, w)| p[j] * w).sum());
    points.map(|p| squared(p.map(|x| mass * x), center))
}

#[derive(PartialEq, Eq)]
struct Snapshot<const N: usize> {
    members: [u16; N],
    weights: [i128; N],
    cases: u16,
    revision: u16,
}

struct Report<'a, const N: usize> {
    snapshot: &'a Snapshot<N>,
    member: u16,
    total: i128,
}

struct Reduction<'a, const N: usize> {
    snapshot: &'a Snapshot<N>,
    spread: Spread,
}

fn reduce<'a, const N: usize>(
    snapshot: &'a Snapshot<N>,
    reports: Option<[Report<'_, N>; N]>,
) -> Option<Reduction<'a, N>> {
    let reports = reports?;
    if reports
        .iter()
        .zip(snapshot.members)
        .any(|(report, member)| report.snapshot != snapshot || report.member != member)
    {
        return None;
    }
    let spread = Spread::from_totals(reports.map(|report| report.total), snapshot.weights);
    Some(Reduction { snapshot, spread })
}

fn decide<const N: usize>(
    report: &Report<'_, N>,
    reduction: Option<&Reduction<'_, N>>,
    budget: (i128, i128),
) -> Option<bool> {
    let reduction = reduction?;
    (report.snapshot == reduction.snapshot && reduction.snapshot.members.contains(&report.member))
        .then(|| reduction.spread.within(report.total, budget))
}

fn report<const N: usize>(snapshot: &Snapshot<N>, i: usize, row: [i128; N]) -> Report<'_, N> {
    Report {
        snapshot,
        member: snapshot.members[i],
        total: row_total(row, snapshot.weights),
    }
}

fn three_rows([ab, ac, bc]: [i128; 3]) -> [[i128; 3]; 3] {
    [[0, ab, ac], [ab, 0, bc], [ac, bc, 0]]
}

#[test]
fn shared_deviation_missing_comparison_changes_the_budget_decision() {
    let scope = Snapshot {
        members: [10, 20, 30],
        weights: [1; 3],
        cases: 2,
        revision: 1,
    };
    let pairs = [[0, 1], [0, 2], [1, 2]];
    let budget = (1, 3);
    for (points, want) in [
        ([[0, 0], [0, 1], [0, 1]], false),
        ([[0, 0], [0, 1], [1, 0]], true),
    ] {
        let mut reads = 0;
        let mut compare = |k: usize| {
            reads += 1;
            let [i, j] = pairs[k];
            // One check-vector comparison; the solver never receives either vector.
            points[i]
                .into_iter()
                .zip(points[j])
                .filter(|(a, b)| a != b)
                .count() as i128
        };
        let first = [compare(0), compare(1)];
        assert_eq!(first, [1, 1]);
        let local = report(&scope, 0, [0, first[0], first[1]]);
        assert_eq!(local.total, 2);
        assert_eq!(decide(&local, reduce(&scope, None).as_ref(), budget), None);
        let last = compare(2);
        let rows = three_rows([first[0], first[1], last]);
        let reduced = reduce(&scope, Some(from_fn(|i| report(&scope, i, rows[i])))).unwrap();
        assert_eq!(decide(&local, Some(&reduced), budget), Some(want));
        assert_eq!(reads, 3);

        let direct_deviations = direct(points, scope.weights);
        assert_eq!(
            reduced.spread.variance * 3,
            direct_deviations.iter().sum::<i128>()
        );
        let totals = rows.map(|row| row_total(row, scope.weights));
        assert_eq!(
            totals.map(|s| reduced.spread.deviation(s)),
            direct_deviations
        );
        let medoid = (0..3)
            .min_by_key(|&i| (totals[i], scope.members[i]))
            .unwrap();
        let direct_costs = points.map(|p| points.map(|q| squared(p, q)).iter().sum::<i128>());
        assert_eq!(totals, direct_costs);
        if want {
            assert_eq!(decide(&local, Some(&reduced), (2, 9)), Some(true));
            // At this budget all fit the mean, but no actual member covers everyone.
            assert!(totals.into_iter().all(|s| reduced.spread.within(s, (5, 9))));
            assert!(
                rows.into_iter()
                    .all(|row| row.into_iter().any(|d| 9 * d > 5))
            );
            assert_eq!(scope.members[medoid], 10);
        } else {
            assert_eq!(scope.members[medoid], 20); // Exact medoid tie.
        }
    }
}

#[test]
fn shared_deviation_reweights_without_reusing_a_stale_reduction() {
    let original = Snapshot {
        members: [10, 20, 30],
        weights: [1; 3],
        cases: 2,
        revision: 1,
    };
    let changed = Snapshot {
        weights: [2, 1, 1],
        ..original
    };
    let replaced = Snapshot {
        members: [10, 20, 40],
        ..changed
    };
    let next = Snapshot {
        revision: 2,
        ..changed
    };
    let new_cases = Snapshot {
        cases: 3,
        ..changed
    };
    let rows = three_rows([1, 1, 0]);
    let supplied = |scope| Some(from_fn(|i| report(scope, i, rows[i])));
    let previous = reduce(&original, supplied(&original)).unwrap();
    let local = report(&changed, 0, rows[0]);
    assert_eq!(
        decide(&report(&original, 0, rows[0]), Some(&previous), (1, 3)),
        Some(false)
    );
    assert_eq!(decide(&local, Some(&previous), (1, 3)), None);
    assert!(reduce(&changed, supplied(&original)).is_none());
    let current = reduce(&changed, supplied(&changed)).unwrap();
    assert_eq!(decide(&local, Some(&current), (1, 3)), Some(true));
    for other in [&replaced, &next, &new_cases] {
        assert_eq!(
            decide(&report(other, 0, rows[0]), Some(&current), (1, 3)),
            None
        );
        assert!(
            reduce(
                &changed,
                Some(from_fn(|i| report(
                    if i == 1 { other } else { &changed },
                    i,
                    rows[i]
                )))
            )
            .is_none()
        );
    }

    let split = Snapshot {
        members: [10, 11, 20, 30],
        weights: [1; 4],
        cases: 2,
        revision: 1,
    };
    let split_rows = [[0, 0, 1, 1], [0, 0, 1, 1], [1, 1, 0, 0], [1, 1, 0, 0]];
    let split_reduction =
        reduce(&split, Some(from_fn(|i| report(&split, i, split_rows[i])))).unwrap();
    assert_eq!(split_reduction.spread.variance, current.spread.variance);
    for (i, previous) in [0, 0, 1, 2].into_iter().enumerate() {
        let old = report(&changed, previous, rows[previous]);
        let new = report(&split, i, split_rows[i]);
        assert_eq!(
            split_reduction.spread.deviation(new.total),
            current.spread.deviation(old.total)
        );
    }
}
