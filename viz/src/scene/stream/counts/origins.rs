//! Move the origin of the bin grid at a fixed width. The minutes are the
//! same; only which minutes share a bin changes.
use super::{Score, replay, wider};

/// Bins of `width` minutes from `offset` on. The partial bin before
/// `offset` and any after the last whole bin are dropped, and every offset
/// keeps the same count of bins, so each scores as many receipts.
fn binned(minutes: &[Option<i64>], width: usize, offset: usize) -> Vec<Option<i64>> {
    assert!(offset < width && width <= minutes.len());
    let mut bins = wider(&minutes[offset..], width).expect("minute sums fit i64");
    bins.truncate((minutes.len() + 1 - width) / width);
    bins
}

const NAMES: [&str; 4] = ["chosen", "persistence", "mean", "median"];

fn losses(s: &Score) -> [u128; 4] {
    [s.loss.chosen, s.loss.repeats[0], s.loss.mean, s.loss.median]
}

/// The lowest loss; a tie goes to the earlier name.
fn winner(losses: [u128; 4]) -> usize {
    (0..4).min_by_key(|&i| losses[i]).unwrap()
}

/// Chosen loss per thousand of persistence's, comparable across widths.
fn ratio(losses: [u128; 4]) -> u128 {
    losses[0] * 1000 / losses[1].max(1)
}

/// Every origin of one width: its whole score and the losses on the first
/// half of its bins. The replay only reads forward, so that prefix is the
/// whole run's first half and the rest is a suffix no choice has seen.
fn origins(minutes: &[Option<i64>], width: usize) -> Vec<(Score, [u128; 4])> {
    (0..width)
        .map(|offset| {
            let bins = binned(minutes, width, offset);
            let prefix = losses(&replay(&bins[..bins.len() / 2]));
            (replay(&bins), prefix)
        })
        .collect()
}

fn summary(name: &str, width: usize, runs: &[(Score, [u128; 4])]) {
    let whole: Vec<_> = runs.iter().map(|(s, _)| losses(s)).collect();
    let span = |i: usize| {
        let (lo, hi) = (
            whole.iter().map(|l| l[i]).min(),
            whole.iter().map(|l| l[i]).max(),
        );
        format!("{} {}–{}", NAMES[i], lo.unwrap(), hi.unwrap())
    };
    let mut ratios: Vec<_> = whole.iter().map(|&l| ratio(l)).collect();
    ratios.sort_unstable();
    let mut wins = [0; 4];
    for &l in &whole {
        wins[winner(l)] += 1;
    }
    // Choose the origin whose prefix favoured the reader most; score the rest.
    let suffix: Vec<_> = (runs.iter().zip(&whole))
        .map(|((_, prefix), all)| ratio([all[0] - prefix[0], all[1] - prefix[1], 0, 0]))
        .collect();
    let pick = (0..runs.len()).min_by_key(|&o| ratio(runs[o].1)).unwrap();
    let rank = suffix.iter().filter(|&&r| r < suffix[pick]).count() + 1;
    let s = &runs[0].0;
    let bins = s.observed + s.gaps;
    println!(
        "{name} width {width}: {} origins of {bins} bins ({} minutes), {} gaps, {} scored; \
         {}, {}, {}, {}; chosen per thousand of persistence {}–{}, lower median {}; \
         wins {wins:?}; prefix picks origin {pick} ({}), suffix {} ranks {rank} of {} \
         (suffixes {}–{})",
        runs.len(),
        bins * width,
        s.gaps,
        s.scored,
        span(0),
        span(1),
        span(2),
        span(3),
        ratios[0],
        ratios[ratios.len() - 1],
        ratios[(ratios.len() - 1) / 2],
        ratio(runs[pick].1),
        suffix[pick],
        runs.len(),
        suffix.iter().min().unwrap(),
        suffix.iter().max().unwrap(),
    );
}

#[test]
fn origins_change_the_rhythm_of_the_same_minutes() {
    // Partial bins at both ends are dropped, and every origin keeps two bins.
    let minutes: Vec<_> = (0..10).map(Some).collect();
    assert_eq!(binned(&minutes, 3, 0), [Some(3), Some(12)]);
    assert_eq!(binned(&minutes, 3, 2), [Some(9), Some(18)]);

    // A burst and a lull on adjacent minutes, every four minutes, and one
    // missing minute. Pairs from minute one cancel; pairs from zero alternate.
    let mut minutes: Vec<_> = (0..240).map(|m| Some([5, 9, 1, 5][m % 4])).collect();
    minutes[101] = None;
    let runs = origins(&minutes, 2);
    summary("control", 2, &runs);
    for (offset, (s, _)) in runs.iter().enumerate() {
        let bins = binned(&minutes, 2, offset);
        assert_eq!(bins.len(), 119);
        assert_eq!(bins[50], None);
        assert_eq!(bins.iter().flatten().count(), 118);
        // Two runs, each with an unscored first bin.
        assert_eq!((s.gaps, s.scored), (1, 116));
    }
    let [even, odd] = [0, 1].map(|offset| losses(&runs[offset].0));
    assert_eq!(odd, [0; 4]);
    assert_eq!(even[1], 8 * 116);
    assert!(even[0] < even[2] && even[2] < even[1]);
    assert_eq!(winner(even), 0);
}
