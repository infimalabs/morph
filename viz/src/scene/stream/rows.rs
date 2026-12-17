//! Declared rows: which column is the clock, which columns are channels, and
//! the counts per unit each channel's reading is multiplied by before
//! rounding. Each channel becomes its own strand on the shared clock, and a
//! tick the clock skipped or a reading that does not parse stays missing.

use core::fmt::Write;

use super::{Chart, Hue, LIMIT, REPLAY, Settings, Shape, Stream};
use crate::scene::{Label, PALETTE, Refusal};

/// Columns count from 1, as a spreadsheet does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowForm {
    pub clock: Option<usize>,
    pub channels: Vec<usize>,
    /// Counts per unit of each channel's readings.
    pub scale: u64,
}

impl RowForm {
    /// `clock 1 channels 2 3 4 scale 100000`. Without a clock each row is
    /// the next tick; without a scale one count is one unit.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        let mut clock = None;
        let mut channels = Vec::new();
        let mut scale = None;
        let mut words = text
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|w| !w.is_empty())
            .peekable();
        while let Some(key) = words.next() {
            let value = words.next().ok_or(Refusal::Rows)?;
            match key {
                "clock" if clock.is_none() => {
                    clock = Some(value.parse().map_err(|_| Refusal::Rows)?);
                }
                "scale" if scale.is_none() => {
                    scale = Some(value.parse().map_err(|_| Refusal::Rows)?);
                }
                "channels" if channels.is_empty() => {
                    channels.push(value.parse().map_err(|_| Refusal::Rows)?);
                    while let Some(Ok(column)) = words.peek().map(|w| w.parse::<usize>()) {
                        if channels.len() == PALETTE.len() {
                            return Err(Refusal::Rows);
                        }
                        channels.push(column);
                        words.next();
                    }
                }
                _ => return Err(Refusal::Rows),
            }
        }
        let columns = channels.iter().chain(&clock);
        if channels.is_empty()
            || scale == Some(0)
            || columns
                .clone()
                .enumerate()
                .any(|(i, c)| *c == 0 || columns.clone().skip(i + 1).any(|d| d == c))
        {
            return Err(Refusal::Rows);
        }
        Ok(Self {
            clock,
            channels,
            scale: scale.unwrap_or(1),
        })
    }
}

/// A declared row form, or none for a blank declaration.
pub fn parse_rows(text: &str) -> Result<Option<RowForm>, Refusal> {
    match text.trim() {
        "" => Ok(None),
        text => RowForm::parse(text).map(Some),
    }
}

/// An exact decimal: `mantissa / 10^places`.
type Decimal = (i128, u32);

/// A decimal reading, exactly: digits with one optional point, sign and
/// exponent.
fn decimal(token: &str) -> Option<Decimal> {
    let (digits, exponent) = match token.split_once(['e', 'E']) {
        Some((digits, exponent)) => (digits, exponent.parse::<i32>().ok()?),
        None => (token, 0),
    };
    let (sign, digits) = match digits.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, digits.strip_prefix('+').unwrap_or(digits)),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let mut mantissa: i128 = 0;
    for b in whole.bytes().chain(fraction.bytes()) {
        if !b.is_ascii_digit() {
            return None;
        }
        mantissa = mantissa
            .checked_mul(10)?
            .checked_add(i128::from(b - b'0'))?;
    }
    let places = i32::try_from(fraction.len()).ok()?.checked_sub(exponent)?;
    // Reject unrepresentable clocks too, before they become the time origin.
    if places > i128::MAX.ilog10() as i32 {
        return None;
    }
    if places < 0 {
        mantissa = mantissa.checked_mul(power(places.unsigned_abs())?)?;
    }
    Some((sign * mantissa, places.max(0) as u32))
}

fn power(places: u32) -> Option<i128> {
    10i128.checked_pow(places)
}

/// `value · scale` rounded to the nearest count, halves away from zero.
fn counts((mantissa, places): Decimal, scale: u64) -> Option<i64> {
    let numerator = mantissa.checked_mul(i128::from(scale))?;
    let denominator = power(places)?;
    let (quotient, remainder) = (numerator / denominator, numerator % denominator);
    let away = 2 * remainder.unsigned_abs() >= denominator.unsigned_abs();
    let rounded = quotient + if away { numerator.signum() } else { 0 };
    i64::try_from(rounded).ok()
}

/// `b − a` over a shared denominator.
fn step((a, p): Decimal, (b, q): Decimal) -> Option<Decimal> {
    let places = p.max(q);
    let a = a.checked_mul(power(places - p)?)?;
    let b = b.checked_mul(power(places - q)?)?;
    Some((b.checked_sub(a)?, places))
}

/// How many cadences `gap` spans, when it spans a whole positive number.
fn cadences(gap: Decimal, cadence: Decimal) -> Option<i128> {
    let places = gap.1.max(cadence.1);
    let gap = gap.0.checked_mul(power(places - gap.1)?)?;
    let cadence = cadence.0.checked_mul(power(places - cadence.1)?)?;
    (gap > 0 && gap % cadence == 0).then(|| gap / cadence)
}

/// Reads lines in a declared form into ticks, one reading or `None` per
/// channel, row after row.
#[derive(Clone, Debug)]
pub struct Rows {
    pub form: RowForm,
    /// The first step of the clock, and its last reading.
    cadence: Option<Decimal>,
    last: Option<Decimal>,
    // Event batches have separate output buffers but share one tick budget.
    placed: usize,
    pub(crate) stopped: bool,
    /// Lines read as rows.
    pub read: usize,
    /// Lines with no readable clock, or unreadable headers before the
    /// first clockless reading.
    pub skipped: usize,
    /// Rows whose clock is not a whole number of cadences past the last.
    pub off: usize,
}

impl Rows {
    pub fn new(form: RowForm) -> Self {
        Self {
            form,
            cadence: None,
            last: None,
            placed: 0,
            stopped: false,
            read: 0,
            skipped: 0,
            off: 0,
        }
    }

    /// Append the ticks `line` places: a missing reading in every channel for
    /// each tick the clock skipped, then the line's own readings.
    pub fn line(&mut self, line: &str, ticks: &mut Vec<Option<i64>>) {
        if self.stopped {
            return;
        }
        // Split before trimming: a tab at either edge marks an empty cell.
        // In comma/semicolon rows, surrounding tabs are just whitespace.
        let fields: Vec<&str> = if line.contains([',', ';']) {
            line.split([',', ';']).map(str::trim).collect()
        } else if line.contains('\t') {
            line.split('\t').map(str::trim).collect()
        } else if line.trim().is_empty() {
            return;
        } else {
            line.split_whitespace().collect()
        };
        let field = |column: usize| fields.get(column - 1).and_then(|f| decimal(f));
        let readings = self
            .form
            .channels
            .iter()
            .map(|&c| field(c).and_then(|v| counts(v, self.form.scale)));
        let mut span = 1;
        match self.form.clock {
            None if self.read == 0 && readings.clone().all(|r| r.is_none()) => {
                self.skipped += 1;
                return;
            }
            None => {}
            Some(clock) => {
                let Some(now) = field(clock) else {
                    self.skipped += 1;
                    return;
                };
                if let Some(last) = self.last {
                    let Some(gap) = step(last, now).filter(|&(delta, _)| delta > 0) else {
                        self.off += 1;
                        return;
                    };
                    let cadence = *self.cadence.get_or_insert(gap);
                    let Some(spanned) = cadences(gap, cadence) else {
                        self.off += 1;
                        return;
                    };
                    span = spanned;
                }
                self.last = Some(now);
            }
        }
        if span > (LIMIT - self.placed) as i128 {
            // Refuse the whole row, never compress a long skip into a short one.
            self.stopped = true;
            return;
        }
        let span = span as usize;
        self.placed += span;
        ticks.extend(core::iter::repeat_n(
            None,
            (span - 1) * self.form.channels.len(),
        ));
        ticks.extend(readings);
        self.read += 1;
    }

    /// Every tick in `text`.
    pub fn text(&mut self, text: &str) -> Vec<Option<i64>> {
        let mut ticks = Vec::new();
        for line in text.lines() {
            self.line(line, &mut ticks);
            if self.stopped {
                break;
            }
        }
        ticks
    }

    /// Rows read, lines that were not rows, rows off the clock, and the scale.
    pub fn describe(&self) -> String {
        let mut summary = format!(
            "rows {} · {} lines not rows · {} off the clock · {} counts per unit",
            self.read, self.skipped, self.off, self.form.scale
        );
        if self.stopped {
            let _ = write!(summary, " · stopped: row exceeds {LIMIT} ticks");
        }
        summary
    }
}

/// One stream per channel, read on a shared clock and drawn in one box.
#[derive(Debug)]
pub struct Strands {
    streams: Vec<Stream>,
    columns: Vec<usize>,
    /// Every tick read, row after row.
    tape: Vec<Option<i64>>,
    /// Ticks the last strands read, read again [`REPLAY`] rows per feed.
    replay: Vec<Option<i64>>,
    replayed: usize,
    pub(super) chart: Chart,
    /// The chart held, or `None` to follow the strands' laws.
    pub(super) shape: Option<Shape>,
    hue: Hue,
}

impl Strands {
    pub fn new(
        settings: &Settings,
        form: &RowForm,
        weights: &[f64],
        total: u64,
        replay: Vec<Option<i64>>,
    ) -> Result<Self, Refusal> {
        let strand = Settings {
            aligned: None,
            rows: Ok(None),
            ..settings.clone()
        };
        let streams = form
            .channels
            .iter()
            .map(|_| Stream::new(&strand, weights, total))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            streams,
            columns: form.channels.clone(),
            tape: Vec::new(),
            replay,
            replayed: 0,
            chart: Chart::default(),
            shape: settings.shape,
            hue: settings.hue,
        })
    }

    /// The declared channel columns.
    pub fn columns(&self) -> &[usize] {
        &self.columns
    }

    /// Each channel's strand, in declared order.
    pub fn strands(&self) -> &[Stream] {
        &self.streams
    }

    /// Ticks read so far: rows, counting those the clock skipped.
    pub fn ticks(&self) -> usize {
        self.tape.len() / self.columns.len()
    }

    /// Every tick read and not yet read again, giving up the strands.
    pub fn into_tape(self) -> Vec<Option<i64>> {
        let mut tape = self.tape;
        if let Some(left) = self.replay.get(tape.len()..) {
            tape.extend_from_slice(left);
        }
        tape
    }

    pub fn is_full(&self) -> bool {
        self.ticks() >= LIMIT
    }

    /// While stored ticks are still being read again: how many have been, of
    /// how many.
    pub fn replaying(&self) -> Option<(usize, usize)> {
        let width = self.columns.len();
        (self.replayed < self.replay.len())
            .then_some((self.replayed / width, self.replay.len() / width))
    }

    /// Read one row: a reading goes to its channel's reader, and a missing
    /// one restarts that reader's history.
    pub fn push(&mut self, row: &[Option<i64>]) {
        if self.is_full() {
            return;
        }
        for (stream, &reading) in self.streams.iter_mut().zip(row) {
            match reading {
                Some(word) => stream.push(word),
                None => stream.miss(),
            }
        }
        self.tape.extend_from_slice(row);
    }

    /// Read the next [`REPLAY`] stored rows or, once none remain, up to
    /// `count` rows from `next`, which sees the ticks read so far and
    /// appends one row.
    pub fn feed(
        &mut self,
        count: usize,
        mut next: impl FnMut(usize, &mut Vec<Option<i64>>) -> bool,
    ) {
        let width = self.columns.len();
        if self.replayed < self.replay.len() {
            let end = self.replay.len().min(self.replayed + REPLAY * width);
            let chunk = core::mem::take(&mut self.replay);
            for row in chunk[self.replayed..end].chunks_exact(width) {
                self.push(row);
            }
            (self.replay, self.replayed) = (chunk, end);
            return;
        }
        if !self.replay.is_empty() {
            (self.replay, self.replayed) = (Vec::new(), 0);
        }
        let mut row = Vec::with_capacity(width);
        for _ in 0..count {
            row.clear();
            if self.is_full() || !next(self.ticks(), &mut row) || row.len() != width {
                break;
            }
            self.push(&row);
        }
    }

    /// Lay every strand's new samples into one box; see [`Stream::lay`]. A
    /// following chart is the highest any strand has moved up to.
    pub fn lay(&mut self, points: &mut Vec<f32>, labels: &mut Vec<Label>) -> usize {
        let shape = self.shape();
        self.chart
            .lay(&self.streams, shape, self.hue, points, labels)
    }

    fn shape(&self) -> Shape {
        let highest = self.streams.iter().map(|s| s.shape).max();
        self.shape.or(highest).unwrap_or(Shape::Time)
    }

    pub fn bounds(&self) -> [f32; 6] {
        self.shape().bounds()
    }

    /// Ticks read, then each column's strand: missing ticks and what its
    /// reader says.
    pub fn summary(&self, out: &mut String) {
        let _ = write!(out, "{} ticks on the shared clock", self.ticks());
        let chart = self.shape();
        for (stream, column) in self.streams.iter().zip(&self.columns) {
            let _ = write!(
                out,
                "\n\ncolumn {column}: {} ticks missing\n",
                stream.missed()
            );
            stream.summary_on(chart, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(text: &str) -> RowForm {
        RowForm::parse(text).unwrap()
    }

    #[test]
    fn a_declared_form_reads_each_channel_at_its_scale_and_keeps_gaps() {
        let mut rows = Rows::new(form("clock 1 channels 2 3 4 scale 100000"));
        let text = "Three-phase voltage record\nt_sec,V1,V2,V3\n\
                    -0.02500,10.00001,-2.5,0\n-0.02499,1e-5,,x\n-0.02497,-0.000005,0.000005,3";
        let ticks = rows.text(text);
        let n = None;
        #[rustfmt::skip]
        assert_eq!(ticks, [
            Some(1_000_001), Some(-250_000), Some(0),
            Some(1), n, n,
            n, n, n,
            Some(-1), Some(1), Some(300_000),
        ]);
        assert_eq!((rows.read, rows.skipped, rows.off), (3, 2, 0));
        assert_eq!(
            rows.describe(),
            "rows 3 · 2 lines not rows · 0 off the clock · 100000 counts per unit"
        );
        // A clock step that is no whole number of cadences places nothing.
        rows.line("-0.024965,1,1,1", &mut Vec::new());
        assert_eq!(rows.off, 1);
        for bad in [
            "",
            "channels",
            "channels 1 1",
            "clock 2 channels 2",
            "channels 0",
            "channels 1 scale 0",
            "clock channels 2",
            "channels 2 clock",
            "channels 2 scale",
            "channels 2 scale 1 scale 100",
            "channels 2 channels 3",
        ] {
            assert_eq!(RowForm::parse(bad), Err(Refusal::Rows), "{bad}");
        }
        assert_eq!(parse_rows("   "), Ok(None));
    }

    #[test]
    fn only_the_first_forward_step_sets_the_cadence() {
        for input in ["0,7\n0,99\n1,8\n2,9", "1,7\n0,99\n2,8\n3,9"] {
            let mut rows = Rows::new(form("clock 1 channels 2"));
            assert_eq!(rows.text(input), [Some(7), Some(8), Some(9)]);
            assert_eq!((rows.read, rows.off), (3, 1));
        }
    }

    #[test]
    fn extreme_exponents_are_missing_and_oversized_skips_stop_the_clock() {
        let layout = form("clock 1 channels 2 3");
        let mut rows = Rows::new(layout.clone());
        let input = "0,0e2147483647,1e-2147483648\n1,3,4\n100000000000000000000,5,6\n2,7,8";
        assert_eq!(rows.text(input), [None, None, Some(3), Some(4)]);
        assert!(rows.describe().contains("stopped"));
        let mut clock = Rows::new(form("clock 1 channels 2"));
        assert_eq!(clock.text("1e-2147483647,7\n0,8\n1,9"), [Some(8), Some(9)]);
        assert_eq!(clock.skipped, 1);

        let mut events = Rows::new(layout);
        assert_eq!(events.text("0,1,2\n1,3,4").len(), 4);
        // Simulate an almost full history without allocating LIMIT rows.
        events.placed = LIMIT - 2;
        assert_eq!(events.text("3,5,6"), [None, None, Some(5), Some(6)]);
        assert!(events.text("4,7,8").is_empty());
        assert!(events.describe().contains("stopped"));
    }

    #[test]
    fn empty_tab_cells_keep_their_columns_in_text_and_events() {
        let declaration = form("channels 1 2 3");
        let text = "A\tB\tC\n\t 2 \t3\n4\t\t6\n7\t8\t\n\t\t\n   \n10  11  12";
        let mut rows = Rows::new(declaration.clone());
        let expected = [
            [None, Some(2), Some(3)],
            [Some(4), None, Some(6)],
            [Some(7), Some(8), None],
            [None; 3],
            [Some(10), Some(11), Some(12)],
        ];
        assert_eq!(rows.text(text), expected.as_flattened());
        assert_eq!((rows.read, rows.skipped), (5, 1));
        let mut events = Rows::new(declaration);
        let mut ticks = Vec::new();
        for line in text.lines() {
            events.line(line, &mut ticks);
        }
        assert_eq!(ticks, expected.as_flattened());
        let mut timed = Rows::new(form("clock 2 channels 1 3"));
        assert_eq!(timed.text("\t0\t3\n4\t1\t"), [None, Some(3), Some(4), None]);
    }

    #[test]
    fn a_clockless_unreadable_row_breaks_all_declared_strands() {
        let mut rows = Rows::new(form("channels 2 3"));
        let settings = Settings {
            laws: Ok(vec![vec![-1, 1]]),
            learn: false,
            ..Settings::default()
        };
        let mut strands = Strands::new(&settings, &rows.form, &[1.0], 1, Vec::new()).unwrap();
        for event in ["id,A,B\n1,7,2\n2,7,2\n3,7,2", "4,,bad", "5,7,2\n6,7,2"] {
            for row in rows.text(event).chunks_exact(2) {
                strands.push(row);
            }
        }
        assert_eq!((rows.read, rows.skipped, strands.ticks()), (6, 1, 6));
        for strand in strands.strands() {
            assert_eq!(strand.missed(), 1);
            // Only the forecast for tick three settled. Four is absent;
            // five starts fresh and six predicts the unseen seventh tick.
            assert_eq!((strand.forecasts[0], strand.kept[0]), (3, 1));
        }
    }

    #[test]
    fn a_missing_reading_restarts_its_strand_and_scores_no_forecast_across_it() {
        // Channel 1 stays at 7: x − 1 forecasts 7 for the missing tick, and
        // the 7 after it must not count as that forecast kept.
        let settings = Settings {
            laws: Ok(vec![vec![-1, 1]]),
            learn: false,
            ..Settings::default()
        };
        let mut strands =
            Strands::new(&settings, &form("channels 1 2"), &[1.0], 1, Vec::new()).unwrap();
        let rows = Rows::new(form("channels 1 2")).text("7 1\n7 2\n7 3\nx 4\n7 5\n7 6");
        strands.feed(usize::MAX, |at, row| {
            let ticks = rows.get(2 * at..2 * at + 2);
            ticks.inspect(|t| row.extend_from_slice(t)).is_some()
        });
        let [steady, other] = strands.strands() else {
            panic!()
        };
        assert_eq!(strands.ticks(), 6);
        assert_eq!((steady.words(), steady.missed()), (&[7, 7, 7, 7, 7][..], 1));
        assert_eq!(other.missed(), 0);
        // Forecasts at ticks 2, 3 and 6; only 3 was scored, and kept.
        assert_eq!((steady.forecasts[0], steady.kept[0]), (3, 1));
        let mut text = String::new();
        strands.summary(&mut text);
        assert!(text.starts_with("6 ticks on the shared clock\n\ncolumn 1: 1 ticks missing\n"));
    }

    #[test]
    fn every_column_names_the_chart_drawn_and_its_own_moves() {
        // Column 1 holds still under x − 1; column 2 repeats under x³ − 1,
        // which moves the shared auto chart to space.
        let settings = Settings {
            laws: Ok(vec![vec![-1, 1], vec![-1, 0, 0, 1]]),
            learn: false,
            ..Settings::default()
        };
        let layout = form("channels 1 2");
        let mut strands = Strands::new(&settings, &layout, &[1.0], 1, Vec::new()).unwrap();
        let rows = Rows::new(layout).text("7 1\n7 2\n7 3\n7 1\n7 2\n7 3\n7 1\n7 2");
        for row in rows.chunks_exact(2) {
            strands.push(row);
        }
        let [still, turning] = strands.strands() else {
            panic!()
        };
        assert_eq!((still.shape, still.moves.len()), (Shape::Time, 0));
        assert_eq!((turning.shape, turning.moves.len()), (Shape::Space, 1));
        assert_eq!(strands.bounds(), Shape::Space.bounds());
        let mut text = String::new();
        strands.summary(&mut text);
        assert_eq!(text.matches("chart auto, space").count(), 2, "{text}");
        assert!(!text.contains("chart auto, time"), "{text}");
        let column = text.split("column 2:").nth(1).unwrap();
        assert!(column.contains("chart moved up: space at sample"), "{text}");
        assert!(!text.split("column 2:").next().unwrap().contains("moved up"));
    }
}
