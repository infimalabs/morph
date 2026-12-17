use super::{
    NULL_ROOT, Poly, apply, cartan, characteristic, coxeter, coxeter_element, det, dot, product,
};

/// Marked end first, followed by the four middle vectors in U ⊕ A₂ order.
fn shared_basis() -> Vec<Poly> {
    let unit = |i: usize| (0..12).map(|j| i128::from(i == j)).collect::<Poly>();
    let mut d = vec![0; 12];
    d[..8].copy_from_slice(&NULL_ROOT[..8]);
    d[11] = NULL_ROOT[9];
    let mut partner = d.iter().map(|v| -v).collect::<Poly>();
    partner[8] -= 1;
    let mut root = unit(9);
    for (a, b) in root.iter_mut().zip(&d) {
        *a -= b;
    }
    (0..7)
        .chain([11])
        .map(unit)
        .chain([d, partner, root, unit(10)])
        .collect()
}

#[test]
fn shared_middle_has_a_hyperbolic_plane_and_an_a2_plane() {
    let g = cartan(12);
    let basis = shared_basis();
    assert_eq!(det(basis.clone()).abs(), 1);
    let middle = [
        vec![0, 1, 0, 0],
        vec![1, 0, 0, 0],
        vec![0, 0, 2, -1],
        vec![0, 0, -1, 2],
    ];
    assert_eq!(det(middle.clone()), -3);
    let e8 = cartan(8);
    for (j, b) in basis.iter().enumerate() {
        let gb = apply(&g, b);
        for (i, a) in basis.iter().enumerate() {
            let expected = match (i < 8, j < 8) {
                (true, true) => e8[i][j],
                (false, false) => middle[i - 8][j - 8],
                _ => 0,
            };
            assert_eq!(dot(a, &gb), expected);
        }
    }
    // A concrete one-lap readout: tick each port separately, then add the four
    // middle pairings. This is a chosen coupling, not an intrinsic transfer.
    let c = coxeter_element(&g);
    let read = |v: &[i128]| {
        let gc = apply(&g, &apply(&c, v));
        basis[8..].iter().map(|b| dot(b, &gc)).collect::<Poly>()
    };
    let mut visible = false;
    for b in &basis[..8] {
        let single = read(b);
        visible |= single.iter().any(|&a| a != 0);
        assert_eq!(
            read(&b.iter().map(|a| 2 * a).collect::<Poly>()),
            single.iter().map(|a| 2 * a).collect::<Poly>()
        );
        assert_eq!(
            read(&b.iter().map(|a| -a).collect::<Poly>()),
            single.iter().map(|a| -a).collect::<Poly>()
        );
    }
    assert!(visible);
}

#[test]
fn shared_middle_simultaneous_writers_keep_the_face_regular() {
    let g = cartan(12);
    let basis = shared_basis();
    let (d, e, b, a) = (&basis[8], &basis[9], &basis[10], &basis[11]);
    let pair = |x: &[i128], y: &[i128]| dot(x, &apply(&g, y));
    // The two actors flip null coefficients separately. The third reflects
    // in the A₂ tip. Pull all three updates from the same pre-state.
    let writers = [(e, d, 2), (d, e, 2), (a, a, 1)];
    let batch = |mask: u8, x: &[i128]| {
        let paired = apply(&g, x);
        let mut y = x.to_vec();
        for (i, (read, direction, scale)) in writers.into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                let change = scale * dot(read, &paired);
                for (value, component) in y.iter_mut().zip(direction) {
                    *value -= change * component;
                }
            }
        }
        y
    };
    let face = |x: &[i128]| {
        let paired = apply(&g, x);
        basis[..8]
            .iter()
            .map(|row| dot(row, &paired))
            .collect::<Poly>()
    };
    let centres = |x: &[i128]| {
        let paired = apply(&g, x);
        [e, d, a].map(|row| dot(row, &paired))
    };
    let x: Poly = (0..12)
        .map(|i| basis[0][i] + d[i] + 2 * e[i] + a[i])
        .collect();
    let states: [Poly; 8] = std::array::from_fn(|mask| batch(mask as u8, &x));
    let readings = states.each_ref().map(|state| centres(state));
    let kept = face(&x);
    assert_eq!(readings[0], [1, 2, 2]);
    assert_eq!(pair(&x, &x), 8);
    for (mask, y) in states.iter().enumerate() {
        assert_eq!(face(y), kept);
        // Every face pairing is blind, but the squared norm detects either
        // unpaired null flip; it reports neither actor's individual bit.
        assert_eq!(
            pair(y, y),
            if (mask & 1 != 0) == (mask & 2 != 0) {
                8
            } else {
                0
            }
        );
        for (i, value) in readings[mask].into_iter().enumerate() {
            // For each centre and every batch: singleton distinguishing set
            // {i}, two undetectable actors. No new action follows from silence.
            for j in 0..3 {
                assert_eq!(readings[mask ^ (1 << j)][i] != value, i == j);
            }
        }
    }
    assert_eq!(readings[7], [-1, -2, -2]);
    for order in [
        [1, 2, 4],
        [1, 4, 2],
        [2, 1, 4],
        [2, 4, 1],
        [4, 1, 2],
        [4, 2, 1],
    ] {
        let serial = order
            .into_iter()
            .fold(x.clone(), |state, bit| batch(bit, &state));
        assert_eq!(serial, states[7]);
    }

    // The combined map is an isometry on the entire marked lattice, not just
    // an accidental equality of one state's squared norm.
    let moved: Vec<_> = basis.iter().map(|state| batch(7, state)).collect();
    for i in 0..12 {
        assert_eq!(batch(7, &moved[i]), basis[i]);
        for j in 0..12 {
            assert_eq!(pair(&moved[i], &moved[j]), pair(&basis[i], &basis[j]));
        }
    }
    let native = coxeter_element(&g);
    let columns: Vec<_> = (0..12)
        .map(|j| batch(7, &(0..12).map(|i| i128::from(i == j)).collect::<Poly>()))
        .collect();
    let change: Vec<Poly> = (0..12)
        .map(|i| columns.iter().map(|v| v[i]).collect())
        .collect();
    let rebased = product(&change, &product(&native, &change));
    assert_eq!(characteristic(&rebased), coxeter(12));
    assert_ne!(face(&apply(&native, &x)), face(&apply(&native, &states[7])));

    // An overlapping A₂ reflection is not another independent writer.
    // Keep the two literal event orders; do not label either result atomic.
    let conflict: Poly = x.iter().zip(b).map(|(v, root)| v + root).collect();
    let reflect_b = |v: &[i128]| {
        let along = pair(b, v);
        v.iter()
            .zip(b)
            .map(|(x, z)| x - along * z)
            .collect::<Poly>()
    };
    let a_then_b = reflect_b(&batch(4, &conflict));
    let b_then_a = batch(4, &reflect_b(&conflict));
    assert_eq!(face(&a_then_b), face(&b_then_a));
    assert_eq!(pair(&a_then_b, &a_then_b), pair(&b_then_a, &b_then_a));
    assert_eq!([centres(&a_then_b)[2], centres(&b_then_a)[2]], [1, -2]);
}

/// Both ends write against the same packet. Their middle deltas add; neither
/// actor gets to read an intermediate state. The three taps read at commit.
#[test]
fn shared_middle_joint_edits_at_three_centres() {
    use morph::experimental::shared_middle::Relay;
    use std::collections::BTreeMap;

    let g = cartan(8);
    let square = |state: Relay| {
        let [u, v, c, d] = state.middle.map(i128::from);
        let end = |e: [i64; 8]| {
            let x = e.map(i128::from);
            dot(&x, &apply(&g, &x))
        };
        end(state.left) + end(state.right) + 2 * (u * v + c * c - c * d + d * d)
    };
    let batch = |[a, h, b, k]: [i64; 4]| {
        let mut state = Relay {
            middle: [1, -2, 0, 0],
            ..Relay::default()
        };
        // Both ends start at simple root 0. Roots 0 and 2 are orthogonal.
        // Replacing (1,0) with (x,y) changes its square by 2(x²+y²−1).
        state.left[0] = a;
        state.left[2] = h;
        state.right[0] = b;
        state.right[2] = k;
        state.middle[1] += (1 - a * a - h * h) + (1 - b * b - k * k);
        assert_eq!(square(state), 0);
        let next = state.round().unwrap();
        assert_eq!(square(next), 0);
        assert_eq!(next.undo(), Some(state));
        state
    };
    let taps = |s: Relay| [s.left[7] - s.left[0], s.middle[1], s.right[0]];
    let quiet = taps(batch([1, 0, 1, 0]));
    for (edit, expected) in [
        ([-1, 0, -1, 0], [true, false, true]),
        ([1, 1, 1, 1], [false, true, false]),
        ([-1, 1, 1, 1], [true, true, false]),
    ] {
        let read = taps(batch(edit));
        let detected = std::array::from_fn(|i| read[i] != quiet[i]);
        assert_eq!(detected, expected);
        println!(
            "{edit:?}: left, middle, right = {:?}",
            detected.map(|d| if d { "detected" } else { "blind" })
        );
    }

    let mut classes = BTreeMap::new();
    for a in -1..=1 {
        for h in -1..=1 {
            for b in -1..=1 {
                for k in -1..=1 {
                    let edit = [a, h, b, k];
                    classes
                        .entry(taps(batch(edit)))
                        .or_insert_with(Vec::new)
                        .push(edit);
                }
            }
        }
    }
    // At fixed visible ends the middle sees h²+k², not the signs or owners.
    assert_eq!(classes.len(), 27);
    let examples = &classes[&[-1, -4, 1]];
    assert!(examples.contains(&[1, 1, 1, 1]) && examples.contains(&[1, -1, 1, 1]));
    assert_ne!(batch([1, 1, 1, 1]), batch([1, -1, 1, 1]));
    println!("81 joint edits, 27 observed triples; {examples:?} all give [-1, -4, 1]");
}

#[test]
fn shared_middle_separates_amplitude_energy_and_integrality() {
    let g = cartan(8);
    let x = [1, -2, 0, 1, 0, 0, 2, 1];
    let norm = |v: &[i128]| dot(v, &apply(&g, v));
    let zero = [0; 8];
    let twice = x.map(|a| 2 * a);
    for (y, common, difference, integral) in [
        (x, twice, zero, true),
        (x.map(|a| -a), zero, twice, true),
        (zero, x, x, false),
        (
            [1, 0, 0, 1, 0, 0, 2, 1],
            [2, -2, 0, 2, 0, 0, 4, 2],
            [0, -2, 0, 0, 0, 0, 0, 0],
            true,
        ),
    ] {
        // Store twice each component, including when the halves aren't lattice points.
        for i in 0..8 {
            assert_eq!((x[i] + y[i], x[i] - y[i]), (common[i], difference[i]));
            assert_eq!(
                (common[i] + difference[i], common[i] - difference[i]),
                (2 * x[i], 2 * y[i])
            );
        }
        assert_eq!(
            common.iter().chain(&difference).all(|v| v % 2 == 0),
            integral
        );
        assert_eq!(norm(&common) + norm(&difference), 2 * (norm(&x) + norm(&y)));
        if y == zero {
            assert_eq!(norm(&common), norm(&x));
        } // single common copy has 1/4 of norm² after halving
    }
}

#[test]
fn shared_middle_relay_recovers_the_sender_at_round_eight() {
    use morph::experimental::shared_middle::Relay;

    let basis = shared_basis();
    let lap = coxeter_element(&cartan(12));
    let delta = &basis[8];
    let pass = |end: &mut [i128; 8], middle: &mut [i128; 4]| {
        let mut native = [0; 12];
        for (&coefficient, b) in end.iter().chain(middle.iter()).zip(&basis) {
            for (slot, &entry) in native.iter_mut().zip(b) {
                *slot += coefficient * entry;
            }
        }
        let v = apply(&lap, &native);
        // In native coordinates the coefficient of δ is v[7]. Remove its
        // marked components, then undo the triangular middle basis change.
        for (slot, i) in end.iter_mut().zip((0..7).chain([11])) {
            *slot = v[i] - v[7] * delta[i];
        }
        *middle = [v[7] - v[8] + v[9], -v[8], v[9], v[10]];
    };
    // Check the fixed-size implementation against the independent integer
    // reflection matrix in the native chart, including nonzero middle inputs.
    for j in 0..20 {
        let mut state = Relay::default();
        *state
            .left
            .iter_mut()
            .chain(&mut state.middle)
            .chain(&mut state.right)
            .nth(j)
            .unwrap() = 1;
        let mut l = state.left.map(i128::from);
        let mut m = state.middle.map(i128::from);
        let mut r = state.right.map(i128::from);
        pass(&mut l, &mut m);
        if j < 8 {
            assert_eq!(m, [i128::from(j == 6), 0, 0, 0]);
        }
        pass(&mut r, &mut m);
        let next = state.round().unwrap();
        assert_eq!(
            (
                next.left.map(i128::from),
                next.middle.map(i128::from),
                next.right.map(i128::from)
            ),
            (l, m, r)
        );
        assert_eq!(next.undo(), Some(state));
    }
    let pulse = [-1, -3, -5, -4, -3, -2, -1, -3];
    let mut snapshots = vec![vec![vec![0; 8]; 8]; 8];
    let mut history = vec![vec![0; 8]; 8];
    for j in 0..8 {
        let mut state = Relay::default();
        state.left[j] = 1;
        let (mut isolated_right, mut isolated_middle) = ([0; 8], [0; 4]);
        for (t, snapshot) in snapshots.iter_mut().enumerate() {
            state = state.round().unwrap();
            let right = state.right.map(i128::from);
            if t == 0 || (j == 0 && t <= 6) {
                assert_eq!(right, if j == 6 || t == 6 { pulse } else { [0; 8] });
            }
            pass(&mut isolated_right, &mut isolated_middle);
            assert_eq!(isolated_right, [0; 8]);
            for (row, value) in snapshot.iter_mut().zip(right) {
                row[j] = value;
            }
            history[t][j] = right[0];
        }
    }
    // Right before left: the receiver misses the pulse in round one.
    let (mut left, mut middle, mut right) = ([0; 8], [0; 4], [0; 8]);
    left[6] = 1;
    pass(&mut right, &mut middle);
    pass(&mut left, &mut middle);
    assert_eq!((right, middle), ([0; 8], [1, 0, 0, 0]));
    pass(&mut right, &mut middle);
    assert_eq!(right, pulse);

    assert_eq!(
        snapshots.into_iter().map(det).collect::<Poly>(),
        [0, 0, 0, 0, 0, 0, 0, 1]
    );
    assert_eq!(det(history), 1);
}

#[test]
fn shared_middle_adjoint_calibrates_the_sender() {
    use morph::experimental::shared_middle::Relay;

    let h = cartan(8);
    let start = Relay {
        left: [3, -1, 4, -1, 5, -9, 2, 6],
        middle: [2, -3, 1, 4],
        right: [0, 2, -1, 3, 1, 0, -2, 1],
    };
    let mut baseline = start;
    let mut senders = [start; 8];
    let mut probes = [Relay::default(); 8];
    for i in 0..8 {
        senders[i].left[i] += 1;
        probes[i].right[i] = 1;
    }
    for k in 1..=8 {
        baseline = baseline.round().unwrap();
        let forward = senders.each_mut().map(|s| {
            *s = s.round().unwrap();
            let delta: [i128; 8] =
                std::array::from_fn(|j| i128::from(s.right[j] - baseline.right[j]));
            apply(&h, &delta)
        });
        // Row j is the left displacement from undoing receiver probe e_j.
        let pulls = probes.each_mut().map(|p| {
            *p = p.undo().unwrap();
            p.left.map(i128::from).to_vec()
        });
        for (j, pull) in pulls.iter().enumerate() {
            let slopes = apply(&h, pull);
            for (i, change) in forward.iter().enumerate() {
                assert_eq!(slopes[i], change[j], "round {k}, control {i}, probe {j}");
            }
        }
        assert_eq!(det(pulls), i128::from(k == 8));
        if k == 1 {
            // Raw coefficients predict neither the pairing nor each other.
            assert_eq!(senders[6].right[0] - baseline.right[0], -1);
            assert_eq!(probes[0].left[6], 2);
            assert_eq!(forward[6][0], 1);
        }
    }

    let unwind = |mut s: Relay| {
        for _ in 0..8 {
            s = s.undo().unwrap();
        }
        s
    };
    assert_eq!(unwind(baseline), start);
    let local_change = |s| {
        let left = unwind(s).left;
        std::array::from_fn(|i| left[i] - start.left[i])
    };
    let edit = [0, -1, 1, -1, 2, -1, 1, 0];
    let mut right_write = baseline;
    for (v, d) in right_write.right.iter_mut().zip(edit) {
        *v += d;
    }
    let isolated = unwind(Relay {
        right: edit,
        ..Relay::default()
    });
    assert_eq!(local_change(right_write), isolated.left);

    let mut middle_write = baseline;
    middle_write.middle[3] += 1;
    assert_eq!(local_change(middle_write), isolated.left);
    assert_eq!(isolated.left[0], -106);
}

#[test]
fn shared_middle_return_tape_recovers_both_edits() {
    use morph::determinant_in_place;
    use morph::experimental::shared_middle::Relay;

    // Columns are the eight right edits followed by the four middle edits.
    let mut basis: [Relay; 12] = std::array::from_fn(|j| {
        let mut r = Relay::default();
        if j < 8 {
            r.right[j] = 1;
        } else {
            r.middle[j - 8] = 1;
        }
        r
    });
    let tap = |l: [i64; 8]| i128::from(l[7]) - i128::from(l[0]);
    let mut raw = [[0; 12]; 12];
    let mut matrix = [[0; 12]; 12];
    for k in 0..12 {
        for r in &mut basis {
            *r = r.undo().unwrap();
            if k == 0 {
                let unit = i64::try_from(tap(r.left)).unwrap();
                assert_eq!(r.left, [2, 4, 6, 5, 4, 3, 2, 3].map(|x| x * unit));
            }
        }
        raw[k] = basis.map(|r| i128::from(r.left[0]));
        matrix[k] = basis.map(|r| tap(r.left));
    }
    assert_eq!(determinant_in_place(&mut raw).unwrap().abs(), 3 * (1 << 12));
    let scratch = &mut raw;
    *scratch = matrix;
    let volume = determinant_in_place(scratch).unwrap();
    assert_eq!(volume.abs(), 3);

    let q = [1, -1, -1, 1, 0, -1, 0, -1, -1, 0, 0, 1];
    for j in 0..12 {
        assert_eq!(
            matrix
                .iter()
                .zip(q)
                .map(|(row, w)| row[j] * w)
                .sum::<i128>()
                % 3,
            0
        );
    }
    let mut decode = |y: &[i128; 12]| -> Option<[i128; 12]> {
        if dot(&q, y) % 3 != 0 {
            return None;
        }
        // Cramer's rule on this bounded fixture, reusing the checked determinant.
        Some(std::array::from_fn(|j| {
            *scratch = matrix;
            for (row, &v) in scratch.iter_mut().zip(y) {
                row[j] = v;
            }
            let n = determinant_in_place(scratch).unwrap();
            assert_eq!(n % volume, 0);
            n / volume
        }))
    };
    let mut impossible = [0; 12];
    impossible[11] = 1;
    assert_eq!(decode(&impossible), None);

    let mut state = Relay {
        left: [2; 8],
        middle: [3, -1, 2, 5],
        right: [-1; 8],
    };
    let outward: [i128; 12] = std::array::from_fn(|_| {
        let reference = tap(state.left);
        state = state.round().unwrap();
        reference
    });
    let edit = [1, -1, 3, 2, 0, 1, -3, 1, 0, 4, -2, 1];
    for (v, d) in state.right.iter_mut().chain(&mut state.middle).zip(edit) {
        *v += d;
    }
    let tape = std::array::from_fn(|j| {
        state = state.undo().unwrap();
        tap(state.left) - outward[11 - j]
    });
    assert_eq!(decode(&tape), Some(edit.map(i128::from)));

    let mut blind = Relay {
        right: [0, 3, 6, 0, 3, 0, -3, 9],
        middle: [0, 9, -7, 1],
        ..Relay::default()
    };
    for _ in 0..11 {
        blind = blind.undo().unwrap();
        assert_eq!(blind.left, [0; 8]);
    }
    assert_eq!(tap(blind.undo().unwrap().left), 3);

    // An impossible integer record can be indistinguishable from a legal one
    // after wrapping. Vary only the last reading by multiples of the modulus.
    for modulus in [2, 3, 8, 9] {
        let lift = (0..3).find_map(|k| {
            let mut candidate = impossible;
            candidate[11] += k * modulus;
            decode(&candidate)
        });
        if let Some(edit) = lift {
            let wrapped = matrix.map(|row| dot(&row, &edit).rem_euclid(modulus));
            assert_eq!(wrapped, impossible);
        }
        assert_eq!(lift.is_some(), matches!(modulus, 2 | 8));
    }

    let radical = Relay {
        middle: [0, 0, 1, -1],
        ..Relay::default()
    };
    let fixed = radical.undo().unwrap();
    assert_eq!(fixed.left.map(|x| x.rem_euclid(3)), [0; 8]);
    assert_eq!(fixed.right.map(|x| x.rem_euclid(3)), [0; 8]);
    assert_eq!(fixed.middle.map(|x| x.rem_euclid(3)), [0, 0, 1, 2]);
}
