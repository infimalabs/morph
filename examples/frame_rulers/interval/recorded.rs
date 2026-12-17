//! Held-out next ADC word. Prefix compatibility, prediction coverage and set
//! size answer different questions; none by itself is an accuracy score.
use super::read;

#[derive(Default)]
struct Score {
    fit: usize,
    hit: usize,
    size: usize,
    direction: usize,
    checkable: usize,
    correct: usize,
    repeat: usize,
    slope: usize,
    fit_repeat: usize,
    fit_slope: usize,
}

impl Score {
    fn record(&mut self, prefix: &[i16], held: i16, one: bool) {
        let e = i64::from(one);
        let y = i64::from(held);
        let last = i64::from(prefix[prefix.len() - 1]);
        let prev = i64::from(prefix[prefix.len() - 2]);
        // Same latent input bands and output tolerance as the law reader.
        let repeat = usize::from((y - last).abs() <= 2 * e);
        let slope = usize::from((y - (2 * last - prev)).abs() <= 4 * e);
        self.repeat += repeat;
        self.slope += slope;
        let r = read(prefix, one).unwrap();
        if r.next.is_empty() {
            return;
        }
        self.fit += 1;
        self.fit_repeat += repeat;
        self.fit_slope += slope;
        self.hit += usize::from(r.next.range(y - e..=y + e).next().is_some());
        // Union of integer output bands, not the convex hull across gaps.
        let width = 2 * e + 1;
        let mut previous = None;
        for &n in &r.next {
            self.size += previous.map_or(width, |p| width.min(n - p)) as usize;
            previous = Some(n);
        }
        if r.changes.len() == 1 {
            self.direction += 1;
            if e == 0 || (y - last).abs() > 2 * e {
                self.checkable += 1;
                self.correct += usize::from(r.changes.contains(&(y - last).signum()));
            }
        }
    }
}

pub(crate) fn run(scored: &[i64]) {
    let blocks = scored.chunks_exact(6);
    let n = blocks.len();
    assert!(blocks.remainder().is_empty());
    let mut scores = [
        [Score::default(), Score::default()],
        [Score::default(), Score::default()],
    ];
    for block in blocks {
        // Verified WFDB format 212 has 12-bit signed words.
        let w: [i16; 6] = std::array::from_fn(|i| i16::try_from(block[i]).unwrap());
        for (row, start) in scores.iter_mut().zip([2, 0]) {
            for (s, one) in row.iter_mut().zip([false, true]) {
                s.record(&w[start..5], w[5], one);
            }
        }
    }
    println!(
        "{n} disjoint blocks; input words, epsilon: fitted, held hits, total possible observed counts, consensus/checkable/right; repeat/slope hits (all; fitted)"
    );
    for (row, len) in scores.iter().zip([3, 5]) {
        for (e, s) in row.iter().enumerate() {
            println!(
                "{len}, {e}: {} {} {}; {}/{}/{}; {}/{}; {}/{}",
                s.fit,
                s.hit,
                s.size,
                s.direction,
                s.checkable,
                s.correct,
                s.repeat,
                s.slope,
                s.fit_repeat,
                s.fit_slope
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_gaps_abstentions_and_unresolvable_direction() {
        let mut s = Score::default();
        s.record(&[10, 1, 1, 9], -4, false); // Between -8 and 0, not in the set.
        assert_eq!(
            (s.fit, s.hit, s.size, s.checkable, s.correct),
            (1, 0, 2, 1, 1)
        );
        s.record(&[0, 0, 0, 1], 0, false);
        assert_eq!((s.fit, s.hit, s.size), (1, 0, 2));
        // A large common offset excludes all nonunity laws. The periodic
        // continuation rises, but this held-out observation cannot resolve
        // even its true direction at ±1 per observation.
        let mut uncertain = Score::default();
        uncertain.record(&[100, 106, 100, 100], 101, true);
        assert_eq!(
            (uncertain.fit, uncertain.direction, uncertain.checkable),
            (1, 1, 0)
        );
    }
}
