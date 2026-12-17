//! Clearing denominators keeps the nonreal, repeated and real cases on one chart.

#[test]
fn side_root_collision_keeps_three_coordinates_and_intertwines_the_tick() {
    // h = n/d; h = 1/4 is the double root. All maps below are scaled
    // integer maps: d * read, (2d+n) * recover, and d * each tick.
    let d = 100;
    for n in [26, 25, 24] {
        let read = |[a, b, c]: [i32; 3]| [d * (a + b + c), d * a - n * c, d * (b - c)];
        let k = 2 * d + n;
        let recover = |[s, u, v]: [i32; 3]| {
            let gap = s - u - v;
            [k * u + n * gap, k * v + d * gap, d * gap]
        };
        let tick = |[a, b, c]: [i32; 3]| [n * c, d * a + (d - n) * c, d * b]; // reduce t³
        let side_tick = |[s, u, v]: [i32; 3]| [d * s, -n * v, d * (u - v)];
        for state in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
            let scaled = state.map(|x| d * k * x);
            assert_eq!(recover(read(state)), scaled);
            assert_eq!(read(recover(state)), scaled);
            assert_eq!(read(tick(state)), side_tick(read(state)));
        }
    }
}

#[test]
fn side_root_collision_distinguishes_a_slope_that_values_never_see() {
    // Clear the denominator in the normalized t tick at h=1/4.
    let tick = |[a, b, c]: [i32; 3]| [c, 4 * a + 3 * c, 4 * b];
    let jet = |[a, b, c]: [i32; 3]| (4 * a - 2 * b + c, b - c); // (4P(m), P′(m))
    let mut hidden = [-1, -1, 2]; // (t−1)(2t+1)
    assert_eq!(jet(hidden), (0, -3));
    for _ in 0..8 {
        let (value, slope) = jet(hidden);
        assert_eq!(hidden.iter().sum::<i32>(), 0); // P(1)
        assert_eq!(value, 0);
        assert_ne!(slope, 0);
        hidden = tick(hidden);
        assert_eq!(jet(hidden), (-2 * value, value - 2 * slope));
    }
    // A constant has zero slope but its value drives the next slope.
    assert_eq!(jet(tick([1, 0, 0])), (-8, 4));
}

#[test]
fn side_root_collision_has_a_turn_even_at_unit_stretch() {
    // At R=1 the side law is t²+t+1. Multiplication by t preserves
    // |u+v exp(2πi/3)|² and returns in three ticks, not one.
    let tick = |[u, v]: [i32; 2]| [-v, u - v];
    let norm = |[u, v]: [i32; 2]| u * u - u * v + v * v;
    for pair in [[1, 0], [0, 1], [-2, 3]] {
        assert_ne!(tick(pair), pair);
        assert_eq!(norm(tick(pair)), norm(pair));
        assert_eq!(tick(tick(tick(pair))), pair);
    }
}
