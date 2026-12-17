//! Two signed launch slots on the second null coordinate of E₈ ⊕ U.
//! Mark the first two interior coordinates before running the experiment. A
//! turn is the first nonzero oriented area between consecutive marked reads.
use super::{E8_NODES, NULL_ROOT, Poly, apply, cartan, coxeter_element, split_coordinates};
use std::{array, collections::BTreeSet};

const TICKS: usize = 9;
type Trace = [Poly; TICKS];

fn run(lap: &[Poly], port: &[i128], drive: [i128; 2]) -> Trace {
    let mut state = vec![0; port.len()];
    array::from_fn(|t| {
        if t != 0 {
            state = apply(lap, &state);
        }
        if let Some(&u) = drive.get(t) {
            for (x, &b) in state.iter_mut().zip(port) {
                *x += u * b;
            }
        }
        state.clone()
    })
}

fn reading(x: &[i128]) -> [i128; 2] {
    [x[0], x[1]]
}

fn first_turn(path: &Trace) -> Option<(usize, i128)> {
    path.windows(2).enumerate().find_map(|(t, pair)| {
        let ([a, b], [c, d]) = (reading(&pair[0]), reading(&pair[1]));
        let area = a * d - b * c;
        (area != 0).then_some((t + 1, area))
    })
}

/// The native lap in the unimodular E8 plus null-pair basis.
fn split_lap(native: &[Poly]) -> Vec<Poly> {
    let unit = |j| (0..10).map(|i| i128::from(i == j)).collect::<Poly>();
    let mut b = NULL_ROOT;
    b[8] += 1;
    // Columns of C in split coordinates, assembled from the native lap.
    let mut split = vec![vec![0; 10]; 10];
    for (j, v) in E8_NODES
        .iter()
        .copied()
        .map(unit)
        .chain([NULL_ROOT.to_vec(), b.to_vec()])
        .enumerate()
    {
        for (row, value) in split.iter_mut().zip(split_coordinates(&apply(native, &v))) {
            row[j] = value;
        }
    }
    split
}

#[test]
fn exterior_impulse_reaches_the_marked_receiver_before_it_turns() {
    let native = coxeter_element(&cartan(10));
    let unit = |j| (0..10).map(|i| i128::from(i == j)).collect::<Poly>();
    let mut b = NULL_ROOT;
    b[8] += 1;
    let split = split_lap(&native);
    let mut cut = split.clone();
    for (i, row) in cut.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            if (i < 8) != (j < 8) {
                *value = 0;
            }
        }
    }
    let port = unit(9);
    let h = run(&split, &port, [1, 0]);
    let (turn, area) = first_turn(&h).unwrap();
    assert_eq!((turn, area), (3, -1));
    assert_eq!(h[1], unit(8));
    assert_eq!(h[2][..8], [-1, -3, -5, -4, -3, -2, -1, -3]);
    assert_eq!(reading(&h[6]), [0, 0]);
    // Blind at this tick, not a vanished state.
    assert_eq!(h[6][..8], [0, 0, -1, -1, -1, -1, -1, -1]);
    for (t, x) in h.iter().enumerate() {
        println!("lag {t}: receiver {:?}, boundary {:?}", reading(x), &x[8..]);
    }

    let mut attainable = BTreeSet::new();
    for u in -1..=1 {
        for v in -1..=1 {
            let y = run(&split, &port, [u, v]);
            let recharted = run(&native, &b, [u, v]);
            let severed = run(&cut, &port, [u, v]);
            for t in 0..TICKS {
                assert_eq!(y[t], split_coordinates(&recharted[t]));
                assert_eq!(severed[t][..8], [0; 8]);
                for (j, &value) in y[t].iter().enumerate() {
                    let delayed = if t == 0 { 0 } else { h[t - 1][j] };
                    assert_eq!(value, u * h[t][j] + v * delayed);
                }
            }
            assert_eq!(first_turn(&severed), None);
            attainable.insert(reading(&y[turn]));
        }
    }
    assert_eq!(attainable.len(), 9);
    assert!(attainable.contains(&[-2, -5]));
    println!(
        "at first marked turn {turn}, signed area {area}: intact {attainable:?}, cut {{[0, 0]}}; forcing stops after tick 1"
    );
}

#[path = "remount.rs"]
mod remount;
