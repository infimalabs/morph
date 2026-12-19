//! A marked integer stream, one causal forecast at a time. Checkout instrument only.
#[path = "session/clock_repair.rs"]
mod clock_repair;
#[path = "session/crossings.rs"]
mod crossings;
#[path = "session/energy.rs"]
mod energy;
#[path = "session/feedback.rs"]
mod feedback;
#[path = "session/meter_wire.rs"]
mod meter_wire;
#[path = "session/probe.rs"]
mod probe;
#[path = "session/reconnect.rs"]
mod reconnect;
#[path = "session/recovery.rs"]
mod recovery;
#[path = "session/review.rs"]
mod review;
#[path = "session/trial.rs"]
mod trial;
use morph::experimental::rank::{Abstain, AfterMiss, Reader, Verdict};
use std::{
    env,
    error::Error,
    fs::File,
    io::{self, BufRead, BufReader, Read, Write},
};

const WIDTH: usize = 8;
const LIMIT: usize = 512;
const LAWS: [&str; 3] = ["constant", "period-two", "linear"];
// A tick is a source slot, not wall time. `span` adjacent primitive ticks are
// summed once; the unit stays unchanged. Distinct meters never share history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Meter<'a> {
    source: &'a str,
    unit: &'a str,
    cadence: &'a str,
    span: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sample<'a> {
    meter: Meter<'a>,
    tick: usize,
    value: Option<i64>,
}
fn reader() -> Reader {
    Reader::new(
        vec![vec![-1, 1], vec![-1, 0, 1], vec![1, -2, 1]],
        WIDTH,
        0,
        AfterMiss::Slide,
    )
    .unwrap()
}
fn extrapolate(a: i64, b: i64) -> Option<i64> {
    (2 * i128::from(b) - i128::from(a)).try_into().ok()
}
fn project(id: usize, h: &[i64]) -> Option<i64> {
    match (id, h) {
        (0, [.., b]) => Some(*b),
        (1, [.., a, _]) => Some(*a),
        (2, [.., a, b]) => extrapolate(*a, *b),
        _ => None,
    }
}
fn cost(p: Option<i64>, v: i64) -> u64 {
    p.map_or(8, |p| v.abs_diff(p).min(16))
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Forecast {
    verdict: Verdict,
    model: Option<usize>,
    value: Option<i64>,
    persistence: Option<i64>,
    adaptive: Option<i64>,
}
struct Session<'a> {
    meter: Meter<'a>,
    next: usize,
    reader: Reader,
    verdict: Verdict,
    history: [i64; WIDTH],
    len: usize,
}
impl<'a> Session<'a> {
    fn new(meter: Meter<'a>) -> Self {
        Self {
            meter,
            next: 0,
            reader: reader(),
            verdict: Verdict::Abstain(Abstain::TooFew),
            history: [0; WIDTH],
            len: 0,
        }
    }
    fn rank_history(&self) -> (usize, [(u64, usize); 3]) {
        let h = &self.history[..self.len];
        // All three see identical historical targets, including penalties for a
        // proposed point that exceeds the word. Tied loss is not a source ID.
        let targets = 2..h.len();
        let mut ranked = std::array::from_fn(|id| {
            (
                targets
                    .clone()
                    .map(|k| cost(project(id, &h[..k]), h[k]))
                    .sum(),
                id,
            )
        });
        ranked.sort_unstable();
        (targets.len(), ranked)
    }

    fn forecast(&self) -> Forecast {
        let h = &self.history[..self.len];
        let (model, value) = match self.verdict {
            Verdict::Forecast { law, value } | Verdict::StepDown { law, value } => {
                (Some(law), Some(value))
            }
            _ => (None, None),
        };
        let persistence = h.last().copied();
        let adaptive = match h {
            [.., a, b, c] if i128::from(*c) - i128::from(*b) == i128::from(*b) - i128::from(*a) => {
                extrapolate(*b, *c)
            }
            _ => persistence,
        };
        Forecast {
            verdict: self.verdict,
            model,
            value,
            persistence,
            adaptive,
        }
    }
    fn push(&mut self, s: Sample<'a>) -> Result<(), &'static str> {
        if s.meter != self.meter || s.tick != self.next || self.meter.span == 0 {
            return Err("wrong source, units, scale or tick");
        }
        if self.next / self.meter.span >= LIMIT {
            return Err("session limit");
        }
        self.next = self
            .next
            .checked_add(self.meter.span)
            .ok_or("tick overflow")?;
        if let Some(v) = s.value {
            if self.len == WIDTH {
                self.history.copy_within(1.., 0);
            } else {
                self.len += 1;
            }
            self.history[self.len - 1] = v;
            self.verdict = self.reader.push(v);
        } else {
            self.reader.restart();
            self.len = 0;
            self.verdict = Verdict::Abstain(Abstain::TooFew);
        }
        Ok(())
    }
}

fn read_sample(
    input: &mut impl BufRead,
    line: &mut String,
    slots: usize,
    limit: usize,
) -> Result<Option<Option<i64>>, Box<dyn Error>> {
    if slots == limit {
        if input.fill_buf()?.is_empty() {
            return Ok(None);
        }
        return Err(format!("more than {limit} slots").into());
    }
    line.clear();
    let bytes = input.take(32).read_line(line)?;
    if bytes == 0 {
        return Ok(None);
    }
    if bytes >= 32 {
        return Err("count line exceeds 31 bytes".into());
    }
    Ok(Some(match line.trim() {
        "?" => None,
        text => Some(text.parse()?),
    }))
}

fn read_counts(file: &str) -> Result<Vec<Option<i64>>, Box<dyn Error>> {
    read_counts_up_to(file, LIMIT)
}

fn read_counts_up_to(file: &str, limit: usize) -> Result<Vec<Option<i64>>, Box<dyn Error>> {
    let mut input = BufReader::new(File::open(file)?);
    let mut line = String::new();
    let mut data = Vec::new();
    while let Some(value) = read_sample(&mut input, &mut line, data.len(), limit)? {
        data.push(value);
    }
    Ok(data)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() {
        trial::run();
        return Ok(());
    }
    if args[0] == "--recovery" {
        let price = match &args[1..] {
            [] => 1,
            [price] => price.parse::<u32>()?,
            _ => return Err("usage: session --recovery [WORD_PRICE_IN_SIXTEENTHS]".into()),
        };
        recovery::run(price);
        return Ok(());
    }
    if args[0] == "--crossings" {
        return crossings::run(&args[1..]);
    }
    if args[0] == "--clock-repair" {
        return clock_repair::run(&args[1..]);
    }
    if args[0] == "--seattle" {
        if args.len() == 1 {
            return Err("usage: session --seattle FILE ...".into());
        }
        return trial::seattle::run(&args[1..]);
    }
    if args == ["--feedback"] {
        feedback::run();
        return Ok(());
    }
    if args == ["--review"] {
        review::demo();
        return Ok(());
    }
    if args == ["--meter-menu"] {
        meter_wire::menu::demo();
        return Ok(());
    }
    if args == ["--meter-release"] {
        meter_wire::menu::release::demo();
        return Ok(());
    }
    if args[0] == "--meter" {
        return meter_wire::run(&args[1..]);
    }
    if args == ["--energy-bill"] {
        energy::run();
        return Ok(());
    }
    if args[0] == "--reconnect" {
        return reconnect::run(&args[1..]);
    }
    read_stream(&args)
}

fn read_stream(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (score, args) = match args.split_first() {
        Some((flag, rest)) if flag == "--score" => (true, rest),
        _ => (false, args),
    };
    let [unit, cadence, files @ ..] = args else {
        return Err(
            "usage: session --clock-repair [FILE] | --crossings [revise | EPOCH FILE] | --energy-bill | --seattle FILE ... | --feedback | --meter [FILE] | --meter-menu | --meter-release | --reconnect [FILE [SLOT]] | --recovery [WORD_PRICE_IN_SIXTEENTHS] | --review | [--score] UNIT CADENCE FILE ... (one i64 count or ? per slot)".into(),
        );
    };
    if files.is_empty() {
        return Err("no sample sets".into());
    }
    for file in files {
        let meter = Meter {
            source: file,
            unit,
            cadence,
            span: 1,
        };
        if score {
            trial::score(meter, &read_counts(file)?, &[], true);
            continue;
        }
        let mut input = BufReader::new(File::open(file)?);
        let mut line = String::new();
        let mut s = Session::new(meter);
        let mut old = None;
        let mut out = io::BufWriter::new(io::stdout().lock());
        writeln!(
            out,
            "source={file} unit={unit} cadence={cadence} span=1 quantum=1 laws={LAWS:?}"
        )?;
        loop {
            if s.next == LIMIT {
                let _ = read_sample(&mut input, &mut line, s.next, LIMIT)?;
                break;
            }
            // Announce the next forecast even to a producer that has not sent
            // its next line. At EOF the final outstanding forecast is unscored.
            let f = s.forecast();
            let (compared, ranked) = s.rank_history();
            writeln!(
                out,
                "{}:{} next={:?} compared={} history-loss/id={:?} segment-start={}",
                file,
                s.next,
                f.verdict,
                compared,
                ranked,
                old != Some(f.model)
            )?;
            out.flush()?;
            old = Some(f.model);
            let Some(value) = read_sample(&mut input, &mut line, s.next, LIMIT)? else {
                break;
            };
            writeln!(
                out,
                "  residual={:?}",
                value.map(|v| i128::from(v) - i128::from(f.value.unwrap_or(0)))
            )?;
            s.push(Sample {
                meter,
                tick: s.next,
                value,
            })?;
        }
        out.flush()?;
    }
    Ok(())
}
