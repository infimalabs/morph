//! Original-coordinate compatibility of exact readings from one signed integer tape.
use morph::experimental::bridge::smith;
use morph::experimental::integer_lift::{IntegerImage, LiftError};

// Lower coefficients of monic moduli, constant first. Small, fixed witnesses only.
const F: [i64; 2] = [-1, -1]; // golden
const F2: [i64; 4] = [1, 2, -1, -2]; // F squared
const H: [i64; 3] = [-1, 0, -2]; // supersilver
const G: [i64; 3] = [-1, -1, 0]; // plastic

fn remainder<const N: usize>(tape: &[i64], law: [i64; N]) -> [i64; N] {
    tape.iter().rev().fold([0; N], |v, &word| {
        std::array::from_fn(|i| i.checked_sub(1).map_or(word, |j| v[j]) - v[N - 1] * law[i])
    })
}

// Each column is a source monomial; rows are target power-basis coefficients.
fn joint_rows<const N: usize, const K: usize>(a: [i64; N], b: [i64; 3]) -> [[i128; K]; K] {
    const { assert!(K == N + 3) };
    let mut rows = [[0; K]; K];
    let mut monomial = [0; K];
    for k in 0..K {
        monomial[k] = 1;
        let column = remainder(&monomial[..=k], a)
            .into_iter()
            .chain(remainder(&monomial[..=k], b));
        for (row, c) in rows.iter_mut().zip(column) {
            row[k] = i128::from(c);
        }
        monomial[k] = 0;
    }
    rows
}

fn half([a, b]: [i64; 2]) -> Option<[i64; 2]> {
    (a % 2 == 0 && b % 2 == 0).then_some([a / 2, b / 2])
}

// Golden residue A0 + F A1, supersilver residue B. Since H = (x−1)F−2,
// solving the two golden digits in turn gives P = B + H (R0 + F R1).
fn lift(a0: [i64; 2], a1: [i64; 2], b: [i64; 3]) -> Option<[i64; 7]> {
    let [r, s] = half([b[0] + b[2] - a0[0], b[1] + b[2] - a0[1]])?;
    let [u, v] = half([b[2] + s - r - a1[0], r - a1[1]])?;
    let mut tape = [0; 7];
    tape[..3].copy_from_slice(&b);
    for (i, c) in [r - u, s - u - v, u - v, v].into_iter().enumerate() {
        tape[i] -= c;
        tape[i + 2] -= 2 * c;
        tape[i + 3] += c;
    }
    Some(tape)
}

#[cfg_attr(test, test)]
pub(super) fn joint_reads() {
    let values = joint_rows::<2, 5>(F, H);
    let slopes = joint_rows::<4, 7>(F2, H);
    assert_eq!(
        smith(5, &joint_rows::<2, 5>(F, G)).unwrap().factors(),
        [1; 5]
    );
    assert_eq!(smith(5, &values).unwrap().factors(), [1, 1, 1, 2, 2]);
    let jet = smith(7, &slopes).unwrap();
    assert_eq!((jet.rank(), jet.image_index()), (7, Some(16)));
    let values = IntegerImage::new(values).unwrap();
    let slopes = IntegerImage::new(slopes).unwrap();

    // Re-read each lifted tape by Horner reduction, independent of the digit solver.
    let zero = [0, 0];
    assert_eq!(lift(zero, zero, [1, 0, 0]), None); // values already incompatible
    assert_eq!(values.lift([0, 0, 1, 0, 0]), Err(LiftError::NotInImage));
    assert_eq!(
        slopes.lift([0, 0, 0, 0, 1, 0, 0]),
        Err(LiftError::NotInImage)
    );
    let value_only = [1, 0, -2, 1]; // 2 + H
    assert_eq!(remainder(&value_only, F), zero);
    assert_eq!(remainder(&value_only, H), [2, 0, 0]);
    assert_eq!(values.lift([0, 0, 2, 0, 0]), Ok([1, 0, -2, 1, 0]));
    assert_eq!(lift(zero, zero, [2, 0, 0]), None); // values fit, zero slope doesn't
    assert_eq!(
        slopes.lift([0, 0, 0, 0, 2, 0, 0]),
        Err(LiftError::NotInImage)
    );
    for (a, d, b) in [(zero, zero, [4, 0, 0]), ([3, -2], [2, 4], [-3, -4, 2])] {
        let tape = lift(a, d, b).unwrap();
        assert_eq!(remainder(&tape, H), b);
        assert_eq!(
            remainder(&tape, F2),
            [a[0] - d[0], a[1] - d[0] - d[1], d[0] - d[1], d[1]]
        );
        let [a0, a1, a2, a3] = remainder(&tape, F2);
        let [b0, b1, b2] = b;
        let joint = [a0, a1, a2, a3, b0, b1, b2].map(i128::from);
        assert_eq!(slopes.lift(joint), Ok(tape.map(i128::from)));
    }

    // A + Bφ becomes (A+B) − Bφ at the conjugate. Both reads share two columns.
    let paired = [[1, 0], [0, 1], [1, 1], [0, -1]];
    assert_eq!(smith(2, &paired).unwrap().rank(), 2);
    let tape = [5, -2, 7, 3];
    let [a, b] = remainder(&tape, F);
    let conjugate = tape.iter().rev().fold([0, 0], |[u, v], &c| [u - v + c, -u]);
    assert_eq!(conjugate, [a + b, -b]);
}
