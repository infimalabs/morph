pub(super) const PLASTIC: [i128; 3] = [-1, -1, 0];
pub(super) const LEHMER: [i128; 10] = [1, 1, 0, -1, -1, -1, -1, -1, 0, 1];

// Coefficients in the power basis modulo the monic polynomial. Multiplying
// by X shifts once and replaces X^D by -sum a_j X^j. Refuse integer overflow.
pub(super) fn step<const D: usize>(v: [i128; D], a: &[i128; D]) -> [i128; D] {
    std::array::from_fn(|j| {
        let shifted = if j == 0 { 0i128 } else { v[j - 1] };
        shifted
            .checked_sub(a[j].checked_mul(v[D - 1]).unwrap())
            .unwrap()
    })
}

#[cfg(feature = "experimental")]
// Apply signed scalar inputs in chronological order, starting from zero.
pub(super) fn drive<const D: usize>(
    word: impl IntoIterator<Item = i128>,
    parent: &[i128; D],
) -> [i128; D] {
    word.into_iter().fold([0; D], |state, input| {
        let mut next = step(state, parent);
        next[0] = next[0].checked_add(input).unwrap();
        next
    })
}

pub(super) fn back<const D: usize>(v: [i128; D], a: &[i128; D]) -> [i128; D] {
    let last = v[0].checked_mul(-a[0]).unwrap(); // a[0] = ±1
    std::array::from_fn(|j| {
        if j + 1 == D {
            last
        } else {
            v[j + 1]
                .checked_add(a[j + 1].checked_mul(last).unwrap())
                .unwrap()
        }
    })
}

fn seeds<const D: usize>(a: &[i128; D]) -> [i128; D] {
    let mut s = [0; D];
    s[0] = D as i128;
    for k in 1..D {
        s[k] = -(k as i128 * a[D - k] + (1..k).map(|j| a[D - j] * s[k - j]).sum::<i128>());
    }
    s
}

pub(super) fn census<const D: usize>(
    name: &str,
    a: &[i128; D],
    root: f64,
    residual: impl Fn(i32) -> f64,
) {
    const N: i32 = 128;
    // Check all basis vectors, not just a fixed point.
    for j in 0..D {
        let mut v = [0; D];
        v[j] = 1;
        let mut w = v;
        for _ in 0..N {
            w = step(w, a);
        }
        for _ in 0..N {
            w = back(w, a);
        }
        assert_eq!(w, v);
    }
    let mut v = [0i128; D];
    v[0] = 1;
    let s = seeds(a);
    println!("{name} root {root:.10}; {N} forward/back ticks restore all {D} integer basis states");
    println!(
        "  n   exact trace   trace-root^n   distance(root^n,Z)   nearest root^j to trace: j, distance"
    );
    for n in 0..=N {
        if n <= 10 || [16, 32, 64, N].contains(&n) {
            let t = v
                .iter()
                .zip(s)
                .try_fold(0i128, |sum, (x, y)| sum.checked_add(x.checked_mul(y)?))
                .unwrap();
            let err = residual(n);
            if n <= 32 {
                assert!((t as f64 - root.powi(n) - err).abs() < 1e-9);
            }
            let lower = ((t.max(1) as f64).ln() / root.ln()).floor() as i32;
            let distance = |j| {
                if j == n {
                    err.abs()
                } else {
                    (root.powi(j) - t as f64).abs()
                }
            };
            let j = if distance(lower) <= distance(lower + 1) {
                lower
            } else {
                lower + 1
            };
            println!(
                "  {n:3} {t:>17} {err:+13.6e} {:13.6e}   {j:3} {:.6e}",
                (err - err.round()).abs(),
                distance(j)
            );
        }
        if n != N {
            v = step(v, a);
        }
    }
    let mut last = [0; D];
    last[D - 1] = 1;
    let image = step(last, a);
    println!(
        "  last basis state maps to {image:?}, coordinate sum 1 -> {}",
        image.iter().sum::<i128>()
    );
}

#[test]
fn reciprocal_trace_echo() {
    // Vectors represent 1, α, α², α³ coordinates modulo the shared quartic.
    let quartic = [1, -1, -1, -1];
    let one = [1, 0, 0, 0];
    let alpha = step(one, &quartic);
    let mut z = back(one, &quartic);
    let mut inverse = alpha;
    assert_ne!(z, alpha);

    // τ at α^-1, 1, α, α², α³: t, 2, t, t+1, t+3.
    for expected in [
        [1, 2, 1, -1],
        [2, 0, 0, 0],
        [1, 2, 1, -1],
        [2, 2, 1, -1],
        [4, 2, 1, -1],
    ] {
        let u = std::array::from_fn(|i| z[i] + inverse[i]);
        assert_eq!(u, expected);
        let next = step(z, &quartic);
        inverse = back(inverse, &quartic);
        let v: [i128; 4] = std::array::from_fn(|i| next[i] + inverse[i]);
        // Two ordered reads recover the state: v − α⁻¹u = (α − α⁻¹)z.
        let back_u = back(u, &quartic);
        let back_z = back(z, &quartic);
        assert_eq!(v, std::array::from_fn(|i| back_u[i] + next[i] - back_z[i]));
        z = next;
    }
}

#[cfg(test)]
mod reciprocal_trace_noise {
    // Actual finite read, not the predicted separation formula.
    fn trace([x, y]: [f64; 2]) -> [f64; 2] {
        let d = x * x + y * y;
        [x + x / d, y - y / d]
    }

    fn gap(g: [f64; 2], z: f64) -> f64 {
        let [x, y] = trace(g.map(|a| a * z));
        let [u, v] = trace(g.map(|a| a / z));
        (x - u).hypot(y - v)
    }

    #[test]
    fn bounded_reads_touch_at_a_shared_observation() {
        let z = 2.0;
        let g = [2.0, 0.0];
        let distance = gap(g, z);
        assert_eq!(distance, 2.25);
        // A concrete read belongs to both closed noise disks at equality.
        let observation = 25.0 / 8.0;
        let epsilon = 9.0 / 8.0;
        for s in [z, 1.0 / z] {
            assert_eq!((trace(g.map(|a| a * s))[0] - observation).abs(), epsilon);
        }
        assert!(distance > 2.0 * 1.0); // smaller disks are disjoint
        assert!(distance < 2.0 * 1.25); // larger disks overlap
        // Unknown state instead: contaminate both reads independently.
        let u = trace([z, 0.0])[0] - epsilon;
        let v = trace([g[0] * z, 0.0])[0] + epsilon;
        let recovered = (v - u / g[0]) / (g[0] - 1.0 / g[0]);
        assert_eq!(
            recovered - z,
            epsilon * (1.0 + 1.0 / g[0]) / (g[0] - 1.0 / g[0])
        );
    }

    #[test]
    fn fixed_states_blind_strides_and_projective_poles() {
        for z in [-1.0, 1.0] {
            assert_eq!(gap([1.0, 1.0], z), 0.0);
        }
        for stride in [-1.0, 1.0] {
            assert_eq!(gap([stride, 0.0], 2.0), 0.0);
        }
        // [X:W] -> [gX:W] -> [X²+W²:XW]; do not use a finite error disk at infinity.
        for (x, w) in [(0, 1), (1, 0)] {
            for g in [-2, 1, 4] {
                let x = g * x;
                assert_ne!(x * x + w * w, 0);
                assert_eq!(x * w, 0);
            }
        }
    }

    #[test]
    fn shared_quartic_scale_separates_while_a_later_turn_can_tie() {
        let (scale, theta) = super::super::shared_quartic();
        let scale_gap = |k| gap([scale.powi(k), 0.0], 2.0);
        let turn_gap = |k: i32| {
            let (s, c) = (f64::from(k) * theta).sin_cos();
            gap([c, s], 2.0)
        };
        // Radius one; reset to the same two known candidates for each stride.
        assert_eq!((0..=2).find(|&k| scale_gap(k) > 2.0), Some(2));
        assert_eq!((0..=1).find(|&k| turn_gap(k) > 2.0), Some(1));
        let near_half = 51.0 * theta - 37.0 * std::f64::consts::PI;
        assert!((0.05..0.052).contains(&near_half));
        for (actual, reported) in [
            (scale_gap(1), 1.71209),
            (scale_gap(2), 3.94255),
            (turn_gap(1), 2.27623),
            (turn_gap(51), 0.15504),
        ] {
            assert!((actual - reported).abs() < 5e-6);
        }
    }
}
