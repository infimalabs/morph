//! Watch every delivered word; schedule only the expensive fit attempts.
use super::{InferError, infer, next_word, run};
use std::{collections::VecDeque, fmt, ops::Range};

#[path = "timing.rs"]
mod timing;
pub(super) use timing::compare_evaluators;

// Words retained and fitting credits per delivery. One fit at order L on S
// words costs S*(L+1) credits, a declared size charge, not an operation count.
const WORDS: usize = 11;
const CREDITS: usize = 66;
const FIXED_RETRY: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Grant {
    receipts: usize,
    fit: usize,
}

const DEFAULT: Grant = Grant {
    receipts: WORDS,
    fit: CREDITS,
};

const fn span(order: usize) -> usize {
    2 * order + 1
}

const fn credits(order: usize) -> usize {
    span(order) * (order + 1)
}

const fn ceiling() -> usize {
    let mut order = 0;
    while span(order + 1) <= WORDS && credits(order + 1) <= CREDITS {
        order += 1;
    }
    order
}

#[derive(Clone, Copy)]
enum Mode {
    Adaptive,
    EveryTick,
    FixedRetry,
}

impl Mode {
    fn order(self) -> usize {
        match self {
            Self::Adaptive => 1,
            _ => ceiling(),
        }
    }
}

struct Reader {
    mode: Mode,
    words: VecDeque<i64>,
    order: usize,
    // Holds the law and forecast for the immediately following clock slot.
    held: Option<(Vec<i64>, i64)>,
    earliest: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trigger {
    NoSignal,
    Evidence,
    RetryWait,
    Fit(usize),
    RejectedFit(InferError),
    RankLimit(InferError),
    Arithmetic,
    Grant,
    Gap(Option<i64>),
    Held,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NextFit {
    Nonzero,
    Tick(usize),
    OnGrant,
    OnRefusal,
}

#[derive(Debug, PartialEq, Eq)]
struct Tick {
    /// Forecast that existed before this delivery, and whether it survived.
    tested: Option<(i64, bool)>,
    issue: Option<i64>,
    evidence: Range<usize>,
    state_words: usize,
    order: usize,
    trigger: Trigger,
    fit_charge: usize,
    grant: Grant,
    next_fit: NextFit,
}

impl Reader {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            words: VecDeque::with_capacity(WORDS),
            order: mode.order(),
            held: None,
            earliest: 0,
        }
    }

    fn push(&mut self, now: usize, word: i64) -> Tick {
        self.advance(now, Some(word), DEFAULT)
    }

    fn push_using(
        &mut self,
        now: usize,
        word: i64,
        evaluate: impl FnMut(&[i64], &[i64]) -> Option<i64>,
    ) -> Tick {
        self.advance_using(now, Some(word), DEFAULT, evaluate)
    }

    fn advance(&mut self, now: usize, word: Option<i64>, grant: Grant) -> Tick {
        self.advance_using(now, word, grant, next_word)
    }

    fn advance_using(
        &mut self,
        now: usize,
        word: Option<i64>,
        grant: Grant,
        mut evaluate: impl FnMut(&[i64], &[i64]) -> Option<i64>,
    ) -> Tick {
        let Some(word) = word else {
            let unverified = self.held.take().map(|(_, prior)| prior);
            self.restart(now);
            return Tick {
                tested: None,
                issue: None,
                evidence: now + 1..now + 1,
                state_words: 0,
                order: self.order,
                trigger: Trigger::Gap(unverified),
                fit_charge: 0,
                grant,
                next_fit: NextFit::Tick(now + span(self.order)),
            };
        };
        let (mut law, tested) = self.held.take().map_or((None, None), |(law, prior)| {
            (Some(law), Some((prior, prior == word)))
        });
        if tested.is_some_and(|(_, correct)| !correct) {
            law = None;
            self.restart(now);
        }
        let order = self.order;
        let retained = span(order).min(grant.receipts);
        let discard = self.words.len().saturating_sub(retained.saturating_sub(1));
        if discard != 0 {
            self.words.drain(..discard);
        }
        let mut fit_charge = 0;
        let trigger = if matches!(self.mode, Mode::Adaptive) && self.words.is_empty() && word == 0 {
            Trigger::NoSignal
        } else {
            if retained != 0 {
                self.words.push_back(word);
            }
            if law.is_some() {
                Trigger::Held
            } else if retained < span(order) || grant.fit < credits(order) {
                Trigger::Grant
            } else if self.words.len() < span(order) {
                Trigger::Evidence
            } else if now < self.earliest {
                Trigger::RetryWait
            } else {
                fit_charge = credits(order);
                self.earliest = now
                    + match self.mode {
                        Mode::FixedRetry => FIXED_RETRY,
                        _ => 1,
                    };
                match infer(self.words.make_contiguous(), order) {
                    Ok(fit) => {
                        let rank = fit.law.len() - 1;
                        law = Some(fit.law);
                        Trigger::Fit(rank)
                    }
                    Err(InferError::Overflow) => Trigger::Arithmetic,
                    Err(reason) => {
                        if order == ceiling() {
                            Trigger::RankLimit(reason)
                        } else {
                            self.order += 1;
                            Trigger::RejectedFit(reason)
                        }
                    }
                }
            }
        };
        let evidence = now + 1 - self.words.len()..now + 1;
        let mut status = trigger;
        let issue = law.and_then(|law| {
            if self.words.len() < law.len() - 1 {
                status = Trigger::Grant;
                return None;
            }
            if let Some(next) = evaluate(&law, self.words.make_contiguous()) {
                self.held = Some((law, next));
                Some(next)
            } else {
                status = Trigger::Arithmetic;
                None
            }
        });
        let next_fit = match status {
            Trigger::NoSignal => NextFit::Nonzero,
            _ if issue.is_some() => NextFit::OnRefusal,
            Trigger::Grant => NextFit::OnGrant,
            _ => NextFit::Tick(
                self.earliest
                    .max(now + (span(self.order) - self.words.len()).max(1)),
            ),
        };
        Tick {
            tested,
            issue,
            evidence,
            state_words: self.words.len() + self.held.as_ref().map_or(0, |(law, _)| law.len() + 1),
            order,
            trigger: status,
            fit_charge,
            grant,
            next_fit,
        }
    }

    fn restart(&mut self, now: usize) {
        self.words.clear();
        self.order = self.mode.order();
        self.earliest = now;
    }
}

#[derive(Default)]
struct Score {
    correct: usize,
    wrong: usize,
    abstained: usize,
    first_issued: Option<usize>,
    first_wrong: Option<usize>,
    after_edge: Option<usize>,
    attempts: usize,
    charged: usize,
    peak_receipts: usize,
    peak_state: usize,
    arithmetic: usize,
    blocked: usize,
    missing: usize,
}

impl Score {
    fn record(&mut self, now: usize, edge: Option<usize>, tick: &Tick) {
        if tick.issue.is_some() {
            self.first_issued.get_or_insert(now);
        }
        match tick.tested {
            Some((_, true)) => {
                self.correct += 1;
                if let Some(edge) = edge.filter(|&edge| edge < now) {
                    self.after_edge.get_or_insert(now - edge);
                }
            }
            Some((_, false)) => {
                self.wrong += 1;
                self.first_wrong.get_or_insert(now);
            }
            None if matches!(tick.trigger, Trigger::Gap(_)) => self.missing += 1,
            None => self.abstained += 1,
        }
        self.attempts += usize::from(tick.fit_charge != 0);
        self.charged += tick.fit_charge;
        self.arithmetic += usize::from(tick.trigger == Trigger::Arithmetic);
        self.blocked += usize::from(tick.trigger == Trigger::Grant);
        self.peak_receipts = self.peak_receipts.max(tick.evidence.len());
        self.peak_state = self.peak_state.max(tick.state_words);
    }
}

impl fmt::Display for Score {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tick = |x| {
            fmt::from_fn(move |f| match x {
                Some(n) => write!(f, "{n}"),
                None => f.write_str("–"),
            })
        };
        write!(
            f,
            "{} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
            self.correct,
            self.wrong,
            self.abstained,
            tick(self.first_issued),
            tick(self.first_wrong),
            tick(self.after_edge),
            self.attempts,
            self.charged,
            self.peak_receipts,
            self.peak_state
        )
    }
}

const MODES: [(&str, Mode); 3] = [
    ("adaptive", Mode::Adaptive),
    ("fixed/every tick", Mode::EveryTick),
    ("fixed/retry 4", Mode::FixedRetry),
];

fn fixtures() -> [(&'static str, Vec<i64>, Option<usize>); 6] {
    let geometric = run(&[-2, 1], &[1], 32).unwrap();
    let fibonacci = run(&[-1, -1, 1], &[1, 1], 32).unwrap();
    let cubes = (1..=32i64).map(|n| n.pow(3));
    let mut switched = geometric[..16].to_vec();
    switched.extend(cubes.clone().take(16));
    let mut corrupt = fibonacci.clone();
    corrupt[16] += 1;
    let mut silent = vec![0; 16];
    silent.extend_from_slice(&fibonacci[..16]);
    [
        ("doubling", geometric, None),
        ("cubes", cubes.collect(), None),
        ("doubling to cubes", switched, Some(16)),
        ("one wrong Fibonacci receipt", corrupt, Some(16)),
        ("zeros to Fibonacci", silent, Some(16)),
        (
            "fifth powers (outside grant)",
            (1..=32i64).map(|n| n.pow(5)).collect(),
            None,
        ),
    ]
}

pub(super) fn print(words: &[i64]) {
    println!(
        "Each tick delivers one word. Up to {WORDS} receipt words retained; {CREDITS} fitting credits per tick. Live state also counts stored law coefficients and the outstanding forecast, excluding solver temporaries and bookkeeping."
    );
    if words.is_empty() {
        println!(
            "stream | rule | correct | wrong | abstained | first issue tick | first mismatch tick | ticks after edge to first checked correct | fits | credits | peak receipt words | peak live state words"
        );
        for (name, words, edge) in fixtures() {
            for (rule, mode) in MODES {
                let mut reader = Reader::new(mode);
                let mut score = Score::default();
                for (now, word) in words.iter().copied().enumerate() {
                    score.record(now, edge, &reader.push(now, word));
                }
                println!("{name} | {rule} | {score}");
            }
        }
    } else {
        let mut reader = Reader::new(Mode::Adaptive);
        for (now, word) in words.iter().copied().enumerate() {
            let tick = reader.push(now, word);
            println!(
                "{now}: read {word}; tested {:?}; evidence {:?} order ≤ {}; {:?}, credits {}; next fit {:?}; issued {:?}; live state {} words",
                tick.tested,
                tick.evidence,
                tick.order,
                tick.trigger,
                tick.fit_charge,
                tick.next_fit,
                tick.issue,
                tick.state_words
            );
        }
    }
}

const EDGE: usize = 14;
const GAP: usize = 21;

fn changing_word(now: usize) -> i64 {
    if now < EDGE {
        1 << now
    } else {
        ((now - EDGE + 1) as i64).pow(3)
    }
}

fn grant_at(now: usize) -> Grant {
    match now {
        7..=9 => Grant {
            receipts: 1,
            fit: 0,
        },
        14..=18 => Grant {
            receipts: 3,
            fit: 6,
        },
        _ => DEFAULT,
    }
}

pub(super) fn print_grants() {
    println!(
        "Words: doubling, then cubes at tick {EDGE}. In the missing arm only, slot {GAP} delivers no receipt. Matched grants: 1 word/0 credits at 7..=9, 3/6 at 14..=18, 11/66 otherwise. Missing slots do not score a forecast."
    );
    println!(
        "case | rule | correct | wrong | abstained | first issue | first mismatch | ticks from edge to first checked correct | fits | credits | peak receipts | peak live state | grant refusals | arithmetic refusals | missing"
    );
    for missing in [false, true] {
        for (rule, mode) in MODES {
            let mut reader = Reader::new(mode);
            let mut score = Score::default();
            for now in 0..46 {
                let actual = (!(missing && now == GAP)).then(|| changing_word(now));
                let tick = reader.advance(now, actual, grant_at(now));
                score.record(now, Some(EDGE), &tick);
                if [7, 10, 14, 19, GAP, GAP + 1].contains(&now) {
                    println!(
                        "  {} {rule} {now}: grant {:?}; tested {:?}; evidence {:?}; next {:?}; live {} words; {:?}",
                        if missing { "missing" } else { "continuous" },
                        tick.grant,
                        tick.tested,
                        tick.evidence,
                        tick.issue,
                        tick.state_words,
                        tick.trigger,
                    );
                }
            }
            println!(
                "{} | {rule} | {score} | {} | {} | {}",
                if missing { "missing" } else { "continuous" },
                score.blocked,
                score.arithmetic,
                score.missing,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contraction_tests_the_prior_forecast_and_keeps_a_supported_law() {
        let mut r = Reader::new(Mode::Adaptive);
        for t in 0..7 {
            r.advance(t, Some(1 << t), grant_at(t));
        }
        let t = r.advance(7, Some(128), grant_at(7));
        assert_eq!((t.tested, t.issue), (Some((128, true)), Some(256)));
        assert_eq!((t.evidence, t.state_words, t.fit_charge), (7..8, 4, 0));
        for t in 8..10 {
            r.advance(t, Some(1 << t), grant_at(t));
        }
        let restored = r.advance(10, Some(1024), grant_at(10));
        assert_eq!(restored.evidence, 9..11);
        assert_eq!(restored.issue, Some(2048));
    }

    #[test]
    fn insufficient_grant_and_missing_receipt_block_recovery_without_backfill() {
        for (_, mode) in MODES {
            let mut r = Reader::new(mode);
            for t in 0..EDGE {
                r.advance(t, Some(changing_word(t)), grant_at(t));
            }
            let broken = r.advance(EDGE, Some(changing_word(EDGE)), grant_at(EDGE));
            if matches!(mode, Mode::Adaptive) {
                assert_eq!(broken.tested, Some((1 << EDGE, false)));
                assert_eq!(broken.evidence, EDGE..EDGE + 1);
            } else {
                assert_eq!(broken.tested, None);
            }
            for t in EDGE + 1..19 {
                let stalled = r.advance(t, Some(changing_word(t)), grant_at(t));
                assert_eq!(stalled.issue, None);
                assert_eq!(
                    stalled.fit_charge,
                    if matches!(mode, Mode::Adaptive) && t == 16 {
                        6
                    } else {
                        0
                    }
                );
            }
            for t in 19..GAP {
                r.advance(t, Some(changing_word(t)), DEFAULT);
            }
            let gap = r.advance(GAP, None, DEFAULT);
            assert!(matches!(gap.trigger, Trigger::Gap(_)));
            assert_eq!(gap.tested, None);
            for t in GAP + 1..30 {
                let s = r.advance(t, Some(changing_word(t)), DEFAULT);
                assert_eq!(s.issue, None);
                assert!(s.evidence.start > GAP);
            }
            let mut checked = false;
            for t in 30..37 {
                let s = r.advance(t, Some(changing_word(t)), DEFAULT);
                checked |= s.tested.is_some_and(|(_, correct)| correct);
            }
            assert!(checked);
        }
    }

    #[test]
    fn missing_target_expires_a_live_forecast_instead_of_testing_it_late() {
        let mut r = Reader::new(Mode::Adaptive);
        for t in 0..3 {
            r.push(t, 1 << t);
        }
        let gap = r.advance(3, None, DEFAULT);
        assert_eq!((gap.trigger, gap.tested), (Trigger::Gap(Some(8)), None));
        let later = r.push(4, 16);
        assert_eq!(
            (later.tested, later.evidence, later.issue),
            (None, 4..5, None)
        );
    }

    #[test]
    fn fit_credits_can_refuse_a_complete_window_without_erasing_it() {
        let mut r = Reader::new(Mode::Adaptive);
        for t in 0..3 {
            let tick = r.advance(
                t,
                Some(1 << t),
                Grant {
                    receipts: WORDS,
                    fit: 5,
                },
            );
            assert_eq!((tick.fit_charge, tick.issue), (0, None));
            assert_eq!(tick.trigger, Trigger::Grant);
        }
        let funded = r.push(3, 8);
        assert_eq!(
            (funded.evidence, funded.fit_charge, funded.issue),
            (1..4, 6, Some(16))
        );
    }

    #[test]
    fn future_grants_and_words_do_not_change_prior_decisions() {
        for (_, mode) in MODES {
            let trace = |alternative| {
                let mut r = Reader::new(mode);
                (0..20)
                    .map(|t| {
                        if alternative && t >= 8 {
                            r.advance(
                                t,
                                Some(t as i64),
                                Grant {
                                    receipts: 0,
                                    fit: 0,
                                },
                            )
                        } else {
                            r.advance(t, Some(1 << t), grant_at(t))
                        }
                    })
                    .collect::<Vec<_>>()
            };
            let (a, b) = (trace(false), trace(true));
            assert_eq!(a[..8], b[..8]);
            assert_ne!(a[8..], b[8..]);
        }
    }

    #[test]
    fn adaptive_realign_is_prefix_causal_through_restarts() {
        for (name, original, edge) in fixtures() {
            let prefix = edge.map_or(14, |at| at + 1);
            let mut changed = original.clone();
            changed[prefix..].fill(-1234);
            for (_, mode) in MODES {
                let receipts = |words: &[i64]| {
                    let mut reader = Reader::new(mode);
                    words
                        .iter()
                        .copied()
                        .enumerate()
                        .map(|(i, word)| reader.push(i, word))
                        .collect::<Vec<_>>()
                };
                assert_eq!(
                    receipts(&original)[..prefix],
                    receipts(&changed)[..prefix],
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn adaptive_realign_lifts_on_rejected_fits_and_reports_the_first_miss() {
        let mut reader = Reader::new(Mode::Adaptive);
        let (_, words, _) = &fixtures()[2];
        let log: Vec<_> = words
            .iter()
            .copied()
            .enumerate()
            .map(|(i, word)| reader.push(i, word))
            .collect();
        assert_eq!(log[2].issue, Some(8));
        assert_eq!(log[16].tested, Some((65_536, false)));
        assert_eq!(log[16].evidence, 16..17);
        assert_eq!(log[18].next_fit, NextFit::Tick(20));
        assert_eq!(log[19].fit_charge, 0);
        assert!(log[24..].iter().any(|t| t.trigger == Trigger::Fit(4)));
        assert_eq!(log[25].tested, Some((1000, true)));
    }

    #[test]
    fn adaptive_realign_separates_absent_evidence_grant_and_arithmetic_from_predictions() {
        let mut reader = Reader::new(Mode::Adaptive);
        for i in 0..16 {
            assert_eq!(reader.push(i, 0).next_fit, NextFit::Nonzero);
        }
        let start = reader.push(16, 1);
        assert_eq!(start.evidence, 16..17);
        assert_eq!(start.trigger, Trigger::Evidence);
        let mut reader = Reader::new(Mode::Adaptive);
        for (i, word) in (1..=11i64).map(|n| n.pow(5)).enumerate() {
            let tick = reader.push(i, word);
            assert_eq!(tick.tested, None);
            if i == 10 {
                assert_eq!(tick.trigger, Trigger::RankLimit(InferError::NoRecurrence));
                assert_eq!(tick.fit_charge, CREDITS);
            }
        }
        let mut reader = Reader::new(Mode::Adaptive);
        reader.push(0, 1 << 60);
        reader.push(1, 1 << 61);
        let overflow = reader.push(2, 1 << 62);
        assert_eq!(overflow.trigger, Trigger::Arithmetic);
        assert_eq!((overflow.tested, overflow.issue), (None, None));
    }

    #[test]
    fn peak_state_includes_the_held_law_and_forecast_at_the_receipt_cap() {
        let (_, words, _) = &fixtures()[0];
        let mut reader = Reader::new(Mode::EveryTick);
        let mut score = Score::default();
        for (now, word) in words.iter().copied().take(WORDS).enumerate() {
            let tick = reader.push(now, word);
            score.record(now, None, &tick);
        }
        assert_eq!((score.peak_receipts, score.peak_state), (11, 14));
        let refused = reader.push(WORDS, 7);
        assert_eq!(refused.tested, Some((2048, false)));
        assert_eq!(refused.state_words, 1);
        assert!(refused.issue.is_none());
    }
}
