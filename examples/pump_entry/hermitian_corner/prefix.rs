//! The closed walk read in order, each failing reading divided by its defect.
use super::{pairing, walk_rows, wilson_basis};
use morph::determinant_in_place;
use morph::experimental::integer_lift::{Saturated, saturate};

#[test]
fn three_shortest_probes_repair_each_failed_reading_by_its_defect() {
    let basis = wilson_basis();
    let gram = basis
        .each_ref()
        .map(|x| basis.each_ref().map(|y| pairing(x, y)));
    // Each reading as a functional in that basis, at tick r / 3.
    let reads = walk_rows().map(|row| basis.each_ref().map(|w| pairing(&row, w)));
    let Saturated {
        rows: kept,
        replaced: log,
    } = saturate(&reads).unwrap();
    assert_eq!(log, [(19, 3), (20, 3), (21, 7), (22, 3), (23, 21)]);
    assert_eq!(kept[..19], reads[..19]);

    let mut scratch = gram;
    let unit = determinant_in_place(&mut scratch).unwrap();
    scratch.copy_from_slice(&kept);
    assert_eq!(determinant_in_place(&mut scratch).unwrap().abs(), 1);
    // The probe reading functional f has squared length f G⁻¹ fᵀ, where G is
    // the Gram matrix: minus G bordered by f, over det G.
    let lengths = std::array::from_fn(|j| {
        let f = &kept[19 + j];
        let mut bordered = [[0; 25]; 25];
        for (i, row) in gram.iter().enumerate() {
            bordered[i][..24].copy_from_slice(row);
            bordered[i][24] = f[i];
        }
        bordered[24][..24].copy_from_slice(f);
        -determinant_in_place(&mut bordered).unwrap() / unit
    });
    assert_eq!(lengths, [4, 4, 10, 4, 8]);

    // By Cramer, reading i's coefficient on kept row j is the determinant with
    // row j replaced. Zero for j > i: every prefix spans its kept rows, so its
    // index is the product of the diagonal so far.
    let mut index = 1;
    let mut indices = [0; 24];
    for (i, row) in reads.iter().enumerate() {
        let mut coefficient = |j: usize| {
            scratch.copy_from_slice(&kept);
            scratch[j] = *row;
            determinant_in_place(&mut scratch).unwrap()
        };
        assert!((i + 1..24).all(|j| coefficient(j) == 0));
        index *= coefficient(i).abs();
        indices[i] = index;
    }
    assert_eq!(indices[18..], [1, 3, 9, 63, 189, 3969]);
    // The Smith factors of every original prefix give the same indices.
    for (n, &index) in indices.iter().enumerate() {
        let smith = morph::experimental::bridge::smith(24, &reads[..=n]).unwrap();
        assert_eq!(smith.image_index(), Some(index));
    }
}
