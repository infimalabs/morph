// Both coordinates use this grid. Each entry encloses the exact response,
// not a piecewise-linear approximation between grid points.
const GRID: u64 = 1 << 16;
type Band = [u64; 2];

fn power(exponent: u32) -> Vec<Band> {
    (0..=GRID)
        .map(|x| {
            (0..exponent).fold([GRID; 2], |[lo, hi], _| {
                [lo * x / GRID, (hi * x).div_ceil(GRID)]
            })
        })
        .collect()
}

fn inverse(graph: &[Band]) -> Vec<Band> {
    let (mut left, mut right) = (0, 0);
    (0..=GRID)
        .map(|y| {
            // A node certainly below y is to the left of its inverse;
            // a node certainly above y is to the right. The unit endpoint
            // is exact, so the second search always ends in the grid.
            while left < GRID as usize && graph[left + 1][1] <= y {
                left += 1;
            }
            while graph[right][0] < y {
                right += 1;
            }
            [left as u64, right as u64]
        })
        .collect()
}

fn arithmetic([a, b]: Band, [c, d]: Band) -> Band {
    [(a + c) / 2, (b + d).div_ceil(2)]
}

fn geometric([a, b]: Band, [c, d]: Band) -> Band {
    let upper = (b * d).isqrt();
    [(a * c).isqrt(), upper + u64::from(upper * upper != b * d)]
}

#[test]
fn pulse_balance_repeated_resets_expose_unbounded_gain() {
    let mut square = power(2);
    let mut softened: Vec<_> = (0..=GRID)
        .zip(&square)
        .map(|(i, &band)| arithmetic([i; 2], band))
        .collect();
    for depth in 1..=3 {
        // Average the forward and inverse values at the same input. The
        // new inverse graph is taken from the new mean on the next pass.
        for graph in [&mut square, &mut softened] {
            let undo = inverse(graph);
            for (value, undo) in graph.iter_mut().zip(undo) {
                *value = arithmetic(*value, undo);
            }
        }
        let pulses = 4_u64.pow(depth + 1);
        let input = (GRID / pulses) as usize;
        let [hard_lo, _] = square[input];
        let [smooth_lo, smooth_hi] = softened[input];
        // These sums have units 1/GRID. The enclosures are strong enough
        // to check the factor of two and the finite relative gain bound.
        assert!(hard_lo * pulses >= 2 * GRID, "depth {depth}");
        let excess = GRID >> depth;
        assert!(smooth_lo * pulses >= GRID - excess, "depth {depth}");
        assert!(smooth_hi * pulses <= GRID + excess, "depth {depth}");
    }
}

#[test]
fn pulse_balance_geometric_nonreciprocal_pair_keeps_curvature() {
    let mut forward = power(2);
    let mut reverse = power(8);
    let input = (GRID / 2) as usize;
    let fourth = GRID / 16;
    for depth in 1..=4 {
        let dual_mean: Vec<_> = inverse(&forward)
            .into_iter()
            .zip(inverse(&reverse))
            .map(|(f, g)| geometric(f, g))
            .collect();
        for (f, &g) in forward.iter_mut().zip(&reverse) {
            *f = geometric(*f, g);
        }
        reverse = inverse(&dual_mean);
        if depth == 1 {
            let [lo, hi] = forward[input];
            assert!((lo..=hi).contains(&(GRID / 32))); // (1/2)^5
            assert!(hi < fourth && reverse[input][0] > fourth);
        }
    }
    // No exponent iteration in the referee: enclose the original response
    // and inverse operations near (1/2)^4, not near the identity.
    for [lo, hi] in [forward[input], reverse[input]] {
        assert!(lo >= fourth - GRID / 512 && hi <= fourth + GRID / 512);
    }
}
