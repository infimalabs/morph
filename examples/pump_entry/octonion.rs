//! Real matrices stored by column: each probe tells where one input axis goes.

#[cfg(test)]
#[path = "octonion/probes.rs"]
mod probes;

pub(super) type Oct = [i64; 8]; // (1, i_0, ..., i_6), as in Wilson §2.

pub(super) fn unit(index: usize) -> Oct {
    let mut value = [0; 8];
    value[index] = 1;
    value
}

pub(super) const fn unit_product(i: usize, j: usize) -> (usize, i64) {
    if i == 0 || j == 0 {
        return (i + j, 1);
    }
    if i == j {
        return (0, -1);
    }
    let mut t = 0;
    while t < 7 {
        let cycle = [t + 1, (t + 1) % 7 + 1, (t + 3) % 7 + 1];
        let mut k = 0;
        while k < 3 {
            let (a, b, c) = (cycle[k], cycle[(k + 1) % 3], cycle[(k + 2) % 3]);
            if i == a && j == b {
                return (c, 1);
            }
            if i == b && j == a {
                return (c, -1);
            }
            k += 1;
        }
        t += 1;
    }
    unreachable!()
}

const PRODUCT: [[(usize, i64); 8]; 8] = {
    let mut table = [[(0, 0); 8]; 8];
    let mut i = 0;
    while i < 8 {
        let mut j = 0;
        while j < 8 {
            table[i][j] = unit_product(i, j);
            j += 1;
        }
        i += 1;
    }
    table
};

pub(super) fn mul(a: &Oct, b: &Oct) -> Oct {
    let mut product = [0; 8];
    for (&x, row) in a.iter().zip(&PRODUCT).filter(|&(&x, _)| x != 0) {
        for (&y, &(k, sign)) in b.iter().zip(row) {
            product[k] += sign * x * y;
        }
    }
    product
}

const AXES: [&str; 8] = ["1", "e1", "e2", "e3", "e4", "e5", "e6", "e7"];
type Action = [Oct; 8];

fn left(a: &Oct) -> Action {
    std::array::from_fn(|j| mul(a, &unit(j)))
}

fn compare(i: usize, j: usize) -> (Action, Action) {
    let (a, b) = (unit(i), unit(j));
    let first = left(&mul(&a, &b));
    let sequential = left(&b).map(|column| mul(&a, &column));
    (first, sequential)
}

// Each basis action is a signed permutation. Its difference from the
// other grouping has either one entry of magnitude two or none.
fn label(column: Oct) -> String {
    match column.iter().position(|&x| x != 0) {
        None => "0".into(),
        Some(i) => match column[i] {
            1 => AXES[i].into(),
            -1 => format!("-{}", AXES[i]),
            n => format!("{n}*{}", AXES[i]),
        },
    }
}

pub(super) fn run(mut args: impl Iterator<Item = String>) {
    let axis = |word: String| word.parse::<usize>().ok().filter(|&n| n < 8);
    let (i, j) = match (
        args.next().and_then(axis),
        args.next().and_then(axis),
        args.next(),
    ) {
        (Some(i), Some(j), None) => (i, j),
        _ => {
            eprintln!("usage: pump_entry --octonion A B   (0 = unit, 1..7 = imaginary axes)");
            std::process::exit(2);
        }
    };
    let (first, sequential) = compare(i, j);
    println!("a = {}, b = {}, ab = {}", AXES[i], AXES[j], label(first[0]));
    println!("probe x    (ab)x    a(bx)    difference");
    let mut changed = 0;
    for ((probe, p), q) in AXES.into_iter().zip(first).zip(sequential) {
        let delta = std::array::from_fn(|k| p[k] - q[k]);
        changed += usize::from(p != q);
        println!("{probe:<11}{:<9}{:<9}{}", label(p), label(q), label(delta));
    }
    println!("Grouping changes {changed} of 8 columns.");
}

#[test]
fn the_unit_column_recovers_the_element_but_can_hide_four_sign_changes() {
    let mixed = [1, -2, 3, 0, 5, 0, -7, 1];
    assert_eq!(left(&mixed)[0], mixed);
    let mut blades = [0; 8];
    for i in 0..8 {
        for j in 0..8 {
            let (first, sequential) = compare(i, j);
            let (k, sign) = unit_product(i, j);
            assert_eq!(first[0], unit(k).map(|x| sign * x));
            if 0 < i && i < j {
                blades[k] += 1;
            }
            for probe in 0..8 {
                let inside = i == 0 || j == 0 || i == j || [0, i, j, k].contains(&probe);
                let expected = if inside {
                    first[probe]
                } else {
                    first[probe].map(|x| -x)
                };
                assert_eq!(sequential[probe], expected, "a={i}, b={j}, x={probe}");
            }
        }
    }
    assert_eq!(blades, [0, 3, 3, 3, 3, 3, 3, 3]);

    // Equal cross products do not predict the next column.
    let (_, a) = compare(1, 2);
    let (_, b) = compare(5, 7);
    assert_eq!([a[0], b[0]], [unit(4); 2]);
    assert_eq!([a[1], b[1]], [unit(2), unit(2).map(|x| -x)]);
}

#[test]
fn the_unit_column_can_hide_a_reordered_intermediate_step() {
    let (grouped, ordered) = compare(1, 2);
    assert_eq!(grouped[1], ordered[1]); // inside the quaternion subalgebra
    assert_eq!(grouped[3], unit(6).map(|x| -x));
    assert_eq!(ordered[3], unit(6));

    for i in 1..8 {
        for j in 1..8 {
            for x in 0..8 {
                let ij = mul(&unit(i), &mul(&unit(j), &unit(x)));
                let ji = mul(&unit(j), &mul(&unit(i), &unit(x)));
                let sum: Oct = std::array::from_fn(|r| ij[r] + ji[r]);
                assert_eq!(
                    sum,
                    if i == j {
                        unit(x).map(|c| -2 * c)
                    } else {
                        [0; 8]
                    }
                );
            }
        }
    }

    // Swap the steps and negate the second. The endpoint survives;
    // the e2 reading at the join does not.
    let run = |first, second: Oct| {
        let middle = mul(&first, &unit(0));
        (middle, mul(&second, &middle))
    };
    let (a, end_a) = run(unit(2), unit(1));
    let (b, end_b) = run(unit(1), unit(2).map(|x| -x));
    assert_eq!([end_a, end_b], [unit(4); 2]);
    assert_eq!([a[4], b[4]], [0, 0]);
    assert_eq!([a[2], b[2]], [1, 0]);
}

#[test]
fn cheapest_permitted_basis_read_for_two_ordered_actions() {
    let (_, a) = compare(1, 2);
    let (_, b) = compare(5, 7);
    // Prices include setting the input and reading the result. Equal
    // prices favour the first allowed input in Wilson order.
    let cheapest = |allowed: u8, signed: bool, prices: [u64; 8]| {
        let read = |column: Oct| {
            if signed { column } else { column.map(i64::abs) }
        };
        (0..8)
            .filter(|&i| allowed & (1 << i) != 0 && read(a[i]) != read(b[i]))
            .map(|i| (prices[i], i))
            .min()
    };

    for allowed in 0..=u8::MAX {
        let first = |order: [usize; 4]| order.into_iter().find(|&i| allowed & (1 << i) != 0);
        assert_eq!(cheapest(allowed, false, [1; 8]), None);
        assert_eq!(
            cheapest(allowed, true, [1; 8]),
            first([1, 2, 5, 7]).map(|i| (1, i))
        );
        let fees = [0, 4, 2, 0, 0, 1, 0, 2];
        assert_eq!(
            cheapest(allowed, true, fees),
            first([5, 2, 7, 1]).map(|i| (fees[i], i))
        );
    }

    // One mixed input can retain relative sign even if the overall sign is lost.
    let x = [1, 1, 0, 0, 0, 0, 0, 0];
    let u = mul(&unit(1), &mul(&unit(2), &x));
    let v = mul(&unit(5), &mul(&unit(7), &x));
    assert_ne!(u, v);
    assert_ne!(u, v.map(|c| -c));
    assert_eq!(u.map(i64::abs), v.map(i64::abs));
}

#[test]
fn ordinary_gray_scan_reads_signed_coordinates_and_returns_with_a_sign() {
    let (a, b, c) = (unit(1), unit(2), unit(3));
    let ab = mul(&a, &b);
    // Binary labels for this doubling, not the Wilson axis numbers.
    let (ac, bc) = (mul(&a, &c), mul(&b, &c));
    let basis = [unit(0), a, b, ab, c, ac, bc, mul(&ab, &c)];
    let scan = |start: Oct, third: Oct| {
        let mut x = start;
        let mut tape = [0; 8];
        tape[0] = x[0];
        for (read, letter) in tape[1..].iter_mut().zip([a, b, a, third, a, b, a]) {
            x = mul(&x, &letter);
            *read = x[0];
        }
        (tape, x)
    };
    for (j, start) in basis.into_iter().enumerate() {
        let (tape, seventh) = scan(start, c);
        let signs = [1, -1, -1, -1, -1, 1, -1, -1];
        for (t, read) in tape.into_iter().enumerate() {
            assert_eq!(read, signs[t] * i64::from(j == (t ^ (t >> 1))));
        }
        let eighth = mul(&seventh, &c);
        assert_eq!(eighth, start.map(|v| -v));
        assert_eq!(mul(&scan(eighth, c).1, &c), start);
        assert_eq!(seventh, mul(&start, &c));
        assert_eq!(mul(&seventh, &c.map(|v| -v)), start);
    }
    let mixed = std::array::from_fn(|i| basis.iter().zip(1..).map(|(e, n)| e[i] * n).sum());
    let (tape, seventh) = scan(mixed, c);
    assert_eq!(tape, [1, -2, -4, -3, -7, 8, -6, -5]);
    assert_eq!(mul(&seventh, &c), mixed.map(|v| -v));
    println!("1213121 on 1..8 reads {tape:?}; on all 8 axes: step 7 xc, step 8 -x, step 16 x");
    // A third axis inside the quaternion space misses its complement.
    assert_eq!(scan(c, ab).0, [0; 8]);
    // (b+c)/√2 leaves that space but is not perpendicular to b. Clear
    // the two √2 denominators: the eighth result on 1 is −2bc, not −2.
    let tilted = std::array::from_fn(|i| b[i] + c[i]);
    let seventh = scan(unit(0), tilted).1;
    assert_eq!(mul(&seventh, &tilted), bc.map(|v| -2 * v));
}

/// Each read pairs the start with a right-nested word, so the determinant of
/// the eight reads is the associator's: 16|det| = N(a)⁶N(b)²‖[a,b,c]‖⁴, and
/// ‖[a,b,c]‖²·G = 4·Gram(1,a,b,ab,c) with G = N(a)N(b) − ⟨a,b⟩².
#[test]
fn ordinary_gray_scan_volume_is_the_associator_to_the_fourth() {
    let dot =
        |x: &Oct, y: &Oct| -> i128 { x.iter().zip(y).map(|(&p, &q)| i128::from(p * q)).sum() };
    let gram = |vectors: &[Oct]| {
        let mut g: Vec<Vec<i128>> = vectors
            .iter()
            .map(|x| vectors.iter().map(|y| dot(x, y)).collect())
            .collect();
        morph::determinant_in_place(&mut g[..]).unwrap()
    };
    // Every imaginary letter with at most two entries ±1, up to sign.
    let mut letters: Vec<Oct> = (1..8).map(unit).collect();
    for i in 1..8 {
        for j in i + 1..8 {
            for s in [1, -1] {
                let mut letter = unit(i);
                letter[j] = s;
                letters.push(letter);
            }
        }
    }
    let mut seen = [[false; 2]; 2];
    for a in [unit(1), letters[7]] {
        for b in &letters {
            for c in &letters {
                let word = [a, *b, a, *c, a, *b, a];
                let mut rows = [[0i128; 8]; 8];
                let mut eighths = [[0; 8]; 8];
                for j in 0..8 {
                    let mut x = unit(j);
                    rows[0][j] = x[0].into();
                    for (row, letter) in rows[1..].iter_mut().zip(&word) {
                        x = mul(&x, letter);
                        row[j] = x[0].into();
                    }
                    eighths[j] = mul(&x, c);
                }
                let volume = morph::determinant_in_place(&mut rows).unwrap().abs();
                let ab = mul(&a, b);
                let (left, right) = (mul(&ab, c), mul(&a, &mul(b, c)));
                let associator: Oct = std::array::from_fn(|i| left[i] - right[i]);
                let square = dot(&associator, &associator);
                let (na, nb, nc) = (dot(&a, &a), dot(b, b), dot(c, c));
                assert_eq!(
                    16 * volume,
                    na.pow(6) * nb.pow(2) * square.pow(2),
                    "{a:?} {b:?} {c:?}"
                );
                let g = na * nb - dot(&a, b).pow(2);
                assert_eq!(
                    square * g,
                    4 * gram(&[unit(0), a, *b, ab, *c]),
                    "{a:?} {b:?} {c:?}"
                );
                if na * nb * nc == 1 {
                    let frame = [a, *b, ab].iter().all(|v| dot(v, c) == 0) && dot(&a, b) == 0;
                    assert_eq!(volume == 1, frame, "{a:?} {b:?} {c:?}");
                }
                // The seven steps act as x(ucu); the eighth gives −N(u)N(c)x iff c ⊥ u.
                let u = mul(&ab, &a);
                let scale = i64::try_from(dot(&u, &u) * nc).unwrap();
                let closes = dot(&u, c) == 0;
                let negated = (0..8).all(|j| eighths[j] == unit(j).map(|v| -scale * v));
                assert_eq!(negated, closes, "{a:?} {b:?} {c:?}");
                seen[usize::from(volume != 0)][usize::from(closes)] = true;
            }
        }
    }
    // Full rank and closure are independent: every combination occurs.
    assert_eq!(seen, [[true; 2]; 2]);
}

// Clear the word's denominator B²C on each independent input axis.
#[cfg(test)]
fn check_scan_spectrum(
    a: Oct,
    (b, nb): (Oct, i64),
    (c, nc): (Oct, i64),
    m: Oct,
) -> (i128, i128, i128) {
    use std::array::from_fn;

    fn dot(x: &Oct, y: &Oct) -> i128 {
        x.iter().zip(y).map(|(&p, &q)| i128::from(p * q)).sum()
    }

    let scale = nb * nb * nc;
    let mut rows = [[0; 8]; 8];
    for j in 0..8 {
        let mut x = unit(j);
        let mut remaining = scale;
        rows[0][j] = m[j] * remaining;
        let word = [(a, 1), (b, nb), (a, 1), (c, nc), (a, 1), (b, nb), (a, 1)];
        for (row, (letter, den)) in rows[1..].iter_mut().zip(word) {
            x = mul(&x, &letter);
            remaining /= den;
            row[j] = i64::try_from(dot(&x, &m)).unwrap() * remaining;
        }
    }
    // The Gram matrix of the normalized probe, multiplied by d.
    let n = dot(&m, &m);
    let d = n * i128::from(scale);
    let gram = rows.map(|x| {
        rows.map(|y| {
            let z = dot(&x, &y);
            assert_eq!(z % i128::from(scale), 0);
            z / i128::from(scale)
        })
    });
    let u = mul(&mul(&a, &b), &a);
    let t = dot(&a, &b) * i128::from(nb * nc) * n;
    let h = dot(&u, &c) * i128::from(nb) * n;
    let th = dot(&a, &b) * dot(&u, &c) * n;
    let w = dot(&a, &c) * i128::from(nb * nb) * n + th;
    let mu = gram[0][5];
    let k = [
        [0, mu, w, 0],
        [-mu, 0, 0, w],
        [-w, 0, 0, -mu],
        [0, -w, mu, 0],
    ];
    for i in 0..4 {
        for j in 0..4 {
            let swap = i128::from(i ^ j == 2);
            let diag = i128::from(i == j);
            assert_eq!(gram[i][j], d * diag - t * swap);
            assert_eq!(gram[4 + i][4 + j], gram[i][j]);
            assert_eq!(gram[i][4 + j], -h * diag + th * swap + k[i][j]);
        }
    }
    let mut letters = [a, b, c].map(|x| [a, b, c].map(|y| dot(&x, &y)));
    let delta = morph::determinant_in_place(&mut letters).unwrap();
    let g = delta * (n * i128::from(nb)).pow(2) - mu * mu;
    assert!(g >= 0 && g <= (d - th.abs()).pow(2));

    // Compare traces of powers 1..8, enough for the monic polynomial.
    // Each quadratic gives p₀ = 2, p₁ = trace, pₖ₊₂ = trace·pₖ₊₁ − g·pₖ.
    let mut power = gram;
    let mut pairs = [d + th, d - th].map(|x| (2 * x, 2, 2 * x));
    for degree in 1..=8 {
        let trace: i128 = (0..8).map(|i| power[i][i]).sum();
        assert_eq!(trace, 2 * (pairs[0].2 + pairs[1].2), "power {degree}");
        if degree < 8 {
            power = power.map(|row| from_fn(|j| (0..8).map(|i| row[i] * gram[i][j]).sum()));
            for (sum, prev, now) in &mut pairs {
                (*prev, *now) = (*now, *sum * *now - g * *prev);
            }
        }
    }
    (g, th, d)
}

#[test]
fn ordinary_gray_scan_spectrum_separates_volume_from_worst_gain() {
    let real = unit(0);
    for i in 1..8 {
        for j in i + 1..8 {
            for k in j + 1..8 {
                check_scan_spectrum(unit(i), (unit(j), 1), (unit(k), 1), real);
            }
        }
    }
    let a = unit(1);
    check_scan_spectrum(a, (a, 1), (unit(3), 1), real);
    let b = [0, 3, 4, 0, 0, 0, 0, 0];
    // Same g, both sharp endpoints and a strict interior case.
    for (v, c, den, coupling) in [
        ("e4", [0, 0, 0, 4, 3, 0, 0, 0], 5, 0),
        ("e2", [0, 0, 3, 4, 0, 0, 0, 0], 5, 36),
        ("u", [0, -9, 12, 20, 0, 0, 0, 0], 25, 45),
    ] {
        let (g, th, d) = check_scan_spectrum(a, (b, 5), (c, den), real);
        assert_eq!(625 * g, 256 * d * d);
        assert_eq!(125 * th, coupling * d);
        assert_eq!((d - th.abs()).pow(2) == g, v == "u");
        // All decisions above are integral. Round only the displayed gains.
        let p = d + th.abs();
        let root = (g as f64).sqrt();
        let kappa = (p as f64 + ((p * p - g) as f64).sqrt()) / root;
        let gain = (kappa * d as f64 / root).sqrt();
        let error = (8 * d * d) as f64 / g as f64;
        println!("v={v}: squared error {error}, worst gain {gain:.2}, condition {kappa:.3}");
        // Polarization covers the Gram blocks for every probe on these triples.
        for i in 0..8 {
            for j in i..8 {
                let mut m = unit(i);
                m[j] = 1;
                check_scan_spectrum(a, (b, 5), (c, den), m);
            }
        }
    }
    // Θ fixes 1 and negates e₃. Normalize the two components separately.
    let rescue = [(1, 0), (2, 1), (1, 1)].map(|(x, y)| {
        let m = [x, 0, 0, y, 0, 0, 0, 0];
        let (g, _, d) = check_scan_spectrum(a, (unit(2), 1), (unit(4), 1), m);
        assert_eq!(25 * g % (d * d), 0);
        25 * g / (d * d)
    });
    assert_eq!(rescue, [0, 16, 25]);
    println!("Fixed e1,e2,e4: probes along 1, 2+e3, 1+e3 give 25g = {rescue:?}");
}

#[cfg(test)]
fn ordinary_scan(a: Oct, b: Oct, c: Oct, m: Oct) -> [Oct; 8] {
    let mut rows = [[0; 8]; 8];
    for j in 0..8 {
        let mut x = unit(j);
        rows[0][j] = m[j];
        for (row, letter) in rows[1..].iter_mut().zip([a, b, a, c, a, b, a]) {
            x = mul(&x, &letter);
            row[j] = x.iter().zip(&m).map(|(p, q)| p * q).sum();
        }
    }
    rows
}

#[test]
fn sparse_unit_reads_tie_at_equal_cost_until_one_read_is_lost() {
    let (a, b, c) = (unit(1), unit(2), unit(4));
    let probes = [
        ordinary_scan(a, b, c, unit(0)),
        ordinary_scan(a, b, c, unit(3)),
    ];
    let axes = std::array::from_fn::<_, 8, _>(|t| {
        probes.map(|rows| {
            let axis = rows[t].iter().position(|&entry| entry != 0).unwrap();
            // Then TᵀT is diagonal, with observation counts as eigenvalues.
            assert_eq!(rows[t], unit(axis).map(|n| n * rows[t][axis].signum()));
            axis
        })
    });
    let score = |mask: usize| {
        let mut counts = [0; 8];
        for (t, pair) in axes.iter().enumerate() {
            counts[pair[mask >> t & 1]] += 1;
        }
        (
            counts.iter().filter(|&&count| count > 0).count(),
            *counts.iter().min().unwrap(),
        )
    };
    assert_eq!(score(0), (4, 0));
    assert_eq!((0..256).filter(|&mask| score(mask) == (8, 1)).count(), 16);

    let mut seen = [false; 8];
    let mut greedy = 0;
    for (t, &[first, second]) in axes.iter().enumerate() {
        let pick = usize::from(seen[first] && !seen[second]);
        seen[axes[t][pick]] = true;
        greedy |= pick << t;
    }
    assert_eq!(score(greedy), (8, 1));
    let split = 0b1111_0000;
    assert_eq!(score(split), (8, 1));
    let read = |mask: usize, t: usize, x: &Oct| -> i64 {
        probes[mask >> t & 1][t]
            .iter()
            .zip(x)
            .map(|(p, q)| p * q)
            .sum()
    };
    let tape = |mask, x: Oct| -> Oct { std::array::from_fn(|t| read(mask, t, &x)) };
    // Select between two optimal schedules after the first, common read.
    let adaptive = |x: Oct| {
        let first = read(0, 0, &x);
        split ^ (if first > 0 { (1 << 1) | (1 << 4) } else { 0 })
    };
    for first in [-1, 0, 1] {
        let x = unit(0).map(|entry| entry * first);
        let mask = adaptive(x);
        assert_eq!(mask & 1, 0);
        assert_eq!(score(mask), (8, 1));
        assert_eq!(read(mask, 0, &x), first);
    }

    let zero = tape(split, [0; 8]);
    let one = tape(split, unit(0));
    assert_eq!(one, unit(0));
    assert_eq!(zero[1..], one[1..]);
    let round = |v: Oct| v.map(|n| (n as f64 / 2.0).round_ties_even() as i64);
    assert_eq!(round(zero), round(one));
    assert_ne!(round(zero), round(tape(split, unit(0).map(|e| 2 * e))));
}

/// Θ = R_a R_b R_c is the Hopf gamma of the third letter: TᵀT = N(m)I + ⟨m,Θm⟩Θ.
/// Every letter commutes with Θ, so no word of them reaches the empty side
/// of a blind probe; a retained transverse letter d supplies u = −m₅ of the
/// old scan, and four switched rows read orthogonally.
#[test]
fn ordinary_gray_scan_blind_half_needs_a_remembered_direction() {
    let dot = |x: &Oct, y: &Oct| -> i64 { x.iter().zip(y).map(|(&p, &q)| p * q).sum() };
    let right = |letter: Oct| -> Action { std::array::from_fn(|j| mul(&unit(j), &letter)) };
    let apply = |m: &Action, x: &Oct| -> Oct {
        std::array::from_fn(|i| m.iter().zip(x).map(|(column, &v)| column[i] * v).sum())
    };
    let compose = |p: &Action, q: &Action| -> Action { q.map(|column| apply(p, &column)) };
    // Gram of the rows pulled back by the actual right steps.
    let gram = |rows: &[Oct; 8]| -> [[i64; 8]; 8] {
        std::array::from_fn(|i| std::array::from_fn(|j| rows.iter().map(|r| r[i] * r[j]).sum()))
    };
    let (a, b, c) = (unit(1), unit(2), unit(4));
    let (ra, rb, rc) = (right(a), right(b), right(c));
    let gamma = |d: Oct| compose(&compose(&ra, &rb), &right(d));
    let theta = gamma(c);
    assert_eq!(compose(&theta, &theta), std::array::from_fn(unit));
    for r in [ra, rb, rc] {
        assert_eq!(compose(&r, &theta), compose(&theta, &r));
    }
    // TᵀT = N(m)I + νΘ with ν = ⟨m,Θm⟩, on a generic and on a blind probe.
    for m in [[1, -2, 3, 0, 5, 0, -7, 1], unit(0)] {
        let (n, nu) = (dot(&m, &m), dot(&m, &apply(&theta, &m)));
        let t = gram(&ordinary_scan(a, b, c, m));
        for i in 0..8 {
            for j in 0..8 {
                assert_eq!(t[i][j], n * i64::from(i == j) + nu * theta[j][i]);
            }
        }
    }
    // Any history of the letters keeps the energy on each side of Θ.
    let mut x = [1, -2, 3, 0, 5, 0, -7, 1];
    let split = |x: &Oct| dot(x, &apply(&theta, x));
    let start = (dot(&x, &x), split(&x));
    for letter in [a, c, b, b, c.map(|v| -v), a, c, a, b] {
        x = mul(&x, &letter);
        assert_eq!((dot(&x, &x), split(&x)), start);
    }
    // The real probe is blind: Θ fixes 1, so the scan has rank four.
    let m = unit(0);
    assert_eq!(apply(&theta, &m), m);
    let blind = ordinary_scan(a, b, c, m);
    for d in [unit(3), unit(5), unit(6), unit(7)] {
        // An old scan with third letter d ⊥ a, b, c already read u = Γ_d m.
        let u = apply(&gamma(d), &m);
        assert_eq!(ordinary_scan(a, b, d, m)[5], u.map(|v| -v));
        assert_eq!(apply(&theta, &u), u.map(|v| -v));
        assert!(blind.iter().all(|row| dot(row, &u) == 0));
        // Keep rows 0–3, read rows 4–7 with u: the eight rows are orthonormal.
        let mut switched = blind;
        switched[4..].copy_from_slice(&ordinary_scan(a, b, c, u)[4..]);
        assert_eq!(gram(&switched), std::array::from_fn(unit));
    }
}

#[cfg(test)]
mod trace {
    use super::*;
    use std::array::from_fn;

    fn word(mask: u8) -> Action {
        let mut action = from_fn(unit);
        for i in (1..8).rev().filter(|i| mask & (1 << (i - 1)) != 0) {
            action = action.map(|column| mul(&unit(i), &column));
        }
        action
    }

    // Eight times the normalized trace pairing.
    fn dot(a: &Action, b: &Action) -> i64 {
        a.as_flattened()
            .iter()
            .zip(b.as_flattened())
            .map(|(x, y)| x * y)
            .sum()
    }

    #[test]
    fn products_through_three_axes_span_the_external_matrix_frame() {
        let mut frame = Vec::new();
        for mask in (0_u8..128).filter(|m| m.count_ones() <= 3) {
            let action = word(mask);
            assert_eq!(dot(&action, &action), 8);
            assert!(frame.iter().all(|other| dot(&action, other) == 0));
            frame.push(action);
        }
        assert_eq!(frame.len(), 64);
    }

    #[derive(Debug, PartialEq)]
    enum Obstruction {
        ThirdGrade,
        NotSimple,
        OutsidePlane,
    }

    // Factor an observed matrix as L_a L_b / denominator. Read the
    // coordinates of 8M, so even a single nonzero entry is exact.
    fn factor(matrix: &Action) -> Result<(Oct, Oct, i64), Obstruction> {
        let mut linear = [0; 8];
        let mut plane = [[0; 8]; 8];
        for mask in (0_u8..128).filter(|m| m.count_ones() <= 3) {
            let value = dot(matrix, &word(mask));
            if value == 0 {
                continue;
            }
            match mask.count_ones() {
                0 => linear[0] = value,
                1 => linear[mask.trailing_zeros() as usize + 1] = value,
                2 => {
                    let i = mask.trailing_zeros() as usize + 1;
                    let j = 8 - mask.leading_zeros() as usize;
                    plane[i][j] = value;
                    plane[j][i] = -value;
                }
                _ => return Err(Obstruction::ThirdGrade),
            }
        }
        let Some(&row) = plane.iter().find(|r| **r != [0; 8]) else {
            return Ok((unit(0), linear, 8));
        };

        // A nonzero contraction of a simple bivector spans its plane
        // together with its next contraction. Test the wedge identity
        // there first, then with the observed vector instead.
        let contract = |u: Oct| {
            let d = u.iter().map(|x| x * x).sum::<i64>();
            let v: Oct = from_fn(|j| u.iter().zip(&plane).map(|(x, r)| x * r[j]).sum());
            for i in 1..8 {
                for j in i + 1..8 {
                    if u[i] * v[j] - u[j] * v[i] != d * plane[i][j] {
                        return None;
                    }
                }
            }
            Some((v, d))
        };
        let (mut v, mut d) = contract(row).ok_or(Obstruction::NotSimple)?;
        let q = linear[0];
        linear[0] = 0;
        let u = if linear == [0; 8] {
            row
        } else {
            (v, d) = contract(linear).ok_or(Obstruction::OutsidePlane)?;
            v[0] = d;
            linear
        };
        for i in 1..8 {
            v[i] -= q * u[i];
        }
        Ok((u, v, 8 * d))
    }

    #[test]
    fn recover_two_left_steps_from_columns_and_price_the_unit_fit() {
        let mixed = [1, -2, 3, 0, 5, 0, -7, 1];
        let pure = [0, 1, -1, 2, 0, 1, 0, -3];
        for (a, b) in [
            (mixed, [3, 0, 1, -2, 0, 4, 1, 0]),
            (pure, [0, 2, 0, 3, 0, 0, 0, 1]),
            (unit(1), unit(2)),
            (mixed, mixed),
            (unit(0), pure),
            ([0; 8], pure),
        ] {
            let matrix = left(&b).map(|x| mul(&a, &x));
            let (u, v, d) = factor(&matrix).unwrap();
            assert_eq!(
                left(&v).map(|x| mul(&u, &x)),
                matrix.map(|x| x.map(|t| d * t))
            );
            let best = from_fn(|i| dot(&matrix, &left(&unit(i))) / 8);
            let loss = |fit: Oct| {
                let single = left(&fit);
                dot(&matrix, &matrix) + dot(&single, &single) - 2 * dot(&matrix, &single)
            };
            assert_eq!(loss(matrix[0]), 2 * loss(best));
            if (a, b) == (unit(1), unit(2)) {
                assert_eq!((best, loss(best)), ([0; 8], 8));
            }
        }
    }

    #[test]
    fn each_obstruction_alone_excludes_two_left_steps() {
        let sum = |x, y| {
            let (a, b) = (word(x), word(y));
            from_fn(|i| from_fn(|j| a[i][j] + b[i][j]))
        };
        assert_eq!(factor(&word(0b111)), Err(Obstruction::ThirdGrade));
        assert_eq!(factor(&sum(0b11, 0b1100)), Err(Obstruction::NotSimple));
        assert_eq!(factor(&sum(0b11, 0b100)), Err(Obstruction::OutsidePlane));
    }

    #[test]
    fn nearest_two_steps_keep_one_rotation_block_not_one_coordinate() {
        let mixture = |terms: &[(i64, u8)]| {
            let mut matrix = [[0; 8]; 8];
            for &(scale, mask) in terms {
                for (column, source) in matrix.iter_mut().zip(word(mask)) {
                    for (value, coefficient) in column.iter_mut().zip(source) {
                        *value += scale * coefficient;
                    }
                }
            }
            matrix
        };
        let check = |observed: &Action, fit: Action, loss: i64| {
            let (a, b, d) = factor(&fit).unwrap();
            assert_eq!(left(&b).map(|x| mul(&a, &x)), fit.map(|x| x.map(|v| d * v)));
            assert_eq!(dot(observed, &fit), dot(&fit, &fit));
            assert_eq!(dot(observed, observed) - dot(&fit, &fit), 8 * loss);
        };
        // (3e₀ − 4e₂) ∧ e₁ has length five, beating the disjoint block of two.
        let noisy = mixture(&[(3, 1), (4, 3), (2, 0b1100), (6, 0b1110000)]);
        check(&noisy, mixture(&[(3, 1), (4, 3)]), 40);

        // C = 2(e₀ ∧ e₁ + e₂ ∧ e₃). Represent x ∧ Jx directly as
        // L_x L_{-conj(Jx)} for |x|² = 2, identifying e₀ with the unit.
        let tied = mixture(&[(2, 1), (2, 6)]);
        let block = |[a, b, c, d]: [i64; 4]| {
            let x = [a, b, c, d, 0, 0, 0, 0];
            let y = [b, a, -d, c, 0, 0, 0, 0];
            left(&y).map(|v| mul(&x, &v))
        };
        let first = mixture(&[(2, 1)]);
        let last = mixture(&[(2, 6)]);
        let diagonal = block([1, 0, 1, 0]);
        let opposite = block([1, 0, -1, 0]);
        let imaginary = block([1, 0, 0, 1]);
        assert_eq!(block([0, 1, 0, 1]), diagonal); // same complex line
        for fit in [first, last, diagonal, opposite, imaginary] {
            check(&tied, fit, 4);
        }
        let distance = |x: &Action, y: &Action| dot(x, x) + dot(y, y) - 2 * dot(x, y);
        assert_eq!(distance(&diagonal, &opposite), 8 * 8);
        assert_eq!(distance(&diagonal, &first), 8 * 4);
        assert_eq!(distance(&diagonal, &imaginary), 8 * 4);

        // Increase only the diagonal block: the old orthogonal mate loses.
        let biased = from_fn(|i| from_fn(|j| tied[i][j] + diagonal[i][j]));
        let winner = diagonal.map(|x| x.map(|t| 2 * t));
        check(&biased, winner, 4);
        assert_eq!(distance(&biased, &opposite), 8 * 16);

        let scalar_and_noise = mixture(&[(2, 0), (-3, 7)]);
        check(&scalar_and_noise, mixture(&[(2, 0)]), 9);
    }
}
