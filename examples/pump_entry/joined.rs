use super::{
    DUAL, FORWARD, NULL_ROOT, Poly, apply, cartan, characteristic, coxeter, det, divide, dot, mul,
};

struct Join {
    k: usize,
    neighbors: Vec<Vec<usize>>,
    black: Vec<bool>,
}

impl Join {
    fn new(k: usize) -> Self {
        let n = 16 + k;
        let mut neighbors = vec![vec![]; n];
        let mut edge = |a: usize, b: usize| {
            neighbors[a].push(b);
            neighbors[b].push(a);
        };
        for base in [0, 8] {
            for i in 0..6 {
                edge(base + i, base + i + 1);
            }
            edge(base + 2, base + 7);
        }
        let mut tip = 6;
        for i in 16..n {
            edge(tip, i);
            tip = i;
        }
        edge(tip, 14);
        let mut black = vec![false; n];
        black[0] = true;
        let mut stack = vec![(0, usize::MAX)];
        while let Some((i, parent)) = stack.pop() {
            for &j in &neighbors[i] {
                if j != parent {
                    black[j] = !black[i];
                    stack.push((j, i));
                }
            }
        }
        Self {
            k,
            neighbors,
            black,
        }
    }
    fn tick(&self, x: &mut [i128], inverse: bool) {
        for color in [!inverse, inverse] {
            for (i, nb) in self.neighbors.iter().enumerate() {
                if self.black[i] == color {
                    x[i] = nb.iter().map(|&j| x[j]).sum::<i128>() - x[i];
                }
            }
        }
    }
    fn swap(&self, i: usize) -> usize {
        if i < 16 {
            i ^ 8
        } else {
            16 + (self.k - 1) - (i - 16)
        }
    }
    fn left(&self, x: &[i128]) -> [i128; 8] {
        // The inverse E8 Gram matrix's tip column is the highest root.
        let bridge = x[if self.k == 0 { 14 } else { 16 }];
        std::array::from_fn(|i| x[i] - bridge * NULL_ROOT[if i == 7 { 9 } else { i }])
    }
}

#[test]
fn plastic_bridge_separates_local_and_through_readings() {
    let t = morph::ring::Plastic::RHO.sqrt().recip();
    let mu = t + t.recip();
    assert!((mu - (t + mu.recip() + mu / (mu * mu - 1.0))).abs() < 1e-14);

    // Eliminate one site per step, independently of the two exponential solutions.
    let (mut h, mut g) = (0.0, 1.0);
    for length in 1..=64 {
        let gain = (1.0 - t * t) * t.powi(length - 1) / (1.0 - t.powi(2 * length));
        assert!((g / gain - 1.0_f64).abs() < 1e-13);
        assert!((h - (t - t.powi(length) * gain)).abs() < 1e-14);
        h = (mu - h).recip();
        g *= h;
    }
}

#[test]
fn weighted_tail_telescope_keeps_the_far_boundary() {
    let r = morph::ring::Plastic::RHO.recip();
    for n in [2, 8, 24] {
        for (amplitude, ratio) in [(0.0, r), (2.0, r * r), (2.0, r), (2.0, r.sqrt())] {
            let sample = |j| amplitude * ratio.powi(j);
            let total: f64 = (0..n)
                .map(|j| (sample(j + 1) - r * sample(j)) * r.powi(-j - 1))
                .sum();
            let end = sample(n) * r.powi(-n);
            assert!((total + sample(0) - end).abs() < 1e-12);
            if ratio == r {
                assert!(total.abs() < 1e-13 && (end - amplitude).abs() < 1e-13);
                let cut_last = -r * sample(n - 1) * r.powi(-n);
                assert!((cut_last + amplitude).abs() < 1e-13);
            } else if ratio < r {
                assert!(end < 2.0 * r.powi(n) + 1e-13);
            } else {
                assert!((end * r.powf(n as f64 / 2.0) - 2.0).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn twisted_ray_telescope_keeps_its_transported_endpoint() {
    type Packet = [f64; 2];
    // P(a,b) = (−b, a−b) with P³ = I; it preserves the A₂ norm.
    let turn = |v: Packet, k: usize| crate::packet_turn(v, k, 0.0);
    let sub = |[a, b]: Packet, [c, d]: Packet| [a - c, b - d];
    let scale = |k: f64, [a, b]: Packet| [k * a, k * b];
    let norm = |[a, b]: Packet| (a * a - a * b + b * b).sqrt();
    let rho = morph::ring::Plastic::RHO;
    let w = [2.0, -1.0];
    // Sum the twisted contrasts term by term; return the sum and the
    // transported far end, after checking sum = v₀ − Pᴺv_N.
    let telescope = |tail: &dyn Fn(usize) -> Packet, n: usize| {
        let sum = (0..n).fold([0.0; 2], |[a, b], j| {
            let [c, d] = turn(sub(tail(j), turn(tail(j + 1), 1)), j);
            [a + c, b + d]
        });
        let end = turn(tail(n), n);
        assert!(norm(sub(sum, sub(tail(0), end))) <= 1e-12 * (1.0 + norm(end)));
        // Transport preserves the endpoint norm, hence the distance of this sum from v₀.
        assert!((norm(end) - norm(tail(n))).abs() <= 1e-12 * (1.0 + norm(end)));
        (sum, end)
    };

    // A decaying plastic tail ρ^(−j/2)w converges to v₀, the error being ‖v_N‖.
    let decaying = |j: usize| scale(rho.powf(-(j as f64) / 2.0), w);
    for n in [10, 40, 120] {
        let (sum, _) = telescope(&decaying, n);
        assert!((norm(sub(sum, w)) - rho.powf(-(n as f64) / 2.0) * norm(w)).abs() < 1e-12);
    }

    // A constant lab-frame tail: the remainder cycles by n mod 3, so the
    // partial sums are quiet every third cut and have no ordinary limit.
    let constant = |_| w;
    for n in 30..36 {
        let (sum, end) = telescope(&constant, n);
        assert_eq!(end, turn(w, n));
        assert_eq!(sum, sub(w, turn(w, n)));
        let expected = if n % 3 == 0 {
            0.0
        } else {
            3.0_f64.sqrt() * norm(w)
        };
        assert!((norm(sum) - expected).abs() < 1e-12);
    }

    // A parallel tail P^(−j)w has every contrast zero, so the sum converges,
    // to zero rather than v₀: its transported endpoint stays w.
    let parallel = |j: usize| turn(w, 2 * j);
    for n in [1, 2, 3, 31] {
        assert_eq!(telescope(&parallel, n), ([0.0; 2], w));
    }

    // An outward-growing tail cannot be grouped away.
    let growing = |j: usize| scale(rho.powi(j as i32), w);
    let ends = [30, 33, 36].map(|n| norm(telescope(&growing, n).1));
    assert!(ends[0] > 1e3 * norm(w) && ends[1] > ends[0] && ends[2] > ends[1]);

    // On one open ray the frames u_j = Pʲv_j turn every twisted contrast into an
    // ordinary difference. The twisted lab data and the untwisted data u give
    // identical readings, so the twist is unmeasured.
    let data = |j: usize| [j as f64 - 3.0, (j * j) as f64 % 7.0 - 2.0];
    let framed = |j: usize| turn(data(j), j);
    let plain = |j: usize| sub(framed(j), framed(j + 1));
    for n in [4, 8, 17] {
        let (sum, end) = telescope(&data, n);
        let ordinary = (0..n).fold([0.0; 2], |[a, b], j| {
            let [c, d] = plain(j);
            [a + c, b + d]
        });
        assert_eq!(sum, ordinary);
        assert_eq!(end, framed(n));
        // A separately marked far end (data(n) in its own frame) fixes the twist:
        // exactly one power of P carries the mark to the transported end.
        if data(n) != [0.0; 2] {
            let fits: Vec<_> = (0..3).filter(|&k| turn(data(n), k) == end).collect();
            assert_eq!(fits, [n % 3]);
        }
    }
}

#[test]
fn edge_return_needs_only_three_settings_modulo_23() {
    let step = |(a, b): (i32, i32), mu: i32| (b, (mu * b - a).rem_euclid(23));
    let settings = [2, 3, 4];
    let periods = [23, 12, 11];
    for mu in 0..23 {
        let mut pair = (0, 1);
        let period = (1..=23)
            .find(|_| {
                pair = step(pair, mu);
                pair.0 == 0
            })
            .unwrap();
        assert!(periods.iter().any(|p| p % period == 0));
        assert!(matches!(pair.1, 1 | 22));
        assert_eq!(6072 % (if pair.1 == 1 { period } else { 2 * period }), 0);
        if let Some(i) = settings.iter().position(|&x| x == mu) {
            assert_eq!(period, periods[i]);
            assert_eq!(pair.1, if mu == 3 { 22 } else { 1 });
        }
    }

    let decode = |mu, period, (x, y)| {
        if (x, y) == (0, 0) {
            return None;
        }
        let mut pair = (0, 1);
        (0..period).find_map(|r| {
            let (a, b) = pair;
            pair = step(pair, mu);
            let product = if a == 0 { b * y } else { a * x };
            ((a * y - b * x) % 23 == 0).then_some((r, product))
        })
    };
    assert_eq!(decode(2, 23, (0, 0)), None);
    assert_eq!(decode(2, 23, (1, 1)), None); // Fixed line outside the orbit.
    let chi = |x: i32| (0..11).fold(1, |p, _| (p * x).rem_euclid(23));
    let scale = |(a, b): (i32, i32), g: i32| (a * g % 23, b * g % 23);
    let mut pairs = [(0, 1); 3];
    for c in 0_i32..=6072 {
        // Let both the reference and the square drift change between arms.
        let g = 1 + c % 22;
        let drift = (1 + c / 22 % 11).pow(2) % 23;
        let g3 = g * drift % 23;
        let (x, y) = scale(pairs[0], g);
        let (r2, _) = decode(2, 23, (x, y)).unwrap();
        let (r4, _) = decode(4, 11, scale(pairs[2], 7)).unwrap();
        for gain in [g3, 23 - g3] {
            let (a, b) = scale(pairs[1], gain);
            let energy = (a * a + b * b - 3 * a * b).rem_euclid(23);
            assert_eq!(energy, gain * gain % 23);
            if drift == 1 {
                assert_eq!(energy, (y - x).pow(2) % 23);
            }
            let (r3, product) = decode(3, 12, (a, b)).unwrap();
            let base = (2508 * r2 + 253 * r3 + 276 * r4) % 3036;
            assert_eq!(base, c % 3036);
            let sign = if base / 12 % 2 == 0 { 1 } else { -1 };
            let flipped = chi(product) != (sign * chi(y - x)).rem_euclid(23);
            let length = base + 3036 * i32::from(flipped);
            // Same energy, opposite answer when the gain promise breaks.
            assert_eq!(length == c % 6072, gain == g3);
        }
        for (pair, mu) in pairs.iter_mut().zip(settings) {
            *pair = step(*pair, mu);
        }
    }
}

#[test]
fn edge_return_splits_ranks_at_the_first_surviving_coefficient() {
    // A path and its first-site cofactor give the two readings without a ratio.
    let mut paths = vec![vec![1]];
    for n in 1..=29 {
        let mut a = vec![vec![0; n]; n];
        for i in 1..n {
            a[i - 1][i] = 1;
            a[i][i - 1] = 1;
        }
        paths.push(characteristic(&a));
    }
    assert_eq!(divide(&paths[5], 1).1, 0);
    for gap in 1..=24 {
        let mut cross = mul(&paths[5], &paths[4 + gap]);
        for (x, y) in cross.iter_mut().zip(mul(&paths[4], &paths[5 + gap])) {
            *x -= y;
        }
        assert_eq!(cross[..gap], paths[gap - 1]);
        assert!(cross[gap..].iter().all(|&x| x == 0));
        assert_eq!(divide(&cross, 1).1.abs(), i128::from(gap % 3 != 0));
        if gap == 6 {
            // Neither setting in F₂ separates these arms.
            assert_eq!(cross[0] % 2, 0);
        }
        // Expand about 2 by removing one factor of μ−2 at a time.
        cross.truncate(gap);
        let mut series = [0; 24];
        for coefficient in &mut series[..gap] {
            (cross, *coefficient) = divide(&cross, 2);
        }
        for &(modulus, order) in match gap {
            4 => &[(2, 3), (4, 1), (8, 0)][..],
            6 => &[(2, 1)],
            11 => &[(11, 5)],
            23 => &[(23, 11)],
            24 => &[(2, 7), (4, 3), (8, 1), (12, 1)],
            _ => continue,
        } {
            let split = series[..gap].iter().position(|x| x % modulus != 0);
            assert_eq!(split, Some(order), "gap {gap} mod {modulus}");
        }
    }

    // A full scalar period later, carry the two sites through order eleven.
    let mut a = [0_i32; 12];
    let mut b = a;
    b[0] = 1;
    for _ in 0..3036 {
        for j in 0..b.len() {
            let shifted = if j == 0 { 0 } else { b[j - 1] };
            a[j] = (2 * b[j] + shifted - a[j]).rem_euclid(23);
        }
        std::mem::swap(&mut a, &mut b);
    }
    assert_eq!(a.iter().position(|&x| x != 0), Some(11));
    assert_ne!(b[0], 0);
}

fn junction_edges<W: Copy>(arms: [(usize, W); 3], unit: W, mut add: impl FnMut(usize, usize, W)) {
    let mut next = 1;
    for (c, spoke) in arms {
        let hub = next;
        add(0, hub, spoke);
        next += 1;
        for len in [1, 2, c] {
            let mut parent = hub;
            for _ in 0..len {
                add(parent, next, unit);
                parent = next;
                next += 1;
            }
        }
    }
}

#[test]
fn three_copy_junction_counts_aligned_hubs_only_with_the_right_couplings() {
    // The junction entry of the inverse is its principal cofactor / determinant.
    let transfer = |arms: [(usize, i128); 3]| {
        let n = 13 + arms.iter().map(|&(c, _)| c).sum::<usize>();
        let mut a = vec![vec![0; n]; n];
        junction_edges(arms, 1, |i, j, w| {
            a[i][j] = w;
            a[j][i] = w;
        });
        let denominator = characteristic(&a);
        a.swap_remove(0);
        for row in &mut a {
            row.swap_remove(0);
        }
        (characteristic(&a), denominator)
    };

    for (k, cuts) in [[4, 4, 6], [4, 5, 6], [5, 5, 6], [5; 3]]
        .into_iter()
        .enumerate()
    {
        let (mut p, mut q) = transfer(cuts.map(|c| (c, 2)));
        // Both traces vanish. Read the second moment from the two monic laws.
        let moment = p[p.len() - 3] - q[q.len() - 3];
        // Common factors at 2 count independent modes invisible to the junction.
        for _ in 1..k {
            let (a, b) = (divide(&p, 2), divide(&q, 2));
            assert_eq!((a.1, b.1), (0, 0));
            (p, q) = (a.0, b.0);
        }
        let q0 = divide(&q, 2).1;
        assert_ne!(q0, 0);
        let (slope, value) = divide(&p, 2);
        if k == 0 {
            assert_ne!(value, 0);
        } else {
            assert_eq!(value, 0);
            assert_eq!(k as i128 * moment * divide(&slope, 2).1, -10 * q0);
        }
    }

    // A collective pole at 2 with no rank-nine hub: 6 + 6 − 10 = 2.
    let (p, q) = transfer([(2, 1), (2, 1), (14, 1)]);
    assert_ne!(divide(&p, 2).1, 0);
    assert_eq!(divide(&q, 2).1, 0);

    let (a, b) = transfer([(5, 3), (5, 4), (4, 5)]);
    let (c, d) = transfer([(4, 3), (4, 4), (5, 5)]);
    assert_eq!(mul(&a, &d), mul(&b, &c));
    assert_eq!(divide(&b, 2).1, 0);
    assert_ne!(divide(&d, 2).1, 0);
}

#[test]
fn three_copy_junction_separates_bright_and_dark_modes() {
    // Apply the native adjacency on the three complete copies; no arm elimination.
    let mode = |c: usize, w: f64, gains: [f64; 3]| {
        let size = c + 4;
        let mut edges = Vec::with_capacity(3 * size);
        let mut x = vec![0.0; 1 + 3 * size];
        junction_edges([(c, w); 3], 1.0, |a, b, weight| edges.push((a, b, weight)));
        for (k, gain) in gains.into_iter().enumerate() {
            let hub = 1 + k * size;
            x[hub..hub + size].fill(gain);
        }
        let mut y = x.clone();
        for _ in 0..3000 {
            // Shift by I to distinguish the positive and negative bipartite partners.
            y.copy_from_slice(&x);
            for &(a, b, weight) in &edges {
                y[a] += weight * x[b];
                y[b] += weight * x[a];
            }
            let scale = y.iter().map(|v| v.abs()).fold(0.0, f64::max);
            if y.iter().zip(&x).all(|(a, b)| (a - scale * b).abs() < 2e-13) {
                return (scale - 1.0, [x[0], x[1], x[1 + size], x[1 + 2 * size]]);
            }
            for (a, b) in x.iter_mut().zip(&y) {
                *a = b / scale;
            }
        }
        panic!("junction mode did not converge: c={c}, w={w}");
    };
    let bright = [1.0; 3];
    let critical = (1.0_f64 / 45.0).sqrt();
    for c in [4, 5, 6] {
        let (old, disconnected) = mode(c, 0.0, bright);
        assert_eq!(disconnected[0], 0.0);
        for (i, w) in [0.5 * critical, critical, 2.0 * critical]
            .into_iter()
            .enumerate()
        {
            let (mu, [junction, a, b, d]) = mode(c, w, bright);
            assert!(junction > 0.0 && (a - b).abs() + (b - d).abs() < 1e-12);
            assert!(mu > old);
            match (c, i) {
                (4, 0) => assert!(mu < 2.0),
                (4, 1) => assert!((mu - 2.0).abs() < 1e-12),
                _ => assert!(mu > 2.0),
            }
            for gains in [[1.0, -1.0, 0.0], [1.0, 0.0, -1.0]] {
                let (dark, [junction, a, b, d]) = mode(c, w, gains);
                assert!((dark - old).abs() < 1e-12 && junction.abs() < 1e-12);
                assert!(a - b > 0.5 && (a + b + d).abs() < 1e-12);
            }
        }
        match c {
            4 => assert!(old < 2.0),
            5 => assert!((old - 2.0).abs() < 1e-12),
            _ => assert!(old > 2.0),
        }
    }
    // With w=1 compare finite native reads against the infinite-ray pole equation.
    let mut previous = 0.0;
    for c in [6, 12, 24] {
        let (mu, _) = mode(c, 1.0, bright);
        assert!(mu > previous);
        previous = mu;
    }
    let mu = previous;
    let tail = 2.0 / (mu + (mu * mu - 4.0).sqrt());
    let b = mu - mu.recip() - mu / (mu * mu - 1.0) - tail;
    assert!((mu * b - 3.0).abs() < 1e-10);
}

#[test]
fn three_long_bridges_distinguish_cancellation_from_attenuation() {
    let t = morph::ring::Plastic::RHO.sqrt().recip();
    let r = t * t;
    let mu = t + t.recip();
    let norm = |[a, b]: [f64; 2]| (a * a - a * b + b * b).sqrt();
    // Solve backward from a zero receiver and unit last site, then pin the source to one.
    let incident = |len| {
        let (source, _) = (0..len).fold((0.0, 1.0), |(a, b), _| (b, mu * b - a));
        1.0 / source
    };
    // For input (1,0), the three receiver frames give (1,0), (0,1), (-1,-1).
    let read = |[a, b, c]: [f64; 3]| [a - c, b - c];
    let limit = read([1.0, r, r * r]).map(|x| (1.0 - r) * x);
    let [a, b] = limit;
    assert!((a + r * b - (1.0 - r) * (1.0 - r.powi(3))).abs() < 1e-14);
    assert!((b - r * (a - b)).abs() < 1e-14);
    for len in [1, 8, 32, 64] {
        let g = incident(len);
        assert!(g > 0.0);
        assert_eq!(read([g; 3]), [0.0; 2]);
        let raw = read([g, incident(len + 2), incident(len + 4)]);
        assert!(raw[0] > raw[1] && raw[1] > 0.0);
        let scale = t.powi(len - 1);
        let observed = raw.map(|x| x / scale);
        let remainder = read([0, 1, 2].map(|j| {
            let end = r.powi(len + 2 * j);
            (1.0 - r) * r.powi(j) * end / (1.0 - end)
        }));
        let error = [observed[0] - limit[0], observed[1] - limit[1]];
        assert!(norm([error[0] - remainder[0], error[1] - remainder[1]]) < 1e-13);
        assert!(norm(error) <= (1.0 - r.powi(3)) * r.powi(len) / (1.0 - r.powi(len)) + 1e-13);
        // Two readings, each uncertain by 0.01 in the packet norm.
        assert_eq!(norm(raw) > 0.02, len <= 8);
    }
}

#[test]
fn plastic_bridge_reads_the_first_arrival_and_signed_echoes() {
    let t = morph::ring::Plastic::RHO.sqrt().recip();
    for k in [0, 1, 9, 21] {
        let mut graph = Join::new(k);
        let length = k + 9; // From degree-three center 2 to its copy 10.
        for connected in [true, false] {
            if !connected {
                graph.neighbors[2].retain(|&j| j != 3);
                graph.neighbors[3].retain(|&j| j != 2);
            }
            let mut x = unit(graph.neighbors.len(), 10);
            let mut first_echo_block = 0.0;
            for step in 1..=5 * length + 2 {
                let active = graph.black[10] ^ (step % 2 == 1);
                let mut incident = 0;
                for (i, neighbors) in graph.neighbors.iter().enumerate() {
                    if graph.black[i] == active {
                        let next = neighbors.iter().map(|&j| x[j]).sum::<i128>() - x[i];
                        if i == 2 {
                            incident = next;
                        }
                        x[i] = if i == 2 || i == 10 { 0 } else { next };
                    }
                }
                let expected = if connected && step >= length {
                    let phase = (step - length) % (2 * length);
                    i128::from(phase == 0) - i128::from(phase == 2)
                } else {
                    0
                };
                assert_eq!(
                    incident, expected,
                    "k={k}, connected={connected}, step={step}"
                );
                if step < 3 * length {
                    first_echo_block += incident as f64 * t.powi(step as i32);
                }
            }
            let discounted = first_echo_block / (1.0 - t.powi(2 * length as i32));
            let gain = if connected {
                (1.0 - t * t) * t.powi(length as i32 - 1) / (1.0 - t.powi(2 * length as i32))
            } else {
                0.0
            };
            assert!((discounted - t * gain).abs() < 1e-14);
        }
    }
}

fn unit(n: usize, i: usize) -> Poly {
    (0..n).map(|j| i128::from(j == i)).collect()
}
fn minus(a: &mut [i128], b: &[i128]) {
    for (x, y) in a.iter_mut().zip(b) {
        *x -= y;
    }
}
fn monic_divides(p: &[i128], q: &[i128]) -> bool {
    let mut r = p.to_vec();
    for end in (q.len() - 1..r.len()).rev() {
        let c = r[end];
        for (j, b) in q.iter().rev().enumerate() {
            r[end - j] -= c * b;
        }
    }
    r.iter().all(|&c| c == 0)
}

#[test]
fn joined_path_spectrum_and_swap_restrictions() {
    for k in 0..=9 {
        let tree = Join::new(k);
        let n = 16 + k;
        let mut numerator = vec![0; k + 11];
        numerator.extend(mul(&FORWARD, &FORWARD));
        minus(&mut numerator, &mul(&DUAL, &DUAL));
        let (law, rem) = divide(&numerator, 1);
        assert_eq!(rem, 0);
        // Transposed operator: characteristic polynomials are unchanged. Check
        // S C = C S for odd paths, S C = C^{-1} S for even ones on each column.
        let cols: Vec<_> = (0..n)
            .map(|i| {
                let mut v = unit(n, i);
                tree.tick(&mut v, false);
                let mut w = unit(n, tree.swap(i));
                tree.tick(&mut w, k % 2 == 0);
                for j in 0..n {
                    assert_eq!(v[j], w[tree.swap(j)]);
                }
                v
            })
            .collect();
        assert_eq!(characteristic(&cols), law);
        assert_eq!(law.iter().sum::<i128>(), k as i128 - 3);
        if k % 2 == 0 {
            let rungs: Vec<_> = (3..=n)
                .filter(|&r| monic_divides(&law, &coxeter(r)))
                .collect();
            assert_eq!(rungs, if k == 8 { vec![4] } else { vec![] });
            continue;
        }
        let h = k / 2;
        for sign in [-1, 1] {
            let reps: Vec<_> = (0..n)
                .filter(|&i| i < tree.swap(i) || (i == tree.swap(i) && sign == 1))
                .collect();
            let restricted: Vec<Poly> = reps
                .iter()
                .map(|&i| {
                    let mut v = unit(n, i);
                    if i != tree.swap(i) {
                        v[tree.swap(i)] = sign;
                    }
                    tree.tick(&mut v, false);
                    for j in 0..n {
                        assert_eq!(v[tree.swap(j)], sign * v[j]);
                    }
                    reps.iter().map(|&j| v[j]).collect()
                })
                .collect();
            let expected = if sign < 0 {
                coxeter(8 + h)
            } else {
                let mut p = vec![0; 6 + h];
                p.extend(FORWARD);
                minus(&mut p, &DUAL);
                p
            };
            assert_eq!(characteristic(&restricted), expected);
        }
    }
}

fn two_eights_and_a_plane() -> Vec<Poly> {
    let g = cartan(8);
    let mut metric = vec![vec![0; 18]; 18];
    for i in 0..16 {
        metric[i][(i / 8) * 8..(i / 8 + 1) * 8].copy_from_slice(&g[i % 8]);
    }
    metric[16][17] = -1;
    metric[17][16] = -1;
    metric
}

#[test]
fn lattice_ladder_distinguishes_high_rungs_from_unimodular_extensions() {
    let phi30 = coxeter(8);
    for n in [8, 16, 24, 38, 68] {
        assert_eq!(monic_divides(&coxeter(n), &phi30), (n - 8) % 30 == 0);
    }
    for (n, determinant) in [(16, -7), (24, -15)] {
        assert_eq!(det(cartan(n)), determinant);
    }

    let mut metric = two_eights_and_a_plane();
    assert!((0..18).all(|i| metric[i][i] % 2 == 0));
    assert_eq!(det(metric.clone()), -1);
    // In D16 replace e₀−e₁ with s=(1/2,…,1/2). The coefficient of
    // e₀−e₁ in 2s is one, so this is a basis of D16 + Zs.
    // Double all coordinates to compute its Gram block integrally.
    let mut basis = [[0_i128; 16]; 16];
    basis[0] = [1; 16];
    for (i, v) in basis.iter_mut().enumerate().take(15).skip(1) {
        v[i] = 2;
        v[i + 1] = -2;
    }
    basis[15][14..].fill(2);
    for (i, a) in basis.iter().enumerate() {
        for (j, b) in basis.iter().enumerate() {
            let product = dot(a, b);
            assert_eq!(product % 4, 0);
            metric[i][j] = product / 4;
        }
    }
    assert!((0..18).all(|i| metric[i][i] % 2 == 0));
    assert_eq!(det(metric), -1);
}

#[test]
fn joined_vinberg_walls_span_the_rank_eighteen_lattice() {
    let g = cartan(8);
    let metric = two_eights_and_a_plane();
    // Sylvester on each E8; the remaining null pair has one square of each sign.
    for end in 1..=8 {
        let minor: Vec<_> = g[..end].iter().map(|row| row[..end].to_vec()).collect();
        assert!(det(minor) > 0);
    }
    let mut roots: Vec<_> = (0..16).map(|i| unit(18, i)).collect();
    let affine = |base: usize| {
        let mut r = unit(18, 16);
        for i in 0..8 {
            r[base + i] = -NULL_ROOT[if i == 7 { 9 } else { i }];
        }
        r
    };
    let mut center = unit(18, 17);
    center[16] = -1;
    roots.extend([affine(0), center, affine(8)]);
    assert_eq!(det(roots[..18].to_vec()).abs(), 1);
    let tree = Join::new(3);
    let gram: Vec<Poly> = roots
        .iter()
        .map(|v| {
            let gv = apply(&metric, v);
            roots.iter().map(|r| dot(&gv, r)).collect()
        })
        .collect();
    assert_eq!(det(metric), -1);
    for (i, row) in gram.iter().enumerate() {
        for (j, &a) in row.iter().enumerate() {
            assert_eq!(
                a,
                if i == j {
                    2
                } else {
                    -i128::from(tree.neighbors[i].contains(&j))
                }
            );
        }
    }
    assert_eq!(det(gram), 0);
    let mut num = vec![0; 14];
    num.extend(mul(&FORWARD, &FORWARD));
    minus(&mut num, &mul(&DUAL, &DUAL));
    let (walls, r) = divide(&num, 1);
    assert_eq!(r, 0);
    let (lattice, r) = divide(&walls, 1);
    assert_eq!(r, 0);
    let salem = [1, 0, -1, -1, -1, 0, 1];
    let mut factors = salem.to_vec();
    for phi in [
        &[-1, 1][..],
        &[1, 1],
        &[1, 1, 1],
        &[1, 1, 1, 1, 1],
        &[1, 0, 0, 0, 1],
    ] {
        factors = mul(&factors, phi);
    }
    assert_eq!(factors, lattice);
    let scaled = |a: i128, b: i128| {
        salem
            .iter()
            .enumerate()
            .map(|(i, c)| c * a.pow(i as u32) * b.pow((6 - i) as u32))
            .sum::<i128>()
    };
    assert!(scaled(1401268, 1000000) < 0 && scaled(1401269, 1000000) > 0);
}

#[test]
fn joined_port_transfer_for_sixty_ticks() {
    let gram = cartan(8);
    for k in 0..=60 {
        let tree = Join::new(k);
        let mut v = unit(16 + k, 8);
        let mut even = v.clone();
        even[0] = 1;
        let mut odd = v.clone();
        odd[0] = -1;
        let mut series = [0; 60];
        for value in &mut series {
            tree.tick(&mut v, false);
            let left = tree.left(&v);
            // Orthogonal projection: reproduce all eight wall pairings independently.
            let dual = apply(&gram, &left);
            for i in 0..8 {
                assert_eq!(
                    dual[i],
                    2 * v[i] - tree.neighbors[i].iter().map(|&j| v[j]).sum::<i128>()
                );
            }
            let square = dot(&left, &dual);
            assert_eq!(square % 2, 0);
            *value = square / 2;
            if k % 2 == 1 {
                tree.tick(&mut even, false);
                tree.tick(&mut odd, false);
                let (a, b) = (tree.left(&even), tree.left(&odd));
                for i in 0..8 {
                    assert_eq!(a[i] + b[i], 2 * left[i]);
                }
            }
        }
        assert_eq!(series.iter().position(|&v| v != 0), Some(k.div_ceil(2) + 2));
        if k == 3 {
            assert_eq!(
                [series[9], series[29], series[59]],
                [6, 4961168, 3067793636864027]
            );
        }
        println!("middle {k}, laps 1..60: {series:?}");
    }
}

#[test]
fn two_rail_fraction_matches_the_clamped_boundary_solve() {
    // Clear the denominator of μ on the full interior graph, keeping both rails.
    let matrix = |sections: usize, twice_mu, rung| {
        (0..2 * sections)
            .map(|i| {
                (0..2 * sections)
                    .map(|j| match (i == j, i.abs_diff(j), i / 2 == j / 2) {
                        (true, _, _) => twice_mu,
                        (false, 2, _) => -2,
                        (false, _, true) => -2 * rung,
                        _ => 0,
                    })
                    .collect::<Poly>()
            })
            .collect::<Vec<_>>()
    };
    for sections in 1..=4 {
        for rung in [0, 1] {
            let a = matrix(sections, 5, rung);
            let denominator = det(a.clone());
            assert_ne!(denominator, 0);
            let continuant = |twice_offset| {
                (0..sections)
                    .fold((0, 1), |(prev, next), _| {
                        (next, twice_offset * next - 4 * prev)
                    })
                    .1
            };
            let plus = continuant(5 - 2 * rung);
            let minus = continuant(5 + 2 * rung);
            for [b0, b1] in [[1, 1], [1, -1], [1, 0]] {
                for (rail, sign) in [1, -1].into_iter().enumerate() {
                    // Only the farthest interior section sees the driven endpoint.
                    let mut numerator = a.clone();
                    for (i, row) in numerator.iter_mut().enumerate() {
                        row[rail] = if i == a.len() - 2 {
                            2 * b0
                        } else if i == a.len() - 1 {
                            2 * b1
                        } else {
                            0
                        };
                    }
                    let modal = (b0 + b1) * minus + sign * (b0 - b1) * plus;
                    assert_eq!(
                        2 * plus * minus * det(numerator),
                        denominator * (1 << sections) * modal,
                    );
                }
            }
        }
    }

    // μ=2 and L=3: a nonzero sum mode with both ends held at zero.
    let pole = matrix(2, 4, 1);
    assert_eq!(apply(&pole, &[1, 1, 1, 1]), [0; 4]);
    assert_ne!(det(matrix(2, 4, 0)), 0);
}
