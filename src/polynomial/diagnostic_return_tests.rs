use super::{
    A, B, COMMANDS, Command, MOD, Phase, Q, STATES, Word, packed, packed_tick, tick, word,
};
use std::collections::BTreeMap;
use std::{vec, vec::Vec};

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

#[derive(Clone, Copy)]
struct Rights {
    diagnoses: bool,
    deadline: usize,
    sealed: Option<Sealed>,
}

#[derive(Clone, Copy)]
struct Sealed {
    arrival: usize,
    parities: [u8; 2],
}

#[derive(Clone, Copy)]
enum Plan {
    Record,
    Raw,
    ReadSeal,
}

#[derive(Debug)]
struct Settlement {
    phase: Phase,
    after: Word,
    label: Option<u8>,
    ticks: usize,
    receipts: Vec<u8>,
    seal_reads: usize,
    fee: usize,
}

fn run(opening: Word, rights: Rights, plan: Plan) -> Settlement {
    let x = packed(false, Q, opening); // public old label, not raw y or z
    let mut out = Settlement {
        phase: Q,
        after: opening,
        label: None,
        ticks: 0,
        receipts: vec![],
        seal_reads: 0,
        fee: 0,
    };
    let commands = match plan {
        Plan::Record => RECORD.as_slice(),
        Plan::Raw => RAW.as_slice(),
        Plan::ReadSeal => {
            if let Some(seal) = rights.sealed.filter(|seal| seal.arrival <= rights.deadline) {
                let [y, z] = seal.parities;
                out.label = Some(packed(true, Q, [x, y, z]));
                out.seal_reads = 1;
                out.fee = 2;
            }
            return out;
        }
    };
    // No partial diagnostic: a non-restoring prefix is not an approved tape.
    if rights.diagnoses && commands.len() <= rights.deadline {
        (out.phase, out.after) = play(opening, commands, |r| out.receipts.push(r));
        out.ticks = commands.len();
        out.fee = out.ticks;
        let parity = |reply| ((MOD + reply - x) % MOD) / 2;
        let y = parity(out.receipts[0]);
        let yz = parity(out.receipts[3]);
        out.label = Some(packed(true, Q, [x, y, y ^ yz]));
    }
    out
}

fn next_agrees(original: Word, out: &Settlement) {
    assert!(matches!(out.phase, Q));
    let label = out.label.unwrap();
    for cmd in COMMANDS {
        let (phase, reply, after) = tick(true, Q, cmd, original).unwrap();
        let (actual_phase, actual_reply, actual) = tick(true, out.phase, cmd, out.after).unwrap();
        let (resume, seen, next_label) = packed_tick(true, Q, cmd, label).unwrap();
        assert_eq!(phase as u8, actual_phase as u8);
        assert_eq!(phase as u8, resume as u8);
        assert_eq!(
            (reply, packed(true, phase, after)),
            (actual_reply, packed(true, actual_phase, actual))
        );
        assert_eq!((reply, packed(true, phase, after)), (seen, next_label));
    }
}

#[test]
fn clock_diagnostic_return_settles_real_ticks_and_preserves_only_what_it_promises() {
    for i in 0..STATES {
        let opening @ [x, y, z] = word(i);
        let live = Rights {
            diagnoses: true,
            deadline: RAW.len(),
            sealed: None,
        };
        let record = run(opening, live, Plan::Record);
        let raw = run(opening, live, Plan::Raw);
        let q = (x + 2 * y) % MOD;
        let r = (x + 2 * (y + z)) % MOD;
        assert_eq!(record.receipts, [q, x, x, r, x, x]);
        assert_eq!(raw.receipts, [q, x, x, r, x, x, x, x]);
        for (settled, length) in [(&record, RECORD.len()), (&raw, RAW.len())] {
            assert_eq!(settled.label, Some(packed(true, Q, opening)));
            assert_eq!(
                (
                    settled.ticks,
                    settled.receipts.len(),
                    settled.seal_reads,
                    settled.fee
                ),
                (length, length, 0, length)
            );
            next_agrees(opening, settled);
        }
        // The menu then admits a direct read of y, without moving the clock.
        assert_eq!(record.after[1], (y + 2 * z) % MOD);
        assert_eq!(record.after[1] != y, z % 2 == 1);
        assert_eq!(raw.after, opening);
    }
}

#[test]
fn clock_diagnostic_return_prices_timely_seal_and_refuses_illegal_prefixes() {
    let opening = [1, 2, 3];
    let seal = Sealed {
        arrival: 1,
        parities: [0, 1],
    };
    let common = Rights {
        diagnoses: true,
        deadline: RAW.len(),
        sealed: Some(seal),
    };
    let read = run(opening, common, Plan::ReadSeal);
    next_agrees(opening, &read);
    assert_eq!(read.after, opening);
    assert_eq!(
        (read.ticks, read.receipts.len(), read.seal_reads, read.fee),
        (0, 0, 1, 2)
    );
    for plan in [Plan::Record, Plan::Raw] {
        let live = run(opening, common, plan);
        assert_eq!(live.label, read.label);
        assert!(read.fee < live.fee);
    }
    let absent = Rights {
        sealed: None,
        ..common
    };
    let late_seal = Rights {
        sealed: Some(Sealed {
            arrival: common.deadline + 1,
            ..seal
        }),
        ..common
    };
    let forbidden = Rights {
        diagnoses: false,
        ..absent
    };
    let late_record = Rights {
        deadline: RECORD.len() - 1,
        ..absent
    };
    let late_raw = Rights {
        deadline: RAW.len() - 1,
        ..absent
    };
    for (rights, plan) in [
        (absent, Plan::ReadSeal),
        (late_seal, Plan::ReadSeal),
        (forbidden, Plan::Record),
        (late_record, Plan::Record),
        (late_raw, Plan::Raw),
    ] {
        let held = run(opening, rights, plan);
        assert!(matches!(held.phase, Q));
        assert_eq!(held.after, opening);
        assert_eq!(held.label, None);
        assert_eq!(
            (held.ticks, held.receipts.len(), held.seal_reads, held.fee),
            (0, 0, 0, 0)
        );
    }
}
