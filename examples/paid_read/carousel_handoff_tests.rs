use super::*;

const STAMP: Stamp = [7, 3];

fn literal(start: u32, rank: u32) -> bool {
    (start..start + M).any(|bin| bin % N == rank)
}

fn prefix(rank: u32, fault: usize) -> (Support, u16) {
    let (mut tick, mut bits) = (0, 0);
    let state = inspect(|gap| {
        let reply = literal(gap, rank) ^ (tick == fault);
        bits |= u16::from(reply) << tick;
        tick += 1;
        reply
    });
    assert_eq!(tick, PREFIX);
    (state, bits)
}

#[test]
fn half_handoff_matches_every_map_and_fault_slot() {
    let mut clean_labels = 0_u128;
    let mut ambiguous = false;
    for rank in 0..N {
        for fault in 0..=PREFIX + 1 {
            let (state, bits) = prefix(rank, fault);
            assert_ne!(state.0 & (1 << rank), 0);
            let code = label(state).unwrap();
            if fault >= PREFIX {
                assert_eq!(code, rank as u16);
                clean_labels |= 1 << code;
            }
            ambiguous |= code == SENTINEL;
            let sealed = frame(STAMP, Format::Chute, &[code]);
            let journal = frame(STAMP, Format::Journal, &[bits]);
            for goal in 0..N {
                let want = literal(goal, rank);
                let answer = |g| Some(literal(g, rank) ^ (fault == PREFIX));
                assert_eq!(
                    route(STAMP, Format::Chute, &sealed, goal, answer),
                    Ok(Some(want))
                );
                assert_eq!(
                    route(STAMP, Format::Journal, &journal, goal, answer),
                    Ok(Some(want))
                );
            }
        }
    }
    assert_eq!(clean_labels, u128::MAX);
    assert!(ambiguous);
}

#[test]
fn half_handoff_eleven_reads_recover_every_rank() {
    for rank in 0..N {
        for fault in 0..=LOCATE {
            let mut tick = 0;
            let (live, _) = locate(|gap| {
                let yes = literal(gap, rank) ^ (tick == fault);
                tick += 1;
                yes
            });
            assert_eq!((live, tick), (1 << rank, LOCATE));
            let sealed = frame(STAMP, Format::Rank, &[live.trailing_zeros() as u16]);
            for goal in 0..N {
                let answer = route(STAMP, Format::Rank, &sealed, goal, |_| {
                    panic!("rank must not scan")
                });
                assert_eq!(answer, Ok(Some(literal(goal, rank))));
            }
        }
    }
    for reads in [PREFIX, PREFIX + 1] {
        assert!((N as usize) * (reads + 1) > 1 << reads);
    }
}

#[test]
fn half_handoff_refuses_without_evidence_or_rights() {
    let frame_yes = frame(STAMP, Format::Chute, &[0]);
    assert_eq!(
        route([7, 4], Format::Chute, &frame_yes, 0, |_| panic!(
            "wrong stamp"
        )),
        Err("wrong stamp, format or frame size")
    );
    let mut malformed = frame_yes;
    malformed[HEADER] = (SENTINEL + 1) as u8;
    assert_eq!(
        route(STAMP, Format::Chute, &malformed, 0, |_| panic!(
            "malformed code"
        )),
        Err("malformed handoff code")
    );
    let sentinel = frame(STAMP, Format::Chute, &[SENTINEL]);
    assert_eq!(
        route(STAMP, Format::Chute, &sentinel, 0, |_| None),
        Ok(None)
    );
    let inconsistent = (0..1_u16 << PREFIX)
        .find(|bits| {
            let mut tick = 0;
            label(inspect(|_| {
                let yes = bits & (1 << tick) != 0;
                tick += 1;
                yes
            }))
            .is_none()
        })
        .unwrap();
    let journal = frame(STAMP, Format::Journal, &[inconsistent]);
    assert_eq!(
        route(STAMP, Format::Journal, &journal, 0, |_| panic!(
            "inconsistent input"
        )),
        Err("inconsistent transcript")
    );
}

#[test]
fn half_handoff_equal_single_wire_width_but_distinct_batches() {
    for (format, codes, single, packed) in [
        (Format::Chute, [0, 1, 17, 31, 65, 95, 127, SENTINEL], 1, 8),
        (Format::Rank, [0, 1, 17, 31, 65, 95, 126, 127], 1, 7),
        (Format::Journal, [0, 1, 17, 31, 130, 255, 256, 511], 2, 9),
    ] {
        assert_eq!(frame(STAMP, format, &codes[..1]).len(), HEADER + single);
        let bytes = frame(STAMP, format, &codes);
        assert_eq!(bytes.len(), HEADER + packed);
        let body = open(STAMP, format, BATCH, &bytes).unwrap();
        for (i, code) in codes.into_iter().enumerate() {
            assert_eq!(
                (body >> (format.width() * i)) & ((1 << format.width()) - 1),
                u128::from(code)
            );
        }
    }
}
