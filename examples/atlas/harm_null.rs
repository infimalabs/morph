use crate::ga::{Alg, add, times};
use morph::experimental::{cartan::determinant, reflections::word, star::Star};

pub(super) fn expanding_blade() -> String {
    // E10: the chain block A9 is positive (leading minors 2 through 10).
    // The negative full determinant gives precisely one negative direction.
    let star = Star::new(1, 2, 6).unwrap();
    let law = star.coxeter_law();
    assert_eq!(star.determinant(), -1);
    assert_eq!(law.iter().sum::<i64>(), -1);
    assert!(law.iter().rev().fold(0, |y, c| 2 * y + c) > 0);
    let basis: [[i64; 10]; 10] =
        std::array::from_fn(|i| std::array::from_fn(|j| i64::from(i == j)));
    let images = basis.map(|mut e| {
        word(&mut e, &[9, 8, 7, 6, 5, 4, 3, 2, 1, 0]).unwrap();
        e
    });
    let pair = |x: &[i64; 10], y: &[i64; 10]| {
        2 * x.iter().zip(y).map(|(a, b)| a * b).sum::<i64>()
            - (0..8)
                .map(|i| x[i] * y[i + 1] + x[i + 1] * y[i])
                .sum::<i64>()
            - x[2] * y[9]
            - x[9] * y[2]
    };
    // Signature (9,1) of the form the lap preserves: positive leading minors
    // through the chain, then a negative full determinant.
    let gram: Vec<Vec<i64>> = basis
        .iter()
        .map(|x| basis.iter().map(|y| pair(x, y)).collect())
        .collect();
    for k in 1..=10 {
        let block: Vec<Vec<i64>> = gram[..k].iter().map(|row| row[..k].to_vec()).collect();
        let expected = if k < 10 { k as i64 + 1 } else { -1 };
        assert_eq!(determinant(&block), Some(expected));
    }
    for i in 0..10 {
        for j in 0..=i {
            assert_eq!(pair(&images[i], &images[j]), pair(&basis[i], &basis[j]));
        }
    }

    // Three orthogonal real infinite-dihedral reflection pairs. In each (1,1)
    // plane the two unit normals are −e and (5e+3f)/4. Their product (up to
    // overall sign) is the rotor 5/4 − 3ef/4. All arithmetic here is dyadic.
    let g = Alg::new(&[1., -1., 1., -1., 1., -1.]);
    let mut lap = g.scalar(1.);
    let rays = [0, 2, 4].map(|i| {
        let (e, f) = (g.blade(1 << i), g.blade(2 << i));
        let normal = add(&times(&e, 1.25), &times(&f, 0.75));
        assert_eq!(g.dot(&normal, &normal), 1.);
        lap = g.gp(&g.gp(&normal, &e), &lap);
        add(&e, &f)
    });
    for ray in &rays {
        assert_eq!(g.sandwich(&lap, ray), times(ray, 4.));
        for other in &rays {
            assert_eq!(g.dot(ray, other), 0.);
        }
    }
    let blade = g.wedge_all(&rays);
    assert_eq!(blade[0b01_01_01], 1.); // independent, despite zero metric square
    assert_eq!(g.gp(&g.rev(&blade), &blade), g.scalar(0.));
    assert_eq!(g.sandwich(&lap, &blade), times(&blade, 64.));
    "E10 preserves its (9,1) form and its law changes sign between 1 and 2: exactly one expanding dimension. In (3,3) three independent rays each grow by 4; their nonzero trivector grows by 64 and still has square zero".into()
}
