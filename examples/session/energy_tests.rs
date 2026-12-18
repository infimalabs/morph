use super::replay::{Arrival, OPEN, quote, receive, wire_costs};
use super::*;
use std::collections::BTreeMap;

#[test]
fn energy_bill_matches_direct_histories_and_checkpoint_widths() {
    // Group literal four-tick usage histories by exactly what each policy
    // delivered. The referee never lifts residues or enumerates totals.
    const TICKS: u16 = 4;
    const OPENINGS: u32 = 2 * MODULUS as u32;
    type Archive = BTreeMap<[Vec<u8>; 3], (u64, u64, u64, u64)>;
    for end in 2..=TICKS {
        for cut in 1..end {
            let desk = Window {
                start: OPEN,
                cut,
                end,
                max_per_tick: MAX_PER_TICK,
            };
            for (full_start, boundary, full_end) in [
                (false, None, false),
                (false, None, true),
                (true, None, true),
                (false, Some(false), false),
                (false, Some(true), false),
                (true, Some(true), true),
            ] {
                let mut archive = Archive::new();
                for opening in 0..OPENINGS {
                    for mut code in 0..(1 + MAX_PER_TICK as u32).pow(end.into()) {
                        let mut abs = [opening; 3];
                        let mut total = 0_u64;
                        let mut paid = 0_u64;
                        for slot in 1..=end {
                            let step = code % (1 + MAX_PER_TICK as u32);
                            code /= 1 + MAX_PER_TICK as u32;
                            total += u64::from(step);
                            paid += u64::from(step) * RATE[usize::from(slot > cut)];
                            if slot == cut {
                                abs[1] += total as u32;
                            }
                        }
                        abs[2] += total as u32;
                        let [a, b, c] = abs;
                        let low = |t, v, f| Frame::encode(OPEN.with_tick(t), v, f).bytes().to_vec();
                        let key = [
                            low(0, a, full_start),
                            boundary.map_or_else(Vec::new, |full| low(cut, b, full)),
                            low(end, c, full_end),
                        ];
                        let r = archive.entry(key).or_insert((total, total, paid, paid));
                        r.0 = r.0.min(total);
                        r.1 = r.1.max(total);
                        r.2 = r.2.min(paid);
                        r.3 = r.3.max(paid);
                    }
                }
                for ([a, b, c], (lo, hi, min_bill, max_bill)) in archive {
                    // Full-cut/full-end stamps near the sampled opening-range
                    // upper boundary could have another admissible opening
                    // above the finite referee's enumeration domain.
                    let outside = [(&b, cut), (&c, end)].into_iter().any(|(frame, t)| {
                        matches!(Word::parse(OPEN.with_tick(t), frame), Some(Word::Full(x)) if x >= u64::from(OPENINGS))
                    });
                    if !full_start && outside {
                        continue;
                    }
                    let got = desk
                        .solve(&a, (!b.is_empty()).then_some(b.as_slice()), &c)
                        .unwrap();
                    assert_eq!(
                        got,
                        Answers {
                            usage: Some(lo..=hi),
                            invoice: Some(min_bill..=max_bill)
                        }
                    );
                }
            }
        }
    }
}

#[test]
fn energy_bill_refuses_missing_wrap_index_and_mixed_epochs() {
    let frame = |t, value, full| Frame::encode(OPEN.with_tick(t), value, full);
    let short = Window {
        start: OPEN,
        cut: 1,
        end: 2,
        max_per_tick: MAX_PER_TICK,
    };
    for (opening, total) in [(0, 2), (6, 4)] {
        let got = short
            .solve(
                frame(0, opening, false).bytes(),
                None,
                frame(2, opening + total, false).bytes(),
            )
            .unwrap();
        assert_eq!(exact(&got.usage), Some(total.into()));
        assert!(exact(&got.invoice).is_none());
    }
    let long = Window {
        cut: 2,
        end: 4,
        ..short
    };
    let start = frame(0, 6, false);
    let end = frame(4, 14, true);
    assert_eq!(
        long.solve(start.bytes(), None, end.bytes()).unwrap().usage,
        Some(0..=8)
    );
    let exact_usage = long
        .solve(frame(0, 6, true).bytes(), None, end.bytes())
        .unwrap();
    assert_eq!(exact(&exact_usage.usage), Some(8));
    assert!(exact(&exact_usage.invoice).is_none());

    let wide_cut = Window {
        cut: 3,
        end: 6,
        ..short
    };
    let start = frame(0, 6, true);
    let end = frame(wide_cut.end, 6 + MODULUS as u32, true);
    let boundary = frame(wide_cut.cut, 6, false);
    let ambiguous = wide_cut
        .solve(start.bytes(), Some(boundary.bytes()), end.bytes())
        .unwrap();
    assert_eq!(exact(&ambiguous.usage), Some(MODULUS));
    assert_eq!(
        ambiguous.invoice,
        Some(RATE[0] * MODULUS..=RATE[1] * MODULUS)
    );
    let boundary = frame(wide_cut.cut, 6, true);
    let narrowed = wide_cut
        .solve(start.bytes(), Some(boundary.bytes()), end.bytes())
        .unwrap();
    assert_eq!(exact(&narrowed.invoice), Some(RATE[1] * MODULUS));

    let start = frame(0, 6, false);
    let reset = Frame::encode(
        Stamp {
            epoch: OPEN.epoch + 1,
            ..OPEN.with_tick(4)
        },
        14,
        true,
    );
    assert!(long.solve(start.bytes(), None, reset.bytes()).is_none());
    let wrong_stamp = frame(2, 7, false);
    assert!(
        short
            .solve(
                start.bytes(),
                Some(wrong_stamp.bytes()),
                frame(2, 10, false).bytes()
            )
            .is_none()
    );
    let no_pair = short
        .solve(start.bytes(), None, frame(2, 13, false).bytes())
        .unwrap();
    assert_eq!(no_pair, Answers::default());
}

#[test]
fn energy_bill_buys_by_deadline_and_full_stream_can_win() {
    let fast = receive(0, 6, 2, Arrival::OnTime);
    let missing = receive(0, 6, 2, Arrival::Missing);
    let late = receive(0, 6, 2, Arrival::Late);
    let tie = receive(0, 6, 3, Arrival::OnTime);
    assert_eq!(exact(&fast.result.usage), Some(4));
    assert_eq!(exact(&fast.result.invoice), Some(17));
    assert!(fast.accepted);
    assert_eq!(fast.reply_bytes, LOW);
    for reply in [&missing, &late, &tie] {
        assert_eq!(exact(&reply.result.usage), Some(4));
        assert_eq!(reply.result.invoice, Some(11..=17));
        assert!(!reply.accepted);
    }
    assert_eq!(
        (
            missing.attempt,
            missing.request_bytes,
            missing.reply_bytes,
            missing.fees
        ),
        (1, REQUEST, 0, 2)
    );
    assert_eq!(
        (
            late.attempt,
            late.request_bytes,
            late.reply_bytes,
            late.fees
        ),
        (1, REQUEST, LOW, 2)
    );
    assert_eq!(
        (tie.attempt, tie.request_bytes, tie.reply_bytes, tie.fees),
        (0, 0, 0, 0)
    );
    assert_eq!((quote(2).stop, quote(2).informed), (81, 54));
    assert_eq!(wire_costs(1), (30, 29, 2));
    assert_eq!(wire_costs(3), (70, 73, 6));
}
