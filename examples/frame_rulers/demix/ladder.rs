//! Causal projections on a *declared* product law. E advances one marked tick.
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub(crate) enum Rung {
    Salem,
    Parent,
}

impl Rung {
    fn law(self) -> &'static [i8] {
        match self {
            Self::Salem => &[1, -1, -1, -1, 1],
            Self::Parent => &[1, -1, -1, 0, 0, -1, -1, 1],
        }
    }

    pub(crate) fn run(self, mut args: impl Iterator<Item = String>) -> Result<(), String> {
        let mut reader = Reader::new(self);
        let delay = self.law().len();
        let port = match self {
            Self::Salem => "Salem",
            Self::Parent => "rung remainder",
        };
        println!(
            "{delay}-tick delay; {} consecutive signed words per fit",
            delay + 1
        );
        let mut arrival = 0;
        let mut feed = |sample| {
            let pair = reader
                .push(sample)
                .map_err(|e| format!("arrival {arrival}: {e}"))?;
            if let Some([golden, rest]) = pair {
                let source = arrival - delay;
                let evidence = if source == 0 {
                    "fit only"
                } else {
                    "held-out word matched"
                };
                println!(
                    "arrival {arrival}, source {source}: golden {golden}, {port} {rest}; {evidence}"
                );
            }
            arrival += 1;
            Ok::<_, String>(pair)
        };
        if let Some(first) = args.next() {
            for word in std::iter::once(first).chain(args) {
                let sample = if word == "?" {
                    None
                } else {
                    Some(word.parse().map_err(|_| "expected i64 or ?")?)
                };
                feed(sample)?;
            }
        } else {
            let (g, r) = witness(self);
            for k in 0..g.len() {
                if let Some(pair) = feed(Some(g[k] + r[k]))? {
                    assert_eq!(pair, [g[k - delay], r[k - delay]].map(i128::from));
                }
            }
        }
        if arrival <= delay {
            return Err("insufficient consecutive words for a fit".into());
        }
        Ok(())
    }
}

struct Reader {
    rung: Rung,
    words: VecDeque<i64>,
    last: Option<i128>,
    expected: Option<i128>,
}

impl Reader {
    fn new(rung: Rung) -> Self {
        Self {
            rung,
            words: VecDeque::with_capacity(rung.law().len()),
            last: None,
            expected: None,
        }
    }

    // A refusal ends this marked run; never bridge a gap or reuse a failed fit.
    fn push(&mut self, sample: Option<i64>) -> Result<Option<[i128; 2]>, &'static str> {
        let sample = sample.ok_or("missing observation; cannot check the marked history")?;
        let law = self.rung.law();
        let oldest = if self.words.len() == law.len() {
            self.words.pop_front()
        } else {
            None
        };
        self.words.push_back(sample);
        if self.words.len() < law.len() {
            return Ok(None);
        }
        // Widen before arithmetic. Each contrast sums at most six signed i64s;
        // the forecast and both projection numerators sum at most two contrasts.
        let h: i128 = law
            .iter()
            .zip(&self.words)
            .map(|(&a, &y)| i128::from(a) * i128::from(y))
            .sum();
        if self.expected.is_some_and(|expected| expected != h) {
            return Err("held-out word contradicts the product law");
        }
        let prev = self.last.replace(h);
        let (Some(p), Some(y)) = (prev, oldest) else {
            return Ok(None);
        };
        self.expected = Some(p + h); // G(E) annihilates the contrasts if the declaration holds.
        let y = i128::from(y);
        let pair = match self.rung {
            Rung::Salem => {
                // −EQ and (E³−1)G at the same source tick; compute the two ports independently.
                let w = |i: usize| i128::from(self.words[i]);
                [-h, (w(4) - w(3) - w(2)) - (w(1) - w(0) - y)]
            }
            Rung::Parent => {
                // H ≡ −2E mod G. Both golden seeds must be integral, not just the first.
                if p % 2 != 0 || h % 2 != 0 {
                    return Err("rational fit only; nonintegral golden seeds");
                }
                let g = (p - h) / 2;
                [g, y - g]
            }
        };
        Ok(Some(pair))
    }
}

// Independently seed each source, not the product recurrence or its filters.
fn witness(rung: Rung) -> ([i64; 16], [i64; 16]) {
    let (mut g, mut s) = ([0; 16], [0; 16]);
    g[..2].copy_from_slice(&[2, -1]);
    s[..4].copy_from_slice(&[3, 0, -2, 1]);
    for k in 2..16 {
        g[k] = g[k - 1] + g[k - 2];
    }
    for k in 4..16 {
        s[k] = s[k - 1] + s[k - 2] + s[k - 3] - s[k - 4];
    }
    if matches!(rung, Rung::Parent) {
        for (k, s) in s.iter_mut().enumerate() {
            *s += [4, -1, 2, -4, 1, -2][k % 6];
        }
    }
    (g, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ports_follow_the_independent_histories_until_a_changed_or_missing_word() {
        for rung in [Rung::Salem, Rung::Parent] {
            let delay = rung.law().len();
            let (g, r) = witness(rung);
            for bad in [None, Some(1)] {
                let mut reader = Reader::new(rung);
                for k in 0..15 {
                    let pair = reader.push(Some(g[k] + r[k])).unwrap();
                    assert_eq!(
                        pair,
                        k.checked_sub(delay).map(|t| [g[t], r[t]].map(i128::from))
                    );
                    if let Some([a, b]) = pair {
                        assert_eq!(a + b, i128::from(g[k - delay] + r[k - delay]));
                    }
                }
                let err = reader.push(bad.map(|x| g[15] + r[15] + x)).unwrap_err();
                assert!(err.starts_with(if bad.is_some() { "held-out" } else { "missing" }));
            }
        }
    }

    #[test]
    fn rejects_fractional_second_seed_even_when_first_is_zero() {
        let mut reader = Reader::new(Rung::Parent);
        for y in [0, 0, 0, 0, 0, 0, 0, 1] {
            assert_eq!(reader.push(Some(y)), Ok(None));
        }
        assert_eq!(
            reader.push(Some(2)),
            Err("rational fit only; nonintegral golden seeds")
        );
    }
}
