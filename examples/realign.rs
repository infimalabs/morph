//! Follow an exact integer stream whose law is unknown and changes. Each tick
//! infers the law from words already read, forecasts the next word before
//! reading it, and restarts from the first word the law refuses. The growth
//! class describes the residual after cyclotomic factors are removed. Pisot
//! conjugates contract, but a seed error in the growing mode does not.
//! A printed law is accepted back verbatim by `--law`.
//!
//! ```text
//! cargo run --features experimental --example realign      # charge-dial replay
//! cargo run --features experimental --example realign -- --charges -5..5
//! cargo run --features experimental --example realign -- 2 1 3 4 7 11 18 29 47
//! cargo run --features experimental --example realign -- --law -1,-1,0,1 --seeds 2,7,1 --len 12 5 8
//! ```
//!
//! See docs/math/recurrences/separation.md.

#[path = "realign/adaptive.rs"]
mod adaptive;
#[path = "realign/dispute.rs"]
mod dispute;
#[path = "realign/specialized.rs"]
mod specialized;

use std::collections::VecDeque;
use std::fmt;
use std::ops::RangeInclusive;
use std::process::ExitCode;
use std::rc::Rc;

use morph::cubic::Orientation::{self, Forward, Reciprocal};
use morph::experimental::rank::{AfterMiss, Clock, InferError, Reader, Verdict, infer, next_word};
use morph::experimental::unit_law::{self, Growth};

/// Order ceiling of the replay and the default for `--order`.
const MAX_ORDER: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Report {
    /// The law explaining every word since the last break, oldest coefficient
    /// first, its unit-law class, and the word it forces next.
    Law {
        law: Rc<[i64]>,
        growth: Result<Growth, unit_law::Error>,
        next: i64,
    },
    /// No law yet: what `infer` said about the newest words.
    Abstain(InferError),
    /// This word refused the forecast; the search restarts from it.
    Break { forecast: i64 },
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Law { law, growth, next } => {
                write!(
                    f,
                    "law {} {}, next {next}",
                    Coefficients(law),
                    Class(growth)
                )
            }
            Self::Abstain(reason) => write!(f, "abstain ({reason:?})"),
            Self::Break { forecast } => write!(f, "break, forecast was {forecast}"),
        }
    }
}

/// Coefficients as `--law` accepts them: a bare comma list, oldest first.
struct Coefficients<'a>(&'a [i64]);

impl fmt::Display for Coefficients<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, c) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

/// The residual's `unit_law` class, or why it has none.
struct Class<'a>(&'a Result<Growth, unit_law::Error>);

impl fmt::Display for Class<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.0 {
            Ok(growth) => write!(f, "{growth:?}"),
            Err(error) => write!(f, "unclassified ({error:?})"),
        }
    }
}

struct Held {
    law: Rc<[i64]>,
    growth: Result<Growth, unit_law::Error>,
    next: i64,
}

struct Realign {
    order: usize,
    words: VecDeque<i64>,
    held: Option<Held>,
}

impl Realign {
    fn new(order: usize) -> Self {
        Self {
            order,
            words: VecDeque::new(),
            held: None,
        }
    }

    /// At the order ceiling there are L coefficient slots. The span leaves
    /// one more residual equation than slots, all checked within the window.
    const fn span(&self) -> usize {
        2 * self.order + 1
    }

    fn push(&mut self, word: i64) -> Report {
        if let Some(held) = self.held.take() {
            if word != held.next {
                self.words.clear();
                self.words.push_back(word);
                return Report::Break {
                    forecast: held.next,
                };
            }
            self.keep(word);
            return self.forecast(held.law, held.growth);
        }
        self.keep(word);
        if self.words.len() < self.span() {
            return Report::Abstain(InferError::TooShort);
        }
        match infer(self.words.make_contiguous(), self.order) {
            Ok(found) => {
                let growth = unit_law::read(&found.law).map(|reading| reading.residual);
                self.forecast(found.law.into(), growth)
            }
            Err(reason) => Report::Abstain(reason),
        }
    }

    fn keep(&mut self, word: i64) {
        if self.words.len() == self.span() {
            self.words.pop_front();
        }
        self.words.push_back(word);
    }

    fn forecast(&mut self, law: Rc<[i64]>, growth: Result<Growth, unit_law::Error>) -> Report {
        let Some(next) = next_word(&law, self.words.make_contiguous()) else {
            return Report::Abstain(InferError::Overflow);
        };
        self.held = Some(Held {
            law: Rc::clone(&law),
            growth,
            next,
        });
        Report::Law { law, growth, next }
    }
}

fn reports(stream: &[i64], order: usize) -> Vec<Report> {
    let mut realign = Realign::new(order);
    stream.iter().map(|&word| realign.push(word)).collect()
}

/// Continue `seeds` to `len` words under a law with leading coefficient ±1.
fn run(law: &[i64], seeds: &[i64], len: usize) -> Option<Vec<i64>> {
    if seeds.len() < law.len().checked_sub(1)? {
        return None;
    }
    let mut words = seeds[..len.min(seeds.len())].to_vec();
    while words.len() < len {
        words.push(next_word(law, &words)?);
    }
    Some(words)
}

/// Whole-charge stations in `charges`, forward then reciprocal. Both
/// orientations share unity, so −2..=2 gives nine.
fn stations(charges: RangeInclusive<i64>) -> impl Iterator<Item = (i64, Orientation)> {
    [Forward, Reciprocal]
        .into_iter()
        .flat_map(move |orientation| {
            charges
                .clone()
                .filter(move |&q| q != 0 || orientation == Forward)
                .map(move |q| (q, orientation))
        })
}

/// The companion at whole charge `q`: forward x³ − qx − 1, reciprocal
/// x³ + qx² − 1. `None` when −q is no `i64`.
fn dial(q: i64, orientation: Orientation) -> Option<[i64; 4]> {
    let q = q.checked_neg()?;
    match orientation {
        Forward => Clock::from_traces(0, q),
        Reciprocal => Clock::from_traces(q, 0),
    }
    .law()
}

fn station(q: i64, orientation: Orientation) -> String {
    if q == 0 {
        "q 0 unity".into()
    } else {
        format!("q {q:+} {orientation:?}")
    }
}

const LUCAS: &[i64] = &[-1, -1, 1];
/// Long enough to realign and then forecast; 13 keeps unity's period-3
/// continuation from repeating the next segment's first seed.
const SEGMENT: usize = 13;
const SEEDS: [i64; 3] = [1, 2, 4];
/// The named stations of `morph::cubic`.
const CHARGES: RangeInclusive<i64> = -2..=2;

/// Each segment's label and law, in stream order.
type Segments = Vec<(String, Vec<i64>)>;

/// Lucas words, then every dial station from the same seeds; `None` when a
/// station's words pass `i64`.
fn family(charges: RangeInclusive<i64>) -> Option<(Vec<i64>, Segments)> {
    let mut stream = run(LUCAS, &[2, 1], SEGMENT)?;
    let mut segments = vec![("quadratic golden".to_string(), LUCAS.to_vec())];
    for (q, orientation) in stations(charges) {
        let law = dial(q, orientation)?;
        stream.extend(run(&law, &SEEDS, SEGMENT)?);
        segments.push((station(q, orientation), law.to_vec()));
    }
    Some((stream, segments))
}

/// Words read from each segment's first word through its first forecast.
fn latencies(forecasts: impl Iterator<Item = bool>) -> Vec<Option<usize>> {
    let forecasts: Vec<bool> = forecasts.collect();
    forecasts
        .chunks(SEGMENT)
        .map(|segment| segment.iter().position(|&f| f).map(|t| t + 1))
        .collect()
}

fn own(log: &[Report]) -> Vec<Option<usize>> {
    latencies(log.iter().map(|r| matches!(r, Report::Law { .. })))
}

/// The same latencies for a reader that must be handed its laws in advance.
fn bank(laws: Vec<Vec<i64>>, stream: &[i64]) -> Vec<Option<usize>> {
    let mut reader =
        Reader::new(laws, 2 * MAX_ORDER + 1, 0, AfterMiss::Restart).expect("valid bank");
    latencies(stream.iter().map(|&w| {
        matches!(
            reader.push(w),
            Verdict::Forecast { .. } | Verdict::StepDown { .. }
        )
    }))
}

/// Cubes follow (x − 1)⁴, one order above the ceiling: every seven-word
/// window has a nonsingular order-four Hankel matrix, so no order-3 law fits.
fn refusals() -> Vec<i64> {
    let mut stream = run(&[-2, 1], &[1], SEGMENT).expect("2¹² fits i64");
    stream.extend((1..=13i64).map(|n| n.pow(3)));
    stream
}

/// Fibonacci to 34, then 34 instead of 55. Either the word was logged wrong
/// and Fibonacci continues from 55, or the stream moved to plastic
/// x[t+3] = x[t+1] + x[t] on the same history, which also gives 34.
fn attribution() -> (Vec<i64>, Vec<i64>) {
    let prefix = run(LUCAS, &[1, 1], 9).expect("fits i64");
    let mut logged = prefix.clone();
    logged.push(34);
    logged.extend(&run(LUCAS, &[34, 55], 9).expect("fits i64")[2..]);
    let moved = run(&[-1, -1, 0, 1], &prefix, 17).expect("fits i64");
    (logged, moved)
}

fn show(latency: Option<usize>) -> String {
    latency.map_or("never".into(), |words| words.to_string())
}

fn print_ticks(stream: &[i64], order: usize) {
    let mut tracker = Realign::new(order);
    for (t, &word) in stream.iter().enumerate() {
        let report = tracker.push(word);
        println!("  {t:>3} {word:>8}  {report}");
    }
}

fn replay(charges: RangeInclusive<i64>) -> ExitCode {
    let Some((stream, segments)) = family(charges) else {
        eprintln!("a station's {SEGMENT} words pass i64; narrow --charges");
        return ExitCode::from(2);
    };
    let log = reports(&stream, MAX_ORDER);
    let own = own(&log);
    let lucas_only = bank(vec![LUCAS.to_vec()], &stream);
    let (names, laws): (Vec<_>, _) = segments.into_iter().unzip();
    let every = bank(laws, &stream);
    println!(
        "Order ceiling {MAX_ORDER}: a law needs {} words since the last break. Stations follow morph::cubic: q +1 Forward is plastic, q +2 Forward contains golden, q -1 and q -2 Reciprocal are supergolden and supersilver, and the other orientation is each one's inverse.",
        2 * MAX_ORDER + 1
    );
    println!("Latency counts words from a segment's first word through its first forecast.\n");
    println!(
        "{:<18} {:>5}  {:<30} {:>7} {:>10} {:>9} {:>5}",
        "segment", "start", "first law and class", "no bank", "Lucas bank", "full bank", "cost"
    );
    for (i, name) in names.iter().enumerate() {
        let start = i * SEGMENT;
        let found = log[start..start + SEGMENT]
            .iter()
            .find_map(|r| match r {
                Report::Law { law, growth, .. } => {
                    Some(format!("{} {}", Coefficients(law), Class(growth)))
                }
                _ => None,
            })
            .unwrap_or_else(|| "none".into());
        let opening = if matches!(log[start], Report::Break { .. }) {
            "break"
        } else {
            ""
        };
        let cost = own[i]
            .zip(every[i])
            .map_or("-".into(), |(a, b)| (a as i64 - b as i64).to_string());
        println!(
            "{name:<18} {start:>3} {opening:<5} {found:<27} {:>7} {:>10} {:>9} {cost:>5}",
            show(own[i]),
            show(lucas_only[i]),
            show(every[i]),
        );
    }
    println!(
        "A bank realigns only on laws it holds. Cost is the words per change a caller pays for holding none.\n"
    );

    println!(
        "Doubling forecasts exactly, but 2ⁿ is no unit law. Cubes need order 4, so at ceiling 3 they abstain (try --order 4):"
    );
    print_ticks(&refusals(), MAX_ORDER);

    let (logged, moved) = attribution();
    println!(
        "\nThe same refused word under two planted causes. Factor x reads as a transient only between these two hypotheses:"
    );
    for (title, stream) in [("34 logged for 55", &logged), ("plastic from here", &moved)] {
        let last = reports(stream, MAX_ORDER).pop().expect("nonempty");
        println!("  {title:<18} {last}");
    }
    dispute::replay();
    ExitCode::SUCCESS
}

const USAGE: &str = "usage: realign [--charges A..B]
       realign --adaptive [WORD ...]
       realign --specialized
       realign --adaptive-grants
       realign [--order N] [--law c0,c1,... --seeds s0,s1,... [--len N]] [WORD ...]
Without words or a law, replay Lucas and the charge-dial stations for whole charges A..B (default -2..2). A law (leading coefficient ±1, oldest first, as printed) continues its seeds to --len words (default 24); trailing words follow. For the zero law, use --law 1 --seeds ''.";

/// A comma list as `Report` prints a law. Brackets are accepted, and an empty
/// argument is the empty list.
fn list(arg: &str) -> Option<Vec<i64>> {
    let arg = arg.trim();
    let values = arg
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(arg)
        .trim();
    if values.is_empty() {
        return Some(Vec::new());
    }
    values
        .split(',')
        .map(|word| word.trim().parse().ok())
        .collect()
}

/// Whole charges `A..B`, inclusive, with A ≤ B.
fn range(arg: &str) -> Option<RangeInclusive<i64>> {
    let (low, high) = arg.split_once("..")?;
    let (low, high) = (low.trim().parse().ok()?, high.trim().parse().ok()?);
    (low <= high).then_some(low..=high)
}

fn main() -> ExitCode {
    let mut order = MAX_ORDER;
    let (mut law, mut seeds, mut len, mut charges) = (None, None, 24, None);
    let mut words: Vec<i64> = Vec::new();
    let mut args = std::env::args().skip(1).peekable();
    if args.peek().is_some_and(|arg| arg == "--adaptive-grants") {
        args.next();
        if args.next().is_some() {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        adaptive::print_grants();
        return ExitCode::SUCCESS;
    }
    if args.peek().is_some_and(|arg| arg == "--adaptive") {
        args.next();
        let Ok(words) = args
            .map(|word| word.parse())
            .collect::<Result<Vec<i64>, _>>()
        else {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        };
        adaptive::print(&words);
        return ExitCode::SUCCESS;
    }
    if args.peek().is_some_and(|arg| arg == "--specialized") {
        args.next();
        if args.next().is_some() {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        adaptive::compare_evaluators();
        return ExitCode::SUCCESS;
    }
    while let Some(arg) = args.next() {
        let value = match arg.as_str() {
            "--order" | "--law" | "--seeds" | "--len" | "--charges" => args.next(),
            _ => None,
        };
        let parsed = match (arg.as_str(), value.as_deref()) {
            ("--order", Some(v)) => v
                .parse::<usize>()
                .ok()
                .filter(|&n| n <= usize::MAX / 2)
                .map(|n| order = n),
            ("--law", Some(v)) => list(v).map(|v| law = Some(v)),
            ("--seeds", Some(v)) => list(v).map(|v| seeds = Some(v)),
            ("--len", Some(v)) => v.parse().ok().map(|v| len = v),
            ("--charges", Some(v)) => range(v).map(|r| charges = Some(r)),
            (word, None) => word.parse().ok().map(|w| words.push(w)),
            _ => None,
        };
        if parsed.is_none() {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    let stream = match (law, seeds, charges) {
        (None, None, charges) if words.is_empty() => return replay(charges.unwrap_or(CHARGES)),
        (None, None, None) => words,
        (Some(law), Some(seeds), None) if matches!(law.last(), Some(1 | -1)) => {
            let Some(mut stream) = run(&law, &seeds, len) else {
                eprintln!("need at least {} seeds; words must fit i64", law.len() - 1);
                return ExitCode::from(2);
            };
            stream.extend(words);
            stream
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    print_ticks(&stream, order);
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPAN: usize = 2 * MAX_ORDER + 1;

    #[test]
    fn every_station_is_inferred_classified_and_broken_on_its_first_word() {
        use Growth::{Cyclotomic, Other, Pisot};
        let (stream, segments) = family(CHARGES).unwrap();
        let log = reports(&stream, MAX_ORDER);
        let classes = [
            Pisot, Other, Other, Cyclotomic, Pisot, Pisot, Pisot, Pisot, Other, Other,
        ];
        for (i, ((name, law), class)) in segments.iter().zip(classes).enumerate() {
            let start = i * SEGMENT;
            if i > 0 {
                assert!(matches!(log[start], Report::Break { .. }), "{name}");
            }
            let at = start + SPAN - 1;
            assert!(
                log[start..at]
                    .iter()
                    .all(|r| !matches!(r, Report::Law { .. })),
                "{name}"
            );
            for (t, report) in log.iter().enumerate().take(start + SEGMENT).skip(at) {
                let Report::Law {
                    law: found,
                    growth,
                    next,
                } = report
                else {
                    panic!("{name} at {t}: {report}");
                };
                assert_eq!((&found[..], *growth), (&law[..], Ok(class)), "{name}");
                match stream.get(t + 1) {
                    Some(word) if t + 1 < start + SEGMENT => assert_eq!(next, word, "{name}"),
                    Some(word) => assert_ne!(next, word, "{name} must break"),
                    None => {}
                }
            }
        }
    }

    #[test]
    fn no_report_reads_a_later_word() {
        let (stream, _) = family(CHARGES).unwrap();
        let log: Vec<String> = reports(&stream, MAX_ORDER)
            .iter()
            .map(Report::to_string)
            .collect();
        for t in 0..stream.len() - 1 {
            let mut altered = stream.clone();
            for w in &mut altered[t + 1..] {
                *w = 3 * *w + 1;
            }
            let prefix: Vec<String> = reports(&altered, MAX_ORDER)[..=t]
                .iter()
                .map(Report::to_string)
                .collect();
            assert_eq!(prefix, log[..=t], "tick {t}");
        }
    }

    #[test]
    fn a_printed_law_reads_back_as_itself() {
        let (stream, _) = family(CHARGES).unwrap();
        let mut laws: Vec<Rc<[i64]>> = reports(&stream, MAX_ORDER)
            .into_iter()
            .filter_map(|r| match r {
                Report::Law { law, .. } => Some(law),
                _ => None,
            })
            .collect();
        laws.dedup();
        assert_eq!(laws.len(), 10);
        for law in laws {
            let printed = list(&Coefficients(&law).to_string()).unwrap();
            let words = run(&printed, &[2, 7, 1][..printed.len() - 1], 2 * SPAN).unwrap();
            for report in &reports(&words, MAX_ORDER)[SPAN - 1..] {
                assert!(
                    matches!(report, Report::Law { law: found, .. } if *found == law),
                    "{law:?}: {report}"
                );
            }
        }
    }

    #[test]
    fn a_fixed_bank_needs_every_law_in_advance() {
        let (stream, segments) = family(CHARGES).unwrap();
        assert!(
            own(&reports(&stream, MAX_ORDER))
                .iter()
                .all(|&l| l == Some(SPAN))
        );
        let lucas_only = bank(vec![LUCAS.to_vec()], &stream);
        assert_eq!(lucas_only[0], Some(3));
        assert!(lucas_only[1..].iter().all(Option::is_none));
        // From seeds (1, 2, 4) the fourth word is 1 + 2q forward and 1 − 4q'
        // reciprocal. Stations with q = −2q' agree on it and need a fifth.
        let expected: Vec<_> = segments
            .iter()
            .map(|(name, _)| match name.as_str() {
                "q +2 Forward" | "q -1 Reciprocal" | "q -2 Forward" | "q +1 Reciprocal" => Some(5),
                _ => Some(4),
            })
            .collect();
        let laws = segments.into_iter().map(|(_, law)| law).collect();
        assert_eq!(bank(laws, &stream), expected);
    }

    #[test]
    fn refusals_name_their_reason() {
        let stream = refusals();
        let log = reports(&stream, MAX_ORDER);
        for t in SPAN - 1..SEGMENT {
            assert_eq!(
                log[t],
                Report::Law {
                    law: Rc::from([-2, 1]),
                    growth: Err(unit_law::Error::NotMonicUnit),
                    next: 2 * stream[t],
                }
            );
        }
        assert_eq!(log[SEGMENT], Report::Break { forecast: 8192 });
        for (k, report) in log[SEGMENT + 1..].iter().enumerate() {
            let reason = if k + 2 < SPAN {
                InferError::TooShort
            } else {
                InferError::NoRecurrence
            };
            assert_eq!(*report, Report::Abstain(reason), "cube {k}");
        }
    }

    #[test]
    fn one_refused_word_reads_as_a_transient_or_a_new_law() {
        let (logged, moved) = attribution();
        assert_eq!(logged[..10], moved[..10]);
        assert_eq!((logged[9], logged[10]), (34, 89));
        let last = |stream: &[i64]| reports(stream, MAX_ORDER).pop().unwrap();
        assert_eq!(
            last(&logged),
            Report::Law {
                law: Rc::from([0, -1, -1, 1]),
                growth: Err(unit_law::Error::NotMonicUnit),
                next: 2584,
            }
        );
        let Report::Law { law, growth, .. } = last(&moved) else {
            panic!("plastic must be read");
        };
        assert_eq!((&law[..], growth), (&[-1, -1, 0, 1][..], Ok(Growth::Pisot)));
    }

    #[test]
    fn past_two_only_the_negative_reciprocal_ray_stays_pisot() {
        use Growth::{Cyclotomic, Other, Pisot};
        for (q, orientation) in stations(CHARGES) {
            let named = Clock::station(q, orientation).and_then(Clock::law);
            assert_eq!(dial(q, orientation), named, "q {q} {orientation:?}");
        }
        let (stream, segments) = family(-5..=5).unwrap();
        let log = reports(&stream, MAX_ORDER);
        let stations = stations(-5..=5).zip(segments.iter().enumerate().skip(1));
        for ((q, orientation), (i, (name, law))) in stations {
            let class = match (orientation, q) {
                (_, 0) => Cyclotomic,
                (Forward, 1 | 2) | (Reciprocal, ..=-1) => Pisot,
                _ => Other,
            };
            let last = &log[(i + 1) * SEGMENT - 1];
            assert!(
                matches!(last, Report::Law { law: found, growth: Ok(g), .. }
                    if found[..] == law[..] && *g == class),
                "{name}: {last}"
            );
        }
    }

    #[test]
    fn charges_whose_words_pass_i64_are_refused() {
        assert_eq!(dial(i64::MIN, Forward), None);
        assert!(family(i64::MIN..=i64::MIN).is_none());
        assert!(family(-100..=-100).is_none());
    }

    #[test]
    fn the_zero_law_continues_an_empty_seed_list() {
        for (law, seeds) in [("1", ""), ("[1]", "[]")] {
            let words = run(&list(law).unwrap(), &list(seeds).unwrap(), 7);
            assert_eq!(words, Some(vec![0; 7]), "--law {law} --seeds {seeds:?}");
        }
    }
}
