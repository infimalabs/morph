//! Successive heights of the cell spanned by T^n e₂, T^n e₃, T^n e₁.
use morph::experimental::joining::short_next;
use morph::ring::Plastic;

fn dot(a: [i64; 3], b: [i64; 3]) -> i64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

fn cross([a, b, c]: [i64; 3], [d, e, f]: [i64; 3]) -> [i64; 3] {
    [b * f - c * e, c * d - a * f, a * e - b * d]
}

/// The primes of odd exponent in a positive integer: its square class.
fn square_class(mut n: i64) -> Vec<i64> {
    let mut odd = Vec::new();
    let mut p = 2;
    while p * p <= n {
        let mut parity = false;
        while n % p == 0 {
            n /= p;
            parity = !parity;
        }
        if parity {
            odd.push(p);
        }
        p += 1;
    }
    if n > 1 {
        odd.push(n);
    }
    odd
}

/// Rank over F₂ of square classes, eliminating on the largest prime.
fn rank(classes: impl IntoIterator<Item = Vec<i64>>) -> u32 {
    let mut basis: Vec<Vec<i64>> = Vec::new();
    for mut class in classes {
        while let Some(&top) = class.last() {
            let Some(pivot) = basis.iter().find(|b| b.last() == Some(&top)) else {
                basis.push(class);
                break;
            };
            class = class
                .iter()
                .filter(|p| !pivot.contains(p))
                .chain(pivot.iter().filter(|p| !class.contains(p)))
                .copied()
                .collect();
            class.sort_unstable();
        }
    }
    basis.len() as u32
}

/// (A, B) at each tick: the squared edge and the squared normal of its
/// first face. The third edge keeps the volume at one.
fn readings(ticks: usize) -> Vec<(i64, i64)> {
    let mut flag = [[0, 1, 0], [0, 0, 1], [1, 0, 0]];
    let mut normal = cross(flag[0], flag[1]);
    (0..ticks)
        .map(|_| {
            let [x, y, z] = flag;
            assert_eq!(dot(cross(x, y), z), 1);
            // Lagrange: the face Gram determinant is the squared normal,
            // and the normal advances by the dual step T^-T.
            assert_eq!(cross(x, y), normal);
            let a = dot(x, x);
            let b = dot(normal, normal);
            // The nearly parallel edges give large products before cancellation.
            let gram = i128::from(a) * i128::from(dot(y, y)) - i128::from(dot(x, y)).pow(2);
            assert_eq!(gram, i128::from(b));
            let [p, q, r] = normal;
            normal = [q - p, r, p];
            flag = flag.map(|v| short_next(v).unwrap());
            (a, b)
        })
        .collect()
}

#[test]
fn the_edge_grows_twice_as_fast_as_the_face_normal() {
    let rho = Plastic::RHO;
    let (mut low, mut high) = (f64::MAX, 0_f64);
    for (n, (a, b)) in readings(61).into_iter().enumerate() {
        let (a, b) = (
            a as f64 / rho.powi(2 * n as i32),
            b as f64 / rho.powi(n as i32),
        );
        if n >= 20 {
            // A/ρ^2n settles; B/ρ^n keeps swinging inside a fixed band.
            assert!((a - 0.563).abs() < 1e-3, "{n}: {a}");
            (low, high) = (low.min(b), high.max(b));
        }
    }
    assert!(
        0.6 < low && low < 0.7 && 1.6 < high && high < 1.8,
        "{low} {high}"
    );
}

#[test]
fn the_height_field_follows_the_square_classes_of_both_gram_readings() {
    let readings = readings(14);
    let classes = |&(a, b): &(i64, i64)| [square_class(a), square_class(b)];
    let degree: Vec<u32> = readings.iter().map(|r| 1 << rank(classes(r))).collect();
    assert_eq!(readings[2], (2, 3));
    assert_eq!(readings[5], (9, 5));
    assert_eq!(readings[13], (29 * 29, 25));
    assert_eq!(degree, [1, 2, 4, 4, 4, 2, 2, 2, 4, 4, 4, 4, 2, 1]);
    // Every height seen so far: the accumulated field keeps doubling.
    assert_eq!(rank(readings.iter().flat_map(classes)), 10);
}
