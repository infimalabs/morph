use super::*;

// Count escapes from the original records, not by reading the sender's bill.
fn check(input: [&[u8]; 2], bytes: bool, chunk: usize) -> Vec<(usize, usize)> {
    let mut sender = Sender::new(input, chunk, 1024, bytes).unwrap();
    let mut receiver = Receiver::default();
    let mut wire = Vec::new();
    let mut turns = Vec::new();
    let mut owed = [0_i64; 2];
    let mut sent = 0;
    while let Some(id) = sender.send(&mut wire).unwrap() {
        let start = receiver.0[id].len();
        let end = (start + chunk).min(input[id].len());
        let escapes = (start as u16)
            .to_le_bytes()
            .iter()
            .chain(&input[id][start..end])
            .filter(|&&x| x == END || x == ESC)
            .count();
        let cost = 4 + end - start + escapes;
        turns.push((id, cost));
        sent += cost;
        assert_eq!(wire.len(), cost);
        assert_eq!(sender.remaining, 1024 - sent);
        if receiver.0[1 - id].len() < input[1 - id].len() {
            let charge = if bytes { cost as i64 } else { 1 };
            owed[id] -= charge;
            owed[1 - id] += charge;
        }
        assert_eq!(sender.sharing.owed(), owed);
        let mut stream = wire.as_slice();
        let receipt = receiver.receive(&mut stream).unwrap();
        assert!(stream.is_empty());
        assert_eq!(receipt, Receipt { id, through: end });
        assert!(sender.confirm(receipt));
        wire.clear();
    }
    assert_eq!(receiver.0, input);
    turns
}

#[test]
fn escaped_bytes_change_the_third_pick() {
    let bytes = check(INPUT, true, CHUNK);
    let turns = check(INPUT, false, CHUNK);
    assert_eq!(&bytes[..3], &[(0, 12), (1, 8), (1, 8)]);
    assert_eq!(&turns[..3], &[(0, 12), (1, 8), (0, 12)]);
    assert_eq!(bytes.last(), Some(&(1, 5)));
    // The low byte of the last two offsets needs stuffing too.
    let one = check([b"", &[0; 127]], true, 1);
    assert_eq!(&one[124..], &[(1, 5), (1, 6), (1, 6)]);
    assert_eq!(check([b"abc", b""], true, 2), [(0, 6), (0, 5)]);
}

#[test]
fn the_channel_must_cover_the_reservation_not_just_the_payload() {
    let mut wire = Vec::new();
    let mut idle = Sender::new([b"", b""], CHUNK, 0, true).unwrap();
    assert_eq!(idle.send(&mut wire), Ok(None));
    assert!(Sender::new(INPUT, usize::MAX, 0, true).is_err());
    for bytes in [true, false] {
        let mut sender = Sender::new(INPUT, CHUNK, 13, bytes).unwrap();
        assert_eq!(sender.send(&mut wire), Err("cannot reserve a frame"));
        assert!(wire.is_empty());
        assert_eq!(sender.sharing.owed(), [0, 0]);
        sender.remaining += 1;
        assert_eq!(sender.send(&mut wire), Ok(Some(0)));
        assert_eq!((wire.len(), sender.remaining), (12, 2));
        wire.clear();
    }
}

#[test]
fn resume_only_at_a_confirmed_frame() {
    let mut sender = Sender::new(INPUT, CHUNK, ALLOWANCE, true).unwrap();
    let mut receiver = Receiver::default();
    let mut wire = Vec::new();
    sender.send(&mut wire).unwrap();
    assert_eq!(
        wire,
        [
            0, 0, 0, 0x7d, 0x5e, 0x7d, 0x5d, 0x7d, 0x5e, 0x7d, 0x5d, 0x7e
        ]
    );
    let mut partial = &wire[..wire.len() - 1];
    assert_eq!(receiver.receive(&mut partial), Err("incomplete"));
    let bad = &[0, 0, 0, 0x7d, 0x5e, 0x7d, 0, 0x7e][..];
    let mut cursor = bad;
    assert_eq!(receiver.receive(&mut cursor), Err("bad escape"));
    assert_eq!(cursor, bad);
    assert!(receiver.0.iter().all(Vec::is_empty));
    assert_eq!(sender.send(&mut wire), Err("awaiting receipt"));
    assert_eq!(sender.sharing.owed(), [-12, 12]);
    let mut stream = wire.as_slice();
    let first = receiver.receive(&mut stream).unwrap();
    assert!(stream.is_empty());
    assert_eq!(receiver.0[0], [0x7e, 0x7d, 0x7e, 0x7d]);
    assert!(!sender.confirm(Receipt { id: 0, through: 3 }));
    assert!(sender.confirm(first));
    assert!(!sender.confirm(first));
    assert!(receiver.receive(&mut wire.as_slice()).is_err());
    assert_eq!(sender.remaining, 70);
    assert_eq!(sender.sharing.owed(), [-12, 12]);

    // Pause with no outstanding receipt. Keep both endpoints and resume
    // from the first unread byte, even as later frames append to the log.
    let mut cursor = wire.len();
    while sender.send(&mut wire).unwrap().is_some() {
        assert!(!sender.confirm(first));
        let receipt = receiver.receive(&mut &wire[cursor..]).unwrap();
        assert!(sender.confirm(receipt));
        cursor = wire.len();
    }
    assert_eq!(receiver.0, INPUT);
    assert_eq!(wire.len(), 73);
}

#[test]
fn malformed_frames_do_not_append_even_a_partial_payload() {
    let mut receiver = Receiver::default();
    for mut stream in [
        &[0, END][..],
        &[2, 0, 0, 1, END],
        &[0, 0, 0, 1, ESC, END],
        &[0, 0, 0, 1, ESC, 0, END],
        &[0, 1, 0, 1, END],
    ] {
        let original = stream;
        assert!(receiver.receive(&mut stream).is_err());
        assert_eq!(stream, original);
        assert!(receiver.0.iter().all(Vec::is_empty));
    }
}
