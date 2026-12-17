//! Same-hand images of null multipliers, in the eight marked Zorn slots.
use super::{Even, volume_sq, volume_tape::step, zorn, zorn_norm};
use morph::experimental::bridge::smith;
use std::array::from_fn;
use std::collections::BTreeMap;

type Columns = [Even; 8];

fn bar([a, u, v, w, x, y, z, b]: Even) -> Even {
    [b, -u, -v, -w, -x, -y, -z, a]
}

fn dot(x: Even, y: Even) -> i64 {
    x.into_iter().zip(y).map(|(a, b)| a * b).sum()
}

fn axis(i: usize) -> Even {
    from_fn(|j| i64::from(i == j))
}

fn plastic(x: Even) -> Even {
    step(true, x)
}

fn gram(columns: Columns) -> Columns {
    columns.map(|x| columns.map(|y| dot(x, y)))
}

#[test]
fn one_moving_pair_covers_the_null_labels_but_a_shared_tick_stays_blind() {
    let pair =
        |x: Even, y: Even| zorn_norm(&from_fn(|i| x[i] + y[i])) - zorn_norm(&x) - zorn_norm(&y);
    let p = [1, 1, 0, 0, 0, 1, 1, 0];
    let mut poles = [p; 4];
    for i in 1..4 {
        poles[i] = plastic(poles[i - 1]);
    }
    let differences: [Even; 3] = from_fn(|i| from_fn(|j| poles[i + 1][j] - poles[i][j]));
    assert_eq!(
        differences.map(|x| differences.map(|y| pair(x, y))),
        [[4, -3, 1], [-3, 4, -3], [1, -3, 4]]
    );
    let label = [0, 1, 0, 0, 0, 0, -1, 0];
    assert_eq!(zorn_norm(&label), 0);
    assert_eq!(pair(bar(p), label), 0);
    assert_eq!(poles.map(|q| pair(q, label)), [0, 0, 0, 1]);
    assert_eq!(pair(bar(p), axis(0)), 1);
    let mut moving = label;
    for q in poles {
        assert_eq!(zorn(&q, &q), q);
        assert_eq!(pair(q, axis(0)), 0);
        assert_eq!(pair(q, bar(q)), 1);
        assert_eq!(
            [q, bar(q), axis(0), axis(7)].map(|r| pair(r, moving)),
            [0; 4]
        );
        moving = plastic(moving);
    }

    // Decode the last chart without division, even for a rescaled representative.
    let p = poles[3];
    let q = bar(p);
    let z = label.map(|v| -3 * v);
    let (a, b) = (pair(p, z), pair(q, z));
    let w: Even = from_fn(|i| z[i] - a * q[i] - b * p[i]);
    assert_eq!([pair(p, w), pair(q, w)], [0, 0]);
    let norm = zorn_norm(&w);
    assert_eq!(
        z.map(|v| a * v),
        from_fn(|i| a * a * q[i] + a * w[i] - norm * p[i])
    );
}

#[test]
fn one_line_survives_all_annihilator_equations_on_either_hand() {
    let mixed = [1, 1, 1, 0, 1, 0, 1, 1];
    assert_ne!(mixed, plastic(mixed));
    for left in [true, false] {
        let act = |a: Even, b: Even| if left { zorn(&a, &b) } else { zorn(&b, &a) };
        for a in [axis(0), axis(2), mixed] {
            let columns: Columns = from_fn(|j| act(a, axis(j)));
            assert_eq!(smith(8, &columns).unwrap().rank(), 4);
            for (label, plane) in [(a, columns), (plastic(a), columns.map(plastic))] {
                // Each of the eight observed vectors gives eight scalar equations
                // on the unknown label. Rank seven plus a witness fixes its line.
                let mut rows = [[0; 8]; 64];
                for (w, block) in plane.into_iter().zip(rows.chunks_exact_mut(8)) {
                    assert_eq!(act(bar(label), w), [0; 8]);
                    for j in 0..8 {
                        let col = act(bar(axis(j)), w);
                        for (row, value) in block.iter_mut().zip(col) {
                            row[j] = value;
                        }
                    }
                }
                assert_eq!(smith(8, &rows).unwrap().rank(), 7);
            }
        }
    }
}

#[test]
fn same_hand_incidence_and_angles_use_both_pairings() {
    let mixed = [1, 1, 1, 0, 1, 0, 1, 1];
    for left in [true, false] {
        let act = |a: Even, b: Even| if left { zorn(&a, &b) } else { zorn(&b, &a) };
        for (a, b, common) in [
            (mixed, mixed.map(|t| -2 * t), 4),
            (axis(0), axis(2), 2),
            (axis(2), mixed, 2),
            (axis(0), axis(7), 0),
            (mixed, plastic(mixed), 0),
        ] {
            assert_eq!((zorn_norm(&a), zorn_norm(&b)), (0, 0));
            let columns = from_fn(|j| act(bar(b), act(a, axis(j))));
            assert_eq!(smith(8, &columns).unwrap().rank(), 4 - common);
            // On the four active axes the Gram eigenvalues are squared sines
            // times scale. Multiply by G once more to include the zero axes.
            let scale = dot(a, a) * dot(b, b);
            let d = zorn_norm(&from_fn(|i| a[i] + b[i]));
            let sum = scale - dot(a, b).pow(2) + d * d;
            let g = gram(columns);
            let g2 = gram(g);
            assert_eq!((0..8).map(|i| g[i][i]).sum::<i64>(), 2 * sum);
            for i in 0..8 {
                for j in 0..8 {
                    assert_eq!(dot(g2[i], g[j]), sum * g2[i][j] - scale * d * d * g[i][j]);
                }
            }
        }
    }
}

// Coordinates in the positive and negative eigenspaces of the split polarity.
fn probe([a, x, y, z]: [i64; 4], [b, f, g, h]: [i64; 4]) -> Even {
    [a + b, x + f, y + g, z + h, f - x, g - y, h - z, a - b]
}

type Table = [[i128; 4]; 4];

// Each observation starts with the same edges. The marker is not an input.
fn centered_gains(edges: [Even; 4]) -> Table {
    let before = volume_sq(&edges);
    assert!(before > 0);
    from_fn(|i| {
        let b = from_fn(|k| i64::from(k == i));
        from_fn(|j| {
            let p = probe(from_fn(|k| 2 * i64::from(k == j)), b);
            assert_eq!(zorn_norm(&p), 3);
            let after = volume_sq(&edges.map(|x| zorn(&zorn(&p, &x), &p)));
            let gain = (after / before).isqrt();
            assert_eq!(after, before * gain * gain);
            135 - gain
        })
    })
}

#[test]
fn volume_gains_identify_the_hand_until_the_first_singular_table() {
    let mixed = [1, 1, 1, 0, 1, 0, 1, 1];
    let read = |z: Even, left: bool, slots: [usize; 4]| {
        let edge = |x: Even| if left { zorn(&z, &x) } else { zorn(&x, &z) };
        let table = centered_gains(slots.map(|i| edge(axis(i))));
        // Each reconstructed graph column must kill the hidden marker.
        for j in 0..4 {
            let x = from_fn(|i| 108 * i64::from(i == j));
            let y = table.each_ref().map(|row| i64::try_from(row[j]).unwrap());
            let p = probe(x, y);
            assert_eq!(if left { zorn(&p, &z) } else { zorn(&z, &p) }, [0; 8]);
        }
        let mut scratch = table;
        let det = morph::determinant_in_place(&mut scratch).unwrap();
        assert_eq!(det, (if left { -1 } else { 1 }) * 108_i128.pow(4));
        table
    };
    read(mixed, true, [0, 1, 2, 3]);
    read(mixed, false, [0, 4, 5, 6]);
    let left = read(axis(0), true, [0, 1, 2, 3]);
    let right = read(axis(7), false, [7, 1, 2, 3]);
    let mut shifted = left;
    shifted[0][0] += 216;
    assert_eq!(shifted, right);
    for (error, sign) in [(107, -1), (108, 0), (109, 1)] {
        let mut observed = left;
        observed[0][0] += error;
        assert_eq!(
            morph::determinant_in_place(&mut observed).unwrap().signum(),
            sign
        );
    }
}

#[test]
fn seven_volumes_separate_the_last_signed_completions() {
    let gain_sq = |edges: &[Even; 4], p: Even| {
        let moved = edges.map(|x| zorn(&zorn(&p, &x), &p));
        let denominator = volume_sq(edges) * i128::from(zorn_norm(&p)).pow(6);
        assert!(denominator > 0);
        let after = volume_sq(&moved);
        assert_eq!(after % denominator, 0);
        after / denominator
    };
    // Both diagonal markers survive every paired command unchanged.
    let e = [axis(0), axis(1), axis(2), axis(3)];
    let f = [axis(7), axis(4), axis(5), axis(6)];
    for cell in [e, f] {
        assert_eq!(volume_sq(&cell.map(plastic)), volume_sq(&cell));
    }
    let diagonal = probe([2, 0, 0, 0], [1, 0, 0, 0]);
    assert_eq!([gain_sq(&e, diagonal), gain_sq(&f, diagonal)], [81, 1]);
    // Same marker E, opposite hands. Compare unsquared volumes so a
    // negative split norm cannot silently reverse the Euclidean gain.
    let p = [1, 1, 0, 0, 0, 0, 0, -2];
    let marker = axis(0);
    let correction = i128::from(zorn_norm(&p)).abs().pow(3);
    let right = [0, 4, 5, 6].map(axis);
    for (edges, image, gain) in [(e, zorn(&p, &marker), 8), (right, zorn(&marker, &p), 16)] {
        let moved = edges.map(|x| zorn(&zorn(&p, &x), &p));
        assert_eq!(correction * i128::from(dot(image, image)), gain);
        assert_eq!(volume_sq(&moved), gain * gain * volume_sq(&edges));
    }

    // Six zero entries force columns ±e₂, ±e₁, ±e₄, ±e₃ in that order.
    // Each candidate command starts from the original plane.
    let menu = [
        ([0, 0, 2, 0], [0, 0, 1, 0]), // Sixth probe again.
        ([1; 4], [2; 4]),
        ([1, 1, 2, 2], [1, 2, 2, 4]),
    ];
    let predictions: [[i128; 16]; 3] = menu.map(|(x, y)| {
        let offset: i64 = x.into_iter().chain(y).map(|v| v * v).sum();
        from_fn(|bits| {
            let dot: i64 = [1, 0, 3, 2]
                .into_iter()
                .enumerate()
                .map(|(j, row)| x[j] * y[row] * if bits & (1 << j) == 0 { 1 } else { -1 })
                .sum();
            i128::from(offset - 2 * dot).pow(2)
        })
    });
    assert_eq!(predictions[0], [25; 16]);
    for (gain, count) in [4i128, 12, 20, 28, 36].into_iter().zip([1, 4, 6, 4, 1]) {
        assert_eq!(
            predictions[1]
                .iter()
                .filter(|&&sq| sq == gain * gain)
                .count(),
            count
        );
    }
    let last = &predictions[2];
    for (i, reading) in last.iter().enumerate() {
        assert!(!last[..i].contains(reading));
    }
    for (s, expected) in [(1, 0b1011), (-1, 0b0100)] {
        let label = [1, s, 0, 0, s, 0, 0, 1];
        let cell = [0, 1, 2, 3].map(|i| zorn(&label, &axis(i)));
        for (col, row) in [(0, 0), (0, 2), (0, 3), (1, 2), (1, 3), (2, 2)] {
            let x = from_fn(|i| if i == col { 2 } else { 0 });
            let y = from_fn(|i| i64::from(i == row));
            assert_eq!(gain_sq(&cell, probe(x, y)), 25);
        }
        let measured = menu.map(|(x, y)| gain_sq(&cell, probe(x, y)));
        assert_eq!(
            measured,
            predictions.each_ref().map(|scores| scores[expected])
        );
        let recovered = last.iter().position(|&v| v == measured[2]).unwrap();
        assert_eq!(recovered, expected);
        let kernel = [1, 0, 3, 2].map(|row| {
            let col = row ^ 1;
            let sign = if recovered & (1 << col) == 0 { 1 } else { -1 };
            let x = from_fn(|i| i64::from(i == col));
            let y = from_fn(|i| if i == row { sign } else { 0 });
            probe(x, y)
        });
        for p in kernel {
            assert_eq!(zorn(&p, &label), [0; 8]);
        }
    }
}

#[test]
fn moving_plane_probe_can_separate_one_dyad_pair_but_miss_another() {
    let golden = |x| step(false, x);
    let block: [fn(Even) -> Even; 6] = [plastic, plastic, golden, plastic, golden, golden];
    let sandwich = |p, x| zorn(&zorn(&p, &x), &p);
    let trap = [1, 0, -1, 0, 0, 1, 0, 0];
    let probes = [trap, [1, 1, 1, 0, -1, 0, -1, 0], [0, 4, 3, 2, 4, -3, -4, 2]];

    // The same null line gives two distinct same-marker hands. Ordinary
    // paired steps measure both identically, even if the sixth is repeated.
    for (word, cumulative) in [
        (b"TTTTTT", [21, 18, 20, 27, 35, 68, 102]),
        (b"TTGTGG", [21, 18, 20, 36, 34, 36, 44]),
    ] {
        let z = [1, 1, 2, -1, 1, 1, 1, 2];
        for (left, slots) in [(true, [0, 1, 2, 3]), (false, [0, 4, 5, 6])] {
            let mut edges = slots.map(|i| {
                let e = axis(i);
                if left { zorn(&z, &e) } else { zorn(&e, &z) }
            });
            let start = volume_sq(&edges);
            assert!(start > 0);
            for (tick, gain) in word.iter().chain(&word[5..]).zip(cumulative) {
                edges = edges.map(|x| step(*tick == b'T', x));
                assert_eq!(196 * volume_sq(&edges), start * gain * gain);
            }
        }
    }
    assert_eq!(probes.each_ref().map(zorn_norm), [1; 3]);

    // Score on transported edges, not a new basis generated from the moved marker.
    let measure = |z: Even, left: bool, ninth: i128| {
        assert_eq!(zorn_norm(&z), 0);
        let act = |p, x| if left { zorn(&p, &x) } else { zorn(&x, &p) };
        let slots = if left { [0, 1, 2, 3] } else { [0, 4, 5, 6] };
        let original = slots.map(|i| act(z, axis(i)));
        let start = volume_sq(&original);
        assert!(start > 0);
        let mut edges = original;
        let mut marker = z;
        for (step, gain) in block.into_iter().zip([21, 18, 20, 36, 34, 36]) {
            edges = edges.map(step);
            marker = step(marker);
            assert_eq!(196 * volume_sq(&edges), start * gain * gain);
        }
        let current = volume_sq(&edges);
        let scores = probes.map(|p| {
            let moved = edges.map(|x| sandwich(p, x));
            let image = act(p, marker);
            // At the sixth tick the squared lengths are 36 and 5 × 36.
            let scale = 5 * 36;
            let numerator = scale * dot(image, image);
            assert_eq!(numerator % dot(marker, marker), 0);
            let score = i128::from(numerator / dot(marker, marker));
            assert_eq!(
                volume_sq(&moved) * i128::from(scale).pow(2),
                current * score * score
            );
            let restored = if p[0] == 1 {
                moved.map(|x| sandwich(p, sandwich(p, x)))
            } else {
                moved.map(|x| sandwich(bar(p), x))
            };
            assert_eq!(restored, edges);
            score
        });
        for (i, step) in block.into_iter().cycle().take(18).enumerate() {
            edges = edges.map(step);
            if let Some(&gain) = [44, 78, ninth].get(i) {
                assert_eq!(196 * volume_sq(&edges), start * gain * gain);
            }
        }
        assert_eq!(edges, original);
        scores
    };

    let scores: [[i128; 3]; 16] = from_fn(|i| {
        let a = [1, 2, -1, -2][i % 4];
        let e = if i & 4 == 0 { 1 } else { -1 };
        measure([a, 1, 2, -1, e, e, e, 2 * e / a], i < 8, 86)
    });
    for (i, row) in scores.iter().enumerate() {
        for other in &scores[..i] {
            assert!((0..3).all(|j| row[j] != other[j]));
        }
    }
    let extra = measure([4, 3, 4, -3, 1, 3, 1, 3], true, 102);
    assert_eq!(scores[5][0], 5 * 42);
    assert_eq!(extra[0], 5 * 42);
    assert!(scores.iter().all(|r| r[1] != extra[1] && r[2] != extra[2]));
}

// One central insertion, then paired insertions with weights L₂ through L₁₆.
const WEIGHTS: [i64; 9] = [1, 3, 7, 18, 47, 123, 322, 843, 2207];
type Digits = [i8; WEIGHTS.len()];
type Trials = BTreeMap<i64, (usize, Digits)>;

fn shear(digit: i8) -> &'static [u8] {
    if digit < 0 {
        b"TTGGTGTTTGTTGTTGTGTTTGTTTGTGTGGTG" // c += a
    } else {
        b"TTGTGGTTGTTTTTTGTTTGTGTTGTGGGTTGTGG" // c -= a
    }
}

fn forecast_trials() -> Trials {
    // Build signed digits one unit at a time in nondecreasing level order.
    // Keep only the cheapest spelling per k, but extend every affordable path.
    fn extend(trials: &mut Trials, digits: Digits, start: usize, k: i64, paid: usize) {
        for i in start..WEIGHTS.len() {
            for sign in [-1, 1] {
                if sign * digits[i] < 0 {
                    continue;
                }
                let units = paid + shear(sign).len() * if i == 0 { 1 } else { 2 };
                let price = units + 48 * i;
                if price > 469 {
                    continue;
                }
                let mut next = digits;
                next[i] += sign;
                let value = k + i64::from(sign) * WEIGHTS[i];
                let best = trials.entry(value).or_insert((price, next));
                if price < best.0 {
                    *best = (price, next);
                }
                extend(trials, next, i, value, units);
            }
        }
    }

    let zero = [0; WEIGHTS.len()];
    let mut trials = Trials::from([(0, (1, zero))]);
    extend(&mut trials, zero, 0, 0, 1);
    trials
}

// S31(1-k) C. At opposite exponents of G² the two signed shear rows
// sum to a scalar multiple of the first row. Only the chosen word is paid.
fn forward_trial(digits: &Digits, mut x: Even) -> (Even, usize) {
    let m = digits.iter().rposition(|&n| n != 0).unwrap_or(0);

    let mut ticks = 0;
    let mut play = |word: &[u8]| {
        for &c in word {
            x = step(c == b'T', x);
            ticks += 1;
        }
    };
    let circuit = b"TTGTGGTTGTGGTTGTGGTTGTGG";
    play(b"T");
    for _ in 0..m {
        play(&circuit[..22]); // G^-2
    }
    for i in 0..=2 * m {
        if i > 0 {
            play(b"GG");
        }
        let digit = digits[i.abs_diff(m)];
        for _ in 0..digit.unsigned_abs() {
            play(shear(digit));
        }
    }
    for _ in 0..m {
        play(&circuit[..22]);
    }
    (x, ticks)
}

fn tuned_step(t: i64, [a, u, v, w, f, g, h, b]: Even) -> Even {
    [a, v, w, u + t * v, g - t * f, h, f, b]
}

#[test]
fn moving_plane_all_forecast_trials_have_bounded_forward_words() {
    let trials = forecast_trials();
    let count = |cap| trials.values().filter(|(cost, _)| *cost <= cap).count();
    assert_eq!((count(424), count(425)), (238, 250));
    let grid = trials
        .range(-323..=323)
        .filter(|(_, (cost, _))| *cost <= 425);
    assert_eq!(grid.count(), 241);
    let last: Vec<_> = (-120..=120).filter(|k| trials[k].0 == 469).collect();
    assert_eq!(last, [70, 81, 99, 110]);
    assert_eq!(trials[&111].0, 436);
    for (&k, (price, digits)) in &trials {
        for i in 0..8 {
            let (actual, ticks) = forward_trial(digits, axis(i));
            assert_eq!(actual, tuned_step(1 - k, axis(i)));
            assert_eq!(ticks, *price);
        }
    }
}

#[test]
fn moving_plane_tuned_paired_endpoint_breaks_the_mixed_tie() {
    // The two left markers above, with squared norms in the ratio 1:5.
    let markers = [[2, 1, 2, -1, -1, -1, -1, -1], [4, 3, 4, -3, 1, 3, 1, 3]];
    let prefix = |x| b"TTGTGG".iter().fold(x, |x, &c| step(c == b'T', x));
    let moved = markers.map(prefix);
    let tune = |ts: &[i64; 12], x| ts.iter().fold(x, |x, &t| tuned_step(t, x));
    let scores = |ts: &[i64; 12]| {
        let [x, y] = moved.map(|x| tune(ts, x));
        [5 * dot(x, x), dot(y, y)]
    };
    let mut witness = None;
    let mut ordinary = moved;
    for j in 1..=12 {
        ordinary = ordinary.map(plastic);
        let ts = from_fn(|i| i64::from(i < j));
        let [a, b] = scores(&ts);
        let [x, y] = ordinary;
        assert_eq!([a, b], [5 * dot(x, x), dot(y, y)]);
        if a != b && witness.is_none() {
            witness = Some(ts);
        }
    }
    assert_eq!(scores(&[0; 12]), [180; 2]);
    let mut ts = witness.unwrap();
    for i in 0..12 {
        // Keep the separating suffix while trying to turn off this shear.
        for t in [0, -1, 1] {
            ts[i] = t;
            let [a, b] = scores(&ts);
            if a != b {
                break;
            }
        }
    }
    let gains = scores(&ts);
    assert_ne!(gains[0], gains[1]);
    let trials = forecast_trials();
    let forward = |x| {
        ts.iter().fold(x, |x, &t| {
            let (price, digits) = &trials[&(1 - t)];
            assert!(*price <= 425);
            forward_trial(digits, x).0
        })
    };
    for (z, gain) in markers.into_iter().zip(gains) {
        let edges = [0, 1, 2, 3].map(|i| prefix(zorn(&z, &axis(i))));
        let after = edges.map(|x| tune(&ts, x));
        assert_eq!(after, edges.map(forward));
        assert_eq!(
            volume_sq(&after) * 180_i128.pow(2),
            volume_sq(&edges) * i128::from(gain).pow(2)
        );
    }
}

fn sphere_right([d, z, x, y]: [i64; 4]) -> Even {
    [0, x, y, 0, 0, 0, z, d]
}

#[test]
fn sphere_distances_recover_the_line_but_not_its_phase() {
    let left = |[a, b, h, p]: [i64; 4]| [a, h, p, 0, h, p, 0, b];
    // Integral Hermitian matrices with kernels [1:0], [1:1], [1:i].
    let probes = [[1, 0, 0, 0], [1, 1, -1, 0], [1, 1, 0, -1]];
    let read = |[d, z, x, y]: [i64; 4]| {
        let w = sphere_right([d, z, x, y]);
        let s = dot(w, w);
        assert_eq!(zorn_norm(&w), 0);
        // Return 2S times each squared principal sine.
        let readings = probes.map(|[a, b, h, p]| {
            let k = left([a, b, h, p]);
            assert_eq!(zorn_norm(&k), 0);
            let image = zorn(&k, &w);
            assert_eq!(
                image,
                sphere_right([
                    b * d + h * x + p * y,
                    b * z + h * y - p * x,
                    a * x + h * d - p * z,
                    a * y + p * d + h * z
                ])
            );
            let numerator = 2 * dot(image, image);
            assert_eq!(numerator % dot(k, k), 0);
            numerator / dot(k, k)
        });
        let [pole, real, imaginary] = readings;
        assert_eq!(
            [pole, s - real, s - imaginary],
            [
                2 * (x * x + y * y),
                2 * (d * x + z * y),
                2 * (d * y - z * x)
            ]
        );
        readings
    };
    assert_eq!(read([1, 0, 0, 0]), [0, 1, 1]);
    assert_eq!(read([0, 0, 1, 0]), [2, 1, 1]);
    assert_eq!(read([1, 0, 0, 1]), [2, 2, 0]);
    assert_eq!(read([1, 0, 0, -1]), [2, 2, 4]);
    let w = [1, 2, 3, -1];
    let iw = [-2, 1, 1, 3];
    assert_eq!(read(w), read(iw));
    // A common phase is invisible even though the two right planes differ.
    let edge = zorn(&axis(0), &sphere_right(w));
    assert_ne!(zorn(&edge, &bar(sphere_right(iw))), [0; 8]);
}

#[test]
fn sphere_phase_is_a_unit_tangent_from_two_chosen_angles() {
    let labels = [
        axis(1),
        [0, 1, 1, 0, -1, 1, 0, 0],
        [1, -1, 0, 0, 1, 0, 0, -1],
    ];
    // Scale both the sphere point and tangent by S for integer arithmetic.
    let read = |w: [i64; 4]| {
        let [d, z, x, y] = w;
        let b = sphere_right(w);
        let s = dot(b, b);
        let r = labels.map(|a| {
            assert_eq!(zorn_norm(&a), 0);
            let ab = zorn(&a, &b);
            let twice = 2 * dot(ab, ab);
            assert_eq!(twice % dot(a, a), 0);
            twice / dot(a, a) - s
        });
        let n = [
            2 * (d * x + z * y),
            2 * (d * y - z * x),
            d * d + z * z - x * x - y * y,
        ];
        let k = (0..3).max_by_key(|&i| n[i].abs()).unwrap();
        let i = (k + 1) % 3;
        let j = (k + 2) % 3;
        assert!(3 * n[k] * n[k] >= s * s);
        let mut recovered = r;
        recovered[k] = -(n[i] * r[i] + n[j] * r[j]) / n[k];
        assert_eq!(recovered, r);
        let im: [i64; 3] = from_fn(|i| {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            (n[j] * recovered[k] - n[k] * recovered[j]) / s
        });
        // Recover twice the two complex squares and their mixed term.
        let [a, b, c] = recovered;
        let [u, v, w] = im;
        assert_eq!([a + v, u - b], [2 * (d * d - z * z), 4 * d * z]);
        assert_eq!([v - a, -u - b], [2 * (x * x - y * y), 4 * x * y]);
        assert_eq!([-c, -w], [2 * (d * x - z * y), 2 * (d * y + z * x)]);
        (n, r)
    };
    // The four diagonal and six mixed coefficients of each quadratic.
    for i in 0..4 {
        for j in i..4 {
            let w = from_fn(|k| i64::from(k == i || k == j));
            let [d, z, x, y] = w;
            assert_eq!(
                read(w).1,
                [
                    d * d - z * z - x * x + y * y,
                    -2 * (d * z + x * y),
                    -2 * (d * x - z * y)
                ]
            );
        }
    }
    let (n, r) = read([1, 0, 1, 0]);
    let (other, rotated) = read([0, 1, 0, 1]);
    assert_eq!(n, other);
    assert_eq!((r, rotated), ([0, 0, -2], [0, 0, 2]));
    read([1, 2, 3, -1]);
}
