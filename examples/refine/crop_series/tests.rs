use super::*;

const POINT: Rect = Rect {
    x: 8,
    y: 7,
    w: 1,
    h: 1,
};
const TILE_BIT: u64 = 2;

fn source(image: &[u8; N]) -> Source<'_> {
    Source {
        image,
        stamp: archive::STAMP,
        grant: GRANT,
        retained: GRANT,
        stale: 0,
    }
}

fn point(id: usize, release: u64, deadline: u64, rights: u64) -> Entry {
    entry(id, release, deadline, POINT, PATCH_LIMIT, rights)
}

#[test]
fn crop_series_reuses_until_exact_expiry_and_honors_new_rights() -> Fallible<()> {
    let image = fixture();
    let source = source(&image);
    let rounds = [
        point(1, 4, 7, GRANT),   // tile arrives at 7, expires at 15
        point(2, 7, 9, GRANT),   // same tile, no time to buy again
        point(3, 9, 12, 0),      // cached but not currently permitted
        point(4, 15, 18, GRANT), // expiry, buy again
    ];
    let keep = replay_series(source, &rounds, Arm::Cache, false)?;
    let forget = replay_series(source, &rounds, Arm::Forget, false)?;
    assert_eq!(
        keep.outcomes.iter().map(|r| r.answer).collect::<Vec<_>>(),
        [Some(true), Some(true), None, Some(true)]
    );
    assert_eq!(keep.outcomes[2].stop, Stop::Denied);
    assert_eq!(forget.outcomes[1].stop, Stop::InFlight);
    assert_eq!(keep.outcomes[3].at, 18);
    assert_eq!(keep.bill.frames, [1, 2, 2]);
    assert_eq!(forget.bill.frames, [1, 3, 3]);
    assert_eq!(keep.bill.bytes, [140, 22, 152]);
    assert_eq!(keep.bill.escapes, 4);
    let raw = replay_series(source, &rounds[..1], Arm::Raw, false)?;
    assert_eq!(raw.outcomes[0].answer, Some(true));
    assert_eq!(raw.bill.bytes, [0, 14, 16]);
    assert_eq!(raw.outcomes[0].at, 6);
    Ok(())
}

#[test]
fn crop_series_late_is_not_missing_or_stale() -> Fallible<()> {
    let image = fixture();
    let source = source(&image);
    let rounds = [point(1, 4, 5, GRANT), point(2, 6, 9, GRANT)];
    let late = replay_series(source, &rounds, Arm::Cache, false)?;
    assert_eq!(
        late.outcomes,
        [
            Outcome {
                answer: None,
                at: 5,
                stop: Stop::InFlight
            },
            Outcome {
                answer: Some(true),
                at: 7,
                stop: Stop::Answer
            },
        ]
    );
    assert_eq!(late.bill.frames, [1, 1, 1]);
    assert_eq!(late.drain, 7);
    let absent = replay_series(
        Source {
            retained: GRANT & !TILE_BIT,
            ..source
        },
        &rounds,
        Arm::Cache,
        false,
    )?;
    assert!(absent.outcomes.iter().all(|r| r.stop == Stop::NotRetained));
    assert_eq!(absent.bill.frames, [1, 0, 0]);
    let stale = replay_series(
        Source {
            stale: TILE_BIT,
            ..source
        },
        &rounds,
        Arm::Cache,
        false,
    )?;
    assert_eq!(stale.outcomes[1].answer, None);
    assert_eq!(stale.outcomes[1].stop, Stop::InFlight);
    assert_eq!(stale.drain, 10);
    let stale_only = replay_series(
        Source {
            stale: TILE_BIT,
            ..source
        },
        &[point(3, 4, 8, GRANT)],
        Arm::Cache,
        false,
    )?;
    assert_eq!(stale_only.outcomes[0].stop, Stop::Rejected);
    Ok(())
}

#[test]
fn crop_series_equal_summaries_do_not_settle_partial_pixels() -> Fallible<()> {
    let image = fixture();
    let mut other = image;
    other.swap(7 * W + SIDE, SIDE);
    assert_eq!(
        summary(&image, archive::STAMP),
        summary(&other, archive::STAMP)
    );
    for (image, want) in [(&image, true), (&other, false)] {
        let queries = [
            entry(
                0,
                4,
                7,
                Rect {
                    x: SIDE,
                    y: 0,
                    w: SIDE,
                    h: SIDE,
                },
                PATCH_LIMIT,
                0,
            ),
            entry(
                1,
                7,
                7,
                Rect {
                    x: W,
                    y: W,
                    w: 0,
                    h: 0,
                },
                0,
                0,
            ),
            point(2, 7, 10, 0),
            point(3, 10, 14, GRANT),
        ];
        let run = replay_series(source(image), &queries, Arm::Cache, false)?;
        assert_eq!(
            run.outcomes.iter().map(|r| r.answer).collect::<Vec<_>>(),
            [Some(true), Some(true), None, Some(want)]
        );
        assert_eq!(run.bill.frames, [1, 1, 1]);
    }
    Ok(())
}

// Literal row-major referee for the four one-pixel intersections of PATCH.
// At each unrevealed tile, enumerate inside intensities that the other 63
// pixels could complete. Enumerate subsets and then the earliest reachable
// certificate under longest-range-first, one turn per request plus two per reply.
#[test]
fn crop_series_tiny_hindsight_certificate_beats_widest_first_by_one() -> Fallible<()> {
    let image = fixture();
    let seen: [(u32, u32); 4] = [(0, 0), (SIDE, 0), (0, SIDE), (SIDE, SIDE)].map(|(x, y)| {
        let r = Rect {
            x,
            y,
            w: SIDE,
            h: SIDE,
        };
        let px = x.max(PATCH.x);
        let py = y.max(PATCH.y);
        (u32::from(image[py * W + px]), replay::direct(&image, r))
    });
    let threshold = PATCH_LIMIT + 0x7e;
    let combinations = |subset: u64| {
        seen.iter()
            .enumerate()
            .fold((0, 0), |(lo, hi), (i, &(actual, sum))| {
                if subset & (1 << i) != 0 {
                    return (lo + actual, hi + actual);
                }
                let mut possible = (0..=WHITE)
                    .filter(|&pixel| pixel <= sum && sum - pixel <= WHITE * (AREA as u32 - 1));
                let least = possible.next().unwrap();
                (lo + least, hi + possible.next_back().unwrap_or(least))
            })
    };
    let best = (0..=GRANT)
        .filter(|&subset| {
            let (lo, hi) = combinations(subset);
            lo >= threshold || hi < threshold
        })
        .map(u64::count_ones)
        .min();
    assert_eq!(best, Some(2));
    assert_eq!(combinations(0b1010).0, threshold);
    let tape = [entry(1, 4, 13, PATCH, threshold, GRANT)];
    let reader = replay_series(source(&image), &tape, Arm::Cache, false)?;
    assert_eq!(reader.outcomes[0].answer, Some(true));
    assert_eq!(reader.outcomes[0].at, 13);
    assert_eq!(reader.bill.frames[Kind::Request as usize], 3);
    assert_eq!(4 + u64::from(best.unwrap()) * 3, 10);
    Ok(())
}

#[test]
fn crop_series_refuses_duplicate_or_overlapping_queries() -> Fallible<()> {
    let ok = "1 4 8 7 2 2 200 7 f\n2 7 8 7 1 1 125 9 all";
    assert_eq!(tape(ok)?.len(), 2);
    assert!(tape(&ok.replace("2 7", "1 7")).is_err());
    assert!(tape(&ok.replace("2 7", "2 6")).is_err());
    assert!(tape(&ok.replace("2 7", "2 10")).is_err());
    Ok(())
}

#[test]
fn crop_series_escape_can_move_delivery_past_a_turn() -> Fallible<()> {
    let plain = [0; link::BYTES_PER_TURN - 1];
    let mut escaped = plain;
    escaped[0] = 0x7e;
    for (body, at) in [(plain, 1), (escaped, 2)] {
        let mut link = Link::default();
        let frame = link.send(0, Kind::Reply, &body);
        assert_eq!(frame.arrival, at);
        assert_eq!(frame.read()?, body);
    }
    Ok(())
}
