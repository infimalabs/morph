//! A synthetic control for the information lost by reading one channel.
use super::{Backwards, Settings, Stream, backwards, parse_laws};

mod dirt;
mod signs;

pub(super) fn fresh() -> Stream {
    let settings = Settings {
        // Withhold the sixth turn. The readers see neither the sample clock
        // nor the other channels, and learn only from their own receipts.
        laws: parse_laws("-1 1; 1 0 1"),
        ..Settings::default()
    };
    Stream::new(&settings, &[1.0], 1).unwrap()
}

// Twice the signed area swept by consecutive points in the plane of
// channel differences. Common offsets cancel. Swapping B and C negates it.
pub(super) fn sweep([a, b, c]: [i64; 3], [x, y, z]: [i64; 3]) -> i128 {
    let [a, b, c, x, y, z] = [a, b, c, x, y, z].map(i128::from);
    (a - b) * (y - z) - (b - c) * (x - y)
}

pub(super) fn sample(t: usize) -> [i64; 3] {
    // 20 cos(t pi/3), delayed by zero, two and four samples.
    [0, 4, 2].map(|shift| [20, 10, -10, -20, -10, 10][(t + shift) % 6])
}

#[test]
fn synchronized_turns_distinguish_the_orders_that_a_alone_cannot() {
    let mut forward = [fresh(), fresh(), fresh()];
    let mut reverse = [fresh(), fresh(), fresh()];
    let swap = |[a, b, c]: [i64; 3]| [a, c, b];
    for t in 0..48 {
        let now = sample(t);
        let next = sample(t + 1);
        assert_eq!(sweep(now, next), 900);
        assert_eq!(sweep(swap(now), swap(next)), -900);
        if t % 3 == 0 {
            // Half-cycle sampling loses the distinction even on all wires.
            assert_eq!(now, swap(now));
        }
        for (readers, row) in [(&mut forward, now), (&mut reverse, swap(now))] {
            for (reader, word) in readers.iter_mut().zip(row) {
                reader.push(word);
            }
        }
        assert_eq!(forward[0].pending, reverse[0].pending);
        assert_eq!(forward[0].tally, reverse[0].tally);
    }
    for reader in forward.iter().chain(&reverse) {
        let (law, _) = reader.pending.expect("a forecast from the learned law");
        assert!(law >= reader.given);
        assert_eq!(reader.laws[law], [1, -1, 1]);
    }
}

#[test]
fn synchronized_turns_cannot_tell_a_reversal_from_an_exchange_or_a_long_lag() {
    let exchange = |[a, b, c]: [i64; 3]| [a, c, b];
    let rotate = |[a, b, c]: [i64; 3]| [b, c, a];
    // Rows `lag` ticks apart on the six-tick wave. Short of half a cycle
    // the sweep is forwards, at half a cycle it is nothing, and past it
    // the same forward feed sweeps backwards.
    for (lag, area) in [(1, 900), (2, 900), (3, 0), (4, -900), (5, -900), (6, 0)] {
        for t in 0..6 {
            let (old, new) = (sample(t), sample(t + lag));
            assert_eq!(sweep(old, new), area);
            // Read backwards, or with B and C exchanged, the sweep is
            // negated. Both together restore it, and so does passing the
            // channels round.
            assert_eq!(sweep(new, old), -area);
            assert_eq!(sweep(exchange(old), exchange(new)), -area);
            assert_eq!(sweep(exchange(new), exchange(old)), area);
            assert_eq!(sweep(rotate(old), rotate(new)), area);
        }
    }
}

#[test]
fn a_reversal_and_an_exchange_collide_on_the_balanced_turn_until_one_gain_differs() {
    let exchange = |[a, b, c]: [i64; 3]| [a, c, b];
    let signs = |rows: &[[i64; 3]]| -> Vec<i128> {
        rows.windows(2)
            .map(|pair| sweep(pair[0], pair[1]).signum())
            .collect()
    };
    let peaks = |rows: &[[i64; 3]]| -> [i64; 3] {
        std::array::from_fn(|j| rows.iter().map(|row| row[j].abs()).max().unwrap())
    };
    for gain in [1, 2] {
        // One whole turn with both ends, B amplified by `gain`.
        let forward: Vec<_> = (0..=6)
            .map(|t| {
                let [a, b, c] = sample(t);
                [a, gain * b, c]
            })
            .collect();
        let reversed: Vec<_> = forward.iter().rev().copied().collect();
        let exchanged: Vec<_> = forward.iter().copied().map(exchange).collect();
        let both: Vec<_> = reversed.iter().copied().map(exchange).collect();
        assert_eq!(signs(&forward), [1; 6]);
        assert_eq!(signs(&reversed), [-1; 6]);
        assert_eq!(signs(&exchanged), [-1; 6]);
        assert_eq!(signs(&both), [1; 6]);
        // Balanced, reading backwards is the exchange row for row, so no
        // reading can tell them apart. One louder channel breaks the tie:
        // it stays put when time reverses and moves when wires exchange.
        assert_eq!(reversed == exchanged, gain == 1);
        assert_eq!(both == forward, gain == 1);
        assert_eq!(peaks(&reversed), peaks(&forward));
        assert_eq!(peaks(&exchanged), [20, 20, 20 * gain]);
    }
}

/// A reader that keeps `reader`'s laws but none of its receipts, for after
/// a known missing row: the structure survives, only alignment is lost.
fn realigned(reader: &Stream) -> Stream {
    let settings = Settings {
        laws: Ok(reader.laws.clone()),
        ..Settings::default()
    };
    Stream::new(&settings, &[1.0], 1).unwrap()
}

/// Right, wrong and withheld forecasts over every channel, each scored
/// before its receipt, and the readers at the end. A missing row restarts
/// every reader, realigned with `carry` and fresh without.
fn replay(rows: impl Iterator<Item = Option<[i64; 3]>>, carry: bool) -> ([usize; 3], [Stream; 3]) {
    let mut readers = [fresh(), fresh(), fresh()];
    let mut score = [0; 3];
    for row in rows {
        let Some(row) = row else {
            readers = readers.each_ref().map(|reader| match carry {
                true => realigned(reader),
                false => fresh(),
            });
            continue;
        };
        for (reader, word) in readers.iter_mut().zip(row) {
            score[match reader.pending {
                Some((_, value)) if value == word => 0,
                Some(_) => 1,
                None => 2,
            }] += 1;
            reader.push(word);
        }
    }
    (score, readers)
}

#[test]
fn a_turn_reads_the_same_law_back_and_after_a_gap_needs_only_realigning() {
    let rows: Vec<_> = (0..=48).map(|t| Some(sample(t))).collect();
    let mut gapped = rows.clone();
    gapped[24] = None;
    // Live forecasts read only earlier rows. Read back, the whole fixed
    // buffer is replayed newest first: a retrospective score, never a
    // forecast someone could have used.
    let live = replay(rows.iter().copied(), false);
    let back = replay(rows.iter().rev().copied(), false);
    for reader in live.1.iter().chain(&back.1) {
        assert_eq!(reader.laws[reader.given..], [[1, -1, 1]]);
    }
    assert_eq!(backwards(&[1, -1, 1]), Backwards::Same);
    // Same counts both ways: 20 withheld words per channel before the
    // turn's law is learned, then none wrong.
    assert_eq!((live.0, back.0), ([87, 0, 60], [87, 0, 60]));
    let back_gapped: Vec<_> = gapped.iter().rev().copied().collect();
    for (rows, after) in [(&gapped, sample(25)), (&back_gapped, sample(23))] {
        let fresh = replay(rows.iter().copied(), false);
        let carried = replay(rows.iter().copied(), true);
        // Neither restart reads across the gap.
        assert_eq!(fresh.1.each_ref().map(|r| r.words()[0]), after);
        assert_eq!(carried.1.each_ref().map(|r| r.words()[0]), after);
        // The first 24 rows score 12 right and 60 withheld either way.
        // Restarted fresh, each channel withholds 20 more; carrying the
        // learned law, 3.
        assert_eq!((fresh.0, carried.0), ([24, 0, 120], [75, 0, 69]));
    }
    // A permanent change at the gap: the turn twice as fast. The carried
    // law withholds rather than misses, and costs nothing over a fresh
    // start while the faster law is learned.
    let faster = |t: usize| [0, 1, 2].map(|shift| [20, -10, -10][(t + shift) % 3]);
    let changed = (0..=48).map(|t| match t {
        ..24 => Some(sample(t)),
        24 => None,
        _ => Some(faster(t)),
    });
    let fresh = replay(changed.clone(), false);
    let carried = replay(changed, true);
    assert_eq!((fresh.0, carried.0), ([24, 0, 120], [24, 0, 120]));
    for reader in fresh.1.iter().chain(&carried.1) {
        assert_eq!(reader.laws.last().unwrap(), &[1, 1, 1]);
    }
}

#[test]
fn synchronized_turns_score_only_consecutive_receipts() {
    let mut readers = [fresh(), fresh(), fresh()];
    for stage in ["clean", "gain", "dirt", "zero B", "gap", "return"] {
        let (mut hits, mut misses, mut abstentions) = (0, 0, 0);
        for t in 0..48 {
            if stage == "gap" && t == 23 {
                // A known missing frame breaks adjacency. Do not settle the
                // pending forecasts or let a window straddle it; keep the laws.
                readers = readers.each_ref().map(realigned);
                continue;
            }
            let mut row = sample(t);
            match stage {
                "gain" => row[1] *= 2,
                "dirt" => row[1] += dirt::disturbance(t),
                "zero B" => row[1] = 0,
                _ => (),
            }
            for (reader, word) in readers.iter_mut().zip(row) {
                match reader.pending {
                    Some((_, value)) if value == word => hits += 1,
                    Some(_) => misses += 1,
                    None => abstentions += 1,
                }
                reader.push(word);
            }
        }
        println!("{stage}: {hits} right, {misses} wrong, {abstentions} withheld");
        match stage {
            "clean" => assert!(hits > 0 && misses == 0 && abstentions > 0),
            "gain" | "dirt" => assert!(misses > 0),
            "zero B" => assert!(readers[1].words().ends_with(&[0; 48])),
            "gap" => {
                assert!(abstentions >= 3);
                assert_eq!(hits + misses + abstentions, 47 * 3);
                assert_eq!(readers[1].words()[0], sample(24)[1]);
            }
            "return" => assert_eq!(hits, 48 * 3),
            _ => unreachable!(),
        }
    }
}
