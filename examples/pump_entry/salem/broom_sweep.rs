//! Coxeter sweeps of the broom. Index order is h, v, f, then a_i, b_i for
//! each short arm, then the path from v outward.
use super::{apply, broom_edges, cyclotomics, evaluate, identity, mul, quotient, salem_rung};
use morph::experimental::bridge::{smith, smith_polynomial};
use morph::experimental::star::Reading;

// The open-sweep fixtures stop before the far tip answers.
const PATH: usize = 24;

// Reflect the path from its far end inward, then b_i, a_i, h, f and v.
fn lap(m: usize, state: &mut [i128]) {
    let n = state.len();
    let mut near = vec![Vec::new(); n];
    for (i, j) in broom_edges(m, n - (3 + 2 * m)) {
        near[i].push(j);
        near[j].push(i);
    }
    let arms = (0..m).map(|i| 4 + 2 * i).chain((0..m).map(|i| 3 + 2 * i));
    for node in (3 + 2 * m..n).rev().chain(arms).chain([0, 2, 1]) {
        state[node] = near[node].iter().map(|&j| state[j]).sum::<i128>() - state[node];
    }
}

fn state(m: usize, h: i128, f: i128, a: &[i128], b: &[i128]) -> Vec<i128> {
    let mut x = vec![0; 3 + 2 * m + PATH];
    (x[0], x[1], x[2]) = (h, h + f, f);
    for i in 0..m {
        (x[3 + 2 * i], x[4 + 2 * i]) = (a[i], b[i]);
    }
    x
}

fn read(m: usize, x: &[i128]) -> [i128; 3] {
    let sum = |start| (0..m).map(|i| x[start + 2 * i]).sum::<i128>();
    let v = x[1];
    [v, v - sum(3), x[0] + (1 - m as i128) * x[2] - sum(4)]
}

// The pure state reading (V, U, W): equal arms and h − f = Σa − Σb.
fn lift(m: usize, [v, u, w]: [i128; 3]) -> Option<Vec<i128>> {
    let m = m as i128;
    let exact = |n: i128, d: i128| (n % d == 0).then_some(n / d);
    let f = exact(v + u - w, m + 2)?;
    let (a, b) = (exact(v - u, m)?, exact(v - w, m)? - f);
    let m = m as usize;
    Some(state(m, v - f, f, &vec![a; m], &vec![b; m]))
}

fn defects(m: usize, [v, u, w]: [i128; 3]) -> [i128; 3] {
    let m = m as i128;
    [
        (v - u).rem_euclid(m),
        (v - w).rem_euclid(m),
        (v + u - w).rem_euclid(m + 2),
    ]
}

#[test]
fn open_broom_sweep_reads_the_reciprocal_cubic_over_a_periodic_kernel() {
    for m in 1..=6 {
        let (zero, one) = (vec![0; m], |i: usize| {
            let mut e = vec![0; m];
            e[i] = 1;
            e
        });
        let mut inputs = vec![state(m, 1, 0, &zero, &zero), state(m, 0, 1, &zero, &zero)];
        inputs.extend((0..m).map(|i| state(m, 0, 0, &one(i), &zero)));
        inputs.extend((0..m).map(|i| state(m, 0, 0, &zero, &one(i))));
        // h, a_1 and b_1 already read a unimodular triangle: the read is onto.
        assert_eq!(read(m, &inputs[0]), [1, 1, 1]);
        assert_eq!(read(m, &inputs[2]), [0, -1, 0]);
        assert_eq!(read(m, &inputs[2 + m]), [0, 0, -1]);
        for mut x in inputs {
            for _ in 0..PATH {
                let [v, u, w] = read(m, &x);
                lap(m, &mut x);
                assert_eq!(x[1], x[0] + x[2]);
                assert_eq!(read(m, &x), [m as i128 * v + w, v, u]);
            }
        }

        // The kernel: a half turn and two third-turn directions per further arm.
        let half = state(m, 1, -1, &zero, &vec![1; m]);
        let mut x = half.clone();
        lap(m, &mut x);
        assert_eq!(x, half.iter().map(|c| -c).collect::<Vec<_>>());
        assert_eq!(read(m, &half), [0; 3]);
        for i in 1..m {
            for (a, b) in [(1, 0), (0, 1)] {
                let mut a_arms = zero.clone();
                let mut b_arms = zero.clone();
                (a_arms[0], a_arms[i], b_arms[0], b_arms[i]) = (-a, a, -b, b);
                let start = state(m, 0, 0, &a_arms, &b_arms);
                assert_eq!(read(m, &start), [0; 3]);
                let mut turns = vec![start.clone()];
                for _ in 0..2 {
                    let mut next = turns.last().unwrap().clone();
                    lap(m, &mut next);
                    turns.push(next);
                }
                let sum: Vec<i128> = (0..start.len())
                    .map(|j| turns.iter().map(|t| t[j]).sum())
                    .collect();
                assert!(sum.iter().all(|&c| c == 0), "m={m}, arm {i}");
            }
        }
        // A zero read forces f = −h, Σa = 0 and Σb = m·h. Removing h halves
        // leaves whole arm differences: the kernel basis is integral.
        for h in -2..=2 {
            let mut a: Vec<i128> = (0..m as i128).map(|i| 2 * i - 3).collect();
            a[0] -= a.iter().sum::<i128>();
            let mut b: Vec<i128> = (0..m as i128).map(|i| h + i * i).collect();
            b[0] -= b.iter().sum::<i128>() - m as i128 * h;
            let x = state(m, h, -h, &a, &b);
            assert_eq!(read(m, &x), [0; 3]);
            let rest: Vec<i128> = x.iter().zip(&half).map(|(c, d)| c - h * d).collect();
            let mut rebuilt = vec![0; rest.len()];
            for i in 1..m {
                for start in [3, 4] {
                    rebuilt[start + 2 * i] += rest[start + 2 * i];
                    rebuilt[start] -= rest[start + 2 * i];
                }
            }
            assert_eq!(rebuilt, rest, "m={m}, h={h}");
        }
    }
}

#[test]
fn open_broom_pure_lift_needs_three_congruences() {
    for m in 1..=6_usize {
        let (big, period) = (m as i128, m as i128 * (m as i128 + 2));
        let mut lifted = 0;
        for v in 0..period {
            for u in 0..period {
                for w in 0..period {
                    let history = [v, u, w];
                    let defect = defects(m, history);
                    let pure = lift(m, history);
                    assert_eq!(pure.is_some(), defect == [0; 3], "{history:?}");
                    // Waiting moves the defect by a third turn and a half turn.
                    let [a, b, c] = defect;
                    let next = defects(m, [big * v + w, v, u]);
                    let moved = [
                        (-b).rem_euclid(big),
                        (a - b).rem_euclid(big),
                        (-c).rem_euclid(big + 2),
                    ];
                    assert_eq!(next, moved);
                    let Some(mut x) = pure else { continue };
                    lifted += 1;
                    // Pure: every coordinate obeys x_{t+3} = m x_{t+2} + x_t.
                    let mut laps = vec![x.clone()];
                    for _ in 0..6 {
                        lap(m, &mut x);
                        laps.push(x.clone());
                    }
                    assert_eq!(read(m, &laps[0]), history);
                    let width = 3 + 2 * m;
                    for t in 0..4 {
                        for ((&next, &previous), &start) in laps[t + 3][..width]
                            .iter()
                            .zip(&laps[t + 2][..width])
                            .zip(&laps[t][..width])
                        {
                            assert_eq!(next, big * previous + start);
                        }
                    }
                }
            }
        }
        // Index m²(m + 2) among all histories.
        assert_eq!(lifted * big * big * (big + 2), period.pow(3));
        // The least multiplier lifting every history is lcm(m, m + 2).
        let unit = |k: i128| [[k, 0, 0], [0, k, 0], [0, 0, k]];
        let least = (1..).find(|&k| unit(k).into_iter().all(|e| lift(m, e).is_some()));
        let lcm = big * (big + 2) / if m % 2 == 0 { 2 } else { 1 };
        assert_eq!(least, Some(lcm));
    }

    // Supersilver: index 16 but multiplier 4. (1, 0, 0) cycles its defect
    // with period six; (2, 0, 0) keeps a nonzero half-turn defect forever.
    let mut history = [1, 0, 0];
    let start = defects(2, history);
    let mut seen = Vec::new();
    for _ in 0..6 {
        seen.push(defects(2, history));
        let [v, u, w] = history;
        history = [2 * v + w, v, u];
    }
    assert_eq!(defects(2, history), start);
    assert!(seen[1..].iter().all(|&d| d != start));
    assert!(lift(2, [2, 0, 0]).is_none() && lift(2, [4, 0, 0]).is_some());
    let mut history = [2, 0, 0];
    for _ in 0..6 {
        assert_eq!(defects(2, history), [0, 0, 2]);
        let [v, u, w] = history;
        history = [2 * v + w, v, u];
    }
}

// Read F(E)y at the tip, and measure its image on the integral kernel of
// S(T). The columns of the lap T are stored as rows, so Tᵀ advances a probe.
fn closed_index(m: usize, r: usize, s: &[i128], f: &[i128]) -> i128 {
    let n = 3 + 2 * m + r;
    let mut clock = identity(n);
    for x in &mut clock {
        lap(m, x);
    }
    let tip = if r == 0 { 1 } else { n - 1 };
    let mut row = vec![0; n];
    row[tip] = 1;
    for &c in f[..f.len() - 1].iter().rev() {
        row = apply(&clock, &row);
        row[tip] += c;
    }
    let columns = evaluate(s, &clock);
    assert_eq!(apply(&columns, &row), vec![0; n], "m={m}, r={r}");
    let d = s.len() - 1;
    let mut read = Vec::with_capacity(d);
    if d > 0 {
        read.push(row);
        for i in 1..d {
            read.push(apply(&clock, &read[i - 1]));
        }
    }
    let onto = smith(n, &read).unwrap();
    assert_eq!((onto.rank(), onto.image_index()), (d, Some(1)));

    // S(T) covers the raw tip histories in the kernel of the filtered
    // read. Reduce the remaining index on the small silent lattice:
    // D(T) of all states, plus S(T) of the half turn and arm differences.
    let mut silent = evaluate(&mul(s, f), &clock);
    let half = (0..n)
        .map(|i| {
            let tips = (0..m).map(|j| columns[4 + 2 * j][i]).sum::<i128>();
            columns[0][i] - columns[2][i] + tips
        })
        .collect();
    silent.push(half);
    for j in 5..3 + 2 * m {
        let difference = columns[j].iter().zip(&columns[j - 2]).map(|(x, y)| x - y);
        silent.push(difference.collect());
    }
    let residual = smith(n, &silent).unwrap();
    assert_eq!(residual.rank(), 2 * m - 1);
    let mut complement = mul(f, &[1, 1]);
    for _ in 1..m {
        complement = mul(&complement, &[1, 1, 1]);
    }
    let full = Reading::resultant(&complement, s).unwrap().abs();
    let torsion = residual.image_index().unwrap();
    assert_eq!(full % torsion, 0);
    full / torsion
}

#[test]
fn the_closed_broom_counts_a_returning_turn_only_once() {
    let turns = cyclotomics(12 + 4);
    for m in 1..=4 {
        let p = [-1, 0, -(m as i128), 1];
        for r in 0..=12 {
            let law = quotient(&salem_rung(&p, r + 2), &[-1, 1]).unwrap();
            let mut s = law.clone();
            for phi in turns.values() {
                while let Some(rest) = quotient(&s, phi) {
                    s = rest;
                }
            }
            assert_eq!(s.len() > 1, m * (r + 3) > 6);
            let mut f = quotient(&law, &s).unwrap();
            let index = closed_index(m, r, &s, &f);
            // A half or third turn already present in F costs nothing extra.
            if r.is_multiple_of(2) {
                f = mul(&f, &turns[&2]);
            }
            if !r.is_multiple_of(3) {
                f = mul(&f, &turns[&3]);
            }
            let expected = smith_polynomial(&f, &s).unwrap();
            assert_eq!(expected.rank(), f.len() - 1);
            assert_eq!(expected.image_index(), Some(index), "m={m}, r={r}");
            if m == 2 && (1..=3).contains(&r) {
                assert_eq!(index, [28, 128, 275][r - 1]);
            }
        }
    }
}
