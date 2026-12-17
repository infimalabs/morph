use super::{Point, VOLUME, closest_pair, cover, frame, inner, sinc2, unzoomed, waves};
use crate::experimental::polynomial::multiplication_matrix;
use crate::{determinant_in_place, experimental::concentric::cover_concentric, polynomial};
use std::vec::Vec;

fn norm(law: &[i128; 5], multiplier: &[i128; 4]) -> i128 {
    let mut matrix = multiplication_matrix(law, multiplier).unwrap();
    determinant_in_place(&mut matrix).unwrap()
}

#[test]
fn reciprocal_quartic_bases_carry_the_same_integer_norm() {
    let t = [-1, -1, 0, 0, 1];
    let u = [-1, 0, 0, 1, 1];
    assert_eq!(polynomial::reciprocal(&t).unwrap(), u);
    let basis = |law: &[i128]| -> [[i128; 4]; 4] {
        let inverse = polynomial::inverse_mod(&[0, 1], law).unwrap().unwrap();
        assert_eq!(inverse.scale, 1);
        let mut power = std::vec![1];
        core::array::from_fn(|_| {
            let mut row = [0; 4];
            row[..power.len()].copy_from_slice(&power);
            let next = polynomial::product(&power, &inverse.numerator).unwrap();
            power = polynomial::div_rem(&next, law).unwrap().1;
            row
        })
    };
    let (a, b) = (basis(&t), basis(&u));
    let change = |row: [i128; 4], m: [[i128; 4]; 4]| -> [i128; 4] {
        core::array::from_fn(|j| (0..4).map(|i| row[i] * m[i][j]).sum())
    };
    for (i, row) in a.into_iter().enumerate() {
        assert_eq!(change(row, b), core::array::from_fn(|j| i128::from(i == j)));
    }
    for (law, derivative) in [(t, [-1, 0, 0, 4]), (u, [0, 0, 3, 4])] {
        assert_eq!(norm(&law, &derivative), -283);
    }
    let address = [3, -2, 5, 1];
    assert_eq!(norm(&u, &address), norm(&t, &change(address, a)));
}

#[test]
fn reciprocal_quartic_ball_gap_and_sheet() {
    const N: u32 = 4096;
    let f = frame::<3>();
    let dots = cover::<3>(N).unwrap();
    // Undo the common zoom on one nonzero site to express the dual wave
    // in the same physical unit-ball coordinates as both dot sets.
    let first = dots[1];
    let [_, x, y, z] = unzoomed::<3>(&f, first.coefficients);
    let zoom = (inner([x, y, z], [x, y, z]) / inner(first.place, first.place)).sqrt();
    let spacing = (VOLUME[2] / f64::from(N)).cbrt();
    let raw_cutoff = 1.25 * f.det.cbrt() / (zoom * spacing);
    let (_, c) = waves::<3>(1., raw_cutoff)
        .into_iter()
        .max_by(|a, b| sinc2(a.1[0]).total_cmp(&sinc2(b.1[0])))
        .unwrap();
    let wave = [c[1], c[2], c[3]].map(|v| v * zoom);
    let read = |mut places: Vec<Point>| {
        let strength = |p: &[Point]| {
            let (mut re, mut im) = (0., 0.);
            for &pt in p {
                let (s, c) = (core::f64::consts::TAU * inner(wave, pt)).sin_cos();
                re += c;
                im += s;
            }
            (re * re + im * im) / (p.len() as f64).powi(2)
        };
        let measure = |p: &[Point]| [closest_pair(p) / spacing, strength(p)];
        let full = measure(&places);
        places.retain(|&pt| inner(pt, pt) <= (1. - 2. * spacing).powi(2));
        [full, measure(&places)]
    };
    let conjugates = read(dots.into_iter().map(|dot| dot.place).collect());
    let turns = read(
        (0..u64::from(N))
            .map(|i| cover_concentric::<3>(i, N.into()).unwrap())
            .collect(),
    );
    std::println!(
        "cycles/spacing {}, [gap, sheet] full and interior: embeddings {conjugates:?}, turns {turns:?}",
        inner(wave, wave).sqrt() * spacing
    );
    assert!((turns[0][1] - 0.000100).abs() < 0.0000005);
    assert!((turns[1][1] - 0.000041).abs() < 0.0000005);
    assert!((inner(wave, wave).sqrt() * spacing - 1.178).abs() < 0.0005);
    for (got, expected) in conjugates.into_iter().chain(turns).zip([
        [0.8213, 0.8817],
        [0.8213, 0.8816],
        [0.5202, 0.0001],
        [0.5202, 0.0000],
    ]) {
        for (value, rounded) in got.into_iter().zip(expected) {
            assert!((value - rounded).abs() < 0.00005, "{value} vs {rounded}");
        }
    }
}
