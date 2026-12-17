use super::{Backwards, backwards, polynomial};
use core::fmt::Write;
use morph::experimental::polynomial::{CoprimeSplit, Projectors};
use morph::polynomial::cadence;

pub(super) const HORIZON: usize = 12;

/// Only the forecast counts change while a law stays on the list.
#[derive(Debug)]
pub(super) struct Description {
    pub name: String,
    pub parts: String,
    pub reverse: Backwards,
    /// What separates the samples the law forecasts from into their parts:
    /// none for a law of one block or whose split was refused.
    pub projectors: Option<Projectors>,
}

impl Description {
    pub fn new(law: &[i64]) -> Self {
        let wide: Vec<_> = law.iter().copied().map(i128::from).collect();
        let (parts, projectors) = match CoprimeSplit::new(&wide) {
            Err(_) => ("split refused".into(), None),
            Ok(split) if split.blocks().len() == 1 => (returns(&wide, &split), None),
            Ok(split) => {
                let mut parts = returns(&wide, &split);
                let projectors = Projectors::new(&split).ok();
                if projectors.is_none() {
                    parts.push_str("; parts not drawn: exact arithmetic exhausted");
                }
                (parts, projectors)
            }
        };
        Self {
            name: polynomial(law),
            parts,
            reverse: backwards(&wide),
            projectors,
        }
    }
}

fn returns(law: &[i128], split: &CoprimeSplit) -> String {
    let whole = split.blocks().len() == 1;
    let mut out = String::from(if whole { "unsplit: " } else { "parts: " });
    for (i, block) in split.blocks().iter().enumerate() {
        if i != 0 {
            out.push_str("; ");
        }
        if block.multiplicity() > 1 {
            let _ = write!(
                out,
                "({})^{}: ",
                polynomial(block.factor()),
                block.multiplicity()
            );
        } else if !whole || block.factor() != law {
            let _ = write!(out, "{}: ", polynomial(block.factor()));
        }
        // The root alone may return even though the whole repeated block does not.
        match cadence(block.power(), HORIZON) {
            Ok(Some((ticks, scale))) => {
                let unit = if ticks == 1 { "tick" } else { "ticks" };
                let _ = write!(out, "{ticks} {unit} ×{scale}");
            }
            Ok(None) => {
                let _ = write!(out, "no return within {HORIZON} ticks");
            }
            Err(_) => out.push_str("return search refused"),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stream::Shape;
    use crate::scene::{PALETTE, STRIDE, Settings, Stream};

    #[test]
    fn level_alternation_and_sixth_turn_return_at_different_scales() {
        let mut stream = Stream::new(&Settings::default(), &[1.0], 1).unwrap();
        for t in 0..48 {
            stream.push(10 + [2, -2][t % 2] + [0, 1, 1, 0, -1, -1][t % 6]);
        }
        let mut out = String::new();
        stream.summary(&mut out);
        let learned = out
            .lines()
            .find(|s| s.starts_with("x^4 - x^3 + x - 1*"))
            .unwrap_or_else(|| panic!("{out}"));
        let split = CoprimeSplit::new(&[-1, 1, 0, -1, 1]).unwrap();
        assert_eq!(split.blocks().len(), 3);
        for block in split.blocks() {
            let factor = polynomial(block.factor());
            let (ticks, scale) = cadence(block.power(), HORIZON).unwrap().unwrap();
            let unit = if ticks == 1 { "tick" } else { "ticks" };
            assert!(
                learned.contains(&format!("{factor}: {ticks} {unit} ×{scale}")),
                "{learned}"
            );
        }
        assert!(learned.contains("x^2 - x + 1: 3 ticks ×-1"));
    }

    #[test]
    fn an_unsplit_power_is_not_a_simple_root_or_a_refusal() {
        let mut too_wide = vec![0; morph::experimental::polynomial::MAX_DEGREE + 2];
        too_wide[0] = -1;
        *too_wide.last_mut().unwrap() = 1;
        let settings = Settings {
            laws: Ok(vec![vec![1, -2, 1], vec![-2, 1], too_wide]),
            ..Settings::default()
        };
        let stream = Stream::new(&settings, &[1.0], 1).unwrap();
        let mut out = String::new();
        stream.summary(&mut out);
        assert!(out.contains("unsplit: (x - 1)^2: no return within 12 ticks"));
        assert!(out.contains("unsplit: 1 tick ×2"));
        assert!(out.lines().any(|s| s.ends_with("split refused")));
        assert!(!out.contains("irreducible"));
    }

    #[test]
    fn three_superposed_vibrations_are_drawn_as_exact_parts() {
        // Parts are drawn in the time chart, which an auto chart leaves for
        // this order-four law.
        let time = Settings {
            shape: Some(Shape::Time),
            ..Settings::default()
        };
        let mut stream = Stream::new(&time, &[1.0], 1).unwrap();
        for t in 0..48 {
            stream.push(10 + [2, -2][t % 2] + [0, 1, 1, 0, -1, -1][t % 6]);
        }
        let law = [-1, 1, 0, -1, 1];
        let k = stream.laws.iter().position(|l| *l == law).unwrap();
        let scale = stream.descriptions[k].projectors.as_ref().unwrap().scale();
        // Every forecast the split law issues is parted, through the newest.
        assert!(stream.parted.iter().all(|p| p.law == k));
        assert_eq!(stream.parted.len() as u64, stream.forecasts[k]);
        assert_eq!(stream.parted.last().map(|p| p.at), Some(47));
        for p in &stream.parted {
            let parts = &stream.parts[p.start..p.start + 3];
            let word = i128::from(stream.words[p.at]);
            assert_eq!(parts.iter().sum::<i128>(), scale * word);
        }
        // Each block's trace obeys that block's power alone.
        let split = CoprimeSplit::new(&law.map(i128::from)).unwrap();
        let mut steps = 0;
        for (b, block) in split.blocks().iter().enumerate() {
            let power = block.power();
            for run in stream.parted.windows(power.len()) {
                if run.windows(2).all(|w| w[1].at == w[0].at + 1) {
                    let parts = run.iter().map(|p| stream.parts[p.start + b]);
                    let residual: i128 = parts.zip(power).map(|(y, &g)| g * y).sum();
                    assert_eq!(residual, 0, "block {b} at {}", run[0].at);
                    steps += 1;
                }
            }
        }
        assert!(steps >= 3, "{steps}");
        // Each sample is followed by its parts, at its time, in each block's tint.
        let (mut points, mut labels) = (Vec::new(), Vec::new());
        stream.lay(&mut points, &mut labels);
        let dots: Vec<_> = points.chunks(STRIDE).collect();
        assert_eq!(dots.len(), stream.words.len() + 3 * stream.parted.len());
        let newest = &dots[dots.len() - 4..];
        for (b, dot) in newest[1..].iter().enumerate() {
            assert_eq!(dot[0], newest[0][0]);
            assert_eq!(dot[3..], PALETTE[b].map(|c| c * 0.6));
        }
        let mut out = String::new();
        stream.summary(&mut out);
        let parted = stream.parted.len();
        assert!(out.contains(&format!("\nparts of {parted} samples")));
    }

    #[test]
    fn a_delay_return_can_hand_off_to_a_forecast_without_continuing_the_parts() {
        let law = [-1, 0, 1];
        let split = CoprimeSplit::new(&law.map(i128::from)).unwrap();
        let level = split
            .blocks()
            .iter()
            .position(|b| b.power() == [-1, 1])
            .unwrap();
        let check = |stream: &Stream, twice: [i128; 2]| {
            let p = stream.parted.last().unwrap();
            assert_eq!(p.at + 1, stream.words.len());
            let scale = stream.descriptions[p.law]
                .projectors
                .as_ref()
                .unwrap()
                .scale();
            let parts = &stream.parts[p.start..p.start + 2];
            assert_eq!(parts[0] + parts[1], scale * i128::from(stream.words[p.at]));
            assert_eq!(
                [2 * parts[level], 2 * parts[1 - level]],
                twice.map(|x| x * scale)
            );
        };

        for (error, receipt) in [(1, 2), (0, 2), (1, 1), (0, 1)] {
            let settings = Settings {
                laws: Ok(vec![law.to_vec()]),
                learn: false,
                shape: Some(Shape::Time),
                error,
                ..Settings::default()
            };
            for (prefix, shifted) in [([5, 1, 5, 1, 1, 5], true), ([1, 5, 1, 5, 1, 5], false)] {
                let mut stream = Stream::new(&settings, &[1.0], 1).unwrap();
                for word in prefix {
                    stream.push(word);
                }
                assert_eq!(stream.pending, Some((0, 1)));
                check(&stream, [6, 4]);
                stream.push(receipt);
                let mut out = String::new();
                stream.forecast(&mut out);
                if receipt == 2 {
                    assert!(out.contains("saw 2 · miss: expected 1"), "{out}");
                    if shifted && error == 1 {
                        assert!(out.contains("Next 5 · given x^2 - 1"), "{out}");
                    } else {
                        assert!(out.contains("Next withheld"), "{out}");
                    }
                }
                if receipt == 1 || (shifted && error == 1) {
                    assert_eq!(stream.pending, Some((0, 5)));
                    check(&stream, if receipt == 1 { [6, -4] } else { [7, -3] });
                } else {
                    assert_eq!(stream.pending, None);
                    assert_eq!(stream.parted.last().unwrap().at, prefix.len() - 1);
                }
            }
        }
    }

    #[test]
    fn a_feed_no_law_splits_draws_one_dot_per_sample() {
        let refused = Settings {
            // (x - 1)(x - 1000)^3: its values exceed the factor search's limit.
            laws: Ok(vec![vec![
                1_000_000_000,
                -1_003_000_000,
                3_003_000,
                -3001,
                1,
            ]]),
            ..Settings::default()
        };
        let sixth: Vec<i64> = (0..48).map(|t| [0, 1, 1, 0, -1, -1][t % 6]).collect();
        for (settings, feed, kind) in [
            (Settings::default(), sixth, "unsplit"),
            (refused, vec![1 << 62; 20], "split refused"),
        ] {
            let mut stream = Stream::new(&settings, &[1.0], 1).unwrap();
            for &word in &feed {
                stream.push(word);
            }
            assert!(stream.forecasts.iter().any(|&n| n > 0));
            assert!(stream.parted.is_empty());
            let (mut points, mut labels) = (Vec::new(), Vec::new());
            stream.lay(&mut points, &mut labels);
            assert_eq!(points.len(), feed.len() * STRIDE);
            let mut out = String::new();
            stream.summary(&mut out);
            assert!(out.contains(kind) && !out.contains("\nparts of"), "{out}");
        }
    }
}
