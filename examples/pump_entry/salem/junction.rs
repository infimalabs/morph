use morph::experimental::unified::UnifiedLaw;

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-12 * expected.abs().max(1.0),
        "{actual} != {expected}"
    );
}

// Eliminate a finite unit-weight path from its wall, without using the
// infinite geometric profile. The remaining hub equation is residual = 0.
fn residual(depth: usize, squared_coupling: f64, mu: f64) -> f64 {
    let path_response = (0..depth).fold(0.0, |r, _| (mu - r).recip());
    mu - squared_coupling * path_response
}

fn finite_boost(depth: usize, squared_coupling: f64) -> f64 {
    assert!(residual(depth, squared_coupling, 2.0) < 0.0);
    let (mut lo, mut hi) = (2.0_f64, 4.0_f64);
    assert!(residual(depth, squared_coupling, hi) > 0.0);
    for _ in 0..52 {
        let mid = lo.midpoint(hi);
        if residual(depth, squared_coupling, mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (2.0 * (lo.midpoint(hi) / 2.0).acosh()).exp()
}

fn lap<const N: usize>(weights: &[f64], hub: &mut f64, arms: &mut [[f64; N]]) {
    for parity in [0, 1] {
        for (arm, &g) in arms.iter_mut().zip(weights) {
            for j in (parity..N).step_by(2) {
                let left = if j == 0 { g * *hub } else { arm[j - 1] };
                let right = arm.get(j + 1).copied().unwrap_or(0.0);
                arm[j] = left + right - arm[j];
            }
        }
    }
    *hub = arms
        .iter()
        .zip(weights)
        .map(|(arm, g)| arm[0] * g)
        .sum::<f64>()
        - *hub;
}

#[test]
fn junction_threshold_and_bound_pair() {
    for depth in [1, 2, 12, 48] {
        let threshold = 2.0 * (depth + 1) as f64 / depth as f64;
        near(residual(depth, threshold, 2.0), 0.0);
        assert!(residual(depth, 2.0, 2.0) > 0.0);
    }
    let mut hub = 1.0;
    let mut shear = [[0.0, 1.0 / 3.0]; 3];
    for expected in [3.0, 5.0] {
        lap(&[1.0; 3], &mut hub, &mut shear);
        near(hub, expected);
    }

    let rho = UnifiedLaw::forward(1.0).unwrap().rest().unwrap().root;
    let plastic_weight = ((rho + 1.0) / 3.0).sqrt();
    for weights in [&[1.0; 3][..], &[plastic_weight; 3], &[1.0; 6]] {
        let squared_coupling = weights.iter().map(|g| g * g).sum::<f64>();
        let lambda = squared_coupling - 1.0;
        let long = finite_boost(48, squared_coupling);
        assert!(finite_boost(12, squared_coupling) <= long + 1e-12);
        assert!((long - lambda).abs() < 1e-5);
        println!(
            "{} arms: depth-48 boost {long:.8}, infinite boost {lambda:.8}",
            weights.len()
        );
        let z = lambda.sqrt().recip();
        let mu = z + z.recip();
        for factor in [lambda, lambda.recip()] {
            let value = |g, j: usize| {
                let color = if j % 2 == 1 { mu / (1.0 + factor) } else { 1.0 };
                g * z.powi(j as i32) * color
            };
            let mut arms: Vec<[f64; 12]> = weights
                .iter()
                .map(|&g| core::array::from_fn(|j| value(g, j + 1)))
                .collect();
            let mut hub = 1.0;
            for k in 1..=3 {
                lap(weights, &mut hub, &mut arms);
                let gain = factor.powi(k);
                near(hub, gain);
                for (arm, &g) in arms.iter().zip(weights) {
                    near(arm[0], value(g, 1) * gain);
                    near(arm[1], value(g, 2) * gain);
                }
            }
        }
    }
}

#[test]
fn junction_hub_read_hides_geometry_and_opposite_arms() {
    let (mut many_hub, mut one_hub) = (1.0, 1.0);
    let (mut many, mut one) = ([[0.0; 12]; 6], [[0.0; 12]; 1]);
    for _ in 0..6 {
        lap(&[1.0; 6], &mut many_hub, &mut many);
        lap(&[6.0_f64.sqrt()], &mut one_hub, &mut one);
        near(many_hub, one_hub);
    }
    assert!((many[0][0] - one[0][0]).abs() > 1.0);

    let mut hub = 0.0;
    let mut dark = [[0.0; 12]; 6];
    dark[0][0] = 1.0;
    dark[1][0] = -1.0;
    for k in 1..=6 {
        lap(&[1.0; 6], &mut hub, &mut dark);
        assert_eq!(hub, 0.0);
        // A branch probe sees the outward front despite the null at the hub.
        assert_eq!(dark[0][2 * k - 1], -1.0);
    }
}

fn predicted_hub_pole(copies: usize, cut: Option<usize>) -> (f64, f64) {
    // Differentiate the elimination recurrence to predict the pole's residue.
    fn path_load(mu: f64, length: usize) -> (f64, f64) {
        (0..length).fold((0.0, 0.0), |(load, slope), _| {
            let next = (mu - load).recip();
            (next, (slope - 1.0) * next * next)
        })
    }

    let load = |mu: f64| {
        let (h1, d1) = path_load(mu, 1);
        let (h2, d2) = path_load(mu, 2);
        let (h, d) = match cut {
            Some(length) => path_load(mu, length),
            None => {
                let gap = (mu * mu - 4.0).sqrt();
                let h = 2.0 / (mu + gap);
                (h, -h / gap)
            }
        };
        (h1 + h2 + h, d1 + d2 + d)
    };
    let k = copies as f64;
    let (mut lo, mut hi) = (2.0_f64, 4.0_f64);
    for _ in 0..52 {
        let mu = lo.midpoint(hi);
        if mu < k * load(mu).0 {
            lo = mu;
        } else {
            hi = mu;
        }
    }
    let mu = lo.midpoint(hi);
    (mu, (1.0 - k * load(mu).1).recip())
}

fn read_pole(graph: &[Vec<usize>], hubs: usize) -> (f64, f64) {
    // Independent local adjacency sweeps, shifted to separate the upper
    // pole from its bipartite mirror. Launch a unit pulse at each read hub.
    let mut state = vec![0.0; graph.len()];
    state[..hubs].fill((hubs as f64).sqrt().recip());
    let mut next = vec![0.0; graph.len()];
    for _ in 0..8192 {
        for (i, neighbors) in graph.iter().enumerate() {
            next[i] = 4.0 * state[i] + neighbors.iter().map(|&j| state[j]).sum::<f64>();
        }
        let norm = next.iter().map(|v| v * v).sum::<f64>().sqrt();
        for v in &mut next {
            *v /= norm;
        }
        std::mem::swap(&mut state, &mut next);
    }
    let from_neighbors = |i: usize| graph[i].iter().map(|&j| state[j]).sum::<f64>();
    let mu = from_neighbors(0) / state[0];
    for (i, &v) in state.iter().enumerate() {
        assert!((from_neighbors(i) - mu * v).abs() < 1e-10);
    }
    (mu, state[..hubs].iter().sum::<f64>().powi(2))
}

#[test]
fn junction_identified_hubs_shift_poles_not_growth_exponent() {
    fn graph(copies: usize, cut: usize, joined: bool) -> (Vec<Vec<usize>>, usize) {
        let hubs = if joined { 1 } else { copies };
        let mut graph = vec![Vec::new(); hubs];
        for copy in 0..copies {
            for length in [1, 2, cut] {
                let mut parent = if joined { 0 } else { copy };
                for _ in 0..length {
                    let child = graph.len();
                    graph[parent].push(child);
                    graph.push(vec![parent]);
                    parent = child;
                }
            }
        }
        (graph, hubs)
    }

    fn ball(graph: &[Vec<usize>], radius: usize) -> usize {
        let mut queue = std::collections::VecDeque::from([(0, 0)]);
        let mut seen = vec![false; graph.len()];
        seen[0] = true;
        let mut count = 0;
        while let Some((site, distance)) = queue.pop_front() {
            count += 1;
            if distance < radius {
                for &neighbor in &graph[site] {
                    if !std::mem::replace(&mut seen[neighbor], true) {
                        queue.push_back((neighbor, distance + 1));
                    }
                }
            }
        }
        count
    }

    let mut previous_limit = 2.0;
    for k in 1..=3 {
        let limit = predicted_hub_pole(k, None);
        assert!(limit.0 > previous_limit && (0.0..1.0).contains(&limit.1));
        previous_limit = limit.0;
        let (mut previous, mut first_gap) = (2.0, 0.0);
        for cut in [16, 80] {
            let (joined, hubs) = graph(k, cut, true);
            let (mu, residue) = read_pole(&joined, hubs);
            let expected = predicted_hub_pole(k, Some(cut));
            near(mu, expected.0);
            near(residue, expected.1);
            assert!(mu >= previous - 1e-12 && mu <= limit.0 + 1e-12);
            previous = mu;
            if cut == 16 {
                first_gap = limit.0 - mu;
            } else {
                assert!((mu - limit.0).abs() < 1e-8 && (residue - limit.1).abs() < 1e-8);
                if k == 1 {
                    assert!(first_gap > 1e-5 && limit.0 - mu < first_gap);
                }
            }
            let (independent, hubs) = graph(k, cut, false);
            let (unshifted, sum_residue) = read_pole(&independent, hubs);
            let one = predicted_hub_pole(1, Some(cut));
            near(unshifted, one.0);
            near(sum_residue, k as f64 * one.1);
            for radius in [2, 5] {
                assert_eq!(ball(&joined, radius), 1 + k * (radius + 3));
                assert_eq!(ball(&independent, radius), 1 + radius + 3);
            }
            println!(
                "{k} copies, cut {cut}: joined {mu:.9} (residue {residue:.9}), independent {unshifted:.9} (sum residue {sum_residue:.9})"
            );
        }
    }
}

#[test]
fn junction_remote_detuning_needs_an_outward_and_return_walk() {
    fn moments(mark: usize, delta: i64, mut hub: i64, start: [i64; 2]) -> [[i64; 3]; 14] {
        let mut arms = start.map(|value| {
            let mut arm = [0; 7];
            arm[mark - 1] = value;
            arm
        });
        core::array::from_fn(|_| {
            let read = [hub, arms[0][mark - 1], arms[1][mark - 1]];
            let next_hub = arms[0][0] + arms[1][0];
            arms = core::array::from_fn(|i| {
                core::array::from_fn(|j| {
                    let left = if j == 0 { hub } else { arms[i][j - 1] };
                    let right = arms[i].get(j + 1).copied().unwrap_or(0);
                    let onsite = if i == 0 && j + 1 == mark {
                        delta * arms[i][j]
                    } else {
                        0
                    };
                    left + right + onsite
                })
            });
            hub = next_hub;
            read
        })
    }

    for l in [2, 5] {
        let left = moments(l, 0, 0, [1, 0]);
        let right = moments(l, 0, 0, [0, 1]);
        let dark = moments(l, 0, 0, [1, -1]);
        for ((a, b), d) in left.into_iter().zip(right).zip(dark) {
            assert_eq!(a, [b[0], b[2], b[1]]);
            assert_eq!(d[0], 0);
        }
        assert_eq!(left[l][0], 1);
        assert_eq!(dark[2], [0, 2, -2]);

        let unperturbed = moments(l, 0, 1, [0; 2]);
        assert!(unperturbed.iter().all(|v| v[1] == v[2]));
        for delta in [2, -3] {
            let altered = moments(l, delta, 1, [0; 2]);
            for (probe, first_changed) in [(1, l + 1), (0, 2 * l + 1)] {
                let changed = altered
                    .iter()
                    .zip(&unperturbed)
                    .position(|(a, b)| a[probe] != b[probe]);
                assert_eq!(changed, Some(first_changed));
                assert_eq!(
                    altered[first_changed][probe] - unperturbed[first_changed][probe],
                    delta
                );
            }
            println!(
                "depth={l}, detuning={delta}: first changed branch moment {}, hub moment {}",
                l + 1,
                2 * l + 1
            );
        }
    }
}

#[test]
fn junction_compactified_end_reading_keeps_direction_and_wall_setback() {
    // Solve the forced finite arm with extrapolated depth-zero value one.
    // Path elimination gives each site's ratio to the preceding one.
    fn finite_at(mu: f64, depth: usize, length: usize) -> f64 {
        let mut ratio = 0.0;
        let mut amplitude = 1.0;
        for j in (1..=length).rev() {
            ratio = (mu - ratio).recip();
            if j <= depth {
                amplitude *= ratio;
            }
        }
        amplitude
    }

    let rho = UnifiedLaw::forward(1.0).unwrap().rest().unwrap().root;
    let z = rho.sqrt().recip();
    let mu = z + z.recip();
    let weight = ((1.0 + rho) / 9.0).sqrt();
    let ends = [2.0 * weight, weight, weight, weight, weight, weight];
    let mut opposite = ends;
    opposite.swap(0, 1);
    let mut previous = [[f64::INFINITY, 0.0]; 2];
    for length in [16_i32, 32, 64] {
        for (probe, depth) in [length, length / 2].into_iter().enumerate() {
            let wall = z.powi(2 * (length + 1 - depth));
            let raw = finite_at(mu, depth as usize, length as usize);
            let decay = z.powi(depth);
            let normalized = raw / decay;
            near(normalized, (1.0 - wall) / (1.0 - z.powi(2 * (length + 1))));
            let radial = (1.0 - decay * decay) / (1.0 + decay * decay);
            assert!(raw < previous[probe][0] && radial > previous[probe][1]);
            previous[probe] = [raw, radial];
            if length == 64 {
                let limit = if probe == 0 { 1.0 - z * z } else { 1.0 };
                assert!((normalized - limit).abs() < 2e-4);
            }

            // Different labeled end tapes give the same scalar read at every
            // cut; one calibrated opposite-axis comparison separates them.
            let a = ends.map(|g| g * normalized);
            let b = opposite.map(|g| g * normalized);
            near(a.into_iter().sum(), b.into_iter().sum());
            assert!(a[0] > a[1] && b[0] < b[1]);
            println!(
                "cut={length}, depth={depth}: radial={radial:.8}, raw/gh={raw:.8}, normalized/gh={normalized:.8}, opposite contrast={:.8}",
                a[0] - a[1]
            );
        }
    }
}
