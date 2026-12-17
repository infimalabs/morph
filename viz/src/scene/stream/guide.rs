//! Project the issued words through the chart fitted to observations only.

use super::{Chart, Shape, Stream};
use crate::scene::Scene;

/// A guide is a reading, not a screen image. Keep its place in the existing
/// tape and the two predictions the next receipt will overwrite. A camera
/// turn or a growing plot box can then project it again without moving time.
#[derive(Clone, Copy, Debug)]
struct Reading {
    at: usize,
    next: Option<(usize, i64)>,
    missed: Option<i64>,
}

impl Reading {
    fn latest(reader: &Stream) -> Option<Self> {
        let word = reader.latest()?;
        Some(Self {
            at: reader.words.len() - 1,
            next: reader.pending,
            missed: reader.tested.map(|(_, x)| x).filter(|&x| x != word),
        })
    }
}

#[derive(Debug, Default)]
struct Snapshot {
    channels: Vec<Option<Reading>>,
    caption: String,
}

impl Snapshot {
    fn save(&mut self, scene: &Scene, readers: &[Stream]) {
        self.channels.clear();
        self.channels.extend(readers.iter().map(Reading::latest));
        self.caption.clear();
        self.caption.push_str("Snapshot · ");
        scene.forecast(&mut self.caption);
    }
}

#[derive(Debug, Default)]
pub(crate) struct Capture {
    until: f64,
    shown: Snapshot,
    waiting: Snapshot,
}

impl Capture {
    fn update(&mut self, scene: &Scene, now: f64) -> bool {
        let readers = match (&scene.stream, &scene.strands) {
            (Some(s), _) => core::slice::from_ref(s),
            (_, Some(rows)) => rows.strands(),
            _ => return false,
        };
        let shown = &self.shown.channels;
        if !shown.is_empty() && now < self.until {
            // Sampling just at the deadline can alias a whole cycle, e.g.
            // show the same sixth-turn law every time and miss the triangle.
            // Reserve one place for the first different law, not a backlog.
            if !self.waiting.channels.is_empty()
                || !readers.iter().zip(shown).any(|(s, old)| {
                    s.pending.is_some_and(|(law, _)| {
                        old.and_then(|r| r.next).map(|(i, _)| i) != Some(law)
                    })
                })
            {
                return false;
            }
            if shown
                .iter()
                .flatten()
                .any(|r| r.next.is_some() || r.missed.is_some())
            {
                self.waiting.save(scene, readers);
                return false;
            }
        }
        if self.waiting.channels.is_empty() {
            self.shown.save(scene, readers);
        } else {
            core::mem::swap(&mut self.shown, &mut self.waiting);
            self.waiting.channels.clear();
        }
        self.until = now + 1_500.;
        true
    }
}

pub(crate) struct Guide<'a> {
    reader: &'a Stream,
    chart: &'a Chart,
    shape: Shape,
    reading: Reading,
}

/// Raw values in chart order, ending at the guide (not the live head).
/// Neither the pending word nor a failed prediction belongs to `words`.
pub(crate) struct Trace<'a> {
    pub(crate) words: &'a [i64],
    pub(crate) tick: usize,
    pub(crate) inputs: usize,
    pub(crate) next: Option<i64>,
    pub(crate) miss: Option<i64>,
}

impl Scene {
    /// Select the guide and its matching caption together. Give a newly
    /// detected law priority over an empty guide, then keep it readable
    /// even if the very next sample breaks it. None returns to live detail.
    pub(crate) fn capture_guides(&mut self, running_ms: Option<f64>) -> bool {
        let Some(now) = running_ms else {
            self.capture.shown.channels.clear();
            self.capture.waiting.channels.clear();
            return true;
        };
        let mut capture = core::mem::take(&mut self.capture);
        let changed = capture.update(self, now);
        self.capture = capture;
        changed
    }

    pub(crate) fn guides_held(&self) -> bool {
        !self.capture.shown.channels.is_empty()
    }

    pub(crate) fn guide_caption(&self) -> &str {
        &self.capture.shown.caption
    }

    // A held reading belongs to the tape. Its replay stop and the strip
    // remain available even when Wave has rolled past its last dot.
    pub(crate) fn single_trace(&self) -> Option<Trace<'_>> {
        let s = self.stream()?;
        Some(self.reading(0, s, &s.chart)?.trace())
    }

    fn reading<'a>(
        &self,
        column: usize,
        reader: &'a Stream,
        chart: &'a Chart,
    ) -> Option<Guide<'a>> {
        let reading = match self.capture.shown.channels.get(column) {
            Some(saved) => *saved,
            None => Reading::latest(reader),
        }?;
        Guide::new(reader, chart, reading)
    }

    /// Rows have separate histories, even when only one column has a guide.
    pub(crate) fn single_guide(&self) -> Option<Guide<'_>> {
        self.stream()?;
        self.guides().next()
    }

    pub(crate) fn guides(&self) -> impl Iterator<Item = Guide<'_>> {
        let guide = |column, reader, chart| {
            self.reading(column, reader, chart)
                .filter(|g| g.visible(g.reading.at))
        };
        let one = self.stream().and_then(|s| guide(0, s, &s.chart));
        let columns = self.strands().into_iter().flat_map(move |rows| {
            rows.strands()
                .iter()
                .enumerate()
                .filter_map(move |(i, s)| guide(i, s, &rows.chart))
        });
        one.into_iter().chain(columns)
    }
}

impl<'a> Guide<'a> {
    fn new(reader: &'a Stream, chart: &'a Chart, reading: Reading) -> Option<Self> {
        let shape = chart.shape?;
        let start = reader.run(reader.words.len()).0;
        // A gap retires only this channel. No prediction crosses a gap.
        if reading.at < start {
            return None;
        }
        if let Shape::Wave(wave) = shape
            && reading.at + 1 - start < wave.lag
        {
            return None;
        }
        Some(Self {
            reader,
            chart,
            shape,
            reading,
        })
    }

    fn visible(&self, i: usize) -> bool {
        !matches!(self.shape, Shape::Wave(_)) || i + self.reader.missed() >= self.chart.wave.first
    }

    fn point(&self, i: usize, word: i64) -> [f32; 3] {
        if let Shape::Wave(wave) = self.shape {
            return wave.guide(self.reader, &self.chart.wave, i, word);
        }
        let raw = self.reader.position(i, word, self.shape);
        Chart::point(raw, self.shape, &self.chart.frame)
    }

    pub(crate) fn observed(&self) -> [f32; 3] {
        let at = self.reading.at;
        self.point(at, self.reader.words[at])
    }

    pub(crate) fn miss(&self) -> Option<[f32; 3]> {
        self.reading.missed.map(|x| self.point(self.reading.at, x))
    }

    pub(crate) fn next(&self) -> Option<[f32; 3]> {
        let (_, word) = self.reading.next?;
        Some(self.point(self.reading.at + 1, word))
    }

    fn order(&self) -> usize {
        self.reading
            .next
            .map_or(0, |(law, _)| self.reader.laws[law].len() - 1)
    }

    /// Indices stay relative to the same reading for the whole hold. Trim
    /// only the initial warmup, not dots subsequently lost from the plot.
    pub(crate) fn trace(&self) -> Trace<'a> {
        let end = self.reading.at + 1;
        let order = self.order();
        let (start, missed) = self.reader.run(end);
        let first = match self.shape {
            Shape::Wave(wave) => start + wave.lag - 1,
            _ => start,
        };
        let words = &self.reader.words[first.max(end.saturating_sub(order.max(16)))..end];
        Trace {
            words,
            tick: end + missed,
            inputs: order.min(words.len()),
            next: self.reading.next.map(|(_, word)| word),
            miss: self.reading.missed,
        }
    }

    pub(crate) fn trace_point(&self, index: usize) -> Option<[f32; 3]> {
        let words = self.trace().words;
        if index == words.len() {
            return self.next();
        }
        let &word = words.get(index)?;
        let i = self.reading.at + 1 - words.len() + index;
        self.visible(i).then(|| self.point(i, word))
    }

    /// Every delay, oldest first. The order can exceed the number of axes.
    pub(crate) fn window(&self) -> impl Iterator<Item = [f32; 3]> + '_ {
        let n = self.reading.at + 1;
        let order = self.order();
        let wave = match self.shape {
            Shape::Wave(w) => Some(w),
            _ => None,
        };
        let start = (n - order).max(self.reader.run(n).0);
        let plain = (start..n).take(if wave.is_none() { order } else { 0 });
        plain
            .map(|i| self.point(i, self.reader.words[i]))
            .chain(wave.into_iter().flat_map(move |w| {
                w.samples(self.reader, start)
                    .take_while(move |&(i, _, _)| i < n)
                    .filter(|&(_, tick, _)| tick >= self.chart.wave.first)
                    .map(move |(_, tick, sums)| w.point(&self.chart.wave, tick, sums))
            }))
    }

    /// Most recent turn on this channel, oldest to newest. A missing tick
    /// separates runs even when their projected endpoints happen to touch.
    pub(crate) fn tail(&self) -> impl Iterator<Item = (usize, [f32; 3])> + '_ {
        let wave = match self.shape {
            Shape::Wave(w) => Some(w),
            _ => None,
        };
        wave.into_iter().flat_map(move |w| {
            let at = self.reading.at;
            let first = at.saturating_sub(w.lag).max(self.reader.run(at).0);
            w.samples(self.reader, first)
                .take_while(move |&(i, _, _)| i <= at)
                .filter(|&(_, tick, _)| tick >= self.chart.wave.first)
                .map(move |(i, tick, sums)| {
                    let band = 3 - (4 * (at - i) / w.lag).min(3);
                    (band, w.point(&self.chart.wave, tick, sums))
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link;
    use crate::scene::{STRIDE, View, demo, parse_rows, tests::params};

    #[test]
    fn a_short_lived_triangle_is_not_lost_between_two_sixth_turns() {
        let mut scene = Scene::default();
        link::stream("#view=stream&stop=16", &mut scene).unwrap();
        assert!(scene.capture_guides(Some(0.)));
        let play = |scene: &mut Scene, count| {
            scene.feed(count, |words| Some(demo(words.len() as u64, words)));
        };
        play(&mut scene, 479);
        assert!(!scene.capture_guides(Some(500.)));
        assert_eq!(scene.guides().next().unwrap().window().count(), 2);
        play(&mut scene, 977);
        assert!(scene.capture_guides(Some(1600.)));
        assert!(scene.guide_caption().contains("#495 saw"));
        let guide = scene.guides().next().unwrap();
        assert_eq!(guide.window().count(), 3);
        assert_eq!(guide.observed(), scene.points[494 * STRIDE..][..3]);
        assert_eq!(guide.next(), guide.window().next());
        assert_eq!(scene.fed(), 1472);
    }

    #[test]
    fn a_fleeting_forecast_stays_at_its_own_tick_until_release() {
        let mut scene = Scene::default();
        link::stream("#view=stream&stop=494", &mut scene).unwrap();
        assert!(scene.capture_guides(Some(0.)));
        assert!(scene.guides().next().unwrap().next().is_none());
        scene.feed(1, |words| Some(demo(494, words)));
        assert!(scene.capture_guides(Some(20.)));
        let guide = scene.guides().next().unwrap();
        let triangle: Vec<_> = guide.window().collect();
        let expected = guide.next().unwrap();
        assert_eq!(triangle[0], expected);
        // A single reading defeats the third-turn law.
        let wrong = demo(495, scene.stream().unwrap().words()) + 1;
        scene.feed(1, |_| Some(wrong));
        assert!(!scene.capture_guides(Some(1020.)));
        let held = scene.guides().next().unwrap();
        assert!(held.window().eq(triangle));
        assert_eq!(held.next(), Some(expected));
        assert_eq!(held.miss(), None);
        let trace = held.trace();
        assert_eq!(trace.tick, 495);
        assert_eq!(trace.inputs, 3);
        assert_eq!(&trace.words[trace.words.len() - 3..], &[2, -4, 6]);
        assert_eq!(trace.next, Some(2));
        assert_eq!(trace.miss, None);
        assert_eq!(held.trace_point(trace.words.len()), held.next());
        for (i, point) in held.window().enumerate() {
            assert_eq!(held.trace_point(trace.words.len() - 3 + i), Some(point));
        }
        assert!(scene.capture_guides(None));
        assert!(!scene.guides_held());
        let latest = scene.guides().next().unwrap();
        assert_eq!(latest.miss(), Some(expected));
        assert_ne!(latest.observed(), expected);
        let trace = latest.trace();
        assert_eq!(trace.words.last(), Some(&wrong));
        assert_eq!(trace.miss, Some(2));
        assert_eq!(trace.next, None);
        assert_eq!(latest.trace_point(trace.words.len()), None);
        assert_eq!(scene.fed(), 496);
    }

    #[test]
    fn held_turn_tracks_the_moving_time_axis_without_growing_a_tail() {
        let mut scene = Scene::default();
        link::stream("#view=stream&shape=wave&lag=3&wrap=0&stop=495", &mut scene).unwrap();
        assert!(scene.capture_guides(Some(0.)));
        let right = scene.guides().next().unwrap().observed();
        scene.feed(20, |words| Some(demo(words.len() as u64, words)));
        assert!(!scene.capture_guides(Some(100.)));
        let guide = scene.guides().next().unwrap();
        assert!(guide.observed()[0] < right[0]);
        assert_eq!(guide.observed(), scene.points[492 * STRIDE..][..3]);
        assert_eq!(guide.tail().last().unwrap().1, guide.observed());
        assert_eq!(guide.window().last(), Some(guide.observed()));
        assert!(scene.capture_guides(Some(2000.)));
        assert_eq!(scene.guides().next().unwrap().observed()[0], right[0]);
        let mut start = Scene::default();
        link::stream("#view=stream&shape=wave&lag=6&stop=7", &mut start).unwrap();
        let wave = start.single_guide().unwrap();
        assert_eq!(wave.trace().words, &start.stream().unwrap().words()[5..]);
        assert_eq!(wave.trace_point(0).unwrap(), start.points[..3]);
    }

    #[test]
    fn rolling_past_a_held_wave_clips_brackets_not_the_replay_stop() {
        let mut scene = Scene::default();
        let mut setup = params(View::Stream);
        setup.stream.shape = Shape::Wave(super::super::wave::Wave::SIX).tuned(6, 0);
        scene.build(&setup).unwrap();
        scene.feed(32, |_| Some(7));
        assert!(scene.capture_guides(Some(0.)));
        let trace = scene.single_trace().unwrap();
        let start = trace.tick - trace.words.len();
        assert_eq!(trace.next, Some(7));

        // Leave tick 32 at the left edge of the time axis. The strip
        // must not assign its first cursor position to the last sample.
        scene.feed(32_767, |_| Some(7));
        assert!(!scene.capture_guides(Some(100.)));
        let held = scene.single_guide().unwrap();
        assert_eq!(held.trace().tick - held.trace().words.len(), start);
        assert_eq!(held.trace_point(0), None);
        assert_eq!(held.trace_point(31 - start).unwrap(), scene.points[..3]);
        assert_eq!(held.trace_point(32 - start), held.next());

        scene.feed(2, |_| Some(7));
        assert!(!scene.capture_guides(Some(200.)));
        assert!(scene.single_guide().is_none());
        let strip = scene.single_trace().unwrap();
        assert_eq!((strip.tick, strip.next), (32, Some(7)));
        assert_eq!(strip.tick - strip.words.len(), start);
        scene.capture_guides(None);
        assert_eq!(scene.single_trace().unwrap().tick, scene.fed());
    }

    #[test]
    fn learning_draws_the_delay_walk_but_only_the_next_word_can_test_it() {
        let mut scene = Scene::default();
        link::stream("#view=stream&stop=495", &mut scene).unwrap();
        let reader = scene.stream().unwrap();
        let word = demo(495, reader.words());
        assert!(scene.summary.contains("no prior forecast"));
        let issue = format!("Next {word} · inferred x^3 - 1");
        assert!(scene.summary.contains(&issue));
        let guide = scene.guides().next().unwrap();
        let trail: Vec<_> = guide.window().collect();
        let next = guide.next().unwrap();
        assert_eq!(trail.len(), 3);
        assert_eq!(next, trail[0]);
        assert_eq!(scene.points.len(), 495 * STRIDE);
        let dots = scene.points.chunks_exact(STRIDE).skip(492);
        for (point, dot) in trail.iter().zip(dots) {
            assert_eq!(point, &dot[..3]);
        }
        scene.feed(1, |_| Some(word));
        let guide = scene.guides().next().unwrap();
        assert_eq!(guide.observed(), next);
        assert_eq!(guide.miss(), None);
        assert_eq!(guide.next(), Some(trail[1]));
        let mut out = String::new();
        scene.forecast(&mut out);
        assert!(out.contains(&format!("hit {word} · inferred x^3 - 1")));
        scene.rewind_stream(495);
        let mut settings = params(View::Stream);
        settings.stream.learn = false;
        scene.build(&settings).unwrap();
        let guide = scene.guides().next().unwrap();
        assert_eq!(guide.next(), None);
        assert_eq!(guide.window().count(), 0);
        assert_eq!(scene.fed(), 495);
        assert_eq!(scene.stream().unwrap().tested, None);
    }

    #[test]
    fn a_miss_is_reprojected_in_the_grown_box_not_the_box_at_issue() {
        let mut scene = Scene::default();
        let mut settings = params(View::Stream);
        settings.stream.laws = Ok(vec![vec![-1, 1]]);
        for shape in [Shape::Time, Shape::Plane, Shape::Space] {
            scene.forget_stream();
            settings.stream.shape = Some(shape);
            scene.build(&settings).unwrap();
            scene.feed(3, |_| Some(7));
            let issued = scene.guides().next().unwrap().next().unwrap();
            scene.feed(1, |_| Some(70));
            let guide = scene.guides().next().unwrap();
            let observed = guide.observed();
            let missed = guide.miss().unwrap();
            assert_ne!(issued, missed);
            assert_eq!(observed, scene.points[3 * STRIDE..3 * STRIDE + 3]);
            let height = if shape == Shape::Space { 2 } else { 1 };
            for axis in 0..3 {
                if axis == height {
                    assert_eq!(missed[axis], scene.points[axis]);
                } else {
                    assert_eq!(missed[axis], observed[axis]);
                }
            }
            let mut out = String::new();
            scene.forecast(&mut out);
            assert!(
                out.contains("saw 70 · miss: expected 7 · given x - 1"),
                "{out}"
            );
        }
    }

    #[test]
    fn a_gap_clears_only_its_own_test_and_guide_on_the_shared_clock() {
        let mut scene = Scene::default();
        let mut settings = params(View::Stream);
        settings.stream.rows = parse_rows("channels 2 4");
        settings.stream.laws = Ok(vec![vec![-1, 1]]);
        scene.build(&settings).unwrap();
        scene.feed_rows(4, |i, row| {
            row.extend([(i != 3).then_some(7), Some(2)]);
            true
        });
        let mut out = String::new();
        scene.forecast(&mut out);
        assert!(out.contains("Column 2 · #4 missing"), "{out}");
        assert!(out.contains("Column 4 · □ #4 saw 2 · hit 2"), "{out}");
        assert_eq!(scene.guides().count(), 1);
        assert!(scene.single_guide().is_none());
        scene.capture_guides(Some(0.));
        scene.feed_rows(1, |_, row| {
            row.extend([Some(7), Some(2)]);
            true
        });
        assert!(!scene.capture_guides(Some(100.)));
        assert_eq!(scene.guides().count(), 1);
        scene.capture_guides(None);
        out.clear();
        scene.forecast(&mut out);
        assert!(out.contains("#5 saw 7 · no prior forecast"), "{out}");
        let mut guides = scene.guides();
        let restarted = guides.next().unwrap();
        let steady = guides.next().unwrap();
        assert_eq!(restarted.observed()[0], steady.observed()[0]);
        assert_eq!(restarted.next(), None);
        assert_eq!(restarted.trace().words, &[7]);
        assert_eq!(restarted.trace().tick, 5);
        assert!(steady.next().unwrap()[0] > steady.observed()[0]);
    }
}
