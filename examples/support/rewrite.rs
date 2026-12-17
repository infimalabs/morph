//! Short signed replays for the two plastic joins and a golden receiver.
pub(super) type Tape = [i64; 32];

pub(super) const SHORT: [usize; 2] = [2, 3];
pub(super) const LONG: [usize; 2] = [1, 5];

pub(super) fn launch(events: &[(usize, i64)], left: [usize; 2], right: [usize; 2]) -> Tape {
    let mut input = [0; 32];
    for &(tick, sign) in events {
        for lag in left {
            input[tick + lag] += sign;
        }
        for lag in right {
            input[tick + lag] -= sign;
        }
    }
    input
}

pub(super) fn at(tape: &Tape, tick: usize, lag: usize) -> i64 {
    tick.checked_sub(lag).map_or(0, |i| tape[i])
}

pub(super) fn receive(input: &Tape, lags: [usize; 2]) -> Tape {
    let mut out = [0; 32];
    for (t, pulse) in input.iter().enumerate() {
        out[t] = pulse + at(&out, t, lags[0]) + at(&out, t, lags[1]);
    }
    out
}

// Corrections for a mistaken +1 at zero. First: use only d,d+1.
// Second: spend the fewest units, even if the last one comes later.
pub(super) fn corrections(d: usize) -> [[(usize, i64); 2]; 2] {
    let (mut f, mut next) = (0, 1);
    for _ in 0..d {
        (f, next) = (next, f + next);
    }
    let consecutive = [(d, -next), (d + 1, -f)];
    let lucas = 2 * next - f;
    let spread = [
        (d, -lucas),
        (2 * d, if d.is_multiple_of(2) { 1 } else { -1 }),
    ];
    [consecutive, if d == 2 { consecutive } else { spread }]
}
