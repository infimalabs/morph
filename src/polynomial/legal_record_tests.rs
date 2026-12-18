use std::array::from_fn;
use std::collections::{BTreeMap, BTreeSet};
use std::{vec, vec::Vec};

#[path = "diagnostic_return_tests.rs"]
mod diagnostic_return;
#[path = "noisy_coordinate_tests.rs"]
mod noisy_coordinate;
#[path = "partial_repair_tests.rs"]
mod partial_repair;

const MOD: u8 = 4;
const DIM: usize = 3;
const STATES: usize = (MOD as usize).pow(DIM as u32);
type Word = [u8; DIM];

#[derive(Clone, Copy, Debug)]
enum Phase {
    P,
    Q,
}
use Phase::{P, Q};
const PHASES: [Phase; 2] = [P, Q];

#[derive(Clone, Copy)]
enum Command {
    A,
    B,
}
use Command::{A, B};
const COMMANDS: [Command; 2] = [A, B];

fn target(added: bool, phase: Phase, command: Command) -> Option<Phase> {
    match (phase, command) {
        (_, B) => Some(Q),
        (P, A) => Some(P),
        (Q, A) => added.then_some(P),
    }
}

fn word(index: usize) -> Word {
    let index = index as u8;
    [index % MOD, (index / MOD) % MOD, index / MOD.pow(2)]
}

fn index([x, y, z]: Word) -> usize {
    usize::from(x + MOD * (y + MOD * z))
}

// Literal tick: update the full state before reading its x coordinate.
fn tick(added: bool, phase: Phase, cmd: Command, [x, y, z]: Word) -> Option<(Phase, u8, Word)> {
    let next = target(added, phase, cmd)?;
    let state = match cmd {
        A => [(x + 2 * y) % MOD, y, z],
        B => [x, (y + z) % MOD, z],
    };
    Some((next, state[0], state))
}

type Table = [[usize; STATES]; PHASES.len()];

fn refine(added: bool) -> Table {
    let mut labels = [[0; STATES]; PHASES.len()];
    loop {
        let next = PHASES.map(|p| {
            let mut seen = BTreeMap::new();
            from_fn(|i| {
                let signature = COMMANDS.map(|cmd| {
                    let (q, read, after) = tick(added, p, cmd, word(i))?;
                    Some((read, labels[q as usize][index(after)]))
                });
                let id = seen.len();
                *seen.entry(signature).or_insert(id)
            })
        });
        if next == labels {
            return labels;
        }
        labels = next;
    }
}

fn pull(cmd: Command, [a, b, c]: Word) -> Word {
    match cmd {
        A => [a, (b + 2 * a) % MOD, c],
        B => [a, b, (c + b) % MOD],
    }
}

fn row_modules(added: bool) -> [BTreeSet<Word>; PHASES.len()] {
    let zero = [0; DIM];
    let x = [1, 0, 0];
    let mut banks = PHASES.map(|_| BTreeSet::from([zero]));
    loop {
        let next = PHASES.map(|p| {
            let mut basis = banks[p as usize].clone();
            for cmd in COMMANDS {
                if let Some(q) = target(added, p, cmd) {
                    for row in banks[q as usize].iter().copied().chain([x]) {
                        let pulled = pull(cmd, row);
                        basis = basis
                            .iter()
                            .flat_map(|r| {
                                (0..MOD).map(move |k| from_fn(|i| (r[i] + k * pulled[i]) % MOD))
                            })
                            .collect();
                    }
                }
            }
            basis
        });
        if next == banks {
            return banks;
        }
        banks = next;
    }
}

fn pairing(r: Word, s: Word) -> u8 {
    r.into_iter().zip(s).map(|(a, b)| a * b).sum::<u8>() % MOD
}

fn packed(added: bool, phase: Phase, [x, y, z]: Word) -> u8 {
    let y_bit = if added || matches!(phase, P) {
        y % 2
    } else {
        0
    };
    let z_bit = if added { z % 2 } else { 0 };
    x + MOD * (y_bit + 2 * z_bit)
}

fn packed_tick(added: bool, phase: Phase, cmd: Command, label: u8) -> Option<(Phase, u8, u8)> {
    let next = target(added, phase, cmd)?;
    let x = label % MOD;
    let y = (label / MOD) % 2;
    let z = label / (2 * MOD);
    let (x, y) = match cmd {
        A => ((x + 2 * y) % MOD, y),
        B => (x, y ^ z),
    };
    Some((next, x, packed(added, next, [x, y, z])))
}

#[test]
fn legal_record_partitions_and_transactions_match_all_openings() {
    for (added, bits) in [(false, [3, 2]), (true, [4, 4])] {
        let table = refine(added);
        let banks = row_modules(added);
        for phase in PHASES {
            let p = phase as usize;
            let labels: [u8; STATES] = from_fn(|i| packed(added, phase, word(i)));
            let count = 1 << bits[p];
            assert_eq!(banks[p].len(), count);
            assert_eq!(BTreeSet::from(labels), (0..count as u8).collect());
            for (i, &label) in labels.iter().enumerate() {
                let x = word(i);
                for (j, &other) in labels.iter().enumerate() {
                    let same = table[p][i] == table[p][j];
                    assert_eq!(label == other, same);
                    assert_eq!(
                        banks[p]
                            .iter()
                            .all(|&r| pairing(r, x) == pairing(r, word(j))),
                        same
                    );
                }
                for cmd in COMMANDS {
                    let direct = tick(added, phase, cmd, x)
                        .map(|(q, reply, s)| (q as usize, reply, packed(added, q, s)));
                    let compact = packed_tick(added, phase, cmd, label)
                        .map(|(q, reply, record)| (q as usize, reply, record));
                    assert_eq!(compact, direct);
                }
            }
        }
    }
    assert_eq!(STATES, 1 << 6);
}

fn reads(added: bool, mut phase: Phase, mut state: Word, commands: &[Command]) -> Option<Vec<u8>> {
    commands
        .iter()
        .map(|&cmd| {
            let (next, reply, after) = tick(added, phase, cmd, state)?;
            phase = next;
            state = after;
            Some(reply)
        })
        .collect()
}

#[test]
fn legal_record_old_labels_cannot_be_upgraded() {
    let zero = [0, 0, 0];
    for (phase, other, commands, wanted) in [
        (P, [0, 0, 1], &[B, A][..], &[0, 2][..]),
        (Q, [0, 1, 0], &[A][..], &[2][..]),
    ] {
        assert_eq!(packed(false, phase, zero), packed(false, phase, other));
        assert_eq!(reads(false, phase, other, commands), None);
        assert_eq!(reads(true, phase, other, commands).as_deref(), Some(wanted));
        assert_eq!(
            reads(true, phase, zero, commands),
            Some(vec![0; commands.len()])
        );
    }
}
