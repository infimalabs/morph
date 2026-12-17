//! Buy one adjacent observation only when its error intervals are disjoint.
use super::{LAWS, Law, visit};

type Forecasts = [Option<[i64; 2]>; LAWS.len()];
const ALIAS: [i16; 4] = [2, 1, -2, 4];
const MIRROR: [i16; 4] = [4, -2, 1, 2];
const ALTERNATING: [i16; 4] = [-1, 1, -1, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Before,
    After,
}

fn forecasts(words: [i16; 4]) -> Forecasts {
    let (seed, tail) = words.split_first_chunk::<3>().unwrap();
    let mut outside = [None; LAWS.len()];
    visit(&LAWS, seed, tail, false, LAWS.len(), |i, _, after| {
        let [before, ..] = LAWS[i].clock().undo(seed.map(i64::from)).unwrap();
        outside[i] = Some([before, after]);
    })
    .unwrap();
    outside
}

fn choose(outside: &Forecasts, [before, after]: [bool; 2], error: u32) -> Option<Side> {
    outside.iter().flatten().nth(1)?; // At least two competing laws.
    let width = 2 * u64::from(error);
    // Prefer existing history if both choices separate.
    [(Side::Before, before), (Side::After, after)]
        .into_iter()
        .find_map(|(side, available)| {
            let col = side as usize;
            (available
                && outside.iter().enumerate().all(|(i, a)| {
                    a.is_none_or(|a| {
                        outside[i + 1..]
                            .iter()
                            .flatten()
                            .all(|b| a[col].abs_diff(b[col]) > width)
                    })
                }))
            .then_some(side)
        })
}

fn compatible(
    outside: &Forecasts,
    side: Side,
    error: u32,
    measured: i64,
) -> impl Iterator<Item = Law> {
    outside.iter().zip(LAWS).filter_map(move |(forecast, law)| {
        let value = forecast.as_ref()?[side as usize];
        (value.abs_diff(measured) <= u64::from(error)).then_some(law)
    })
}

pub(super) fn run() {
    for (words, delivery) in [
        (ALIAS, [-6, -3]),
        (MIRROR, [-3, -6]),
        (ALTERNATING, [1, -1]),
    ] {
        let outside = forecasts(words);
        println!("Outside reads for {words:?} at ±2 on the bought word:");
        for (forecast, law) in outside.iter().zip(LAWS) {
            if let Some([before, after]) = forecast {
                println!("  {:?}: before {before}, after {after}", law.label());
            }
        }
        println!(
            "  before-only {:?}; after-only {:?}",
            choose(&outside, [true, false], 2),
            choose(&outside, [false, true], 2)
        );
        if let Some(side) = choose(&outside, [true, true], 2) {
            let measured = delivery[side as usize];
            let mut fits = compatible(&outside, side, 2, measured);
            let law = fits.next().unwrap();
            assert!(fits.next().is_none());
            println!("  buy {side:?}: reading {measured} keeps {:?}", law.label());
        } else {
            println!("  buy neither: the available readings cannot separate the clocks");
        }
    }
    let touching = forecasts(ALIAS.map(|x| 2 * x));
    println!(
        "Doubled window at ±5: {:?}; one shared predecessor reading, -7.",
        choose(&touching, [true, true], 5)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_separating_tap_changes_side_when_the_window_is_reversed() {
        for (words, side, available, outcomes) in [
            (
                ALIAS,
                Side::Before,
                [true, false],
                [(-6, Law::new(2, false)), (-1, Law::new(1, true))],
            ),
            (
                MIRROR,
                Side::After,
                [false, true],
                [(-6, Law::new(2, true)), (-1, Law::new(1, false))],
            ),
        ] {
            let outside = forecasts(words);
            assert_eq!(choose(&outside, [true, true], 2), Some(side));
            assert_eq!(choose(&outside, available, 2), Some(side));
            assert_eq!(choose(&outside, available.map(|v| !v), 2), None);
            assert_eq!(choose(&outside, [false, false], 2), None);
            assert_eq!(choose(&outside, [true, true], 3), None);
            for (value, law) in outcomes {
                for error in -2..=2 {
                    assert!(compatible(&outside, side, 2, value + error).eq([law]));
                }
            }
        }
    }

    #[test]
    fn touching_intervals_and_an_alternating_alias_buy_no_read() {
        let touching = forecasts(ALIAS.map(|x| 2 * x));
        assert_eq!(choose(&touching, [true, true], 4), Some(Side::Before));
        assert_eq!(choose(&touching, [true, true], 5), None);
        let laws = [Law::new(2, false), Law::new(1, true)];
        assert!(compatible(&touching, Side::Before, 5, -7).eq(laws));
        assert!(compatible(&touching, Side::Before, 5, -12).eq([laws[0]]));
        assert!(compatible(&touching, Side::Before, 5, -2).eq([laws[1]]));

        let alternating = forecasts(ALTERNATING);
        assert_eq!(choose(&alternating, [true, true], 0), None);
        let laws = [Law::new(2, false), Law::new(2, true)];
        assert!(compatible(&alternating, Side::Before, 0, 1).eq(laws));
        assert!(compatible(&alternating, Side::After, 0, -1).eq(laws));
    }
}
