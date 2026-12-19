use super::*;

const ADDRESS: Address = Address {
    epoch: 7,
    tick: -32,
};

#[test]
fn transferred_answers_match_direct_signed_windows() {
    let mut rows = generated();
    for shift in 0..PERIOD {
        // Change exactly one B sample to exercise every phase on every wire.
        rows[28] = generated()[28].map(|n| n + i32::from(shift));
        let direct = |span: std::ops::Range<usize>| -> [i64; 3] {
            std::array::from_fn(|c| rows[span.clone()].iter().map(|row| i64::from(row[c])).sum())
        };
        let b = direct(28..48);
        let c = direct(48..58);
        let first = rows[0].map(i64::from);
        for (offer, size, mean, sample) in [
            (Offer::Relative, 60, None, None),
            (Offer::Moments, 69, Some(b), None),
            (Offer::Raw, 789, Some(b), Some(first)),
        ] {
            let mut packet = Capture::seal(&rows, ADDRESS, offer).unwrap().packet;
            assert_eq!(packet.len(), size);
            let window = receive(&packet, ADDRESS).unwrap();
            assert_eq!(window.contrast, std::array::from_fn(|i| b[i] - 2 * c[i]));
            assert_eq!(window.mean, mean);
            assert_eq!(window.first, sample);
            packet.push(0);
            assert!(receive(&packet, ADDRESS).is_err());
        }
    }
}

#[test]
fn identical_packet_cannot_supply_absolute_mean_or_another_address() {
    let original = generated();
    let raised = original.map(|row| row.map(|v| v + 1));
    let pack = |kind, rows| Capture::seal(rows, ADDRESS, kind).unwrap().packet;
    let wire = pack(Offer::Relative, &original);
    assert_eq!(wire, pack(Offer::Relative, &raised));
    let means = |rows| {
        receive(&pack(Offer::Moments, rows), ADDRESS)
            .unwrap()
            .mean
            .unwrap()
    };
    assert_eq!(means(&raised), means(&original).map(|s| s + 20));
    for end in 0..wire.len() {
        assert!(receive(&wire[..end], ADDRESS).is_err());
    }
    for wrong in [
        Address {
            epoch: 8,
            ..ADDRESS
        },
        Address { tick: 0, ..ADDRESS },
    ] {
        assert!(receive(&wire, wrong).is_err());
    }
    let mut swapped = wire;
    swapped.swap(1, 4);
    assert!(receive(&swapped, ADDRESS).is_err());
}

#[test]
fn signed_voltage_rows_need_consecutive_five_place_times() {
    use std::fmt::Write;
    let mut text = String::from("generated\n10 us\nt_sec,V1,V2,V3\n");
    for tick in 0..=64 {
        writeln!(text, "0.{tick:05},-0.00001,2.00003,-3.00000").unwrap();
    }
    assert_eq!(
        slice(text.as_bytes(), 1).unwrap(),
        [[-1, 200003, -300000]; 64]
    );
    assert!(slice(text.as_bytes(), 2).is_err());
    let missing = text.replace("0.00032,", "0.00033,");
    assert!(slice(missing.as_bytes(), 1).is_err());
}
