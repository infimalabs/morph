use super::{Cubic, CubicRoots, Error, Reader, Scaled, report};
use crate::experimental::stream::Decision;
use crate::polynomial::multiply_mod;
use std::{println, vec, vec::Vec};

mod ports;

const SEVEN: [i64; 3] = [-1, -2, 1];
const THIRTEEN: [i64; 3] = [1, -4, 1];
const PLASTIC: [i64; 3] = [-1, -1, 0];

fn samples([c, b, a]: [i64; 3]) -> [i64; 16] {
    let mut y = [0; 16];
    y[2] = 1;
    for i in 3..y.len() {
        y[i] = -c * y[i - 3] - b * y[i - 2] - a * y[i - 1];
    }
    y
}

fn reports(reader: &Reader) -> Vec<Cubic> {
    reader.cubics().map(Result::unwrap).collect()
}

// Dual of substitution: apply the history to 1, S and S² modulo P.
// Keep a common denominator even when a rotated history isn't integral.
fn substitution(cubic: &Cubic) -> (i128, impl Fn([i128; 3]) -> [i128; 3] + '_) {
    let CubicRoots::Cycle(s) = &cubic.roots else {
        panic!("expected a cycle")
    };
    let [c, b, a] = cubic.law;
    let square = multiply_mod(&s.numerator, &s.numerator, &[c, b, a, 1]).unwrap();
    let turn = move |history: [i128; 3]| {
        let at = |p: &[i128]| p.iter().zip(history).map(|(k, y)| k * y).sum::<i128>();
        [
            history[0] * s.scale.pow(2),
            at(&s.numerator) * s.scale,
            at(&square),
        ]
    };
    (s.scale.pow(2), turn)
}

fn check_action(cubic: &Cubic, words: &[i64]) {
    let (scale, turn) = substitution(cubic);
    let mut moved = false;
    for w in words.windows(3) {
        let start = [w[0], w[1], w[2]].map(i128::from);
        let once = turn(start);
        moved |= once != start.map(|v| v * scale);
        assert_eq!(turn(turn(once)), start.map(|v| v * scale.pow(3)));
    }
    assert!(moved);
}

#[test]
fn the_learned_cycle_acts_on_the_history_not_on_time() {
    for (law, delta, roots) in [
        (
            SEVEN,
            49,
            CubicRoots::Cycle(Scaled {
                numerator: vec![-2, 0, 1],
                scale: 1,
            }),
        ),
        (
            THIRTEEN,
            169,
            CubicRoots::Cycle(Scaled {
                numerator: vec![-3, 1, 1],
                scale: 1,
            }),
        ),
        (PLASTIC, -23, CubicRoots::NonSquare),
        // Twice each of seven's roots: the map now needs a denominator.
        (
            [-8, -8, 2],
            49 * 64,
            CubicRoots::Cycle(Scaled {
                numerator: vec![-8, 0, 1],
                scale: 2,
            }),
        ),
        ([2, -1, -2], 36, CubicRoots::Separate([-1, 1, 2])),
        ([0, -2, -1], 36, CubicRoots::Separate([-1, 0, 2])),
        ([-1, 3, -3], 0, CubicRoots::Repeated),
        (
            [1, -3, 0],
            81,
            CubicRoots::Cycle(Scaled {
                numerator: vec![-2, 0, 1],
                scale: 1,
            }),
        ),
    ] {
        let words = samples(law);
        let mut reader = Reader::new(3, 0).unwrap();
        for &y in &words[..6] {
            assert!(reader.cubics().next().is_none());
            reader.push(y);
        }
        let found = reports(&reader);
        println!("after 6: {found:?}");
        let expected = Cubic {
            block: None,
            law: law.map(i128::from),
            discriminant: delta,
            roots,
        };
        if matches!(expected.roots, CubicRoots::Cycle(_)) {
            check_action(&found[0], &words);
        }
        assert_eq!(found, [expected]);
        assert_eq!(reader.forecast(), Some(words[6]));
    }
    assert_eq!(
        report([1 << 32, 0, 0], None, None),
        Err(Error::ArithmeticLimit)
    );
}

#[test]
fn a_bad_receipt_loses_the_report_and_a_mixture_has_two() {
    let seven = samples(SEVEN);
    let plastic = samples(PLASTIC);
    let mut noisy = Reader::new(3, 0).unwrap();
    let mut mixed = Reader::new(6, 0).unwrap();
    for i in 0..seven.len() {
        noisy.push(seven[i] + if i == 6 { 101 } else { 0 });
        let step = mixed.push(seven[i] + plastic[i]);
        let n = i + 1;
        let single = reports(&noisy);
        let both = reports(&mixed);
        println!("after {n}: pulse {single:?}, sum {step:?} {both:?}");
        if n == 6 || n >= 13 {
            assert_eq!(single.len(), 1);
            assert_eq!(single[0].law, SEVEN.map(i128::from));
            assert!(matches!(single[0].roots, CubicRoots::Cycle(_)));
        } else {
            assert!(single.is_empty());
        }
        if n < 12 {
            assert!(both.is_empty());
            continue;
        }
        assert_eq!(
            step,
            match n {
                12 => Decision::Proposed,
                13 => Decision::Admitted,
                _ => Decision::Tracking,
            }
        );
        assert_eq!(both.len(), 2);
        for cubic in both {
            let part = mixed.parts().nth(cubic.block.unwrap()).unwrap();
            let component = if cubic.law == SEVEN.map(i128::from) {
                check_action(&cubic, &seven);
                &seven
            } else {
                assert_eq!(cubic.law, PLASTIC.map(i128::from));
                assert_eq!(cubic.roots, CubicRoots::NonSquare);
                &plastic
            };
            if let Some(&next) = component.get(n) {
                assert_eq!(part.value, i128::from(next) * part.scale);
            }
        }
    }
}
