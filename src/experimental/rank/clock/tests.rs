use super::Clock;
use crate::cubic::Orientation::{Forward, Reciprocal};
use crate::experimental::rank::{Abstain, AfterMiss, Reader, Verdict};
use std::vec;

// Drive, orientation, quadratic and linear coefficients.
const CASES: [(i64, crate::cubic::Orientation, i64, i64); 9] = [
    (-2, Forward, 0, 2),
    (-1, Forward, 0, 1),
    (0, Forward, 0, 0),
    (1, Forward, 0, -1),
    (2, Forward, 0, -2),
    (-2, Reciprocal, -2, 0),
    (-1, Reciprocal, -1, 0),
    (1, Reciprocal, 1, 0),
    (2, Reciprocal, 2, 0),
];

fn dense([u, v, w]: [i64; 3], a: i64, b: i64, ticks: u32) -> [i64; 3] {
    (0..ticks).fold([u, v, w], |[x, y, z], _| [y, z, x - b * y - a * z])
}

#[test]
fn nine_clocks_step_and_undo_the_same_words() {
    let mut actual = [1, -2, 3];
    let mut expected = actual;
    for (charge, orientation, a, b) in CASES {
        let clock = Clock::station(charge, orientation).unwrap();
        assert_eq!(clock.law(), Some([-1, b, a, 1]));
        for basis in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
            let next = clock.step(basis).unwrap();
            assert_eq!(next, dense(basis, a, b, 1));
            assert_eq!(clock.undo(next), Some(basis));
            let [x, y, z] = next;
            let [u, v, w] = basis;
            assert_eq!(clock.reverse().step([z, y, x]), Some([w, v, u]));
        }
        actual = clock.step(actual).unwrap();
        expected = dense(expected, a, b, 1);
        assert_eq!(actual, expected);
    }
    let unity = Clock::station(0, Reciprocal).unwrap();
    assert_eq!(unity.step([1, 2, 3]), Some([2, 3, 1]));
    assert_eq!(dense([1, 2, 3], 0, 0, 3), [1, 2, 3]);
    assert!(Clock::station(3, Forward).is_none());
    assert_eq!(Clock::from_traces(2, 0).step([0, 0, i64::MAX]), None);
    assert_eq!(Clock::from_traces(0, 2).undo([i64::MAX, 0, 0]), None);
    assert_eq!(Clock::from_traces(i64::MIN, 0).law(), None);
    assert_eq!(Clock::from_traces(i64::MAX, 0).stride(6), None);
}

#[test]
fn powered_clocks_match_dense_samples_and_compose() {
    for (q, orientation, a, b) in CASES {
        let native = Clock::station(q, orientation).unwrap();
        for h in [2, 3] {
            let coarse = native.stride(h).unwrap();
            assert_eq!(coarse.reverse(), native.reverse().stride(h).unwrap());
            for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
                let samples =
                    core::array::from_fn::<_, 8, _>(|k| dense(seed, a, b, k as u32 * h)[0]);
                for words in samples.windows(4) {
                    assert_eq!(
                        coarse.step(words[..3].try_into().unwrap()).unwrap()[2],
                        words[3]
                    );
                }
            }
        }
        assert_eq!(native.stride(2).unwrap().stride(3), native.stride(6));
        assert_eq!(native.stride(0), Some(Clock::from_traces(3, 3)));
    }
}

#[test]
fn paired_traces_match_dense_ticks_in_both_directions() {
    for p in -3..=3 {
        for q in -3..=3 {
            let clock = Clock::from_traces(p, q);
            let mut forward = [3, p, p * p - 2 * q];
            let mut backward = [3, q, q * q - 2 * p];
            for n in 0..=24 {
                assert_eq!(
                    clock.stride(n),
                    Some(Clock::from_traces(forward[0], backward[0]))
                );
                forward = clock.step(forward).unwrap();
                backward = clock.reverse().step(backward).unwrap();
            }
        }
    }
    let cycle = Clock::from_traces(0, 0);
    assert_eq!(cycle.stride(u32::MAX), cycle.stride(0));
    let edge = Clock::from_traces(i64::MIN, i64::MAX);
    assert_eq!(edge.stride(1), Some(edge));
    assert_eq!(edge.stride(2), None);
    assert_eq!(edge.stride(u32::MAX), None);
}

#[test]
fn quadratic_miss_is_one_backward_stride() {
    use crate::experimental::rank::{Certificate, certify};

    let clock = Clock::station(1, Forward).unwrap().stride(29).unwrap();
    let [a, b, c, d, e] = [-58_i32, -29, 0, 29, 58].map(|n| {
        if n < 0 {
            dense([3, -1, 1], 1, 0, n.unsigned_abs())[0]
        } else {
            dense([3, 0, 2], 0, -1, n as u32)[0]
        }
    });
    assert_eq!((b, d), (-1, 3480));
    assert_eq!(clock.step([b, c, d]), Some([c, d, e]));
    assert_eq!(e - d * d - c, b);
    assert!(matches!(
        certify(&[a, b, c, d, e], 0),
        Ok(Certificate::AtLeast { order: 3, .. })
    ));
}

fn read(clock: Clock, words: &[i64]) -> Verdict {
    let mut reader =
        Reader::new(vec![clock.law().unwrap().to_vec()], 4, 0, AfterMiss::Slide).unwrap();
    words.iter().map(|&word| reader.push(word)).last().unwrap()
}

#[test]
fn coarse_words_do_not_reveal_hidden_phases_or_license_another_grid() {
    let unity = Clock::station(0, Forward).unwrap();
    for seed in [[3, 2, 1], [3, 5, 8]] {
        let words = core::array::from_fn::<_, 4, _>(|k| dense(seed, 0, 0, k as u32 * 3)[0]);
        assert_eq!(
            read(unity.stride(3).unwrap(), &words),
            Verdict::Forecast { law: 0, value: 3 }
        );
    }
    let native = Clock::station(1, Forward).unwrap();
    let coarse = native.stride(2).unwrap();
    let words = [0, 0, 1, 2];
    assert_eq!(read(coarse, &words), Verdict::Forecast { law: 0, value: 3 });
    for wrong in [native, coarse.reverse()] {
        assert_eq!(read(wrong, &words[..3]), Verdict::Abstain(Abstain::TooFew));
        assert_eq!(read(wrong, &words), Verdict::Abstain(Abstain::Neither));
    }
}
