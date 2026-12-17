//! Dudenhefner's CM2 (FSCD 2022, Definition 2), on checked host words.
#[derive(Clone, Copy)]
enum Counter {
    A,
    B,
}

#[derive(Clone, Copy)]
enum Instruction {
    Inc(Counter),
    Dec(Counter, usize),
}

#[derive(Debug, Eq, PartialEq)]
enum Stop {
    Halt,
    Fuel,
    Overflow,
}

type State = (usize, [u64; 2]);

// A stop returns the last exact configuration. No instruction or history allocation.
fn run(program: &[Instruction], (mut pc, mut v): State, mut fuel: usize) -> (Stop, State) {
    while let Some(&instruction) = program.get(pc) {
        if fuel == 0 {
            return (Stop::Fuel, (pc, v));
        }
        fuel -= 1;
        match instruction {
            Instruction::Inc(c) => {
                let x = &mut v[c as usize];
                let Some(next) = x.checked_add(1) else {
                    return (Stop::Overflow, (pc, v));
                };
                *x = next;
                pc += 1;
            }
            Instruction::Dec(c, q) => {
                let x = &mut v[c as usize];
                if *x == 0 {
                    pc += 1;
                } else {
                    *x -= 1;
                    pc = q;
                }
            }
        }
    }
    (Stop::Halt, (pc, v))
}

use Counter::{A, B};
use Instruction::{Dec, Inc};
use Stop::{Fuel, Halt, Overflow};

#[test]
fn transfer_matches_addition_and_stops_on_the_last_step() {
    let transfer = [Inc(B), Dec(A, 0)];
    for n in 0..=16 {
        for b in [0, 7, u64::MAX - n] {
            let start = (1, [n, b]);
            let moves = 2 * n as usize;
            assert_eq!(run(&transfer, start, moves), (Fuel, (1, [0, b + n])));
            assert_eq!(run(&transfer, start, moves + 1), (Halt, (2, [0, b + n])));
        }
    }
    assert_eq!(
        run(&transfer, (1, [2, u64::MAX - 1]), 4),
        (Overflow, (0, [0, u64::MAX]))
    );
    // A jump need not land just one past the end, and off-list needs no fuel.
    assert_eq!(
        run(&[Dec(B, usize::MAX)], (0, [8, 1]), 1),
        (Halt, (usize::MAX, [8, 0]))
    );
    assert_eq!(
        run(&[], (usize::MAX, [8, 0]), 0),
        (Halt, (usize::MAX, [8, 0]))
    );
}

#[test]
fn returning_to_an_instruction_is_not_returning_to_a_state() {
    let start = (0, [0, 0]);
    let cycle = [Inc(A), Dec(A, 0)];
    let growth = [Inc(B), Inc(A), Dec(A, 0)];
    for laps in 1..=12 {
        assert_eq!(run(&cycle, start, 2 * laps), (Fuel, start));
        assert_eq!(run(&growth, start, 3 * laps), (Fuel, (0, [0, laps as u64])));
    }
    // Both branches of this decrement have the same successor.
    for a in [0, 1] {
        assert_eq!(run(&[Dec(A, 1)], (0, [a, 7]), 1), (Halt, (1, [0, 7])));
    }
}
