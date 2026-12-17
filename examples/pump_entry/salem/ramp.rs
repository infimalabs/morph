use morph::experimental::cartan::Cartan;

#[path = "ramp_interval.rs"]
mod ramp_interval;

type State<const N: usize> = [f64; N];

fn norm<const N: usize>(state: &State<N>) -> f64 {
    state.iter().map(|x| x * x).sum::<f64>().sqrt()
}

fn distance<const N: usize>(a: &State<N>, b: &State<N>) -> f64 {
    norm(&core::array::from_fn::<_, N, _>(|i| a[i] - b[i]))
}

#[test]
fn a_switched_reflection_pair_gains_only_the_work_of_its_switches() {
    let lap = |w: f64, [a, b]: [f64; 2]| {
        let b = w * a - b;
        [w * b - a, b]
    };
    let energy = |w: f64, [a, b]: [f64; 2]| a * a + b * b - w * a * b;
    let schedule = [0.5, 0.5, 0.5, 0.5, 1.0];
    let period = |v| schedule.into_iter().fold(v, |x, w| lap(w, x));
    // Every entry here is an exactly representable dyadic rational.
    let [a, c] = period([1.0, 0.0]);
    let [b, d] = period([0.0, 1.0]);
    assert_eq!(a + d, 33.0 / 16.0);
    assert_eq!(a * d - b * c, 1.0);
    let lambda = (33.0 + 65.0_f64.sqrt()) / 32.0;
    let start = [b, lambda - a];
    // With the whole two-site plane retained there is no leakage, even
    // though the ordered product amplifies and every frozen radius is one.
    let mut bound = [norm(&start), 0.0];
    for w in schedule {
        let blocks = block_bounds(|x| *x, |x| *x, |x| *x = lap(w, *x));
        bound = advance_bound(blocks, bound, 0.0);
    }
    assert_eq!(bound[1], 0.0);
    assert!(norm(&period(start)) > norm(&start));
    assert!(norm(&period(start)) <= bound[0]);
    let (mut x, mut fixed, mut previous, mut work) = (start, start, 0.5, 0.0);
    for _ in 0..4 {
        for w in schedule {
            work += (previous - w) * x[0] * x[1];
            x = lap(w, x);
            fixed = lap(0.5, fixed);
            previous = w;
        }
    }
    // Close the cycle at the starting setting, with both coordinates held.
    work += (previous - 0.5) * x[0] * x[1];
    let initial = energy(0.5, start);
    let final_energy = energy(0.5, x);
    assert!(initial > 0.0 && work > 0.0);
    assert!(distance(&x, &start.map(|v| lambda.powi(4) * v)) < 1e-12);
    assert!((final_energy - initial - work).abs() < 1e-12);
    assert!((energy(0.5, fixed) - initial).abs() < 1e-12);
    println!(
        "four periods: amplitude x{:.6}, fixed-setting energy x{:.6}, switched energy {initial:.6} -> {final_energy:.6}, switch work {work:.6}",
        lambda.powi(4),
        energy(0.5, fixed) / initial
    );
}

struct Ladder<const N: usize> {
    star: Cartan,
    color: [usize; N],
}

impl<const N: usize> Ladder<N> {
    const ARMS: [(usize, usize); 3] = [(1, 2), (2, 4), (4, N)];

    fn new() -> Self {
        let mut color = [0; N];
        for (first, end) in Self::ARMS {
            for (depth, side) in color[first..end].iter_mut().enumerate() {
                *side = (depth + 1) % 2;
            }
        }
        Self {
            star: Cartan::star([1, 2, N - 4]).unwrap(),
            color,
        }
    }

    fn lap(&self, w: f64, state: &mut State<N>) {
        for side in [1, 0] {
            for (i, row) in self.star.rows().iter().enumerate() {
                if self.color[i] != side {
                    continue;
                }
                let exposed = row
                    .iter()
                    .enumerate()
                    .filter(|&(_, &edge)| edge == -1)
                    .map(|(j, _)| state[j] * if i == N - 1 || j == N - 1 { w } else { 1.0 })
                    .sum::<f64>();
                state[i] = exposed - state[i];
            }
        }
    }

    fn plane(&self, w: f64) -> Plane<N> {
        // Path elimination gives each child / parent amplitude independently
        // of the reflection sweep. In these two ranks, 2 is above every arm
        // pole and at or below the leading adjacency eigenvalue.
        let incoming = |i| if i == N - 1 { w } else { 1.0 };
        let eliminate = |sigma: f64| {
            let mut ratio = [0.0; N];
            for (first, end) in Self::ARMS {
                let mut response = 0.0;
                for i in (first..end).rev() {
                    let edge = incoming(i);
                    ratio[i] = edge / (sigma - response);
                    response = edge * ratio[i];
                }
                ratio[0] += response;
            }
            ratio
        };
        let (mut lo, mut hi) = (2.0_f64, 3.0_f64);
        for _ in 0..52 {
            let mid = lo.midpoint(hi);
            if mid < eliminate(mid)[0] {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let sigma = lo.midpoint(hi);
        let ratio = eliminate(sigma);
        let mut shape = [1.0; N];
        for (first, end) in Self::ARMS {
            let mut amplitude = 1.0;
            for i in first..end {
                amplitude *= ratio[i];
                shape[i] = amplitude;
            }
        }
        let mut square = [0.0; 2];
        for (i, x) in shape.iter().enumerate() {
            square[self.color[i]] += x * x;
        }
        Plane {
            sigma,
            shape,
            square,
        }
    }
}

struct Plane<const N: usize> {
    sigma: f64,
    shape: State<N>,
    square: [f64; 2],
}

impl<const N: usize> Plane<N> {
    fn multiplier(&self) -> f64 {
        (2.0 * (self.sigma / 2.0).acosh()).exp()
    }

    fn lift(&self, color: &[usize; N], a: [f64; 2]) -> State<N> {
        core::array::from_fn(|i| self.shape[i] * a[color[i]])
    }

    fn project(&self, color: &[usize; N], state: &State<N>) -> State<N> {
        let mut dot = [0.0; 2];
        for (i, x) in state.iter().enumerate() {
            dot[color[i]] += x * self.shape[i];
        }
        self.lift(color, core::array::from_fn(|c| dot[c] / self.square[c]))
    }
}

// Columns come from the ambient orthonormal basis. Project each input and
// output so the Frobenius norms bound the four block operator norms.
fn block_bounds<const N: usize>(
    before: impl Fn(&State<N>) -> State<N>,
    after: impl Fn(&State<N>) -> State<N>,
    lap: impl Fn(&mut State<N>),
) -> [[f64; 2]; 2] {
    let mut squares = [[0.0; 2]; 2];
    for i in 0..N {
        let mut unit = [0.0; N];
        unit[i] = 1.0;
        let inside = before(&unit);
        let outside = core::array::from_fn(|j| unit[j] - inside[j]);
        for (column, mut part) in [inside, outside].into_iter().enumerate() {
            lap(&mut part);
            let projected = after(&part);
            squares[0][column] += projected.iter().map(|x| x * x).sum::<f64>();
            squares[1][column] += part
                .iter()
                .zip(projected)
                .map(|(x, y)| (x - y) * (x - y))
                .sum::<f64>();
        }
    }
    squares.map(|row| row.map(f64::sqrt))
}

fn advance_bound(blocks: [[f64; 2]; 2], [p, q]: [f64; 2], source: f64) -> [f64; 2] {
    [
        blocks[0][0] * p + blocks[0][1] * q,
        source + blocks[1][0] * p + blocks[1][1] * q,
    ]
}

struct Sweep<const N: usize> {
    state: State<N>,
    frozen_gain: f64,
    final_leak: f64,
    peak_leak: f64,
    absolute_bound: f64,
    relative_bound: f64,
}

fn measure<const N: usize>(rung: &Ladder<N>, weights: &[f64]) -> Sweep<N> {
    let first = rung.plane(weights[0]);
    // Start on the growing line; at unity this is the single fixed line.
    let mut state = first.lift(&rung.color, [1.0, first.sigma / (1.0 + first.multiplier())]);
    let length = norm(&state);
    state.iter_mut().for_each(|x| *x /= length);
    let mut prepared = state;
    let mut bound = [0.0; 2];
    let mut relative_bound = 0.0;
    let mut previous = first;
    let (mut frozen_gain, mut final_leak, mut peak_leak) = (1.0, 0.0_f64, 0.0_f64);
    for &w in weights {
        let plane = rung.plane(w);
        rung.lap(w, &mut state);
        frozen_gain *= plane.multiplier();
        let blocks = block_bounds(
            |x| previous.project(&rung.color, x),
            |x| plane.project(&rung.color, x),
            |x| rung.lap(w, x),
        );
        rung.lap(w, &mut prepared);
        let projected = plane.project(&rung.color, &prepared);
        bound = advance_bound(blocks, bound, distance(&prepared, &projected));
        prepared = projected;
        let inside = plane.project(&rung.color, &state);
        let outside = distance(&state, &inside);
        let full_norm = norm(&state);
        let lower = norm(&prepared) - bound[0];
        relative_bound = if lower > bound[1] {
            bound[1] / lower
        } else {
            1.0
        };
        // The unprojected lap-by-lap trajectory never uses the envelope.
        let tolerance = 1e-12 * full_norm;
        assert!(distance(&inside, &prepared) <= bound[0] + tolerance);
        assert!(outside <= bound[1] + tolerance);
        final_leak = outside / full_norm;
        assert!(final_leak <= relative_bound + 1e-12);
        previous = plane;
        peak_leak = peak_leak.max(final_leak);
    }
    Sweep {
        state,
        frozen_gain,
        final_leak,
        peak_leak,
        absolute_bound: bound[1],
        relative_bound,
    }
}

#[test]
fn weighted_rank_moving_sweep() {
    fn compare<const N: usize>() {
        let rung = Ladder::<N>::new();
        let old = rung.plane(0.0);
        if N == 10 {
            assert!((old.sigma - 2.0).abs() < 1e-14);
            let mut tilted = old.lift(&rung.color, [1.0, 0.0]);
            // The cluster is invariant, but a non-eigenline state drifts at unity.
            for expected in [3.0, 5.0] {
                rung.lap(0.0, &mut tilted);
                assert!((tilted[0] - expected).abs() < 1e-13);
                assert!(distance(&tilted, &old.project(&rung.color, &tilted)) < 1e-13);
            }
        } else {
            assert!(old.multiplier() > 1.1);
        }
        let fixed = measure(&rung, &[0.5; 5]);
        assert!(fixed.peak_leak < 1e-13);
        assert!(fixed.absolute_bound < 1e-11);
        let small = measure(&rung, &[0.0, 0.025]);
        assert!(small.final_leak > 1e-7);
        assert!(small.relative_bound < 0.01);
        assert!((norm(&fixed.state) / fixed.frozen_gain - 1.0).abs() < 1e-13);

        let coarse_weights = [0.0, 0.25, 0.5, 0.75, 1.0];
        let fine_weights: [_; 13] = core::array::from_fn(|i| i as f64 / 12.0);
        let mut permuted = coarse_weights;
        permuted.swap(1, 3);
        let coarse = measure(&rung, &coarse_weights);
        let fine = measure(&rung, &fine_weights);
        let reordered = measure(&rung, &permuted);
        assert!(coarse.peak_leak > 1e-3 && fine.peak_leak > 1e-3);
        assert!((norm(&coarse.state) / coarse.frozen_gain - 1.0).abs() > 1e-3);
        assert!((coarse.frozen_gain / reordered.frozen_gain - 1.0).abs() < 1e-14);
        let order_difference = distance(&coarse.state, &reordered.state) / norm(&coarse.state);
        assert!(order_difference > 1e-3);
        for (name, weights, run) in [
            ("fixed", 5, &fixed),
            ("monotone", coarse_weights.len(), &coarse),
            ("monotone", fine_weights.len(), &fine),
            ("reordered", permuted.len(), &reordered),
        ] {
            println!(
                "{}->{N} {name:9} laps={weights:2}: actual gain {:.6}, frozen gain {:.6}, final leakage {:.6}, peak leakage {:.6}, final absolute bound {:.6}, final relative bound {:.6}",
                N - 1,
                norm(&run.state),
                run.frozen_gain,
                run.final_leak,
                run.peak_leak,
                run.absolute_bound,
                run.relative_bound,
            );
        }
        println!(
            "{}->{N}: reordered relative final-state difference {order_difference:.6}",
            N - 1
        );
    }
    compare::<10>();
    compare::<11>();
}
