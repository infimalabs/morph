use super::{Abstain, PALETTE, Settings, Stream, Verdict};
use core::fmt::Write;

impl Stream {
    /// A copy fails on the third row. The fixed third port and the sum
    /// survive. Unlike a trace, these rows are constructed to show the checks.
    pub const PORT_DEMO: [[i64; 4]; 4] =
        [[1, 1, 7, -2], [2, 2, 7, -4], [2, 3, 7, -5], [4, 4, 7, -8]];

    /// All samples through the current stop must form whole aligned rows.
    /// Never trim a partial last row to the preceding pair.
    #[cfg(any(target_arch = "wasm32", test))]
    fn port_pairs(
        &self,
    ) -> Result<impl ExactSizeIterator<Item = Result<(i64, i64), ()>> + '_, &'static str> {
        let aligned = match &self.aligned {
            Some(Ok(aligned)) => aligned,
            Some(Err(reason)) => return Err(reason),
            None => return Err("use Aligned rows with Rows blank."),
        };
        if self.missed() != 0 {
            return Err("missing samples.");
        }
        let rows = self.words.chunks_exact(aligned.width);
        if !rows.remainder().is_empty() {
            return Err("partial row at this stop.");
        }
        if rows.len() == 0 {
            return Err("no rows read.");
        }
        Ok(rows.map(|r| Ok((r[0], r[1]))))
    }

    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn capture_ports(&self) -> Result<(usize, morph::moment::Gram), &'static str> {
        let pairs = self.port_pairs()?;
        let count = pairs.len();
        let gram = morph::moment::Gram::capture(pairs).map_err(|_| "capture overflow.")?;
        Ok((count, gram))
    }

    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn capture_steps(&self) -> Result<morph::moment::Transitions, &'static str> {
        morph::moment::Transitions::capture(self.port_pairs()?)
            .map_err(|_| "step capture overflow.")
    }

    // After learning, the new reader's answer can differ from the verdict
    // that triggered the fit. The dots and tally keep that earlier verdict.
    pub(super) fn stand(&mut self, verdict: Verdict) {
        self.pending = match verdict {
            Verdict::Forecast { law, value } | Verdict::StepDown { law, value } => {
                Some((law, value))
            }
            _ => None,
        };
        self.waiting = match verdict {
            Verdict::Abstain(Abstain::TooFew) => {
                "Too few samples to test every law. Add more samples."
            }
            Verdict::Abstain(Abstain::Several) => {
                "Several laws still fit. Add more samples to test where they differ."
            }
            Verdict::Abstain(Abstain::Neither) => "No candidate fits the latest samples.",
            Verdict::StepUp { .. } => "The samples require a higher order than any candidate.",
            Verdict::Overflow => "The calculation exceeded its number range.",
            _ => "",
        };
    }
}

impl Settings {
    /// Validate declared text rows separately from the scalar parser,
    /// which tolerates skipped tokens.
    pub fn align(&mut self, text: &str) {
        self.aligned = Some(columns(text));
    }
}

fn columns(text: &str) -> Result<usize, &'static str> {
    let mut width = None;
    for line in text.trim().lines() {
        let mut count = 0;
        for word in line.split_whitespace() {
            // The scalar reader rounds through f64. Require exactly the same
            // count, including for large integers just beyond its precision.
            let Ok(n) = word.parse::<i64>() else {
                return Err("Use whole counts separated by spaces, one row per line.");
            };
            if n as f64 as i64 != n {
                return Err("A count loses precision in the sample reader.");
            }
            count += 1;
        }
        if *width.get_or_insert(count) != count {
            return Err("Give every row the same number of ports, with no gaps.");
        }
    }
    width.ok_or("Add a row of whole counts, one per port.")
}

#[derive(Debug)]
enum Link {
    Constant(usize, i64),
    Copy(usize, usize),
    Sum(i128),
}

impl Link {
    fn holds(&self, row: &[i64]) -> bool {
        match *self {
            Self::Constant(i, n) => row[i] == n,
            Self::Copy(i, j) => row[i] == row[j],
            Self::Sum(total) => sum(row) == total,
        }
    }

    fn describe(&self, out: &mut String, width: usize) -> usize {
        match *self {
            Self::Constant(i, n) => {
                let _ = write!(out, "port {} stayed at {n}", i + 1);
                i + 1
            }
            Self::Copy(i, j) => {
                let _ = write!(out, "ports {} and {} matched", i + 1, j + 1);
                j + 1
            }
            Self::Sum(total) => {
                let _ = write!(out, "all ports summed to {total}");
                width
            }
        }
    }
}

fn sum(row: &[i64]) -> i128 {
    row.iter().copied().map(i128::from).sum()
}

/// The first row supplies every candidate. Later rows can only remove one.
#[derive(Debug)]
pub(super) struct Aligned {
    width: usize,
    rows: usize,
    links: Vec<(Link, Option<usize>)>,
}

impl Aligned {
    pub(super) fn new(width: usize) -> Result<Self, &'static str> {
        // As for laws, bound the panel's list: it can show a link for every pair.
        if !(2..=PALETTE.len()).contains(&width) {
            return Err("Use 2 to 10 ports, one row per line.");
        }
        Ok(Self {
            width,
            rows: 0,
            links: Vec::new(),
        })
    }

    pub(super) fn receive(&mut self, words: &[i64]) {
        if !words.len().is_multiple_of(self.width) {
            return;
        }
        let row = &words[words.len() - self.width..];
        self.rows += 1;
        if self.rows == 1 {
            for (i, &value) in row.iter().enumerate() {
                self.links.push((Link::Constant(i, value), None));
                for (j, &other) in row.iter().enumerate().skip(i + 1) {
                    if other == value {
                        self.links.push((Link::Copy(i, j), None));
                    }
                }
            }
            self.links.push((Link::Sum(sum(row)), None));
        } else {
            for (link, failed) in &mut self.links {
                if failed.is_none() && !link.holds(row) {
                    *failed = Some(self.rows);
                }
            }
        }
    }

    pub(super) fn summary(&self, out: &mut String) {
        let _ = write!(
            out,
            "{} aligned ports · {} complete rows",
            self.width, self.rows
        );
        if self.rows < 2 {
            out.push_str(" · need two rows to compare");
            return;
        }
        let mut any = false;
        for (link, failed) in &self.links {
            // A constant or sum seen only on the first row was never advice.
            if *failed == Some(2) {
                continue;
            }
            out.push('\n');
            let redundant = link.describe(out, self.width);
            if let Some(row) = failed {
                let _ = write!(out, " until row {row} broke the relation");
            } else {
                any = true;
                let _ = write!(out, ": port {redundant} added nothing on these rows");
            }
        }
        if !any {
            out.push_str("\nNo constant port, equal pair or constant sum across all rows.");
        }
    }
}

#[cfg(test)]
mod tests;
