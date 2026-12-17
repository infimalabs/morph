//! One chosen register per opportunity. Only the scorer receives the complete injected differences.
use super::fixture::{C, Case, Frame, N, Row, Tape, golden};
use morph::turn;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Lookup {
    Pooled,
    Time,
    Scrambled,
    Indexed,
    Flat,
}

pub(super) struct Reference {
    pooled: Row,
    by_phase: [Row; C],
    radius: Row,
}

impl Reference {
    pub fn fit(tape: &Tape) -> Self {
        let quantile = |v: &mut [i32], pct: usize| {
            let k = (v.len() - 1) * pct / 100;
            *v.select_nth_unstable(k).1
        };
        let mut pooled = [0; C];
        let mut by_phase = [[0; C]; C];
        let mut radius = [0; C];
        let mut buf = Vec::with_capacity(tape.fit);
        for c in 0..C {
            let value = |(i, r): (usize, &Row)| r[c] + if i % C == c { tape.pilot } else { 0 };
            let rows = &tape.rows[..tape.fit];
            buf.clear();
            buf.extend(rows.iter().enumerate().map(value));
            pooled[c] = quantile(&mut buf, 50);
            for (p, r) in by_phase.iter_mut().enumerate() {
                buf.clear();
                buf.extend(rows.iter().enumerate().skip(p).step_by(C).map(value));
                r[c] = quantile(&mut buf, 50);
            }
            buf.clear();
            buf.extend(
                rows.iter()
                    .enumerate()
                    .map(|(i, r)| (value((i, r)) - by_phase[i % C][c]).abs()),
            );
            radius[c] = quantile(&mut buf, 95);
        }
        Self {
            pooled,
            by_phase,
            radius,
        }
    }

    fn sign(&self, lookup: Lookup, time: usize, phase: usize, c: usize, v: i32) -> i32 {
        let reference = match lookup {
            Lookup::Pooled => self.pooled[c],
            Lookup::Time => self.by_phase[time % C][c],
            Lookup::Scrambled => self.by_phase[[2, 0, 3, 1][phase]][c],
            Lookup::Indexed => {
                self.by_phase[turn::rank((phase as u64) << 62, C as u64) as usize][c]
            }
            Lookup::Flat => self.by_phase[phase][c],
        };
        let d = v - reference;
        if d.abs() > self.radius[c] {
            d.signum()
        } else {
            0
        }
    }
    pub fn print(&self) {
        println!(
            "Frozen per-channel radii {:?}; pooled medians {:?}; phase medians {:?}.",
            self.radius, self.pooled, self.by_phase
        );
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Scan {
    Cycle,
    Oldest,
    Stride(usize, usize),
    Shuffle,
    Golden,
    Finite,
    Fixed,
    All,
}

// Fisher-Yates over the four labels, once per complete traversal. Not independent draws.
fn permutation(block: usize, round: usize) -> [usize; C] {
    let mut x = 0x5eed_u64 ^ (1 + block as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ round as u64;
    let mut p = [0, 1, 2, 3];
    for i in (1..C).rev() {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        p.swap(i, ((x as u128 * (i + 1) as u128) >> 64) as usize);
    }
    p
}

#[derive(Clone, Copy)]
struct Reading {
    t: usize,
    c: usize,
    v: i32,
    phase: usize,
}
#[derive(Clone, Copy, Default)]
struct Answer {
    sign: i32,
    received: usize,
}

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Score {
    pub eligible: usize,
    pub timely: usize,
    pub seen: usize,
    pub false_calls: usize,
    quiet: usize,
    quiet_observed: usize,
    wrong_sign: usize,
    delay: usize,
    onset_abs: usize,
    off_abs: usize,
    off_n: usize,
    pub blind: usize,
    pub reads: usize,
    delivered: usize,
    stale: usize,
    shuffles: usize,
}
impl Score {
    pub fn add(&mut self, s: Self) {
        self.eligible += s.eligible;
        self.timely += s.timely;
        self.seen += s.seen;
        self.false_calls += s.false_calls;
        self.quiet += s.quiet;
        self.quiet_observed += s.quiet_observed;
        self.wrong_sign += s.wrong_sign;
        self.delay += s.delay;
        self.onset_abs += s.onset_abs;
        self.off_abs += s.off_abs;
        self.off_n += s.off_n;
        self.blind = self.blind.max(s.blind);
        self.reads += s.reads;
        self.delivered += s.delivered;
        self.stale += s.stale;
        self.shuffles += s.shuffles;
    }
    pub fn print(&self) {
        println!(
            "{}/{} | {} | {} | {}/{}/{} | {} | {}/{} | {}/{} | {}/{} | {} | {}/{}/{} | {}",
            self.timely,
            self.eligible,
            self.eligible - self.timely,
            self.eligible - self.seen,
            self.false_calls,
            self.quiet,
            self.quiet_observed,
            self.wrong_sign,
            self.onset_abs,
            self.seen,
            self.delay,
            self.seen,
            self.off_abs,
            self.off_n,
            self.blind,
            self.reads,
            self.delivered,
            self.stale,
            self.shuffles
        );
    }
    pub fn rank(&self) -> (usize, std::cmp::Reverse<usize>) {
        (self.timely, std::cmp::Reverse(self.false_calls))
    }
}

fn collect_answers(
    f: &Frame,
    model: &Reference,
    lookup: Lookup,
    scan: Scan,
    answers: &mut [[Option<Answer>; C]; N],
    score: &mut Score,
) {
    let mut last = [None; C];
    let mut gap = [0; C];
    let mut delayed = None;
    let mut order = [0; C];
    let mut position = (f.origin as u64) << 62;
    let increment = if scan == Scan::Golden {
        turn::golden(1)
    } else {
        5 << 61
    };
    for now in 0..f.n {
        let mut fresh = [false; C];
        let mut receive = |r: Reading| {
            score.delivered += 1;
            if last[r.c].is_some_and(|t| t >= r.t) {
                score.stale += 1;
                return;
            }
            fresh[r.c] = true;
            last[r.c] = Some(r.t);
            answers[r.t][r.c] = Some(Answer {
                sign: model.sign(lookup, f.start + r.t, r.phase, r.c, r.v),
                received: now,
            });
        };
        if let Some((due, r)) = delayed
            && due == now
        {
            receive(r);
            delayed = None;
        }
        let c = match scan {
            Scan::Cycle => (now + f.origin) % C,
            Scan::Oldest => (0..C)
                .map(|j| (f.origin + j) % C)
                .min_by_key(|&c| std::cmp::Reverse(gap[c]))
                .unwrap(),
            Scan::Stride(s, k) => (s * now + k + f.origin) % C,
            Scan::Golden | Scan::Finite => {
                let address = turn::rank(position, C as u64) as usize;
                position = position.wrapping_add(increment); // Attempts advance even without delivery.
                address
            }
            Scan::Shuffle => {
                if now % C == 0 {
                    order = permutation(f.start / N, now / C);
                    score.shuffles += C - 1;
                }
                (order[now % C] + f.origin) % C
            }
            Scan::Fixed => f.origin,
            Scan::All => 0,
        };
        let end = if scan == Scan::All { C } else { c + 1 };
        for ch in c..end {
            score.reads += 1;
            if scan == Scan::All {
                // Scorer's full recorder sees source values, even when the consumer transport fails.
                receive(Reading {
                    t: now,
                    c: ch,
                    v: f.values[now][ch],
                    phase: f.phase[now],
                });
            } else if let Some(due) = f.delivery(now) {
                let r = Reading {
                    t: now,
                    c: ch,
                    v: f.values[now][ch],
                    phase: f.phase[now],
                };
                if due == now {
                    receive(r);
                } else {
                    assert!(delayed.replace((due, r)).is_none());
                }
            }
        }
        for (g, delivered) in gap.iter_mut().zip(fresh) {
            if delivered {
                *g = 0;
            } else {
                *g += 1;
                score.blind = score.blind.max(*g);
            }
        }
    }
}

pub(super) fn replay(f: &Frame, model: &Reference, lookup: Lookup, scan: Scan) -> Score {
    let mut answers = [[None; C]; N];
    let mut score = Score::default();
    collect_answers(f, model, lookup, scan, &mut answers, &mut score);
    // A report is a signed localization of a sampled source minute, not a guess continued
    // across the gaps. Use source time for attribution, delivery time for deadlines.
    for c in 0..C {
        let mut t = 0;
        while t < f.n {
            let sign = f.changed[t][c].signum();
            if sign == 0 {
                score.quiet += 1;
                score.quiet_observed += usize::from(answers[t][c].is_some());
                if answers[t][c].is_some_and(|a| a.sign != 0) {
                    score.false_calls += 1;
                }
                t += 1;
                continue;
            }
            let start = t;
            while t < f.n && f.changed[t][c].signum() == sign {
                t += 1;
            }
            score.eligible += 1;
            let mut hit = None;
            for (u, row) in answers.iter().enumerate().take(t).skip(start) {
                if let Some(a) = row[c] {
                    if a.sign == sign && hit.is_none() {
                        hit = Some((u, a.received));
                    }
                    if a.sign == -sign {
                        score.wrong_sign += 1;
                    }
                }
            }
            if let Some((u, at)) = hit {
                score.seen += 1;
                score.onset_abs += u - start;
                score.delay += at - start;
                score.timely += usize::from(at - start <= 3);
                // First actual return/crossing after this call, not silence. Exclude
                // a censored end and don't match a clearing read across the next episode.
                if t < f.n {
                    let until = (t..f.n)
                        .find(|&k| f.changed[k][c].signum() == sign)
                        .unwrap_or(f.n);
                    if let Some(a) = answers[u + 1..until]
                        .iter()
                        .filter_map(|row| row[c])
                        .find(|a| a.sign != sign)
                    {
                        score.off_abs += a.received.abs_diff(t);
                        score.off_n += 1;
                    }
                }
            }
        }
    }
    score
}

/// A separate, authenticated source manifest seals the event count for this labelled
/// minute. The received list contains no duplicates. A clock or another minute is not a seal.
fn absence(events: usize, seal: Option<(usize, usize)>, minute: usize) -> &'static str {
    if events > 0 {
        return "present";
    }
    match seal {
        Some((t, 0)) if t == minute => "confirmed zero",
        Some((t, _)) if t == minute => "present; payload missing",
        _ => "unknown",
    }
}

pub(super) fn witnesses(tape: &Tape) {
    let t = 1;
    let mut without = [""; 2];
    let mut with = [""; 2];
    for (i, (source, drop)) in [(0, false), (1, true)].into_iter().enumerate() {
        let received = if drop { 0 } else { source };
        without[i] = absence(received, None, t);
        with[i] = absence(received, Some((t, source)), t);
    }
    assert_eq!(without, ["unknown", "unknown"]);
    assert_eq!(with, ["confirmed zero", "present; payload missing"]);
    assert_eq!(absence(0, Some((t - 1, 0)), t), "unknown");
    println!(
        "Source zero and one undelivered event yield empty payloads. Without a seal: {without:?}. With independent source counts 0 and 1: {with:?}. A seal costs one extra count for that minute."
    );
    // Both worlds yield the same entire acquisition transcript, not just the same total score.
    let mut frame = Frame::new(tape, tape.train, 1, Case::Quiet, N);
    let t = 9;
    let hidden = (golden(t, frame.origin) + 1) % C;
    let observed = |f: &Frame| {
        std::array::from_fn::<_, N, _>(|t| {
            let c = golden(t, f.origin);
            (t, c, f.phase[t], f.values[t][c])
        })
    };
    let left = observed(&frame);
    frame.values[t][hidden] += 1;
    let right = observed(&frame);
    assert_eq!(left, right);
    let count = |log: &[(usize, usize, usize, i32)]| {
        log.iter()
            .find(|&&(i, c, _, _)| i == t && c == hidden)
            .map(|r| r.3)
    };
    assert!(count(&left).is_none() && count(&right).is_none());
    println!(
        "Identical golden read transcripts for all {N} opportunities: add one to unread channel {hidden} at tick {t}, or add nothing. Which world occurred is unknown to the reader. Four aggregate labels give no job identity, even to the count recorder."
    );
}

#[test]
fn a_read_transcript_cannot_resolve_an_unread_event() {
    witnesses(&super::fixture::generated());
}
