//! The whole bank has a check on its *sum*, not an inverse for its components.
use super::super::erasure::{Diagnosis, Reading, diagnose, recover};
use super::{ALTERNATING, DRIFT, LAWS, Law, degree, get, history, multiply};

// Strip exactly the factor already present, retaining all new multiplicities.
// Inputs are small monic polynomials in the law table's leading-first order.
fn quotient(poly: &[i64], by: &[i64]) -> Vec<i64> {
    let mut rem = poly.to_vec();
    let n = poly.len() + 1 - by.len();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let c = rem[i];
        out.push(c);
        for (r, &b) in rem[i..].iter_mut().zip(by) {
            *r -= c * b;
        }
    }
    assert!(rem.iter().all(|&x| x == 0));
    out
}

fn aggregate_check(laws: &[Law]) -> Vec<i64> {
    let mut row = vec![1];
    for law in laws {
        let shared: &[i64] = match law.name {
            "1/golden cubic" => &[1, 1], // alternating mode of golden cubic
            DRIFT => &[1, -1],           // constant mode of unity
            ALTERNATING => &[1, 0, -1],  // already have a constant and an alternator
            "golden" => law.poly,        // contained in the full golden cubic
            _ => &[1],
        };
        row = multiply(&row, &quotient(law.poly, shared));
    }
    row.reverse(); // repair uses oldest word first
    row
}

#[test]
fn full_bank_repairs_the_sum_at_sharp_window_lengths() {
    for (laws, order, marked, wrong) in [(&LAWS[..9], 26, 28, 29), (&LAWS[..], 29, 30, 31)] {
        let check = aggregate_check(laws);
        assert_eq!(check.len(), order + 1);
        let mut tape = vec![0; wrong];
        for (i, &law) in laws.iter().enumerate() {
            let seeds = [i as i64 - 4, -2, 1];
            for (word, part) in tape
                .iter_mut()
                .zip(history(law, &seeds[..degree(law)], wrong))
            {
                *word += part;
            }
        }
        assert!(
            tape.windows(check.len()).all(|w| w
                .iter()
                .zip(&check)
                .map(|(x, c)| x * c)
                .sum::<i64>()
                == 0)
        );

        // All isolated faults, arbitrary nonzero sizes: each column is nonzero
        // and no pair lies on the same rational line. Check the actual minors.
        let rows = wrong - order;
        let coeff = |tick: usize, r: usize| {
            tick.checked_sub(r)
                .and_then(|j| check.get(j))
                .copied()
                .unwrap_or(0)
        };
        for i in 0..wrong {
            for j in 0..i {
                assert!((0..rows).any(|a| {
                    (0..a).any(|b| coeff(i, a) * coeff(j, b) != coeff(i, b) * coeff(j, a))
                }));
            }
            for delta in [-7, 11] {
                let truth = tape[i];
                tape[i] += delta;
                assert_eq!(diagnose(&check, &tape, false), Diagnosis::Replace(i, truth));
                if i < marked {
                    assert_eq!(recover(&check, &tape[..marked], i), Reading::One(truth));
                }
                tape[i] = truth;
            }
        }
        // Shortest failed windows. With all twelve, 29 words don't even make
        // one row. With nine, coefficient 13 of the first row vanishes.
        let hole = if laws.len() == 9 { 13 } else { 0 };
        assert_eq!(recover(&check, &tape[..marked - 1], hole), Reading::Any);
        // Nine: columns 0 and 14 are (-1,0), (195,0). Twelve: columns 0 and
        // 1 of the first row are -1 and 2. Each admits two integer repairs.
        let (tick, delta) = if laws.len() == 9 { (14, 195) } else { (1, 2) };
        tape[0] -= delta;
        assert_eq!(
            diagnose(&check, &tape[..wrong - 1], false),
            Diagnosis::Ambiguous
        );
        tape[0] += delta;
        tape[tick] += 1;
        assert_eq!(
            diagnose(&check, &tape[..wrong - 1], false),
            Diagnosis::Ambiguous
        );
    }
}

#[test]
fn assigning_the_alternator_to_either_source_gives_the_same_total() {
    let seed = &[1, -1, 1];
    assert_eq!(
        history(get("golden cubic"), seed, 31),
        history(get("1/golden cubic"), seed, 31)
    );
}

// Tag differences from any integer decomposition of the same aggregate.
// Coordinates: quadratic golden seeds, two constant transfers, two alternating transfers.
fn fixed_exchange([a0, a1, a2, a3]: [i64; 4], [b0, b1]: [i64; 2]) -> Option<[i64; 6]> {
    let twice_u = a0 + 2 * a1 - a3;
    let twice_c = b0 + b1;
    if twice_u % 2 != 0 || twice_c % 2 != 0 {
        return None;
    }
    let (u, c) = (twice_u / 2, twice_c / 2);
    let v = a2 - a1 - a0 + u;
    Some([a0 - u - v, a1 - u + v, u, c, v, b0 - c])
}

// A single pre-sum tap: forward golden cubic for three ticks, then unity,
// drift, reciprocal golden cubic. The last reading is on an odd tick.
fn switched_exchange([f0, f1, f2, u, drift, reverse]: [i64; 6]) -> [i64; 6] {
    let v = f2 - f1 - f0;
    [f0 - v, f1 + v, u, -drift - u, v, reverse - v]
}

#[test]
fn six_tagged_reads_resolve_the_entire_aggregate_kernel() {
    // Six exchanges plus one signed mixture; each port samples the histories,
    // not their exchange-coordinate parametrization.
    let mixed = [-1, 1, -2, 1, 3, -2];
    for x @ [g, h, u, c, v, a] in (0..6)
        .map(|i| core::array::from_fn(|j| i64::from(i == j)))
        .chain([mixed])
    {
        let mut total = [0; 29];
        let mut tap_a = [0; 4];
        let mut tap_b = [0; 2];
        let mut late_b = [0; 2];
        let mut switched = [0; 6];
        for law in LAWS {
            let seed = match law.name {
                "golden cubic" => [g + v, h - v, g + h + v],
                "golden" => [-g, -h, 0],
                "unity" => [u; 3],
                DRIFT => [-u - c; 3],
                ALTERNATING => [c + a, c - a, c + a],
                "1/golden cubic" => [-v - a, v + a, -v - a],
                _ => [0; 3],
            };
            let part = history(law, &seed[..degree(law)], total.len());
            for (sum, y) in total.iter_mut().zip(&part) {
                *sum += y;
            }
            match law.name {
                "golden cubic" | "unity" => {
                    for (sum, y) in tap_a.iter_mut().zip(&part) {
                        *sum += y;
                    }
                }
                ALTERNATING => {
                    tap_b.copy_from_slice(&part[..2]);
                    late_b.copy_from_slice(&part[4..6]);
                }
                _ => (),
            }
            match law.name {
                "golden cubic" => switched[..3].copy_from_slice(&part[..3]),
                "unity" => switched[3] = part[3],
                DRIFT => switched[4] = part[4],
                "1/golden cubic" => switched[5] = part[5],
                _ => (),
            }
        }
        assert_eq!(total, [0; 29]);
        assert_eq!(fixed_exchange(tap_a, tap_b), Some(x));
        assert_eq!(fixed_exchange(tap_a, late_b), Some(x)); // one switch after tick 3
        assert_eq!(switched_exchange(switched), x); // three switches, no division
        if x == mixed {
            assert_eq!((tap_a, tap_b), ([0, -4, 1, -4], [-1, 3]));
            assert_eq!(switched, [2, -2, 3, -2, 1, 1]);
        }
    }
    assert_eq!(fixed_exchange([0, 0, 0, 1], [0; 2]), None);
    assert_eq!(fixed_exchange([0; 4], [1, 0]), None);

    // Even unequal fixed gains (0,1,2) cannot distinguish this from silence.
    let constants = [("unity", 1), (DRIFT, -2), (ALTERNATING, 1)]
        .map(|(name, c)| history(get(name), &[c; 3], 29));
    for t in 0..29 {
        let [p, q, r] = constants.each_ref().map(|h| h[t]);
        assert_eq!((p + q + r, q + 2 * r), (0, 0));
    }
}
