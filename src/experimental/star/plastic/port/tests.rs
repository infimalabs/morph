use super::*;
use crate::experimental::reflections::reflect;

fn lap(x: &mut [i64], inverse: bool) {
    for j in 0..x.len() {
        reflect(x, if inverse { j } else { x.len() - 1 - j }).unwrap();
    }
}

#[test]
fn native_labels_and_integer_images() {
    for n in 8..=10 {
        for p in 0..n {
            let port = Port::new(n, p).unwrap();
            let rank = if n == 9 {
                [8, 8, 6, 5, 8, 7, 8, 9, 7][p]
            } else {
                n
            };
            let torsion: &[i128] = match (n, p) {
                (9, 1) => &[4],
                (9, 4) => &[2, 2],
                (10, 5) => &[3, 3],
                _ => &[],
            };
            let mut expected = vec![1; rank - torsion.len()];
            expected.extend(torsion);
            assert_eq!(port.image().factors(), expected, "({n},{p})");
            assert_eq!(port.kernel().len(), n - rank);
            for v in port.kernel() {
                let mut native: Vec<_> = v.iter().map(|&x| i64::try_from(x).unwrap()).collect();
                for _ in 0..=n {
                    assert_eq!(native[p], 0);
                    lap(&mut native, false);
                }
            }
            for j in 0..n {
                let mut state = vec![0; n];
                state[j] = 1;
                let mut words = vec![0; n + 1];
                let mut h = port.encode(&state, &mut words).unwrap();
                let mut native = state.clone();
                for &x in h.as_slices().0 {
                    assert_eq!(x, native[p]);
                    lap(&mut native, false);
                }
                for step in [0, 1, -1, -1] {
                    match step {
                        1 => {
                            h.advance().unwrap();
                            lap(&mut state, false);
                        }
                        -1 => {
                            h.retreat().unwrap();
                            lap(&mut state, true);
                        }
                        _ => (),
                    }
                    if rank == n {
                        assert_eq!(port.decode(&h).unwrap(), state, "({n},{p}), basis {j}");
                    } else {
                        assert_eq!(port.decode(&h), Err(PortError::NonUnique));
                    }
                }
            }
        }
    }
}

#[test]
fn silence_is_not_an_unattainable_history() {
    let port = Port::new(9, 0).unwrap();
    let state = [0, 0, 0, -1, 0, -1, 0, -1, 1];
    let mut words = [1; 10];
    let tape = port.encode(&state, &mut words).unwrap();
    assert_eq!(tape.as_slices().0, &[0; 10]);
    assert_eq!(port.decode(&tape), Err(PortError::NonUnique));
    for (n, p) in [(9, 0), (10, 5)] {
        // A valid E_n recurrence, not a valid recording at this coordinate.
        let mut words = vec![0; n + 1];
        words[0] = 1;
        words[n] = -1;
        let tape = History::new(&mut words).unwrap();
        assert_eq!(
            Port::new(n, p).unwrap().decode(&tape),
            Err(PortError::OutsideImage)
        );
    }
}

#[test]
fn extending_the_rung_does_not_extend_the_lap() {
    // The old long tip (7) is next to the inserted tip (8); the branch leaf
    // shifts from label 8 to 9. Inclusion inserts a zero at the new tip.
    let mut old = [0; 9];
    let mut extended = [0; 10];
    old[7] = 1;
    extended[7] = 1;
    lap(&mut old, false);
    lap(&mut extended, false);
    assert_eq!(extended[8], 1);
    assert_ne!(extended[7], old[7]);
}

#[test]
fn arithmetic_refusal_is_not_information_loss() {
    let port = Port::new(10, 2).unwrap();
    let mut state = [0; 10];
    state[1] = i64::MAX;
    state[9] = i64::MIN;
    let mut words = [17; 11];
    assert!(matches!(
        port.encode(&state, &mut words),
        Err(PortError::ArithmeticLimit)
    ));
    assert_eq!(words, [17; 11]);
}
