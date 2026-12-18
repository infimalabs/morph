use super::*;
use std::collections::BTreeSet;

#[test]
fn meter_menu_counts_only_reachable_answer_patterns() {
    assert!(!reachable([[1, 1], [0, 0]], 1));
    for m in 0..=6 {
        let mut cells = BTreeSet::new();
        let mut answers = BTreeSet::new();
        for x in -m..=m {
            for y in -m..=m {
                let bits = [x + y, x - y].map(|v| CUTS.map(|t| v >= t));
                cells.insert(bits.map(|axis| axis.into_iter().filter(|&b| b).count()));
                answers.insert(bits);
            }
        }
        let labels = alphabet(m);
        assert_eq!(answers.len(), labels.len());
        assert!(cells.into_iter().eq(labels.iter().copied()));
        if m == M {
            assert_eq!(labels.len(), 9);
        }
    }
}

#[test]
fn meter_menu_decisions_match_every_native_preimage() {
    let labels = alphabet(M);
    let stamp = Stamp::batch(0, 1);
    for x in -M..=M {
        for y in -M..=M {
            let pair = [x, y];
            for format in [Format::Dense, Format::Bins, Format::Bitmap, Format::Native] {
                let frame = format.send(stamp, &[pair], &labels);
                let record = format.receive(stamp, &frame, 0, &labels).unwrap();
                for axis in 0..2 {
                    for cut in -2 * M..=2 * M + 1 {
                        let mut possible = [false; 2];
                        for a in -M..=M {
                            for b in -M..=M {
                                let agrees = CUTS.iter().all(|&t| {
                                    (a + b >= t) == (x + y >= t) && (a - b >= t) == (x - y >= t)
                                });
                                let fits = if matches!(format, Format::Native) {
                                    pair == [a, b]
                                } else {
                                    agrees
                                };
                                if fits {
                                    possible[usize::from([a + b, a - b][axis] >= cut)] = true;
                                }
                            }
                        }
                        let expected = (possible[0] != possible[1]).then_some(possible[1]);
                        assert_eq!(
                            record.answer(axis, cut),
                            expected,
                            "{format:?} {pair:?} {axis} >= {cut}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn meter_menu_changing_the_question_costs_a_stamped_reply() {
    let labels = alphabet(M);
    let stamp = Stamp::batch(1, 1);
    let frozen = Format::Dense.send(stamp, &[[1, 1]], &labels);
    assert_eq!(frozen, Format::Dense.send(stamp, &[[0, 0]], &labels));
    let old = Format::Dense.receive(stamp, &frozen, 0, &labels).unwrap();
    assert_eq!(old.answer(0, 1), None);
    let reply = Format::Native.send(stamp, &[[1, 1]], &labels);
    let ask = |frame: &[u8], at| {
        wire::refine(old, stamp, frame, &labels, at, 1).and_then(|row| row.answer(0, 1))
    };
    assert_eq!(ask(&reply, 1), Some(true));
    assert_eq!(ask(&reply, 2), None);
    assert_eq!(
        ask(&Format::Native.send(stamp, &[[0, 0]], &labels), 1),
        Some(false)
    );
    assert_eq!(
        ask(&Format::Native.send(stamp, &[[4, 4]], &labels), 1),
        None
    );
    assert_eq!(ask(&reply[..reply.len() - 1], 1), None);
    for field in 0..stamp.encode().len() {
        let mut wrong = reply.clone();
        wrong[field] ^= 1;
        assert_eq!(ask(&wrong, 1), None);
        assert!(Format::Native.receive(stamp, &wrong, 0, &labels).is_none());
    }
    let capture = Stamp::batch(0, ROWS.len());
    let [dense, bins, bitmap, native] =
        [Format::Dense, Format::Bins, Format::Bitmap, Format::Native].map(|format| {
            let frame = format.send(capture, &ROWS, &labels);
            for (i, [x, y]) in ROWS.into_iter().enumerate() {
                let row = format.receive(capture, &frame, i, &labels).unwrap();
                for threshold in CUTS {
                    assert_eq!(row.answer(0, threshold), Some(x + y >= threshold));
                    assert_eq!(row.answer(1, threshold), Some(x - y >= threshold));
                }
            }
            frame.len()
        });
    assert_eq!(
        Format::Bins.send(stamp, &[[1, 1]], &labels).len(),
        frozen.len()
    );
    assert!(dense < bins && bins < native && native < bitmap);
    assert!(dense + stamp.encode().len() + reply.len() > native);
}
