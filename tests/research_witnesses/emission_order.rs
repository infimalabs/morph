//! Unnormalized Gaussian-integer amplitudes for the sequential carrier and its cuts.

const SITES: usize = 4;
const B: usize = 1;
const C: usize = 2;
const I_POWERS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
type Order = [usize; SITES];

fn orders() -> impl Iterator<Item = Order> {
    (0..SITES.pow(SITES as u32))
        .map(|value| std::array::from_fn(|i| value / SITES.pow(i as u32) % SITES))
        .filter(|order| order.iter().fold(0, |set, site| set | (1 << site)) == (1 << SITES) - 1)
}

fn index(word: &[usize], m: usize) -> usize {
    word.iter().fold(0, |key, digit| key * m + digit)
}

fn literal(m: usize, k: usize, order: Order) -> Vec<Option<usize>> {
    (0..m.pow(SITES as u32))
        .map(|mut key| {
            let mut word = [0; SITES];
            for site in order.into_iter().rev() {
                word[site] = key % m;
                key /= m;
            }
            (word.iter().sum::<usize>() % m == 0).then_some(k * word[B] * word[C] % m)
        })
        .collect()
}

// The first emission stores p. The second stores the pair sum, and only
// on a split cut stores the earlier phase endpoint modulo its character period.
fn emit(m: usize, k: usize, order: Order) -> Vec<Option<usize>> {
    let mut result = vec![None; m.pow(SITES as u32)];
    let period = (1..=m).find(|j| (k * j).is_multiple_of(m)).unwrap();
    let left = order.map(|site| site == B || site == C);
    for p in 0..m {
        for q in 0..m {
            let sum = (p + q) % m;
            let label = if left[0] { p } else { q } % period;
            for u in 0..m {
                let v = (2 * m - sum - u) % m;
                let product = match (left[0], left[1]) {
                    (true, true) => p * q,
                    (false, false) => u * v,
                    _ => label * if left[2] { u } else { v },
                };
                let output = &mut result[index(&[p, q, u, v], m)];
                assert_eq!(output.replace(k * product % m), None);
            }
        }
    }
    result
}

fn gram(coefficients: &[Option<usize>], m: usize, cut: usize) -> Vec<Vec<[i32; 2]>> {
    let stride = m.pow((SITES - cut) as u32);
    let rows = coefficients.chunks_exact(stride);
    rows.clone()
        .map(|a| {
            rows.clone()
                .map(|b| {
                    a.iter()
                        .zip(b)
                        .filter_map(|(p, q)| Some((p.as_ref()?, q.as_ref()?)))
                        .fold([0, 0], |[re, im], (p, q)| {
                            let [x, y] = I_POWERS[(p + m - q) % m * (4 / m)];
                            [re + x, im + y]
                        })
                })
                .collect()
        })
        .collect()
}

fn assert_spectrum(g: &[Vec<[i32; 2]>], rank: usize, weight: i32) {
    // A Hermitian Gram matrix with G² = weight·G has only 0 and weight
    // as eigenvalues; the trace independently fixes the multiplicity.
    assert_eq!(
        (0..g.len()).map(|i| g[i][i][0]).sum::<i32>(),
        rank as i32 * weight
    );
    for (i, row) in g.iter().enumerate() {
        for (j, &[x, y]) in row.iter().enumerate() {
            let squared = row.iter().zip(g).fold([0, 0], |[re, im], (&[a, b], r)| {
                let [c, d] = r[j];
                [re + a * c - b * d, im + a * d + b * c]
            });
            assert_eq!(squared, [weight * x, weight * y], "row {i}, column {j}");
        }
    }
}

#[test]
fn emission_order_matches_literal_amplitudes_and_cut_spectra() {
    // Expected rank at a mixed middle cut. At a grouped cut it is m.
    for (m, k, mixed_rank) in [
        (2, 0, 2),
        (2, 1, 4),
        (2, 2, 2),
        (4, 0, 4),
        (4, 1, 16),
        (4, 2, 8),
    ] {
        for order in orders() {
            let coefficients = literal(m, k, order);
            assert_eq!(emit(m, k, order), coefficients, "{m}, {k}, {order:?}");
            let split = order[..2].contains(&B) != order[..2].contains(&C);
            // Use the smaller side at singleton cuts, including cut three.
            let reversed = literal(m, k, [order[3], order[2], order[1], order[0]]);
            for single in [&coefficients, &reversed] {
                assert_spectrum(&gram(single, m, 1), m, (m * m) as i32);
            }
            let rank = if split { mixed_rank } else { m };
            assert_spectrum(&gram(&coefficients, m, 2), rank, (m.pow(3) / rank) as i32);
        }
    }
}

// Infer the nonzero eigenvalue from tr(G²)/tr(G), then verify flatness
// before interpreting the rank as a power of two worth of entropy.
fn entropy_bits(k: usize, order: Order, cut: usize) -> i32 {
    let g = gram(&literal(4, k, order), 4, cut);
    let trace: i32 = g.iter().enumerate().map(|(i, row)| row[i][0]).sum();
    let square_trace: i32 = g.iter().flatten().map(|[x, y]| x * x + y * y).sum();
    let weight = square_trace / trace;
    let rank = (trace / weight) as usize;
    assert_spectrum(&g, rank, weight);
    assert!(rank.is_power_of_two());
    rank.ilog2() as i32
}

// Only the six visible cuts enter. In half-bits, split the remaining
// singleton capacity between the ab,cd edges and the hub spokes.
fn forecasts(singletons: [i32; SITES], ac: i32, ad: i32) -> [i32; 2] {
    let s = singletons[0];
    assert_eq!(singletons, [s; SITES]);
    let v = 2 * s - ac;
    let w = 2 * s - ad;
    let remaining = 2 * s - v - w;
    assert!(v >= 0 && w >= 0 && remaining >= 0);
    let mut bounds = [0; 2];
    for spoke in 0..=remaining {
        let u = remaining - spoke;
        let links = [
            (0, 1, u),
            (2, 3, u),
            (0, 2, v),
            (1, 3, v),
            (0, 3, w),
            (1, 2, w),
        ];
        let cut = |side: &[usize]| {
            let direct: i32 = links
                .iter()
                .filter(|(i, j, _)| side.contains(i) != side.contains(j))
                .map(|&(_, _, capacity)| capacity)
                .sum();
            let cost = |hub| {
                direct + spoke * (0..SITES).filter(|i| side.contains(i) != hub).count() as i32
            };
            let half_bits = cost(false).min(cost(true));
            assert_eq!(half_bits % 2, 0);
            half_bits / 2
        };
        for (i, bits) in singletons.iter().enumerate() {
            assert_eq!(cut(&[i]), *bits);
        }
        assert_eq!([cut(&[0, 2]), cut(&[1, 3])], [ac; 2]);
        assert_eq!([cut(&[0, 3]), cut(&[1, 2])], [ad; 2]);
        let hidden = cut(&[0, 1]);
        assert_eq!(hidden, cut(&[2, 3]));
        if spoke == 0 {
            bounds[0] = hidden;
        }
        assert_eq!(hidden, bounds[0] + spoke);
        bounds[1] = hidden;
    }
    bounds
}

#[test]
fn withheld_cut_rejects_the_unsigned_fit_but_not_every_signed_fit() {
    for (k, interval, actual) in [(0, [4, 4], 2), (2, [3, 4], 3), (1, [2, 4], 4)] {
        let singletons = std::array::from_fn(|site| {
            let mut order = [0, 1, 2, 3];
            order.swap(0, site);
            entropy_bits(k, order, 1)
        });
        let ac = entropy_bits(k, [0, 2, 1, 3], 2);
        let ad = entropy_bits(k, [0, 3, 1, 2], 2);
        let [low, high] = forecasts(singletons, ac, ad);
        assert_eq!([low, high], interval);

        let ab = entropy_bits(k, [0, 1, 2, 3], 2);
        assert_eq!(ab, entropy_bits(k, [2, 3, 0, 1], 2));
        assert_eq!(ab, actual);
        assert_eq!((low..=high).contains(&ab), k != 0);
        assert_eq!(ab == low, k == 2); // No hidden vertex.
    }
}
