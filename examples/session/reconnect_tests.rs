use super::*;

const STAMP: Stamp = Stamp {
    generation: GENERATION,
    slot: 0,
};

fn at(slot: usize) -> Stamp {
    Stamp {
        slot: slot as u16,
        ..STAMP
    }
}

#[test]
fn reconnect_replays_every_cut_across_laws_and_missing_slots() {
    let data = fixture();
    for cut in 0..data.len() {
        let [prefix, checkpoint, raw] = measure(&data, cut).unwrap();
        assert_eq!(prefix.updates, data.len());
        assert_eq!(checkpoint.updates, data.len() - cut);
        assert_eq!(raw.updates, checkpoint.updates);
        let stream = send(&data, cut, STAMP);
        let suffix = &stream.bytes[stream.boundary..];
        let at = at(cut);
        let expected = &data[cut..];
        let mut cold = envelope(STREAM, at, expected.len());
        cold.extend(suffix);
        let first = suffix.iter().copied().find(|&tag| tag != GAP);
        assert_eq!(
            verified(&cold, at, expected).is_ok(),
            first.is_none_or(|tag| tag >= RESTART)
        );
    }
    let [prefix, checkpoint, raw] = measure(&data, 56).unwrap();
    assert!(checkpoint.bytes < prefix.bytes.min(raw.bytes));
    let [prefix, checkpoint, _] = measure(&data, 0).unwrap();
    assert!(prefix.bytes < checkpoint.bytes);
    let [prefix, checkpoint, raw] = measure(&data, data.len() - 1).unwrap();
    assert!(raw.bytes < prefix.bytes.min(checkpoint.bytes));
    assert!(measure(&data, data.len()).is_err());
}

#[test]
fn reconnect_period_two_needs_both_native_words() {
    let at = Stamp { slot: 2, ..STAMP };
    for first in [4, -8] {
        let mut opening = History::default();
        let mut prefix = envelope(STREAM, STAMP, 2);
        opening.encode(1, Some(first), &mut prefix);
        opening.encode(1, Some(11), &mut prefix);
        assert_eq!(receive(&prefix, STAMP).unwrap(), [Some(first), Some(11)]);
        let mut packet = envelope(CHECKPOINT, at, 1);
        opening.write(&mut packet);
        let mut residual = Vec::new();
        opening.encode(1, Some(first), &mut residual);
        assert_eq!(residual, [HALF as u8]);
        packet.extend(&residual);
        assert_eq!(receive(&packet, at).unwrap(), [Some(first)]);
        let mut cold = envelope(STREAM, at, 1);
        cold.extend(&residual);
        assert_eq!(receive(&cold, at), Err("residual without native history"));
        let mut short = envelope(CHECKPOINT, at, 1);
        short.extend([2, 1]); // period-two, but only the shared last word
        short.extend(11_i64.to_le_bytes());
        short.extend(&residual);
        assert_eq!(receive(&short, at), Err("residual without native history"));
        let other_generation = Stamp {
            generation: GENERATION + 1,
            ..at
        };
        for wrong in [STAMP, other_generation] {
            let error = receive(&packet, wrong).unwrap_err();
            assert_eq!(error, "wrong meter generation or slot");
        }
        assert!(receive(&packet[..packet.len() - 1], at).is_err());
        packet.push(0);
        assert!(receive(&packet, at).is_err());
    }
}

#[test]
fn reconnect_reset_is_literal_and_a_missing_slot_clears_history() {
    let commands = [
        (0, Some(8)),
        (0, Some(8)),
        (0, None),
        (2, Some(0)),
        (2, Some(2)),
        (2, Some(4)),
        (2, None),
        (2, Some(i64::MIN)),
        (2, Some(i64::MAX)),
        (2, Some(0)),
        (2, None),
    ];
    let mut payload = envelope(STREAM, STAMP, commands.len());
    let mut history = History::default();
    let mut tags = Vec::new();
    let mut offsets = Vec::new();
    for (mode, value) in commands {
        let at = payload.len();
        offsets.push(at);
        history.encode(mode, value, &mut payload);
        tags.push(payload[at]);
    }
    assert_eq!(
        tags,
        [
            RESTART,
            HALF as u8,
            GAP,
            RESTART + 2,
            LITERAL,
            HALF as u8,
            GAP,
            LITERAL,
            LITERAL,
            LITERAL,
            GAP,
        ]
    );
    let values = commands.map(|(_, value)| value);
    assert_eq!(receive(&payload, STAMP).unwrap(), values);

    // Re-envelope the exact bytes at authorized record offsets; the oracle
    // is the original counts, not an encoder or a predicted success bit.
    for cut in [2, 6, 10] {
        let stamp = at(cut);
        let expected = &values[cut..];
        let mut cold = envelope(STREAM, stamp, expected.len());
        cold.extend(&payload[offsets[cut]..]);
        match cut {
            6 => assert_eq!(receive(&cold, stamp), Err("literal before predictor start")),
            _ => {
                assert_eq!(receive(&cold, stamp).unwrap(), expected);
                assert_eq!(receive(&cold, STAMP), Err("wrong meter generation or slot"));
            }
        }
    }

    let mut broken = envelope(STREAM, STAMP, 3);
    broken.extend([RESTART]);
    broken.extend(8_i64.to_le_bytes());
    broken.extend([GAP, HALF as u8]);
    assert_eq!(
        receive(&broken, STAMP),
        Err("residual without native history")
    );
}
