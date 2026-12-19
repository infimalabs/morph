//! Recover an opening label, not the state left after the last read.
use super::super::{pairing, pull};
use super::{A, B, COMMANDS, Command, Phase, Q, Word, packed, play, tick};

// A bit of a group names the original y,z at known x=1, not the live word.
const ALL: u16 = u16::MAX;

fn opening(i: usize) -> Word {
    [1, (i / 4) as u8, (i % 4) as u8]
}

fn kernel(commands: &[Command]) -> u16 {
    let mut mask = ALL;
    for end in 1..=commands.len() {
        let row = commands[..end]
            .iter()
            .rev()
            .fold([1, 0, 0], |r, &c| pull(c, r));
        for i in 0..16 {
            let [_, y, z] = opening(i);
            if pairing(row, [0, y, z]) != 0 {
                mask &= !(1 << i);
            }
        }
    }
    mask
}

fn settled(group: u16, floor: u32) -> bool {
    let label = |i| packed(true, Q, opening(i));
    let first = group.trailing_zeros() as usize;
    group.count_ones() >= floor
        && (0..16).all(|i| group & (1 << i) == 0 || label(i) == label(first))
}

// A costs two slots and B one. Check every legal preset within six slots,
// including its intermediate replies, not just its final phase.
fn best_preset(floor: u32) -> Option<usize> {
    let mut best = None;
    let mut path = [B; 6];
    for len in 0..=path.len() {
        let tape = &mut path[..len];
        for bits in 0usize..1 << len {
            let cost = len + bits.count_ones() as usize;
            if cost > 6 {
                continue;
            }
            for (i, c) in tape.iter_mut().enumerate() {
                *c = if bits & (1 << i) == 0 { B } else { A };
            }
            let traces: [u16; 16] = std::array::from_fn(|i| {
                let mut trace = 0;
                play(opening(i), tape, |x| trace = 4 * trace + u16::from(x));
                trace
            });
            let differences = kernel(tape);
            for key in traces {
                let mut group = 0;
                for (i, &other) in traces.iter().enumerate() {
                    if key == other {
                        group |= 1 << i;
                    }
                }
                if key == traces[0] {
                    assert_eq!(group, differences);
                }
                assert_eq!(group.count_ones(), differences.count_ones());
                assert_eq!(settled(group, floor), settled(differences, floor));
            }
            if !matches!(tape.last(), Some(A)) && settled(differences, floor) {
                best = Some(best.map_or(cost, |prior: usize| prior.min(cost)));
            }
        }
    }
    best
}

fn feedback(states: &[Word; 16], phase: Phase, live: u16, left: usize, floor: u32) -> bool {
    if matches!(phase, Q) && settled(live, floor) {
        return true;
    }
    COMMANDS.into_iter().any(|command| {
        let cost = if matches!(command, A) { 2 } else { 1 };
        if cost > left {
            return false;
        }
        let mut after = [[0; 3]; 16];
        let mut replies = [0u16; 4];
        for (i, &state) in states.iter().enumerate() {
            if live & (1 << i) != 0 {
                let (_, x, next) = tick(true, phase, command, state).unwrap();
                after[i] = next;
                replies[x as usize] |= 1 << i;
            }
        }
        let next = super::super::target(true, phase, command).unwrap();
        replies
            .into_iter()
            .all(|branch| branch == 0 || feedback(&after, next, branch, left - cost, floor))
    })
}

#[test]
fn one_clock_word_matches_feedback_at_the_public_floor() {
    let states = std::array::from_fn(opening);
    for (floor, expected) in [(4, Some(6)), (5, None)] {
        assert_eq!(best_preset(floor), expected);
        let best = (0..=6).find(|&slots| feedback(&states, Q, ALL, slots, floor));
        assert_eq!(best, expected);
    }
    // ABAB restores the even-even branch. At odd z, even the next B
    // distinguishes this word's physical endpoint from the opening.
    let tape = [A, B, A, B];
    let (_, even) = play(opening(0), &tape, |_| {});
    assert_eq!(even, opening(0));
    let (phase, odd) = play(opening(1), &tape, |_| {});
    assert!(matches!(phase, Q));
    let next = |state| tick(true, Q, B, state).unwrap().1;
    assert_ne!(next(odd), next(opening(1)));
}

// Three native binary coordinates. A fixed word is determined by the
// set of coordinates it visits, even if one is read more than once.
const BITS: [u8; 3] = [4, 2, 1];

fn fiber(support: u8, mask: u8, value: u8) -> u8 {
    (0..8).fold(0, |group, i| {
        if (i ^ value) & mask == 0 {
            group | (support & (1 << i))
        } else {
            group
        }
    })
}

fn exact(group: u8, target: u8, floor: u32) -> bool {
    group.count_ones() >= floor && fiber(group, target, group.trailing_zeros() as u8) == group
}

fn tree(support: u8, target: u8, floor: u32, left: u32) -> bool {
    exact(support, target, floor)
        || left > 0
            && BITS.iter().any(|&bit| {
                let lo = fiber(support, bit, 0);
                lo != 0
                    && lo != support
                    && [lo, support ^ lo]
                        .into_iter()
                        .all(|s| tree(s, target, floor, left - 1))
            })
}

fn preset(support: u8, target: u8, floor: u32, reads: u32) -> bool {
    (0u8..8).any(|mask| {
        mask.count_ones() <= reads
            && (0..8).all(|i| {
                let group = fiber(support, mask, i);
                group == 0 || exact(group, target, floor)
            })
    })
}

#[test]
fn coordinate_feedback_needs_a_changed_opening_set() {
    let cube = u8::MAX;
    for target in 0u8..8 {
        let size = 1 << (3 - target.count_ones());
        for floor in [size, size + 1] {
            for reads in 0..=3 {
                let predicted = reads >= target.count_ones() && floor <= size;
                assert_eq!(preset(cube, target, floor, reads), predicted);
                assert_eq!(tree(cube, target, floor, reads), predicted);
            }
        }
    }
    // An irreversible choice of coordinate allows at most one new bit.
    for i in 0u8..8 {
        for j in 0..i {
            assert!(BITS.iter().any(|bit| (i ^ j) & bit != 0));
        }
    }
    assert!(!tree(cube, 7, 1, 1));
    let sparse = (1 << 0) | (1 << 2) | (1 << 4) | (1 << 5);
    for reads in 0..=3 {
        assert_eq!(preset(sparse, 7, 1, reads), reads == 3);
        assert_eq!(tree(sparse, 7, 1, reads), reads >= 2);
    }
}
