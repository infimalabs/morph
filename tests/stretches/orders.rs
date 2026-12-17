use super::classes::four_classes;
use super::polynomial::{Poly, characteristic, irreducible, real_rooted};
use super::splits::quartic_law;

// Norm in Z[y]/h: determinant of multiplication in the power basis.
fn norm(h: &[i128], g: &[i128]) -> i128 {
    let mut row = g.to_vec();
    let mut matrix = Vec::new();
    for _ in 0..4 {
        matrix.push(row.clone());
        let lead = row[3];
        row.rotate_right(1);
        row[0] = 0;
        for (v, c) in row.iter_mut().zip(h) {
            *v -= lead * c;
        }
    }
    characteristic(&matrix)[0]
}

fn prime(n: i128) -> bool {
    n >= 2 && (2..=n.isqrt()).all(|p| n % p != 0)
}

fn divides_mod(g: &[i128], f: &[i128], p: i128) -> bool {
    let d = f.len() - 1;
    let mut a = g.to_vec();
    for i in (d..a.len()).rev() {
        let t = a[i].rem_euclid(p);
        for (j, c) in f.iter().enumerate() {
            a[i - d + j] -= t * c;
        }
    }
    a.iter().take(d).all(|v| v % p == 0)
}

// Every ideal class has an integral representative of norm <= 3 sqrt(D)/32
// in a totally real quartic. With squarefree D this power basis is maximal.
// A monic irreducible f dividing h mod p gives a prime ideal (p,f(theta));
// if it contains g(theta) with |N(g)|=p^deg(f), the two ideals are equal.
fn certify(h: &[i128], discriminant_primes: &[i128], generators: &[[i128; 4]]) {
    assert!(real_rooted(h) && irreducible(h));
    let disc = norm(h, &[h[1], 2 * h[2], 3 * h[3], 4]);
    assert_eq!(disc, discriminant_primes.iter().product());
    assert!(discriminant_primes.iter().copied().all(prime));
    assert!(discriminant_primes.windows(2).all(|w| w[0] < w[1]));
    let bound = (9 * disc).isqrt() / 32;
    let norms: Vec<_> = generators.iter().map(|g| norm(h, g).abs()).collect();
    for p in (2..=bound).filter(|&p| prime(p)) {
        let mut factors: Vec<Poly> = Vec::new();
        for degree in 1..=4 {
            let size = p.pow(degree as u32);
            if size > bound {
                break;
            }
            for mut code in 0..size {
                let mut f = vec![0; degree + 1];
                for v in &mut f[..degree] {
                    *v = code % p;
                    code /= p;
                }
                f[degree] = 1;
                if !divides_mod(h, &f, p) || factors.iter().any(|d| divides_mod(&f, d, p)) {
                    continue;
                }
                assert!(
                    generators
                        .iter()
                        .zip(&norms)
                        .any(|(g, &n)| n == size && divides_mod(g, &f, p)),
                    "missing prime ideal ({p},{f:?})"
                );
                factors.push(f);
            }
        }
    }
}

#[test]
fn the_ordinary_ideal_class_group_does_not_separate_class_paths() {
    let with = quartic_law(9, 17, 8);
    let without = quartic_law(18, 46, 17);
    assert!(
        four_classes(&with)
            .iter()
            .any(|c| c.is_path() && c.trees(&with).next().is_some())
    );
    assert!(four_classes(&without).is_empty());
    certify(
        &with,
        &[7537],
        &[[34, -12, 1, 0], [305, -142, 21, -1], [-267, 129, -20, 1]],
    );
    // Principal generators found with PARI bnfisprincipal. No prime labels,
    // class-group output, software or factorization from that search is trusted.
    certify(
        &without,
        &[881, 20533],
        &[
            [2, 0, 0, 0],
            [3, 0, 0, 0],
            [-81, 21, -1, 0],
            [-8589, 2698, -231, 6],
            [3186, -1080, 103, -3],
            [-87, 22, -1, 0],
            [80, -21, 1, 0],
            [1210, -394, 36, -1],
            [-86, 22, -1, 0],
            [-2463, 810, -73, 2],
            [79, -21, 1, 0],
            [1428, -457, 39, -1],
            [5462, -1732, 151, -4],
            [-9799, 3092, -267, 7],
            [1348, -436, 38, -1],
            [-740, 353, -51, 2],
            [-1347, 436, -38, 1],
            [1115, -374, 35, -1],
            [-83, 21, -1, 0],
            [-1563, 483, -40, 1],
            [-6, 1, 0, 0],
            [-723, 270, -30, 1],
            [5319, -1724, 151, -4],
            [-313, 83, -4, 0],
            [2776, -893, 77, -2],
            [-4251, 1338, -115, 3],
            [-1390, 439, -38, 1],
            [-705, 187, -9, 0],
            [-2318, 1163, -175, 7],
            [-12488, 3947, -342, 9],
            [-8095, 2617, -228, 6],
            [32086, -10131, 876, -23],
            [-1345, 436, -38, 1],
            [-3899, 1249, -111, 3],
            [88, -22, 1, 0],
            [-1126, 372, -35, 1],
            [-101, 23, -1, 0],
            [2689, -855, 75, -2],
            [-2775, 893, -77, 2],
            [-1349, 436, -38, 1],
            [78, -21, 1, 0],
            [-352, 89, -4, 0],
            [1035, -353, 34, -1],
            [74, -20, 1, 0],
            [9523, -3074, 267, -7],
            [1018, -270, 13, 0],
            [7026, -2215, 191, -5],
            [-173, 44, -2, 0],
            [-2504, 810, -73, 2],
            [8236, -2609, 227, -6],
            [-2861, 899, -77, 2],
            [855, -540, 94, -4],
            [-1124, 372, -35, 1],
            [-1298, 416, -37, 1],
            [-18, 1, 0, 0],
            [-7, 1, 0, 0],
            [-3546, 1160, -107, 3],
            [-2688, 855, -75, 2],
            [-1396, 439, -38, 1],
            [23497, -7433, 645, -17],
            [1311, -417, 37, -1],
            [-2336, 766, -71, 2],
            [-1380, 438, -38, 1],
            [6668, -2160, 189, -5],
            [82, -22, 1, 0],
            [4041, -1620, 197, -7],
            [161, -42, 2, 0],
            [-10558, 3427, -301, 8],
            [84, -21, 1, 0],
            [-233, 62, -3, 0],
            [-392, 104, -5, 0],
            [-802, 291, -31, 1],
        ],
    );
}
