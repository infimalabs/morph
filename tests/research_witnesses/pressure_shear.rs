use std::f64::consts::{PI, TAU};

fn binomial(n: u32, k: u32) -> u128 {
    (1..=k).fold(1, |z, i| z * u128::from(n - i + 1) / u128::from(i))
}

#[test]
fn packet_recurrence_matches_the_exact_composition_law() {
    const MAX: u32 = 14;
    const WIDTH: usize = 6 * MAX as usize + 1;
    // All coefficients of row n share denominator 10^(2n).
    let mut rows = [[0u128; WIDTH]; MAX as usize + 1];
    rows[0][0] = 1;
    for n in 1..=MAX as usize {
        for i in 0..WIDTH {
            let p = rows[n - 1][i];
            if p != 0 {
                rows[n][i + 1] += 70 * p;
                rows[n][i + 3] += 30 * p;
            }
            if n < 2 {
                continue;
            }
            let p = rows[n - 2][i];
            if p != 0 {
                for k in 0..=4 {
                    rows[n][i + 4 + 2 * k as usize] +=
                        p * binomial(4, k) * 7u128.pow(4 - k) * 3u128.pow(k);
                }
            }
        }
    }
    for n in 0..=MAX {
        let mut oracle = [0u128; WIDTH];
        for j in 0..=n / 2 {
            let packets = n + 2 * j;
            let tilings = binomial(n - j, j);
            for k in 0..=packets {
                oracle[(packets + 2 * k) as usize] += tilings
                    * binomial(packets, k)
                    * 7u128.pow(packets - k)
                    * 3u128.pow(k)
                    * 10u128.pow(2 * n - packets);
            }
        }
        // Exact coefficient equality implies equality at every rational input.
        assert_eq!(rows[n as usize], oracle, "level {n}");
    }
    // Check evaluation at three inputs independently of coefficient generation.
    // Residues keep the homogeneous rational numerators bounded; equality above is exact.
    const PRIME: i128 = 1_000_000_007;
    for (p, q) in [(1i128, 1i128), (2, 5), (-3, 2)] {
        let mut q_power = [1; WIDTH];
        for i in 1..WIDTH {
            q_power[i] = q_power[i - 1] * q % PRIME;
        }
        let z_num = 7 * p * q * q + 3 * p.pow(3);
        let mut prev = 0;
        let mut next = 1;
        for (n, row) in rows.iter().enumerate() {
            let scaled = row[..=6 * n]
                .iter()
                .rev()
                .enumerate()
                .fold(0i128, |acc, (j, &a)| {
                    (acc * p + (a as i128 % PRIME) * q_power[j]).rem_euclid(PRIME)
                });
            assert_eq!(scaled, next, "{p}/{q} at level {n}");
            (prev, next) = (
                next,
                (10 * q.pow(3) * z_num * next + z_num.pow(4) * prev).rem_euclid(PRIME),
            );
        }
    }
}

type Point = (f64, f64);

fn mul((x, y): Point, (a, b): Point) -> Point {
    (x * a - y * b, x * b + y * a)
}

fn angle((x, y): Point) -> f64 {
    y.atan2(x)
}

fn log((x, y): Point) -> Point {
    (x.hypot(y).ln(), y.atan2(x))
}

fn observed_turn(a: Point, b: Point) -> f64 {
    angle(mul((a.0, -a.1), b))
}

fn gaps(u: f64, last_root: &mut Point) -> (Point, Point) {
    let z = (
        0.7 * u.cos() + 0.3 * (3.0 * u).cos(),
        0.7 * u.sin() + 0.3 * (3.0 * u).sin(),
    );
    let zz = mul(z, z);
    let d = (1.0 + 4.0 * zz.0, 4.0 * zz.1);
    let (sin, cos) = (angle(d) / 2.0).sin_cos();
    let len = d.0.hypot(d.1).sqrt();
    let mut root = (len * cos, len * sin);
    if root.0 * last_root.0 + root.1 * last_root.1 < 0.0 {
        root = (-root.0, -root.1);
    }
    *last_root = root;
    let plus = mul(z, ((1.0 + root.0) / 2.0, root.1 / 2.0));
    let minus = mul(z, ((1.0 - root.0) / 2.0, -root.1 / 2.0));
    assert!(plus.1 > 0.0 && minus.1 > 0.0);
    let p = log(plus);
    let q = log(minus);
    let delta = (p.0 - q.0, p.1 - q.1);
    (mul(zz, d), mul(delta, delta))
}

#[test]
fn squared_gaps_wind_in_both_coordinates_but_endpoints_alias() {
    let start = (1.0 / 6.0f64.sqrt()).acos();
    let stop = PI - start;
    let mut root = (0.0, 1.0);
    let a = gaps(start, &mut root);
    let b = gaps(stop, &mut root);
    assert!(observed_turn(a.0, b.0).abs() < 1e-12);
    assert!(observed_turn(a.1, b.1).abs() < 1e-12);
    for steps in [4, 8, 64, 256] {
        let mut root = (0.0, 1.0);
        let mut old = gaps(start, &mut root);
        let initial_root = root;
        let mut winding = (0.0, 0.0);
        for i in 1..=steps {
            let new = gaps(
                start + (stop - start) * f64::from(i) / f64::from(steps),
                &mut root,
            );
            winding.0 += observed_turn(old.0, new.0);
            winding.1 += observed_turn(old.1, new.1);
            old = new;
        }
        assert!((winding.0 - TAU).abs() < 1e-12, "{steps}: {winding:?}");
        assert!((winding.1 - TAU).abs() < 1e-12, "{steps}: {winding:?}");
        assert!((root.0 + initial_root.0).hypot(root.1 + initial_root.1) < 1e-12);
    }
}

#[test]
fn pressure_stress_remembers_where_the_stronger_eddy_was() {
    // Direct Cartesian derivative of log(hypot(x,y)), independent of complex phases.
    let kernel = |x: f64, y: f64| {
        let xxx_y = 24.0 * x * y * (y * y - x * x) / (x * x + y * y).powi(4);
        -(4.0 - 1.0) * xxx_y / TAU
    };
    for r in [0.01f64, 0.1] {
        let (sin, cos) = (PI / 8.0).sin_cos();
        let c = (r * cos, r * sin);
        let taps = [
            kernel(c.0, c.1),
            kernel(2.0 * c.0, 2.0 * c.1),
            kernel(c.0, -c.1),
            kernel(2.0 * c.0, -2.0 * c.1),
        ];
        let response =
            |amps: [f64; 4]| taps.iter().zip(amps).map(|(k, a)| k * a * a).sum::<f64>() * r.powi(4);
        assert!(response([1.0, 2.0, -1.0, -2.0]).abs() < 1e-12);
        assert!((response([2.0, 1.0, -1.0, -2.0]) - 405.0 / (16.0 * PI)).abs() < 1e-12);
    }
}

#[test]
fn rounded_moments_separate_touch_then_alias() {
    // M2 is exactly one in the fixture. In half-ulps above one, a rounded
    // center b conservatively encloses [2b-1,2b+1], with b in ulps.
    let centers = |n: i32| {
        [0, 1].map(|s| {
            let m3 = 1.0 + f64::from(6 * n - s) * 2f64.powi(-8 - 12 * n);
            (m3.to_bits() - 1f64.to_bits()) as i64
        })
    };
    let gap = |[a, b]: [i64; 2]| (2 * a - 1) - (2 * b + 1);
    assert_eq!(centers(3), [4608, 4352]);
    assert!(gap(centers(3)) > 0);
    assert_eq!(centers(4), [2, 1]);
    assert_eq!(gap(centers(4)), 0);
    assert_eq!(centers(5), [0, 0]);
    assert!(gap(centers(5)) < 0);
}
