use super::*;
use crate::experimental::rank::{AfterMiss, Reader, Verdict};
use std::println;

// Independent leading-Hankel solve. Report checked product, sum, difference
// and exact division counts, excluding allocation, search and GCD remainders.
fn hankel(window: &[i64], cap: usize) -> (Option<Vec<i128>>, usize) {
    let mut count = 0;
    if window.iter().all(|&x| x == 0) {
        return (Some(vec![1]), count);
    }
    'orders: for d in 1..=cap {
        let mut matrix: Vec<Vec<i128>> = window
            .windows(d + 1)
            .take(d)
            .map(|w| w.iter().map(|&x| i128::from(x)).collect())
            .collect();
        let mut prior = 1;
        for col in 0..d {
            let Some(pivot) = (col..d).find(|&i| matrix[i][col] != 0) else {
                continue 'orders;
            };
            matrix.swap(col, pivot);
            let (used, rest) = matrix.split_at_mut(col + 1);
            let top = &used[col];
            for row in rest {
                let old = row[col];
                for (r, &t) in row[col + 1..].iter_mut().zip(&top[col + 1..]) {
                    count += 4;
                    let numerator = r
                        .checked_mul(top[col])
                        .unwrap()
                        .checked_sub(old.checked_mul(t).unwrap())
                        .unwrap();
                    assert_eq!(numerator % prior, 0);
                    *r = numerator / prior;
                }
                row[col] = 0;
            }
            prior = top[col];
        }
        let mut law = vec![0i128; d + 1];
        law[d] = prior;
        for (i, row) in matrix.iter().enumerate().rev() {
            let mut rhs = 0i128
                .checked_sub(row[d].checked_mul(prior).unwrap())
                .unwrap();
            count += 2;
            for (&a, &b) in row[i + 1..d].iter().zip(&law[i + 1..d]) {
                rhs = rhs.checked_sub(a.checked_mul(b).unwrap()).unwrap();
                count += 2;
            }
            assert_eq!(rhs % row[i], 0);
            law[i] = rhs / row[i];
            count += 1;
        }
        for words in window.windows(d + 1) {
            if residual(law.iter().copied(), words.iter().copied(), &mut |n| {
                count += n
            })
            .unwrap()
                != 0
            {
                continue 'orders;
            }
        }
        let content = law.iter().fold(0, |g, &i| gcd(g, i.unsigned_abs())) as i128;
        let sign = if prior < 0 { -1 } else { 1 };
        for c in &mut law {
            *c /= sign * content;
            count += 1;
        }
        return (Some(law), count);
    }
    (None, count)
}

fn same_law(window: &[i64], cap: usize) -> (Result<Inference, InferError>, usize, usize) {
    let (independent, hankel_work) = hankel(window, cap);
    let mut bm_work = 0;
    let fit = run(window, cap, |n| bm_work += n);
    match independent {
        Some(law) if law.last() == Some(&1) => {
            let law: Vec<_> = law.into_iter().map(|c| i64::try_from(c).unwrap()).collect();
            assert_eq!(
                fit,
                Ok(Inference {
                    law,
                    checked: window.len()
                })
            );
        }
        Some(_) => assert_eq!(fit, Err(NonMonic)),
        None => assert_eq!(fit, Err(NoRecurrence)),
    }
    (fit, bm_work, hankel_work)
}

#[test]
fn finite_windows_cover_singular_prefixes_and_all_least_orders() {
    for mut code in 0..3_usize.pow(6) {
        let words: [i64; 6] = std::array::from_fn(|_| {
            let x = (code % 3) as i64 - 1;
            code /= 3;
            x
        });
        let _ = same_law(&words, 3);
    }
    assert_eq!(infer(&[0; 8], 4).unwrap().law, [1]);
    assert_eq!(infer(&[1, 2, 3], 2), Err(TooShort));
    assert_eq!(infer(&[8, 4, 2, 1], 2), Err(NonMonic));
    assert_eq!(infer(&[0, 0, 0, 1], 2), Err(NoRecurrence));
    assert_eq!(infer(&[i64::MAX, 1, 0, i64::MAX, 0, 0], 3), Err(Overflow));

    // Unit leading coefficient, but only the negative sign fits signed words.
    let sign = infer(&[1, i64::MIN], 1).unwrap();
    assert_eq!(sign.law, [i64::MIN, -1]);
    let mut reader = Reader::new(vec![sign.law], 2, 0, AfterMiss::Slide).unwrap();
    reader.push(1);
    assert_eq!(reader.push(i64::MIN), Verdict::Overflow);
}

fn trace(start: &[i64], law: &[i64], end: usize) -> Vec<i64> {
    let mut words = start.to_vec();
    while words.len() < end {
        let next = -words[words.len() - start.len()..]
            .iter()
            .zip(law)
            .map(|(w, c)| w * c)
            .sum::<i64>();
        words.push(next);
    }
    words
}

#[test]
fn exact_recurrence_inference_cost_on_identical_windows_and_switch() {
    let laws: [&[i64]; 4] = [
        &[-1, -1, 1],
        &[-1, -1, 0, 1],
        &[-1, 0, -1, 1],
        &[-1, 0, -2, 1],
    ];
    let seeds: [&[i64]; 4] = [&[2, -1], &[1, 1, 2], &[1, 0, 3], &[0, 1, -2]];
    let samples = 22;
    let tapes: [_; 4] = std::array::from_fn(|i| trace(seeds[i], laws[i], samples + 1));
    let mut mixed = vec![0; samples + 1];
    let mut product = vec![1];
    for (tape, law) in tapes.iter().zip(laws) {
        for (w, &v) in mixed.iter_mut().zip(tape) {
            *w += v;
        }
        let mut next = vec![0; product.len() + law.len() - 1];
        for (i, &a) in product.iter().enumerate() {
            for (j, &b) in law.iter().enumerate() {
                next[i + j] += a * b;
            }
        }
        product = next;
    }
    let bank: Vec<_> = laws
        .iter()
        .map(|law| law.to_vec())
        .chain([product.clone()])
        .collect();
    for (label, tape, expected_index) in [
        ("golden", &tapes[0], 0),
        ("plastic", &tapes[1], 1),
        ("four-law sum", &mixed, 4),
    ] {
        let expected = &bank[expected_index];
        let (fit, bm, bareiss) = same_law(&tape[..samples], 11);
        let fit = fit.unwrap();
        assert_eq!(&fit.law, expected);
        let mut menu = Reader::new(bank.clone(), samples, 0, AfterMiss::Slide).unwrap();
        let verdict = tape[..samples].iter().map(|&word| menu.push(word)).last();
        assert_eq!(
            verdict,
            Some(if expected_index == 4 {
                Verdict::Forecast {
                    law: expected_index,
                    value: tape[samples],
                }
            } else {
                Verdict::StepDown {
                    law: expected_index,
                    value: tape[samples],
                }
            })
        );
        let mut reader =
            Reader::new(vec![expected.to_vec()], expected.len(), 0, AfterMiss::Slide).unwrap();
        let verdict = tape[..samples].iter().map(|&word| reader.push(word)).last();
        assert_eq!(
            verdict,
            Some(Verdict::Forecast {
                law: 0,
                value: tape[samples]
            })
        );
        if label == "four-law sum" {
            assert!(bm < bareiss);
        }
        let order = expected.len() - 1;
        println!(
            "{label}: {samples} words, order {order}; wide ops BM={bm}, Hankel={bareiss}; known Reader: {} residual/forecast pairs at {} ops each",
            samples - order,
            5 * (order + 1)
        );
    }
    let switched = [&tapes[0][..11], &tapes[1][..11]].concat();
    assert_eq!(same_law(&switched, 5).0, Err(NoRecurrence));
    assert_eq!(same_law(&switched[11..], 5).0.unwrap().law, laws[1]);
}
