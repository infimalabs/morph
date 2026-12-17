use core::fmt::Write;

/// A missed delay leaves one observed cycle just before the break. Keep
/// indices into the stream's tape, not another copy of either cycle.
#[derive(Debug, Default)]
pub(super) struct Phase {
    attempt: Option<(usize, usize)>, // law, first sample after the break
    shifts: Vec<usize>,
    last: Option<(usize, usize, usize)>, // period, break, shift
    returns: usize,
}

impl Phase {
    pub fn start(&mut self, law: usize, coefficients: &[i64], at: usize) {
        // A missed bridge isn't a new restart of the underlying reader.
        if self.attempt.take().is_some() {
            return;
        }
        // Persistence has no alternative phase. Both signs of x^q - 1
        // predict by copying the word q places back.
        let q = coefficients.len() - 1;
        if q > 1
            && coefficients[0] == -coefficients[q]
            && coefficients[1..q].iter().all(|&c| c == 0)
        {
            self.attempt = Some((law, at));
        }
    }

    pub fn stop(&mut self) {
        self.attempt = None;
    }

    /// With `substitute`, offset `q` keeps the old cycle unshifted past a
    /// changed first word, so a miss outside every rotation still leaves it.
    fn observe<'a>(
        &mut self,
        words: &'a [i64],
        laws: &[Vec<i64>],
        substitute: bool,
    ) -> Option<(usize, &'a [i64], usize)> {
        let (law, at) = self.attempt?;
        let q = laws[law].len() - 1;
        let tail = &words[at - q..at];
        let seen = words.len() - at;
        let actual = words[words.len() - 1];
        // Admission tolerates noise. A phase must have kept every word.
        if seen == 1 {
            self.shifts.clear();
            self.shifts.extend((0..q).filter(|&s| actual == tail[s]));
            if substitute {
                self.shifts.push(q);
            }
        } else {
            self.shifts.retain(|&s| actual == tail[(s + seen - 1) % q]);
        }
        if self.shifts.is_empty() {
            self.stop();
            return None;
        }
        Some((law, tail, seen))
    }

    /// Only bridge the ordinary reader's warmup. A prediction from that
    /// reader before the miss already required q + 1 consecutive samples.
    pub fn next(&mut self, words: &[i64], laws: &[Vec<i64>]) -> Option<(usize, i64)> {
        let (law, tail, seen) = self.observe(words, laws, false)?;
        let q = tail.len();
        if seen == q && self.shifts.len() != 1 {
            self.stop();
            return None;
        }
        if seen < q {
            return None;
        }
        let shift = self.shifts[0];
        if seen == q {
            self.last = Some((q, words.len() - seen, shift));
            self.returns += 1;
        }
        Some((law, tail[(shift + seen) % q]))
    }

    pub fn summary(&self, out: &mut String) {
        if let Some((q, at, shift)) = self.last {
            let _ = write!(
                out,
                "\nDelay returns: {} · last return from miss at sample {at} (from 0), \
                 shift +{shift} modulo {q} after {q} samples",
                self.returns
            );
        }
    }
}

#[cfg(test)]
#[path = "phase/early.rs"]
pub(super) mod early;
