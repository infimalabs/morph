//! Shell quadrature of curved cuts with independently varied shapes.

const RHO: f64 = morph::ring::Plastic::RHO;
const EPSILON: f64 = 0.1;
const TOL: f64 = 1e-10;

#[derive(Clone, Copy)]
struct Shares {
    skin: f64,
    bulk: f64,
}

impl Shares {
    fn native() -> Self {
        let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
        Self {
            skin: phi.powi(-2),
            bulk: RHO.powi(-3),
        }
    }

    fn baseline(self, x: f64) -> f64 {
        self.skin + 4.0 * (self.bulk - self.skin) * (1.0 - x)
    }

    fn profile(self, x: f64, epsilon: f64) -> f64 {
        self.baseline(x) + epsilon * (1.0 - x) * (x - 0.6)
    }

    // Cumulative volume of each child relative to that child's own total.
    fn child_cdfs(self, parent_cdf: f64, epsilon: f64) -> [f64; 2] {
        let x = parent_cdf.cbrt();
        let left = parent_cdf
            * (self.skin + (self.bulk - self.skin) * (4.0 - 3.0 * x)
                - 0.6 * epsilon * (1.0 - x).powi(2));
        [left / self.bulk, (parent_cdf - left) / (1.0 - self.bulk)]
    }
}

// Integrate the resulting shell widths, without using the CDF update to read mass.
fn integrate<const N: usize>(widths: impl Fn(f64) -> [f64; N]) -> [f64; N] {
    const PANELS: u32 = 1024;
    let mut sums = [0.0; N];
    for i in 0..=PANELS {
        let r = f64::from(i) / f64::from(PANELS);
        let weight = if i == 0 || i == PANELS {
            1.0
        } else if i % 2 == 0 {
            2.0
        } else {
            4.0
        };
        for (sum, width) in sums.iter_mut().zip(widths(r)) {
            *sum += weight * 3.0 * r * r * width;
        }
    }
    sums.map(|sum| sum / (3.0 * f64::from(PANELS)))
}

fn edges(shares: Shares, r: f64, [root, left, right, inner]: [f64; 4]) -> [f64; 6] {
    let l = shares.profile(r, root);
    let [fl, fr] = shares.child_cdfs(r.powi(3), root);
    let ll = l * shares.profile(fl.cbrt(), left);
    let rl = l + (1.0 - l) * shares.profile(fr.cbrt(), right);
    let [fll, _] = shares.child_cdfs(fl, left);
    let lll = ll * shares.profile(fll.cbrt(), inner);
    [0.0, lll, ll, l, rl, 1.0]
}

fn widths(edges: [f64; 6]) -> [f64; 5] {
    core::array::from_fn(|i| edges[i + 1] - edges[i])
}

fn near(observed: f64, expected: f64) {
    assert!(
        (observed - expected).abs() < TOL,
        "{observed} vs {expected}"
    );
}

#[test]
fn curved_cut_disjoint_edits_keep_mixed_frontier_shares() {
    let shares = Shares::native();
    let edits = [
        [EPSILON, EPSILON, -EPSILON, 0.05],
        [EPSILON, -EPSILON, EPSILON, -0.05],
    ];
    let addresses = ["LLL", "LLR", "LR", "RL", "RR"];
    let target = |left: f64| {
        addresses.map(|word| {
            word.bytes()
                .map(|b| if b == b'L' { left } else { 1.0 - left })
                .product::<f64>()
        })
    };
    for edit in edits {
        let band_widths = |r| widths(edges(shares, r, edit));
        let skin = band_widths(1.0);
        let bulk = integrate(band_widths);
        for (observed, expected) in skin.into_iter().zip(target(shares.skin)) {
            near(observed, expected);
        }
        for (observed, expected) in bulk.into_iter().zip(target(shares.bulk)) {
            near(observed, expected);
        }
    }

    // Same root cut; the L and R subtree boundaries move in opposite directions.
    let [a, b] = edits.map(|edit| edges(shares, 0.25, edit));
    near(a[3], b[3]);
    assert!(a[2] < b[2] && a[4] > b[4]);
}

#[test]
fn curved_cut_single_constraint_controls_fail_the_other_measure() {
    let shares = Shares::native();
    let skin_only = |r| shares.baseline(r) + EPSILON * (1.0 - r);
    let bulk_only = |r| shares.baseline(r) + EPSILON * (r - 0.75);
    near(skin_only(1.0), shares.skin);
    near(bulk_only(1.0), shares.skin + EPSILON / 4.0);
    let [skin_only_bulk, bulk_only_bulk] = integrate(|r| [skin_only(r), bulk_only(r)]);
    near(skin_only_bulk, shares.bulk + EPSILON / 4.0);
    near(bulk_only_bulk, shares.bulk);
}

#[test]
fn curved_cut_stale_ancestor_preserves_skin_but_loses_bulk() {
    let shares = Shares::native();
    let left_left = |r: f64| {
        let left = shares.profile(r, EPSILON);
        [EPSILON, 0.0].map(|root| {
            let [cdf, _] = shares.child_cdfs(r.powi(3), root);
            left * shares.baseline(cdf.cbrt())
        })
    };
    for skin in left_left(1.0) {
        near(skin, shares.skin.powi(2));
    }
    let [current, stale] = integrate(left_left);
    near(current, shares.bulk.powi(2));
    assert!(current - stale > 1e-5, "stale bulk {stale} vs {current}");
}

#[test]
fn curved_cut_equal_moments_separate_at_half_radius() {
    let shares = Shares::native();
    let other = |x: f64| (1.0 - x) * (7.0 * x * x - 8.0 * x + 2.0) / 2.0;
    for e in [-EPSILON, EPSILON] {
        let first = |x| shares.profile(x, e);
        let second = |x| shares.baseline(x) + e * other(x);
        near(first(1.0), shares.skin);
        near(second(1.0), shares.skin);
        near(first(0.75) - shares.bulk, e * 3.0 / 80.0);
        near(first(0.6), shares.baseline(0.6));
        near(second(0.6) - first(0.6), -e * 7.0 / 125.0);
        let [b1, b2, m0, m1, m2, half] = integrate(|x| {
            [
                first(x),
                second(x),
                x * shares.baseline(x),
                x * first(x),
                x * second(x),
                (second(x / 2.0) - shares.baseline(x / 2.0)) / 8.0,
            ]
        });
        near(b1, shares.bulk);
        near(b2, shares.bulk);
        near(m1 - m0, e / 100.0);
        near(m2, m0);
        near(half, e / 256.0);
    }
}

#[test]
fn curved_cut_direct_and_inverse_bulk_odds_have_different_domains() {
    let skin = Shares::native().skin;
    for (p, m) in [
        (1.0, 1.465_571_231_876_768_f64),
        (2.0, 2.205_569_430_400_59),
    ] {
        near(m.powi(3) - p * m.powi(2), 1.0);
        let direct = Shares {
            skin,
            bulk: 1.0 / (1.0 + m),
        };
        let inverse = Shares {
            skin,
            bulk: 1.0 / (1.0 + 1.0 / m),
        };
        near(inverse.bulk, 1.0 - direct.bulk);
        for endpoint in [direct.baseline(0.0), direct.baseline(1.0)] {
            assert!(endpoint > EPSILON && endpoint < 1.0 - EPSILON);
        }
        assert_eq!(direct.baseline(0.0) > skin, p == 1.0);
        assert!(inverse.baseline(0.0) > 1.0);
    }
}

#[test]
fn curved_cut_address_error_from_skin_or_bulk() {
    // Independently route one draw from each possible source to every leaf.
    fn branch(depth: u32, u: f64, v: f64, a: f64, b: f64) -> [f64; 2] {
        if depth == 0 {
            return [a.min(b) / 2.0, (a * b).sqrt()];
        }
        let left = branch(depth - 1, u, v, a * u, b * v);
        let right = branch(depth - 1, u, v, a * (1.0 - u), b * (1.0 - v));
        [left[0] + right[0], left[1] + right[1]]
    }
    fn by_left_count(n: i32, u: f64, v: f64) -> f64 {
        let mut choose = 1.0;
        let mut error = 0.0;
        for k in 0..=n {
            let word = |p: f64| p.powi(k) * (1.0 - p).powi(n - k);
            error += choose * word(u).min(word(v)) / 2.0;
            choose *= f64::from(n - k) / f64::from(k + 1);
        }
        error
    }
    let Shares { skin: u, bulk: v } = Shares::native();
    let affinity = (u * v).sqrt() + ((1.0 - u) * (1.0 - v)).sqrt();
    for n in [0, 1, 4, 8, 12, 64, 256] {
        let h = affinity.powi(n);
        let e = by_left_count(n, u, v);
        assert!(e > 0.0 && e <= h / 2.0 + TOL);
        assert!(e + TOL >= (1.0 - (1.0 - h * h).sqrt()) / 2.0);
        near(by_left_count(n, v, u), e);
        near(by_left_count(n, u, u), 0.5);
        if n <= 12 {
            let direct = branch(n as u32, u, v, 1.0, 1.0);
            near(direct[0], e);
            near(direct[1], h);
        }
    }
    for (n, expected) in [
        (8, 0.44394205244),
        (64, 0.34772915064),
        (256, 0.21614189323),
    ] {
        near(by_left_count(n, u, v), expected);
    }
}
