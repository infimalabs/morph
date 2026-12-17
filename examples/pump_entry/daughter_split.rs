use crate::exact::{Q, int};

fn lift(a: i128, b: i128) -> [[i128; 3]; 4] {
    [[a, a, b], [-a, a, -b], [-a, -a, b], [a, -a, -b]]
}

/// Closest and mean pairwise squared separations, normalized by squared radius.
fn separation<const D: usize>(points: [[i128; D]; 4]) -> (Q, Q) {
    let square = |v: [i128; D]| v.into_iter().map(|x| x * x).sum::<i128>();
    let radius_sq = square(points[0]);
    let mut closest = 4 * radius_sq;
    let mut sum = 0;
    for (i, a) in points.iter().enumerate() {
        assert_eq!(square(*a), radius_sq);
        for b in &points[..i] {
            let sq = square(std::array::from_fn(|axis| a[axis] - b[axis]));
            closest = closest.min(sq);
            sum += sq;
        }
    }
    (Q::new(closest, radius_sq), Q::new(sum, 6 * radius_sq))
}

#[test]
fn daughter_split_bottleneck_switches_at_the_tetrahedron() {
    for (a, b, closest) in [
        (1, 0, int(2)),
        (2, 1, Q::new(20, 9)),
        (1, 1, Q::new(8, 3)),
        (1, 2, Q::new(4, 3)),
    ] {
        assert_eq!(separation(lift(a, b)), (closest, Q::new(8, 3)));
    }
    let centered_weights = std::array::from_fn::<_, 4, _>(|i| {
        std::array::from_fn::<_, 4, _>(|j| if i == j { 3 } else { -1 })
    });
    assert_eq!(separation(centered_weights), (Q::new(8, 3), Q::new(8, 3)));
}

#[test]
fn daughter_split_axis_price_depends_on_scale_and_objective() {
    use std::cmp::Ordering::{Equal, Greater, Less};
    let (square_closest, square_mean) = separation(lift(1, 0));
    let (tetra_closest, tetra_mean) = separation(lift(1, 1));
    for (radius, cost, winner) in [(1, 1, Less), (2, 1, Greater), (3, 6, Equal)] {
        let scale = int(radius * radius);
        assert_eq!(
            (tetra_closest * scale - int(cost)).cmp(&(square_closest * scale)),
            winner
        );
    }
    let cost = Q::new(1, 3);
    assert!(tetra_closest - cost > square_closest);
    assert!(tetra_mean - cost < square_mean);
}
