use super::{
    A, B, COMMANDS, Command, MOD, Phase, Q, STATES, Word, packed, packed_tick, tick, word,
};
use std::collections::BTreeMap;

#[path = "adaptive_diagnostic_tests.rs"]
mod adaptive;
#[path = "affine_feedback_tests.rs"]
mod affine_feedback;
#[path = "parity_record_tests.rs"]
mod parity_record;

const RECORD: [Command; 6] = [A, A, B, A, A, B];
const RAW: [Command; 8] = [A, A, B, A, A, B, B, B];

fn play(mut state: Word, commands: &[Command], mut record: impl FnMut(u8)) -> (Phase, Word) {
    let mut phase = Q;
    for &cmd in commands {
        let (next, reply, successor) = tick(true, phase, cmd, state).unwrap();
        record(reply);
        phase = next;
        state = successor;
    }
    (phase, state)
}

// Independent exhaustive check: no use of the observation rows or the
// even/odd B-count bound. Each fixed length has an injective 2-bit word
// encoding, even when its first observations are zero.
fn classify(commands: &[Command]) -> (bool, bool) {
    let mut replies = BTreeMap::new();
    let mut restores_record = true;
    let mut restores_raw = true;
    let mut diagnostic = true;
    for i in 0..STATES {
        let opening @ [x, y, z] = word(i);
        let mut key = 0u16;
        let (phase, after) = play(opening, commands, |r| key = (key << 2) | u16::from(r));
        let at_home = matches!(phase, Q);
        restores_record &= at_home && packed(true, Q, after) == packed(true, Q, opening);
        restores_raw &= at_home && opening == after;
        let parity = [y % 2, z % 2];
        diagnostic &= replies
            .insert((x, key), parity)
            .is_none_or(|prior| prior == parity);
    }
    (diagnostic && restores_record, diagnostic && restores_raw)
}

#[test]
fn clock_diagnostic_return_preset_minima() {
    let mut wins = [(0, 0); RAW.len() + 1];
    for (length, count) in wins.iter_mut().enumerate() {
        for bits in 0..1 << length {
            let mut commands = [A; RAW.len()];
            for (i, cmd) in commands[..length].iter_mut().enumerate() {
                *cmd = COMMANDS[(bits >> i) & 1];
            }
            let (record, raw) = classify(&commands[..length]);
            count.0 += usize::from(record);
            count.1 += usize::from(raw);
        }
    }
    assert_eq!(wins.iter().position(|&(r, _)| r != 0), Some(RECORD.len()));
    assert_eq!(wins.iter().position(|&(_, r)| r != 0), Some(RAW.len()));
    assert_eq!(classify(&RECORD), (true, false));
    assert_eq!(classify(&RAW), (true, true));
}
