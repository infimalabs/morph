use morph::search::{CapFit, CapSummary, InvertedBand};

type Band = (u128, u128);

fn direct(bands: &[Band], cap: u128) -> CapFit {
    let mut possible: Vec<_> = (0..bands.len()).filter(|&i| bands[i].0 <= cap).collect();
    possible.sort_unstable_by_key(|&i| (bands[i].0, i));
    match possible.as_slice() {
        [] => CapFit::None,
        &[slot] if bands[slot].1 <= cap => CapFit::Guaranteed { slot },
        &[slot] => CapFit::Possible { slot },
        &[first, second, ..] => CapFit::Multiple { first, second },
    }
}

#[test]
fn changing_cap_keeps_possible_and_guaranteed_separate() {
    use CapFit::*;
    let mut bands = [(2, 5), (4, 6)];
    let saved = CapSummary::prepare(&bands).unwrap();
    assert_eq!(saved.at(1), None);
    assert_eq!(saved.at(2), Possible { slot: 0 });
    assert_eq!(saved.at(3), Possible { slot: 0 });
    assert_eq!(
        saved.at(4),
        Multiple {
            first: 0,
            second: 1
        }
    );
    bands[0].1 = 3;
    assert_eq!(
        CapSummary::prepare(&bands).unwrap().at(3),
        Guaranteed { slot: 0 }
    );
    assert_eq!(saved.at(3), Possible { slot: 0 }); // a new reading requires rebuilding

    let choices: Vec<_> = (0..=3)
        .flat_map(|lo| (lo..=3).map(move |hi| (lo, hi)))
        .collect();
    for n in 0..=4 {
        for mut code in 0..choices.len().pow(n) {
            let mut input = [(0, 0); 4];
            let input = &mut input[..n as usize];
            for band in &mut *input {
                *band = choices[code % choices.len()];
                code /= choices.len();
            }
            let summary = CapSummary::prepare(input).unwrap();
            for cap in 0..=4 {
                assert_eq!(summary.at(cap), direct(input, cap), "{input:?} at {cap}");
            }
            for split in 0..=input.len() {
                let (left, right) = input.split_at(split);
                let mut kept = Vec::new();
                for (base, chunk) in [(0, left), (split, right)] {
                    match CapSummary::prepare(chunk).unwrap().at(u128::MAX) {
                        None => (),
                        Guaranteed { slot } => kept.push(base + slot),
                        Multiple { first, second } => kept.extend([base + first, base + second]),
                        Possible { .. } => unreachable!("every exact upper endpoint fits"),
                    }
                }
                kept.sort_unstable(); // feed the same global occurrence order
                let compact: Vec<_> = kept.iter().map(|&i| input[i]).collect();
                let joined = CapSummary::prepare(&compact).unwrap();
                for cap in 0..=4 {
                    let restored = match joined.at(cap) {
                        None => None,
                        Possible { slot } => Possible { slot: kept[slot] },
                        Guaranteed { slot } => Guaranteed { slot: kept[slot] },
                        Multiple { first, second } => Multiple {
                            first: kept[first],
                            second: kept[second],
                        },
                    };
                    assert_eq!(
                        restored,
                        direct(input, cap),
                        "{input:?} at {cap}, split {split}"
                    );
                }
            }
        }
    }
    let max = u128::MAX;
    let wide = CapSummary::prepare(&[(max - 1, max)]).unwrap();
    assert_eq!(wide.at(max - 1), Possible { slot: 0 });
    assert_eq!(wide.at(max), Guaranteed { slot: 0 });
    assert_eq!(
        CapSummary::prepare(&[(max, max); 2]).unwrap().at(max),
        Multiple {
            first: 0,
            second: 1
        }
    );
    assert_eq!(
        CapSummary::prepare(&[(0, 0), (1, 1), (max, 0)]),
        Err(InvertedBand { slot: 2 })
    );
}

const TRACK: i32 = 4;
const EXIT: i32 = 2;
const TRAVEL: i32 = 9;

fn walked_lifts(entry: i32) -> Vec<i32> {
    // Independent oracle: walk the folded track rather than using residues.
    let mut lifts = Vec::new();
    if entry == EXIT {
        lifts.push(entry);
    }
    for initial in [-1, 1] {
        let (mut position, mut direction) = (entry, initial);
        for elapsed in 1..=TRAVEL {
            if position == 0 || position == TRACK {
                direction = -direction;
            }
            position += direction;
            if position == EXIT {
                lifts.push(entry + initial * elapsed);
            }
        }
    }
    lifts.sort_unstable();
    lifts
}

fn clock_summary(entry: i32, lifts: &[i32], center: i32) -> CapSummary {
    let bands: Vec<_> = lifts
        .iter()
        .map(|&lift| {
            let error = u128::from((2 * (lift - entry).abs() - center).unsigned_abs());
            (error, error)
        })
        .collect();
    CapSummary::prepare(&bands).unwrap()
}

fn check_clock_fit(
    entry: i32,
    walked: &[i32],
    interval: std::ops::RangeInclusive<i32>,
    fit: CapFit,
) {
    let inside = |slot: usize| interval.contains(&(2 * (walked[slot] - entry).abs()));
    let mut matches = (0..walked.len()).filter(|&slot| inside(slot));
    match (matches.next(), matches.next(), fit) {
        (None, None, CapFit::None) => {}
        (Some(only), None, CapFit::Guaranteed { slot }) if slot == only => {}
        (Some(_), Some(_), CapFit::Multiple { first, second })
            if first != second && inside(first) && inside(second) => {}
        _ => panic!("entry {entry}, doubled clock interval {interval:?}: {fit:?}"),
    }
}

#[test]
fn a_folded_path_needs_a_two_sided_clock_reading() {
    use CapFit::{Guaranteed, Multiple};
    for entry in [EXIT, EXIT + 1] {
        let lifts: Vec<_> = (entry - TRAVEL..=entry + TRAVEL)
            .filter(|lift| {
                let residue = lift.rem_euclid(2 * TRACK);
                residue == EXIT || residue == 2 * TRACK - EXIT
            })
            .collect();
        let walked = walked_lifts(entry);
        assert_eq!(lifts, walked);
        assert_eq!(lifts, [-6, -2, 2, 6, 10]);

        // Clock centers and half-widths are in half-unit counts. Compare
        // the summary with direct membership in the original closed interval.
        for center in 0..=2 * TRAVEL {
            let saved = clock_summary(entry, &lifts, center);
            for width in 0..=2 * TRAVEL {
                check_clock_fit(
                    entry,
                    &walked,
                    center - width..=center + width,
                    saved.at(width as u128),
                );
            }
        }

        let at_eight = clock_summary(entry, &lifts, 16);
        if entry == EXIT {
            assert_eq!(
                at_eight.at(0),
                Multiple {
                    first: 0,
                    second: 4
                }
            );
        } else {
            assert_eq!(at_eight.at(0), CapFit::None);
            assert_eq!(
                at_eight.at(2),
                Multiple {
                    first: 0,
                    second: 4
                }
            );
            let saved = clock_summary(entry, &lifts, 15);
            assert_eq!(saved.at(1), Guaranteed { slot: 4 }); // [7,8], lift 10
            assert_eq!(
                saved.at(3),
                Multiple {
                    first: 4,
                    second: 0
                }
            ); // [6,9]
            let rebuilt = clock_summary(entry, &lifts, 17);
            assert_eq!(rebuilt.at(1), Guaranteed { slot: 0 }); // [8,9], lift −6
        }
    }
}

// In sixteenths: x=s+u, y=(s+8 mod 16)+v, u,v in [0,16]. Split at
// the two law boundaries (4,12) and the wrap (8). On each quarter the
// allowed set for s is an intersection of intervals with one open end.
fn supports(readings: [Option<i32>; 2], middle: bool, e: i32) -> bool {
    (0..4).any(|quarter| {
        if (quarter == 1 || quarter == 2) != middle {
            return false;
        }
        let (start, end) = (4 * quarter, 4 * (quarter + 1));
        let (mut lo, mut hi) = (start, end);
        let shift = if quarter < 2 { 8 } else { -8 };
        for (reading, offset) in readings.into_iter().zip([0, shift]) {
            if let Some(value) = reading {
                lo = lo.max(value - offset - e - 16);
                hi = hi.min(value - offset + e);
            }
        }
        lo <= hi && lo < end
    })
}

fn least_error(readings: [Option<i32>; 2], middle: bool) -> u128 {
    // For the fixture domain [0,32], 32 covers both laws. Search integer
    // errors; a continuous infimum at an open endpoint need not be feasible.
    (0..=32).find(|&e| supports(readings, middle, e)).unwrap() as u128
}

fn enumerated_error(readings: [Option<i32>; 2], middle: bool) -> u128 {
    // Twice the original scale. Intersection endpoints for integer e lie
    // on the original grid, so any nonempty interval contains a half-grid point.
    (0..32)
        .filter(|&s| (8..24).contains(&s) == middle)
        .map(|s| {
            readings
                .into_iter()
                .zip([s, (s + 16) % 32])
                .filter_map(|(reading, base)| {
                    reading.map(|r| (base - 2 * r).max(2 * r - base - 32).max(0))
                })
                .max()
                .unwrap_or(0)
        })
        .min()
        .map(|e| ((e + 1) / 2) as u128)
        .unwrap()
}

#[test]
fn joint_read_before_cap() {
    use CapFit::*;
    let thresholds = |x, y| [true, false].map(|inside| least_error([x, y], inside));
    for x in 0..=32 {
        for y in 0..=32 {
            let input = [Some(x), Some(y)];
            for inside in [true, false] {
                assert_eq!(least_error(input, inside), enumerated_error(input, inside));
            }
        }
    }
    assert_eq!(thresholds(Some(6), Option::None), [0, 0]);
    assert_eq!(thresholds(Option::None, Some(10)), [0, 0]);
    let summary =
        |x, y| CapSummary::prepare(&thresholds(Some(x), Some(y)).map(|e| (e, e))).unwrap();
    assert_eq!(thresholds(Some(6), Some(10)), [2, 0]);
    let joint = summary(6, 10);
    // Guaranteed means the exact required error fits, not that the law is true.
    assert_eq!(joint.at(0), Guaranteed { slot: 1 });
    assert_eq!(joint.at(1), Guaranteed { slot: 1 });
    assert_eq!(
        joint.at(2),
        Multiple {
            first: 1,
            second: 0
        }
    );
    assert_eq!(
        summary(16, 16).at(0),
        Multiple {
            first: 0,
            second: 1
        }
    );
    assert_eq!(summary(0, 0).at(0), None);
}
