//! Sealed 240-minute windows of four synchronous classes, not a minute log.
use std::fs::File;
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::recording;

pub(super) const MINUTES: usize = 240;
pub(super) const PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
const GOOGLE: &str =
    "Google clusterdata-2011-2 filtered SUBMIT; minute 0 starts at trace second 7800";
// Version 1 fixes cadence, window width, class order, pair order and little-endian u128 fields.
const MAGIC: &[u8; 8] = b"MRPH240\x01";
const HEADER: usize = 8 + 1 + 8 + 4; // magic, paired flag, window count, UTF-8 source length

pub(super) fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Marginals,
    Gram,
    SixPairs,
    GramToSix,
    Pair01,
}

impl Layout {
    fn tag(self) -> u8 {
        match self {
            Self::Marginals => 0,
            Self::Gram => 1,
            Self::SixPairs | Self::GramToSix => 2,
            Self::Pair01 => 3,
        }
    }

    fn fields(self) -> usize {
        match self {
            Self::Marginals => 4,
            Self::Gram => 10,
            Self::SixPairs | Self::GramToSix => 6,
            Self::Pair01 => 1,
        }
    }
}

pub(super) fn pooled(a: u128, c: u128, cross: u128) -> io::Result<u128> {
    cross
        .checked_mul(2)
        .and_then(|b| b.checked_add(a)?.checked_add(c))
        .ok_or_else(|| invalid("pooled window sum exceeds u128"))
}

/// Accumulate four marginal squares, optionally followed by six cross terms.
pub(super) fn accumulate(fields: &mut [u128], row: [u64; 4]) -> io::Result<()> {
    let x = row.map(u128::from);
    let terms = x
        .iter()
        .map(|v| v * v)
        .chain(PAIRS.iter().map(|&(i, j)| x[i] * x[j]));
    for (sum, term) in fields.iter_mut().zip(terms) {
        *sum = sum
            .checked_add(term)
            .ok_or_else(|| invalid("window sum exceeds u128"))?;
    }
    Ok(())
}

/// Only complete windows reach the payload. Keep summaries, never individual minutes.
struct Capture {
    layout: Layout,
    used: usize,
    fields: [u128; 10],
    payload: Vec<u8>,
}

impl Capture {
    fn new(layout: Layout) -> Self {
        Self {
            layout,
            used: 0,
            fields: [0; 10],
            payload: Vec::new(),
        }
    }

    fn push(&mut self, row: [u64; 4]) -> io::Result<()> {
        if matches!(self.layout, Layout::SixPairs | Layout::Pair01) {
            for (sum, (i, j)) in self.fields[..self.layout.fields()].iter_mut().zip(PAIRS) {
                let v = u128::from(row[i]) + u128::from(row[j]);
                let square = v
                    .checked_mul(v)
                    .ok_or_else(|| invalid("pooled count squared exceeds u128"))?;
                *sum = sum
                    .checked_add(square)
                    .ok_or_else(|| invalid("window sum exceeds u128"))?;
            }
        } else {
            let fields = if self.layout == Layout::Marginals {
                4
            } else {
                10
            };
            accumulate(&mut self.fields[..fields], row)?;
        }
        self.used += 1;
        if self.used == MINUTES {
            if self.layout == Layout::GramToSix {
                let gram = self.fields;
                for (p, (i, j)) in PAIRS.into_iter().enumerate() {
                    self.fields[p] = pooled(gram[i], gram[j], gram[4 + p])?;
                }
            }
            for sum in &self.fields[..self.layout.fields()] {
                self.payload.extend_from_slice(&sum.to_le_bytes());
            }
            self.fields = [0; 10];
            self.used = 0;
        }
        Ok(())
    }

    fn publish(self, path: &Path, source: &str) -> io::Result<()> {
        if self.used != 0 {
            return Err(invalid(format!(
                "partial final window: {} of {MINUTES} minutes",
                self.used
            )));
        }
        if self.payload.is_empty() {
            return Err(invalid("no arrival windows"));
        }
        let count = self.payload.len() as u64 / (16 * self.layout.fields() as u64);
        let length = u32::try_from(source.len()).map_err(|_| invalid("source name too long"))?;
        // Do not create or overwrite any output until the entire input is known to fit.
        let mut out = io::BufWriter::new(File::create_new(path)?);
        out.write_all(MAGIC)?;
        out.write_all(&[self.layout.tag()])?;
        out.write_all(&count.to_le_bytes())?;
        out.write_all(&length.to_le_bytes())?;
        out.write_all(source.as_bytes())?;
        out.write_all(&self.payload)?;
        out.flush()
    }
}

/// One minute per row, with four class counts and no inferred timestamp.
pub(super) fn rows(
    mut input: impl BufRead,
    mut visit: impl FnMut([u64; 4]) -> io::Result<()>,
) -> io::Result<()> {
    let mut line = String::new();
    let mut number = 0_u64;
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            return Ok(());
        }
        number += 1;
        if line.starts_with('#') {
            continue;
        }
        let malformed = || {
            invalid(format!(
                "line {number}: expected four nonnegative class counts"
            ))
        };
        let mut words = line.split_whitespace();
        let mut row = [0; 4];
        for count in &mut row {
            *count = words
                .next()
                .and_then(|word| word.parse().ok())
                .ok_or_else(malformed)?;
        }
        if words.next().is_some() {
            return Err(malformed());
        }
        visit(row)?;
    }
}

pub(super) fn seal(path: &Path, source: Option<&Path>, layout: Layout) -> io::Result<()> {
    let mut capture = Capture::new(layout);
    let label = if let Some(input) = source {
        recording::walk(input, |row| capture.push(row))?;
        input
            .to_str()
            .ok_or_else(|| invalid("source label must be UTF-8"))?
    } else {
        recording::walk(
            &crate::week::checkout_root().join(recording::TRACE),
            |row| capture.push(row),
        )?;
        if capture.payload.len() != 42 * 16 * layout.fields() {
            return Err(invalid(format!(
                "{}: expected 42 arrival windows",
                recording::TRACE
            )));
        }
        GOOGLE
    };
    capture.publish(path, label)
}

pub(super) fn seal_week(path: &Path, tape: &[[u64; 4]]) -> io::Result<()> {
    let mut capture = Capture::new(Layout::Gram);
    for &row in tape {
        capture.push(row)?;
    }
    capture.publish(path, GOOGLE)
}

pub(super) struct Archive {
    pub(super) source: String,
    pub(super) windows: usize,
    layout: Layout,
    file: File,
    start: u64,
}

impl Archive {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        Self::open_layout(path, &[Layout::Marginals, Layout::Gram])
    }

    pub(super) fn open_layout(path: &Path, allowed: &[Layout]) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut head = [0; HEADER];
        file.read_exact(&mut head)?;
        if &head[..8] != MAGIC {
            return Err(invalid("unknown arrival archive version or mode"));
        }
        let layout = allowed
            .iter()
            .copied()
            .find(|mode| mode.tag() == head[8])
            .ok_or_else(|| invalid("incompatible arrival archive layout"))?;
        let count = u64::from_le_bytes(head[9..17].try_into().unwrap());
        let length = u32::from_le_bytes(head[17..].try_into().unwrap());
        let start = HEADER as u64 + u64::from(length);
        let size = file.metadata()?.len();
        let expected_size = count
            .checked_mul(16 * layout.fields() as u64)
            .and_then(|bytes| start.checked_add(bytes));
        if count == 0 || length == 0 || expected_size != Some(size) {
            return Err(invalid("archive length does not match its windows"));
        }
        let windows = usize::try_from(count).map_err(|_| invalid("window count too large"))?;
        let mut label = vec![0; length as usize];
        file.read_exact(&mut label)?;
        let source = String::from_utf8(label).map_err(|_| invalid("invalid source label"))?;
        Ok(Self {
            source,
            windows,
            layout,
            file,
            start,
        })
    }

    pub(super) fn read<const N: usize>(
        &mut self,
        window: usize,
        field: usize,
    ) -> io::Result<[u8; N]> {
        if window >= self.windows || field * 16 + N > self.layout.fields() * 16 {
            return Err(invalid("window or field outside archive"));
        }
        self.file.seek(SeekFrom::Start(
            self.start + (window as u64 * self.layout.fields() as u64 + field as u64) * 16,
        ))?;
        let mut bytes = [0; N];
        self.file.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    pub(super) fn squares(&mut self, window: usize) -> io::Result<[u128; 4]> {
        let words = self.read::<64>(window, 0)?;
        Ok(std::array::from_fn(|i| {
            u128::from_le_bytes(words[16 * i..16 * (i + 1)].try_into().unwrap())
        }))
    }

    pub(super) fn cross(&mut self, window: usize, pair: usize) -> io::Result<Option<u128>> {
        if pair >= PAIRS.len() || window >= self.windows {
            return Err(invalid("pair or window outside archive"));
        }
        if self.layout == Layout::Marginals {
            return Ok(None);
        }
        Ok(Some(u128::from_le_bytes(self.read(window, 4 + pair)?)))
    }
}

pub(super) fn show(path: &Path) -> io::Result<()> {
    let mut archive = Archive::open(path)?;
    println!(
        "source: {}; {} windows of {MINUTES} minutes; jobs per minute, classes 0 1 2 3",
        archive.source, archive.windows
    );
    for window in 0..archive.windows {
        let squares = archive.squares(window)?;
        let start = window as u128 * MINUTES as u128;
        print!(
            "minutes [{start}, {}): squares {squares:?}; ",
            start + MINUTES as u128
        );
        if archive.layout == Layout::Gram {
            print!("pairs");
            for (p, (i, j)) in PAIRS.iter().enumerate() {
                print!(" {i}{j}={}", archive.cross(window, p)?.unwrap());
            }
            println!();
        } else {
            println!("pairs absent");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Source, cadence and pair 01 are fixed; the bit must match window and cap.
    fn overload(
        peaks: [u64; 2],
        window: usize,
        cap: u64,
        bit: Option<(usize, u64, bool)>,
    ) -> Option<bool> {
        if peaks[0].max(peaks[1]) > cap {
            return Some(true);
        }
        if u128::from(peaks[0]) + u128::from(peaks[1]) <= u128::from(cap) {
            return Some(false);
        }
        bit.filter(|&(w, c, _)| (w, c) == (window, cap))
            .map(|(_, _, hit)| hit)
    }

    #[test]
    fn later_overload_same_moments_opposite_decisions() {
        let seal = |b: [u64; 4]| {
            let mut gram = Capture::new(Layout::Gram);
            let mut hit = false;
            for i in 0..MINUTES {
                let (a, b) = b.get(i).map_or((0, 0), |&b| (6 * i as u64, 6 * b));
                gram.push([a, b, 0, 0]).unwrap();
                hit |= a + b > 32;
            }
            (gram.payload, hit)
        };
        let (first, low) = seal([0, 2, 3, 1]);
        let (second, high) = seal([2, 0, 1, 3]);
        assert_eq!(first, second);
        assert_eq!((low, high), (false, true));
        for truth in [low, high] {
            assert_eq!(overload([18, 18], 7, 32, Some((7, 32, truth))), Some(truth));
            for evidence in [None, Some((6, 32, truth)), Some((7, 31, truth))] {
                assert_eq!(overload([18, 18], 7, 32, evidence), None);
            }
        }
        assert_eq!(overload([10, 22], 7, 32, None), Some(false));
        assert_eq!(overload([33, 0], 7, 32, None), Some(true));
    }

    #[test]
    #[ignore = "requires the prepared Google recording"]
    fn later_overload_prices_the_fixed_decision_after_expiry() {
        let mut minutes = recording::trace(|row| row).unwrap().into_iter();
        let mut training = [0; 6];
        for peak in &mut training {
            *peak = minutes
                .by_ref()
                .take(MINUTES)
                .map(|r| r[0] + r[1])
                .max()
                .unwrap();
        }
        training.sort_unstable();
        let cap = training[2]; // Lower median of the first day's six maxima.
        let (mut hits, mut free, mut paid) = (0, 0, 0);
        for w in 6..42 {
            let mut peaks = [0; 2];
            let mut bit = false;
            let mut oracle = 0;
            for _ in 0..MINUTES {
                let r = minutes.next().unwrap();
                peaks = std::array::from_fn(|i| peaks[i].max(r[i]));
                bit |= u128::from(r[0]) + u128::from(r[1]) > u128::from(cap);
                oracle = oracle.max(r[0] + r[1]); // Raw audit only; not query input.
            }
            let truth = oracle > cap;
            hits += usize::from(truth);
            if let Some(answer) = overload(peaks, w, cap, None) {
                assert_eq!(answer, truth);
                free += 1;
            }
            assert_eq!(bit, truth); // Direct one-bit retention, no marginals.
            assert_eq!(overload(peaks, w, cap, Some((w, cap, bit))), Some(truth));
            paid += 1;
        }
        assert!(minutes.next().is_none());
        assert_eq!((cap, hits, free, paid), (32, 26, 13, 36));
    }

    #[test]
    fn sealed_pairs_keep_their_class_and_window_after_the_source_expires() {
        let dir = std::env::temp_dir().join(format!("morph-window-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let input = dir.join("minutes");
        let full = dir.join("full");
        let marginal = dir.join("marginal");
        let mut minutes = String::from("# classes 0 1 2 3\n1 0 3 4\n0 2 5 7\n");
        minutes.push_str(&"0 0 0 0\n".repeat(MINUTES - 2));
        minutes.push_str(&"1 2 0 0\n".repeat(MINUTES));
        std::fs::write(&input, minutes).unwrap();
        seal(&full, Some(&input), Layout::Gram).unwrap();
        seal(&marginal, Some(&input), Layout::Marginals).unwrap();
        std::fs::remove_file(input).unwrap();
        let mut all = Archive::open(&full).unwrap();
        let mut cheap = Archive::open(&marginal).unwrap();
        assert_eq!(all.windows, 2);
        assert_eq!(cheap.squares(0).unwrap(), [1, 4, 34, 65]);
        assert_eq!(all.squares(0).unwrap(), cheap.squares(0).unwrap());
        for (pair, product) in [0, 3, 4, 10, 14, 47].into_iter().enumerate() {
            assert_eq!(all.cross(0, pair).unwrap(), Some(product));
            assert_eq!(cheap.cross(0, pair).unwrap(), None);
        }
        assert_eq!(all.squares(1).unwrap(), [240, 960, 0, 0]);
        assert_eq!(all.cross(1, 0).unwrap(), Some(480));
        assert!(cheap.cross(2, 0).is_err());
        assert_eq!(
            all.file.metadata().unwrap().len() - cheap.file.metadata().unwrap().len(),
            2 * 6 * 16
        );
        // Losing a complete final record must not look like a valid shorter recording.
        File::options()
            .write(true)
            .open(&full)
            .unwrap()
            .set_len(all.start + 16 * Layout::Gram.fields() as u64)
            .unwrap();
        assert!(Archive::open(&full).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_classes_and_out_of_range_sums_are_not_idle_minutes() {
        for line in ["\n", "0 0 0\n", "0 0 0 0 0\n", "0 ? 0 0\n", "0 0 -1 0\n"] {
            assert!(rows(line.as_bytes(), |_| panic!("malformed minute delivered")).is_err());
        }
        let mut capture = Capture::new(Layout::Marginals);
        capture.push([0, 0, 0, u64::MAX]).unwrap();
        assert!(capture.push([0, 0, 0, u64::MAX]).is_err());
    }
}
