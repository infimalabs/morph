use super::machine::{Symbol, step};
#[cfg(feature = "experimental")]
use morph::experimental::rim::Rim;
use morph::machine::{Error, Machine, Migration};

// Each column stores the single nonzero row of M and the coefficient of O.
const ROTATE: [(usize, u8); 4] = [(1, 1), (2, 0), (3, 0), (0, 0)];
const DECREMENT: [(usize, u8); 4] = [(0, 1), (0, 0), (1, 0), (2, 0)];

fn apply(symbol: Symbol, x: [u8; 4]) -> ([u8; 4], u8) {
    let columns = match symbol {
        Symbol::Rotate => ROTATE,
        Symbol::Decrement => DECREMENT,
    };
    let mut y = [0; 4];
    let mut output = 0;
    for (coefficient, (destination, read)) in x.into_iter().zip(columns) {
        y[destination] += coefficient;
        output += coefficient * read;
    }
    (y, output)
}

fn basis(state: u8) -> [u8; 4] {
    let mut x = [0; 4];
    x[usize::from(state)] = 1;
    x
}

#[test]
fn finite_transducer_matches_every_state_and_output_of_short_words() {
    for start in 0..4 {
        for length in 0..=8 {
            for word in 0..1 << length {
                let mut state = start;
                let mut x = basis(start);
                for bit in 0..length {
                    let symbol = if word & (1 << bit) == 0 {
                        Symbol::Rotate
                    } else {
                        Symbol::Decrement
                    };
                    let (next, output) = step(state, symbol);
                    let (y, read) = apply(symbol, x);
                    assert_eq!((y, read), (basis(next), u8::from(output)));
                    (state, x) = (next, y);
                }
            }
        }
    }
}

#[cfg(feature = "experimental")]
#[test]
fn finite_transducer_order_merge_and_native_permutation() {
    use Symbol::{Decrement, Rotate};
    let zero = basis(0);
    let one = basis(1);
    assert_eq!(apply(Decrement, apply(Rotate, zero).0), (zero, 0));
    assert_eq!(apply(Rotate, apply(Decrement, zero).0), (one, 1));
    assert_eq!(apply(Decrement, zero), (zero, 1));
    assert_eq!(apply(Decrement, one), (zero, 0));

    let ranks = [0, 3, 1, 2];
    let rim = Rim::from_ends([1, 2, 4]).unwrap();
    for (state, rank) in ranks.into_iter().enumerate() {
        let (next, _) = step(state as u8, Rotate);
        let destination = ranks[usize::from(next)];
        assert_eq!(rim.step(rank), Some(destination));
        assert_eq!(rim.inverse().step(destination), Some(rank));
    }
}

#[cfg(feature = "experimental")]
#[test]
fn witnessed_decoder_predicts_parity_only_for_the_closed_command() {
    use morph::experimental::evidence::witnessed_decoder;

    // Rename even/odd to sparse labels; the map must not index by label.
    let label = |state: u8| if state % 2 == 0 { -70 } else { 300 };
    let rows = |cmd| (0..4).map(move |s| (label(s), label(step(s, cmd).0)));
    let rotate = witnessed_decoder(rows(Symbol::Rotate)).unwrap();
    for s in 0..4 {
        let (first, predicted) = rotate[&label(s)];
        assert_eq!(label(first as u8), label(s));
        assert_eq!(predicted, label(step(s, Symbol::Rotate).0));
    }
    assert!(!rotate.contains_key(&0));
    // Starts 0 and 2 both look even; decrement takes them to 0 and 1.
    assert_eq!(witnessed_decoder(rows(Symbol::Decrement)), Err((0, 2)));
    // If empty decrement refuses rather than saturates, that too is visible.
    let partial = (0..4).map(|s| (label(s), s.checked_sub(1).map(label)));
    assert_eq!(witnessed_decoder(partial), Err((0, 2)));
}

#[cfg(feature = "experimental")]
#[test]
fn parity_decision_needs_a_finer_key_at_each_of_two_deadlines() {
    use morph::experimental::evidence::witnessed_decoder;

    // Query parity after any offered word, including the empty word.
    // The machine's own zero output is not part of the decision.
    let odd = |state: u8| state % 2 != 0;
    let trace = |state, len, word| {
        odd((0..len).fold(state, |state, bit| {
            let command = if word & (1 << bit) == 0 {
                Symbol::Rotate
            } else {
                Symbol::Decrement
            };
            step(state, command).0
        }))
    };
    let mut signatures = [0u8; 4];
    for (len, groups) in [[0, 1, 0, 1], [0, 1, 2, 1], [0, 1, 2, 3]]
        .into_iter()
        .enumerate()
    {
        for word in 0..1 << len {
            for (start, pattern) in signatures.iter_mut().enumerate() {
                *pattern = (*pattern << 1) | u8::from(trace(start as u8, len, word));
            }
        }
        for i in 0..4 {
            for j in 0..i {
                assert_eq!(
                    signatures[i] == signatures[j],
                    groups[i] == groups[j],
                    "starts {i} and {j}, deadline {len}"
                );
            }
        }
    }

    // At the one-command deadline the proposed key merges 1 and 3.
    // Accepting one more decrement would need to distinguish their successors.
    let one_command = [0, 1, 2, 1];
    let rows = (0..4).map(|start| {
        (
            one_command[start as usize],
            one_command[step(start, Symbol::Decrement).0 as usize],
        )
    });
    assert_eq!(witnessed_decoder(rows), Err((1, 3)));

    // Separate partial decision table: zero abstains and 3 has no record.
    let partial =
        witnessed_decoder((0u8..3).map(|start| (start, start.checked_sub(1).map(odd)))).unwrap();
    assert_eq!(partial.get(&0), Some(&(0, None)));
    assert_eq!(partial.get(&1), Some(&(1, Some(false))));
    assert_eq!(partial.get(&3), None);
}

#[test]
fn refinement_matches_exploring_pairs_until_repetition() {
    let empty = Machine::<u8, 0>::new(0, vec![]).unwrap();
    assert!(empty.classes().is_empty());
    assert_eq!(
        Machine::new(0, vec![(0, [Some(1)])]).unwrap_err(),
        Error::BadTarget
    );
    // A cyclic command plus every partial map and yes/no reading on three states.
    for map in 0..64usize {
        for mask in 0..8 {
            let rows = [0, 1, 2].map(|i| {
                let target = (map >> (2 * i)) & 3;
                let steps = [Some((i + 1) % 3), (target < 3).then_some(target)];
                (mask >> i & 1, steps)
            });
            let table = Machine::new(0, rows.to_vec()).unwrap();
            let key = table.classes();
            for i in 0..3 {
                // Every step from every start, not just the final partition.
                assert_eq!(table.read(key[i]), Ok(&rows[i].0));
                for (command, target) in rows[i].1.into_iter().enumerate() {
                    assert_eq!(table.step(key[i], command), Ok(target.map(|j| key[j])));
                }
                for j in 0..i {
                    let mut seen = [[false; 3]; 3];
                    let mut stack = vec![(i, j)];
                    let same = 'search: loop {
                        let Some((a, b)) = stack.pop() else {
                            break true;
                        };
                        if seen[a][b] {
                            continue;
                        }
                        seen[a][b] = true;
                        if rows[a].0 != rows[b].0 {
                            break false;
                        }
                        for pair in rows[a].1.into_iter().zip(rows[b].1) {
                            match pair {
                                (Some(x), Some(y)) => stack.push((x, y)),
                                (None, None) => (),
                                _ => break 'search false,
                            }
                        }
                    };
                    assert_eq!(key[i] == key[j], same);
                }
            }
        }
    }
    // Separate command sets are different from two readings on one machine.
    // From 2, B then A reaches 0. From 3 it cannot. Neither command alone tells.
    let rows = [0, 1, 2, 3].map(|i| {
        let a = if i == 1 { 0 } else { i };
        let b = if i == 2 { 1 } else { i };
        (i == 0, [Some(a), Some(b)])
    });
    let both = Machine::new(0, rows.to_vec()).unwrap();
    assert_ne!(both.classes()[2], both.classes()[3]);
    for k in 0..2 {
        let single =
            Machine::new(0, rows.map(|(label, steps)| (label, [steps[k]])).to_vec()).unwrap();
        assert_eq!(single.classes()[2], single.classes()[3]);
    }
    // Restrict to A. Its old class {2,3} splits only after B then A.
    let a = Machine::new(0, rows.map(|(label, steps)| (label, [steps[0]])).to_vec()).unwrap();
    let saved = a.classes()[2];
    assert_eq!(a.migrate(saved, &both, 0), Err(Error::Workspace));
    assert_eq!(
        a.migrate(saved, &both, 16),
        Ok(Migration::Split {
            starts: [2, 3],
            word: vec![1, 0]
        })
    );
    for i in [2, 3] {
        assert_eq!(
            both.migrate(both.classes()[i], &a, 0),
            Ok(Migration::Ready(saved))
        );
    }
}

#[cfg(feature = "experimental")]
#[test]
fn two_slow_phases_recover_the_fast_lap() {
    use morph::experimental::{evidence::witnessed_decoder, frame::lap::Lap};

    // Embed every three-bit counter in the high bits of a byte. Build the
    // tables from individual ticks, not from the sampled recurrence.
    for law in [Lap::PLASTIC, Lap::CRYSTAL] {
        let tick = |[a, b, c]: [u8; 3]| {
            let next = if law == Lap::PLASTIC {
                a.wrapping_add(b)
            } else {
                a.wrapping_add(b).wrapping_add(b).wrapping_sub(c)
            };
            [b, c, next]
        };
        let sample = |mut s| {
            std::array::from_fn::<_, 5, _>(|_| {
                let [a, _, _] = s;
                for _ in 0..7 {
                    s = tick(s);
                }
                a
            })
        };
        let states: Vec<_> = (0..512usize)
            .map(|i| [(i << 5) as u8, (i << 2) as u8 & 224, (i >> 1) as u8 & 224])
            .collect();
        let mut jump = Vec::new();
        let mut codes = Vec::new();
        for &s in &states {
            let [a, b, c, d, e] = sample(s);
            let code = law.pack([a, b, c]).unwrap();
            let (slow, detail) = law.split(code).unwrap();
            assert_eq!(law.doubled().unpack(slow), Some([a, c, e]));
            assert_eq!(law.join(slow, detail), Some(code));
            assert_eq!(law.advance(code), law.pack([b, c, d]));
            codes.push(code);
            let [x, y, z] = (0..7).fold(s, |s, _| tick(s)).map(|v| usize::from(v >> 5));
            jump.push(x + 8 * y + 64 * z);
        }
        let read = |offset: usize, gap: usize| {
            let table: Vec<_> = (0..states.len())
                .map(|i| {
                    let at = |n| (0..n).fold(i, |j, _| jump[j]);
                    (states[at(offset)][0], [Some(at(gap))])
                })
                .collect();
            Machine::new(0, table).unwrap()
        };
        let (fast, even, odd) = (read(0, 1), read(0, 2), read(1, 2));
        let (fast, even, odd) = (fast.classes(), even.classes(), odd.classes());
        let paired = |i: usize| (even[i], odd[i]);
        let starts = 0..states.len();
        let merged = witnessed_decoder(starts.clone().map(|i| (paired(i), codes[i]))).unwrap();
        let split = witnessed_decoder(starts.clone().map(|i| (fast[i], paired(i)))).unwrap();
        assert_eq!(merged.len(), 1 << (3 + 2 + 1));
        assert_eq!(split.len(), merged.len());
        assert!(witnessed_decoder(starts.map(|i| (even[i], codes[i]))).is_err());
    }
}
