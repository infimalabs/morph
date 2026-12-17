use super::{Parts, golden_step, plastic_step, split_wide};
use morph::determinant_in_place;
use morph::experimental::integer_lift::{IntegerImage, LiftError};

// Two plastic residuals on the sum are 7v-4u and 17v-7u, where
// (u,v) are the first two *even-tick* golden reads.
fn decode([a, b, c, d, e]: [i64; 5]) -> Option<Parts> {
    let [a, b, c, d, e] = [a, b, c, d, e].map(i128::from);
    let r = d - b - a;
    let t = e - c - b;
    if (t - 16 * r) % 19 != 0 {
        return None;
    }
    let (u, v) = ((7 * t - 17 * r) / 19, (4 * t - 7 * r) / 19);
    Some(Parts {
        golden: [u, v - u],
        plastic: [a - u, b - v, c - (3 * v - u)],
    })
}

fn raw<const N: usize>(seed: Parts, stride: [usize; 2], phase: [usize; 2]) -> [i128; N] {
    let Parts {
        mut golden,
        mut plastic,
    } = seed;
    for _ in 0..phase[0] {
        golden = golden_step(golden).unwrap();
    }
    for _ in 0..phase[1] {
        plastic = plastic_step(plastic).unwrap();
    }
    std::array::from_fn(|_| {
        let word = golden[0] + plastic[0];
        for _ in 0..stride[0] {
            golden = golden_step(golden).unwrap();
        }
        for _ in 0..stride[1] {
            plastic = plastic_step(plastic).unwrap();
        }
        word
    })
}

#[test]
fn mixed_stride_integral_lift_and_new_read() {
    let window = |strides| {
        let cols: [[i128; 5]; 5] = std::array::from_fn(|j| {
            let [u, v, x, y, z] = std::array::from_fn(|i| i128::from(i == j));
            raw(
                Parts {
                    golden: [u, v],
                    plastic: [x, y, z],
                },
                strides,
                [0, 0],
            )
        });
        std::array::from_fn(|i| cols.map(|col| col[i]))
    };
    assert_eq!(determinant_in_place(&mut window([1, 1])).unwrap().abs(), 1);
    let rows = window([2, 1]);
    let mut determinant_rows = rows;
    assert_eq!(
        determinant_in_place(&mut determinant_rows).unwrap().abs(),
        19
    );
    let image = IntegerImage::new(rows).unwrap();
    // Identical reads and row count, different marked clock: the last
    // unit is outside the index-19 image but legal at unit stride.
    let reads = [0, 0, 0, 0, 1];
    assert_eq!(image.lift(reads), Err(LiftError::NotInImage));
    let unit = IntegerImage::new(window([1, 1])).unwrap();
    let [a, b, c, d, e] = unit.lift(reads).unwrap();
    let recovered = Parts {
        golden: [a, b],
        plastic: [c, d, e],
    };
    assert_eq!(recovered, split_wide(reads));
    assert_eq!(raw::<5>(recovered, [1, 1], [0, 0]), reads);

    for mut code in 0..3_i128.pow(5) {
        let [u, v, x, y, z] = std::array::from_fn(|_| {
            let digit = code % 3 - 1;
            code /= 3;
            digit
        });
        let seed = Parts {
            golden: [u, v],
            plastic: [x, y, z],
        };
        assert_eq!(split_wide(raw(seed, [1, 1], [0, 0])), seed);
        let mixed: [_; 12] = raw(seed, [2, 1], [0, 0]);
        let received = std::array::from_fn(|i| mixed[i] as i64);
        let fitted = decode(received).unwrap();
        assert_eq!(fitted, seed);
        let [a, b, c, d, e] = image.lift(received.map(i128::from)).unwrap();
        let lifted = Parts {
            golden: [a, b],
            plastic: [c, d, e],
        };
        assert_eq!(lifted, fitted);
        assert_eq!(raw::<12>(lifted, [2, 1], [0, 0]), mixed);
        for s in mixed.windows(6) {
            assert_eq!(s[5], 3 * s[4] - 2 * s[2] - 2 * s[1] + s[0]);
        }
    }
    // Each nonzero change of the newest count modulo 19 then has an
    // exact rational lift but no integer native seed.
    for t in -18..=18 {
        assert_eq!(decode([0, 0, 0, 0, t]).is_some(), t == 0);
        let lifted = image.lift([0, 0, 0, 0, i128::from(t)]);
        assert_eq!(
            lifted,
            if t == 0 {
                Ok([0; 5])
            } else {
                Err(LiftError::NotInImage)
            }
        );
    }
}

#[test]
fn mixed_stride_lift_handles_free_coordinates_and_inconsistent_rows() {
    let rows = [[0, 0, 0], [6, 10, 0], [9, 15, 0], [0, 1, 2]];
    let image = IntegerImage::new(rows).unwrap();
    let reads = [0, 2, 3, 5];
    let x = image.lift(reads).unwrap();
    assert_eq!(
        rows.map(|row| row.into_iter().zip(x).map(|(a, b)| a * b).sum::<i128>()),
        reads
    );
    for other in [[1, 2, 3, 5], [0, 1, 1, 5], [0, 2, 4, 5]] {
        assert_eq!(image.lift(other), Err(LiftError::NotInImage));
    }
}

#[test]
fn mixed_stride_lift_separates_overflow_from_nonmembership() {
    assert_eq!(
        IntegerImage::new([[-1, i128::MIN]]).err(),
        Some(LiftError::Overflow)
    );
    let image = IntegerImage::new([[-1]]).unwrap();
    assert_eq!(image.lift([i128::MIN]), Err(LiftError::Overflow));
    let image = IntegerImage::new([[1, 1], [0, 1]]).unwrap();
    assert_eq!(image.lift([i128::MIN, 1]), Err(LiftError::Overflow));
}

#[test]
fn mixed_stride_does_not_report_unknown_phase() {
    let seed = Parts {
        golden: [3, -1],
        plastic: [-2, 1, 4],
    };
    let moved = seed.step().unwrap();
    assert_ne!(seed, moved);
    let marked: [_; 12] = raw(seed, [2, 1], [1, 1]);
    assert_eq!(marked, raw::<12>(moved, [2, 1], [0, 0]));
    assert_ne!(marked, raw::<12>(seed, [2, 1], [0, 0]));
    assert_eq!(
        decode(std::array::from_fn(|i| marked[i] as i64)),
        Some(moved)
    );
}
