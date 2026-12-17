//! A stationary rank is not a certificate of integer closure.
use super::smith;
use crate::experimental::integer_lift::{IntegerImage, LiftError};
use core::array::from_fn;

mod ends;
mod glue;
mod stride;

// A lift through the transpose gives coefficients on the recorded rows.
// Check the decoder in the original coordinates, not just its Smith class.
fn contains<const N: usize, const D: usize>(rows: &[[i128; D]; N]) -> impl Fn([i128; D]) -> bool {
    let transpose: [[i128; N]; D] = from_fn(|j| from_fn(|i| rows[i][j]));
    let image = IntegerImage::new(transpose).unwrap();
    move |target| match image.lift(target) {
        Ok(coefficients) => {
            let recovered = from_fn(|j| (0..N).map(|i| coefficients[i] * rows[i][j]).sum::<i128>());
            assert_eq!(target, recovered);
            true
        }
        Err(LiftError::NotInImage) => false,
        Err(LiftError::Overflow) => panic!("membership undecided"),
    }
}

#[test]
fn three_snapshots_determine_the_state_but_six_buy_an_integer_decoder() {
    // Companion for X^6 − X − 1: each row advances by one place,
    // and its last entry contributes to positions zero and one.
    let mut bank = [[1, 0, 0, 0, 0, 0], [1, 0, 0, 2, 0, 0]];
    let mut rows = [[0i128; 6]; 14];
    for pair in rows.chunks_exact_mut(2) {
        pair.copy_from_slice(&bank);
        for row in &mut bank {
            row.rotate_right(1);
            row[1] += row[0];
        }
    }
    for (h, index) in (1..=7).zip([2, 4, 8, 4, 2, 1, 1]) {
        let form = smith(6, &rows[..2 * h]).unwrap();
        assert_eq!(form.rank(), (2 * h).min(6));
        assert_eq!(form.image_index(), Some(index));
    }
    let before = contains(rows.first_chunk::<10>().unwrap());
    let complete = contains(rows.first_chunk::<12>().unwrap());
    for j in 0..6 {
        let unit = from_fn(|i| i128::from(i == j));
        assert_eq!(before(unit), j != 5);
        assert!(complete(unit));
    }
    assert!(rows[12..].iter().copied().all(complete));
}

#[test]
fn no_field_sees_the_gain_and_a_skipped_tick_hides_it() {
    let bank = [[1i128, 2], [1, 10]];
    let step = |[a, b]: [i128; 2]| [a, -b];
    let [a, b] = bank;
    let [c, d] = bank.map(step);
    let [e, f] = [c, d].map(step);
    let first_two = [a, b, c, d];
    // Only characteristic two divides either nonunit factor.
    assert_eq!(smith(2, &bank).unwrap().factors(), [1, 8]);
    assert_eq!(smith(2, &first_two).unwrap().factors(), [1, 4]);
    let closed = contains(&first_two);
    assert!([e, f].into_iter().all(&closed));
    assert!(closed([0, 4]));
    assert!(!closed([0, 2]));
    assert!(!closed([0, 1]));

    // Ignore tick one. Every other tick would remain in this lattice,
    // but switching back to single steps immediately adds a new row.
    assert!([e, f].into_iter().all(contains(&bank)));
    let skipped = [a, b, e, f];
    assert_eq!(smith(2, &skipped).unwrap().image_index(), Some(8));
    assert!(!contains(&skipped)(step(e)));
    assert_eq!(
        smith(2, &[a, b, e, f, step(e)]).unwrap().image_index(),
        Some(4)
    );
}

#[test]
fn a_closed_bank_can_still_miss_a_direction() {
    // Same sign change, with an independent third coordinate.
    let bank = [[1, 2, 0], [1, 10, 0], [1, -2, 0], [1, -10, 0]];
    let closed = contains(&bank);
    assert!(bank.map(|[x, y, z]| [x, -y, z]).into_iter().all(&closed));
    assert_eq!(smith(3, &bank).unwrap().rank(), 2);
    let extra = [0, 0, 1];
    assert!(!closed(extra));
    let [a, b, c, d] = bank;
    assert_eq!(smith(3, &[a, b, c, d, extra]).unwrap().factors(), [1, 1, 4]);
}
