//! Plastic scalar probes on a known, uninterrupted clock.
use super::{IntegerImage, LiftError, contains, smith};
use crate::experimental::joining::short_next;

type Row = [i128; 3];
const BASIS: [Row; 3] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const PROBES: [Row; 3] = [[1, 0, 0], [-2, 1, 0], [3, 2, 1]];

fn read(row: Row, state: Row) -> i128 {
    row.into_iter().zip(state).map(|(a, b)| a * b).sum()
}

// Rows on the original three words, from the actual clock run on basis seeds.
fn at(t: usize) -> [Row; 3] {
    let columns = BASIS.map(|unit| {
        let start = unit.map(|x| i64::try_from(x).unwrap());
        (0..t)
            .fold(start, |s, _| short_next(s).unwrap())
            .map(i128::from)
    });
    PROBES.map(|probe| columns.map(|state| read(probe, state)))
}

#[test]
fn which_extra_probe_breaks_the_congruence() {
    let [a, f, g] = at(0);
    let [b, h, k] = at(6);
    let c = at(12)[0];
    let raw = [a, b, c];
    let pair = [f, g, h, k];
    assert_eq!(smith(3, &raw).unwrap().factors(), [1, 1, 5]);
    assert_eq!(smith(3, &pair).unwrap().factors(), [1, 1, 5]);
    let raw_span = contains(&raw);
    let pair_span = contains(&pair);
    let u = [0, 1, -2];
    let v = [-2, 1, -1];
    for direction in [u, v] {
        for j in 0..3 {
            assert_eq!(
                (read(at(6 + j)[0], direction) - 3 * direction[j]).rem_euclid(5),
                0
            );
        }
    }
    for phase in 0..6 {
        for (probe, row) in at(phase).into_iter().enumerate() {
            let repairs_raw = [phase != 0, phase != 2, false][probe];
            let repairs_pair = [phase != 4, phase != 0, false][probe];
            assert_eq!(read(row, u) % 5 != 0, repairs_raw);
            assert_eq!(read(row, v) % 5 != 0, repairs_pair);
            assert_eq!(!raw_span(row), repairs_raw);
            assert_eq!(!pair_span(row), repairs_pair);
            let extended = smith(3, &[a, b, c, row]).unwrap();
            assert_eq!(
                extended.image_index(),
                Some(if repairs_raw { 1 } else { 5 })
            );
            let extended = smith(3, &[f, g, h, k, row]).unwrap();
            assert_eq!(
                extended.image_index(),
                Some(if repairs_pair { 1 } else { 5 })
            );
        }
    }
}

#[test]
fn a_stride_interval_can_settle_only_the_sign() {
    let [one, six, twelve] = [1, 6, 12].map(|t| at(t)[0]);
    // Enumerate starts independently of the congruence. The four intervals
    // give -4 <= 1 - 5b <= 6, so |b| <= 1 and -4 <= c <= 0 suffice.
    let starts = (-1..=1).flat_map(|b| (-4..=0).map(move |c| [3, b, c]));
    let compatible = |lo, hi| {
        starts
            .clone()
            .filter(move |&s| read(six, s) == 1 && (lo..=hi).contains(&read(twelve, s)))
    };
    assert!(compatible(2, 4).next().is_none());
    assert!(compatible(0, 4).eq([[3, 0, -2]]));
    let answers = compatible(-4, 1).map(|s| (read(one, s), s[2]));
    assert!(answers.eq([(0, -2), (1, -4)]));
    assert!(compatible(-4, 6).any(|s| s == [3, -1, 0]));
}

#[test]
fn a_decoder_needs_no_division_but_is_not_a_damage_detector() {
    let [a, f, g] = at(0);
    let [b, h, k] = at(6);
    let c = at(12)[0];
    let [extra, off, _] = at(1);
    let raw = IntegerImage::new([a, b, c]).unwrap();
    assert_eq!(raw.lift([0, 0, 1]), Err(LiftError::NotInImage));
    assert_eq!(raw.lift([0, 0, 5]), Ok([0, -1, 2]));
    let pair = IntegerImage::new([f, g, h, k]).unwrap();
    // Satisfies the exact row relation, but not the congruence.
    assert_eq!(pair.lift([0, 0, 1, 6]), Err(LiftError::NotInImage));
    for unit in BASIS {
        let [x, y, z] = [a, b, extra].map(|row| read(row, unit));
        assert_eq!([x, z, y - x - 2 * z], unit);
        let [p, q, r, s] = [f, g, h, off].map(|row| read(row, unit));
        let first = q - s + 2 * r;
        let second = p + 2 * first;
        assert_eq!([first, second, s + 2 * second], unit);
    }
}

#[test]
fn stride_six_lifts_one_in_five_consistent_triples() {
    let [x, f, g] = at(0);
    let [y, h, k] = at(6);
    let raw = IntegerImage::new([x, y, at(12)[0]]).unwrap();
    let pair = IntegerImage::new([f, g, h, k]).unwrap();
    for p in 0..5 {
        for q in 0..5 {
            for r in 0..5 {
                let b5 = 7 * q - 2 * p - r;
                let expected = if b5 % 5 == 0 {
                    let b = b5 / 5;
                    Ok([p, b, q - p - 2 * b])
                } else {
                    Err(LiftError::NotInImage)
                };
                assert_eq!(raw.lift([p, q, r]), expected);

                let a5 = -2 * p - r;
                let expected = if a5 % 5 == 0 {
                    let a = a5 / 5;
                    let b = p + 2 * a;
                    Ok([a, b, q - 3 * a - 2 * b])
                } else {
                    Err(LiftError::NotInImage)
                };
                let s = 7 * p + 9 * q + 6 * r;
                assert_eq!(pair.lift([p, q, r, s]), expected);
                // Even the correct residue cannot replace the exact fourth reading.
                assert_eq!(pair.lift([p, q, r, s + 5]), Err(LiftError::NotInImage));
            }
        }
    }
}
