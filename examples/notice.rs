//! When should a host re-send its model of what arrives? A replay of the
//! classes of a recorded week of jobs.
//!
//! The host sees every job and keeps a split over the classes. The receiver
//! of each job holds the split it was last sent. A job of a class the held
//! split gives a share `p` costs the receiver `-log2 p` bits: its surprise.
//! A notice re-sends the host's split at a price in bits. Every job is
//! handed over and billed under every policy.
//!
//! The signal is a proxy: bits under a held split of recorded job classes.
//! It is not a measurement of any agent's surprise.

use morph::partition::Partition;
use std::num::NonZeroUsize;
use trial::Schedule;

#[path = "revision/balance.rs"]
mod balance;
#[path = "notice/chain.rs"]
mod chain;
#[cfg(test)]
#[path = "notice/decision.rs"]
mod decision;
#[path = "notice/guide.rs"]
mod guide;
#[path = "notice/log_bits.rs"]
mod log_bits;
#[path = "notice/probe.rs"]
mod probe;
#[path = "notice/scales.rs"]
mod scales;
#[path = "notice/slots.rs"]
mod slots;
#[path = "notice/thresholds.rs"]
mod thresholds;
#[path = "revision/trial.rs"]
mod trial;

#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

/// Scheduling classes in the recorded week.
const K: usize = 4;
/// Jobs of each class in one minute.
type Jobs = [u64; K];
/// Bits, in units of 2^-32 of a bit.
type Bits = u128;
const FRACTION: u32 = 32;
/// Prices of one notice in bits: a fact of the receiver, shown as a grid.
const PRICES: [u64; 4] = [1, 16, 256, 4096];
/// Seed of every drawn stream.
const SEED: u64 = 1;
/// Lots drawn for the shuffled signal, seeded 1 to this.
const LOTS: u64 = 16;

/// Whole bits, rounded to nearest, for display.
fn whole(bits: Bits) -> u128 {
    (bits + (1 << (FRACTION - 1))) >> FRACTION
}

/// A split over the classes: the jobs counted of each, and one more each
/// so that no class has an empty share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Split {
    ends: [u64; K],
}

impl Split {
    fn parts(self) -> Jobs {
        std::array::from_fn(|i| self.ends[i] - if i == 0 { 0 } else { self.ends[i - 1] })
    }

    fn of(counted: Jobs) -> Self {
        let (mut ends, mut end) = ([0; K], 0);
        for (class, count) in counted.into_iter().enumerate() {
            end += count + 1;
            ends[class] = end;
        }
        Split { ends }
    }

    /// The split of one who has counted nothing.
    fn even() -> Self {
        Split::of([0; K])
    }

    fn same_shares(self, other: Self) -> bool {
        (0..K - 1).all(|i| {
            u128::from(self.ends[i]) * u128::from(other.ends[K - 1])
                == u128::from(other.ends[i]) * u128::from(self.ends[K - 1])
        })
    }

    /// What `jobs` cost one who holds this split.
    fn bill(&self, jobs: &Jobs) -> Bits {
        let log2 = log_bits::log2::<FRACTION>;
        let cells = Partition::from_ends(&self.ends).expect("rising ends");
        let all = log2(cells.total());
        let class = |(class, &jobs): (usize, &u64)| {
            let cell = cells.range(class).expect("a class of the split");
            u128::from(jobs) * u128::from(all.saturating_sub(log2(cell.end - cell.start)))
        };
        jobs.iter().enumerate().map(class).sum()
    }
}

/// The jobs of each class before each minute, and after the last.
fn sums(stream: &[Jobs]) -> Vec<Jobs> {
    let mut sums = Vec::with_capacity(stream.len() + 1);
    let mut sum = [0; K];
    sums.push(sum);
    for jobs in stream {
        (0..K).for_each(|class| sum[class] += jobs[class]);
        sums.push(sum);
    }
    sums
}

/// Window lengths in minutes up to `limit`, each `grow` of the ones before.
fn ladder(limit: usize, grow: impl Fn(&[usize]) -> usize) -> Vec<usize> {
    let mut rungs = vec![1];
    loop {
        let next = grow(&rungs);
        if next > limit {
            return rungs;
        }
        rungs.push(next);
    }
}

/// 1, 2, 4, 8: each rung twice the last.
fn doubling(limit: usize) -> Vec<usize> {
    ladder(limit, |rungs| 2 * rungs[rungs.len() - 1])
}

/// 1, 2, 3, 5, 8: each rung the sum of the last two.
fn golden(limit: usize) -> Vec<usize> {
    ladder(limit, |rungs| match rungs {
        [.., a, b] => a + b,
        _ => 2,
    })
}

/// 1, 2, 3, 4, 5, 7, 9, 12: each rung the sum of the second and third
/// before it, after 1 to 5.
fn plastic(limit: usize) -> Vec<usize> {
    ladder(limit, |rungs| match rungs {
        [_, _, .., a, b, _] => a + b,
        _ => rungs.len() + 1,
    })
}

/// The host's split before each minute, from that minute's past alone.
struct Host {
    models: Vec<Split>,
    /// What each minute's jobs cost under that minute's model.
    bills: Vec<Bits>,
    /// Window splits billed to keep the models.
    work: u64,
    /// Times the rung taken differed from the one taken the minute before.
    swaps: u64,
}

/// One split a rung, counted over that many minutes just past. Before each
/// minute the host takes the rung whose splits have cost least on every
/// minute so far, the shortest on a tie.
fn host(stream: &[Jobs], rungs: &[usize]) -> Host {
    let sums = sums(stream);
    let mut lost = vec![0u128; rungs.len()];
    let mut host = Host {
        models: Vec::with_capacity(stream.len()),
        bills: Vec::with_capacity(stream.len()),
        work: 0,
        swaps: 0,
    };
    let mut led = None;
    for (now, jobs) in stream.iter().enumerate() {
        let split = |window: usize| {
            let (to, from) = (sums[now], sums[now.saturating_sub(window)]);
            Split::of(std::array::from_fn(|class| to[class] - from[class]))
        };
        let lead = (0..rungs.len()).min_by_key(|&rung| lost[rung]);
        host.swaps += u64::from(now > 0 && lead != led);
        led = lead;
        let model = lead.map_or(Split::even(), |rung| split(rungs[rung]));
        host.models.push(model);
        host.bills.push(model.bill(jobs));
        for (lost, &window) in lost.iter_mut().zip(rungs) {
            *lost += split(window).bill(jobs);
            host.work += 1;
        }
    }
    host
}

/// When the host sends its split.
#[derive(Clone, Copy, Debug)]
enum Policy<'a> {
    Scheduled(Schedule),
    /// Before one minute alone.
    Once(usize),
    /// Before every minute after the first.
    Always,
    /// When the last minute cost the receiver more than the one before.
    Recent,
    /// The host can omit a due notice when the receiver already has the proposed shares.
    Changed,
    /// Offline control: signed excesses recorded from a separate causal run.
    Frozen(&'a [i128]),
}

/// One policy over one stream.
#[derive(Debug, Default, PartialEq, Eq)]
struct Run {
    /// Minutes before which a notice was sent.
    notices: Vec<usize>,
    /// What each minute's jobs cost the receiver.
    bills: Vec<Bits>,
}

impl Run {
    fn handed(&self) -> Bits {
        self.bills.iter().sum()
    }

    /// Jobs and notices together, with a notice at `price` bits.
    fn total(&self, price: u64) -> Bits {
        trial::bill(
            self.handed(),
            self.notices.len(),
            u128::from(price) << FRACTION,
        )
    }
}

/// SplitMix64: the same numbers for the same seed on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        ((u128::from(self.next()) * u128::from(bound)) >> 64) as u64
    }
}

/// Fisher-Yates only swaps recorded values, including negative ones and duplicates.
fn shuffle(signal: &mut [i128], seed: u64) {
    let mut rng = Rng(seed);
    for at in (1..signal.len()).rev() {
        signal.swap(at, rng.below(at as u64 + 1) as usize);
    }
}

/// Hand every job over under `policy`. A notice before a minute carries the
/// host's split for that minute, which the host built from earlier minutes.
fn run(stream: &[Jobs], host: &Host, policy: Policy<'_>, price: u64) -> Run {
    let (mut held, mut excess) = (Split::even(), balance::Balance::default());
    let mut last = [0, 0];
    let mut run = Run {
        notices: Vec::new(),
        bills: Vec::with_capacity(stream.len()),
    };
    let price = u128::from(price) << FRACTION;
    for (now, jobs) in stream.iter().enumerate() {
        let send = now > 0
            && match policy {
                Policy::Scheduled(schedule) => schedule.due(now, &excess, price),
                Policy::Once(at) => now == at,
                Policy::Always => true,
                Policy::Recent => last[0] > last[1],
                Policy::Frozen(_) => Schedule::Priced.due(now, &excess, price),
                Policy::Changed => {
                    Schedule::Priced.due(now, &excess, price) && !held.same_shares(host.models[now])
                }
            };
        if send {
            held = host.models[now];
            excess.committed();
            run.notices.push(now);
        }
        let bill = held.bill(jobs);
        run.bills.push(bill);
        last = [bill, last[0]];
        match policy {
            Policy::Scheduled(Schedule::Priced) | Policy::Changed => {
                excess.observe(bill as i128 - host.bills[now] as i128)
            }
            Policy::Frozen(signal) => excess.observe(signal[now]),
            _ => {}
        }
    }
    run
}

struct Lots {
    least: (Bits, usize),
    most: (Bits, usize),
    beaten: usize,
    first: Run,
}

fn null_lots(stream: &[Jobs], host: &Host, causal: &Run, price: u64) -> Lots {
    let signal: Vec<_> = causal
        .bills
        .iter()
        .zip(&host.bills)
        .map(|(&held, &fresh)| held as i128 - fresh as i128)
        .collect();
    assert_eq!(run(stream, host, Policy::Frozen(&signal), price), *causal);
    let causal_cost = causal.total(price);
    let mut lots = Lots {
        least: (Bits::MAX, 0),
        most: (0, 0),
        beaten: 0,
        first: Run::default(),
    };
    let mut permuted = Vec::with_capacity(signal.len());
    for seed in 1..=LOTS {
        permuted.clone_from(&signal);
        shuffle(&mut permuted, seed);
        let lot = run(stream, host, Policy::Frozen(&permuted), price);
        let cost = (lot.total(price), lot.notices.len());
        lots.least = lots.least.min(cost);
        lots.most = lots.most.max(cost);
        lots.beaten += usize::from(causal_cost < cost.0);
        if seed == 1 {
            lots.first = lot;
        }
    }
    lots
}

/// The gap of `Every` that cost least at `price`, known only afterwards,
/// among the rungs given: the gap and its total.
fn best_gap(stream: &[Jobs], host: &Host, gaps: &[usize], price: u64) -> (usize, Bits) {
    let total = |&gap: &usize| {
        run(
            stream,
            host,
            Policy::Scheduled(Schedule::Every(NonZeroUsize::new(gap).unwrap())),
            price,
        )
        .total(price)
    };
    let best = gaps.iter().copied().min_by_key(|gap| total(gap));
    best.map_or((0, 0), |gap| (gap, total(&gap)))
}

/// As many jobs in each minute as `stream` has, each of a class drawn by
/// lot from the split of `mix`. From minute `turn` on the classes are
/// taken in the opposite order.
fn drawn(stream: &[Jobs], mix: Split, turn: usize) -> Vec<Jobs> {
    // The lot uses the counted jobs alone, without the one more a class.
    let ends: [u64; K] = std::array::from_fn(|class| mix.ends[class] - class as u64 - 1);
    let cells = Partition::from_ends(&ends).expect("rising ends");
    let mut rng = Rng(SEED);
    let minute = |(now, jobs): (usize, &Jobs)| {
        let mut out = [0; K];
        for _ in 0..jobs.iter().sum::<u64>() {
            let lot = cells.locate(rng.below(cells.total().max(1)));
            let class = lot.map_or(0, |(class, _)| class);
            out[if now < turn { class } else { K - 1 - class }] += 1;
        }
        out
    };
    stream.iter().enumerate().map(minute).collect()
}

/// What the receiver paid above a receiver sent every model, in `minutes`.
fn stale(run: &Run, host: &Host, minutes: std::ops::Range<usize>) -> i128 {
    let over = |now: usize| run.bills[now] as i128 - host.bills[now] as i128;
    minutes.map(over).sum()
}

/// Whole bits of a signed sum, rounded to nearest, for display.
fn near(bits: i128) -> i128 {
    (bits + (1 << (FRACTION - 1))) >> FRACTION
}

fn print_row(name: &str, runs: [&Run; 4]) {
    print_costs(
        name,
        std::array::from_fn(|i| (runs[i].total(PRICES[i]), runs[i].notices.len())),
    );
}

fn print_costs(name: &str, costs: [(Bits, usize); 4]) {
    print!("{name:<26} |");
    for (bill, _) in costs {
        print!(" {:>9}", whole(bill));
    }
    print!(" |");
    for (_, notices) in costs {
        print!(" {notices:>5}");
    }
    println!();
}

/// Largest excess of each notice rule, and the number of cases in which the
/// original rule beats never sending, always sending and recent error.
fn print_stream(name: &str, stream: &[Jobs], turn: Option<usize>) -> (f64, usize, f64) {
    let rungs = doubling(stream.len().max(1));
    let host = host(stream, &rungs);
    print_stream_header(name, stream, &host);
    let each = |policy: Policy| PRICES.map(|price| run(stream, &host, policy, price));
    let (once, mut least) = print_baselines(each);
    let looped = each(Policy::Scheduled(Schedule::Priced));
    print_row("surprise loop", looped.each_ref());
    let lots: [_; 4] = std::array::from_fn(|i| null_lots(stream, &host, &looped[i], PRICES[i]));
    println!("Frozen identity replay: same notices and job bills at all four prices.");
    print_costs(
        "shuffled signal, least",
        lots.each_ref().map(|lot| lot.least),
    );
    print_costs("shuffled signal, most", lots.each_ref().map(|lot| lot.most));
    for (least, lot) in least.iter_mut().zip(&lots) {
        *least = (*least).min(lot.least.0);
    }
    print!("lots the loop beat, of {LOTS:<3} |");
    for lot in &lots {
        print!(" {:>9}", lot.beaten);
    }
    println!(" |");
    let best = print_gaps(stream, &host, &rungs);
    for (least, &(_, total)) in least.iter_mut().zip(&best) {
        *least = (*least).min(total);
    }
    print!("stale bits, surprise loop  |");
    for run in &looped {
        print!(" {:>9}", near(stale(run, &host, 0..stream.len())));
    }
    println!(" | above a receiver sent every model");
    print!("notice bits, surprise loop |");
    for (run, price) in looped.iter().zip(PRICES) {
        print!(" {:>9}", run.notices.len() as u64 * price);
    }
    println!(" | its notices at their price");
    print!("loop over the best other   |");
    let mut worst = f64::MIN;
    for ((run, least), price) in looped.iter().zip(least).zip(PRICES) {
        let over = 100.0 * (run.total(price) as f64 - least as f64) / (least as f64).max(1.0);
        worst = worst.max(over);
        print!(" {over:>+8.2}%");
    }
    println!(" | the least other row, picked afterwards");
    let plain = [
        Policy::Scheduled(Schedule::Hold),
        Policy::Always,
        Policy::Recent,
    ]
    .map(each);
    let under = |&at: &usize| {
        let looped = looped[at].total(PRICES[at]);
        plain.iter().all(|runs| looped < runs[at].total(PRICES[at]))
    };
    let ladder_worst = thresholds::report(
        stream,
        &host,
        std::array::from_fn(|i| looped[i].total(PRICES[i])),
        once,
        best,
        least,
    );
    let worst = (worst, (0..PRICES.len()).filter(under).count(), ladder_worst);
    if let Some(turn) = turn {
        let recent = each(Policy::Recent);
        print_after_swap(stream, &host, turn, &recent, &looped, &lots);
    }
    worst
}

fn print_baselines(each: impl Fn(Policy) -> [Run; 4]) -> ([Bits; 4], [Bits; 4]) {
    let arms = [
        ("never", Policy::Scheduled(Schedule::Hold)),
        ("once, after the first day", Policy::Once(week::DAY)),
        ("always", Policy::Always),
        ("recent error", Policy::Recent),
    ];
    let mut once = [0; 4];
    let mut least = [Bits::MAX; 4];
    for (name, policy) in arms {
        let runs = each(policy);
        for (i, price) in PRICES.into_iter().enumerate() {
            let total = runs[i].total(price);
            least[i] = least[i].min(total);
            if matches!(policy, Policy::Once(_)) {
                once[i] = total;
            }
        }
        print_row(name, runs.each_ref());
    }
    (once, least)
}

fn print_stream_header(name: &str, stream: &[Jobs], host: &Host) {
    let jobs: u64 = stream.iter().flatten().sum();
    println!(
        "\n{name}: {jobs} jobs of {K} classes in {} minutes.",
        stream.len()
    );
    let revised = host.models.windows(2).filter(|pair| pair[0] != pair[1]);
    println!(
        "The host revised its split before {} minutes and changed the window it trusts {} times.",
        revised.count(),
        host.swaps
    );
    println!(
        "Its own bill is {} bits; it billed {} window splits to keep its model.",
        whole(host.bills.iter().sum()),
        host.work
    );
    print!("price of a notice, bits    |");
    PRICES.iter().for_each(|price| print!(" {price:>9}"));
    println!(" | notices at each price");
}

fn print_gaps(stream: &[Jobs], host: &Host, rungs: &[usize]) -> [(usize, Bits); 4] {
    print!("best fixed gap, hindsight  |");
    let best = PRICES.map(|price| best_gap(stream, host, rungs, price));
    best.iter()
        .for_each(|&(_, total)| print!(" {:>9}", whole(total)));
    print!(" |");
    best.iter().for_each(|&(gap, _)| {
        print!(" {:>5}", stream.len().saturating_sub(1) / gap.max(1));
    });
    print!("   gaps");
    best.iter().for_each(|&(gap, _)| print!(" {gap}"));
    println!();
    best
}

fn print_after_swap(
    stream: &[Jobs],
    host: &Host,
    turn: usize,
    recent: &[Run; 4],
    looped: &[Run; 4],
    lots: &[Lots; 4],
) {
    println!(
        "The hour after the classes change order at minute {turn}: stale bits | minutes to the first notice"
    );
    let hour = turn..(turn + 60).min(stream.len());
    for (name, runs) in [
        ("recent error", recent.each_ref()),
        ("surprise loop", looped.each_ref()),
        (
            "shuffled signal, lot 1",
            lots.each_ref().map(|lot| &lot.first),
        ),
    ] {
        print!("{name:<26} |");
        for run in &runs {
            print!(" {:>9}", near(stale(run, host, hour.clone())));
        }
        print!(" |");
        for run in &runs {
            match run.notices.iter().find(|&&at| at >= turn) {
                Some(at) => print!(" {:>5}", at - turn),
                None => print!("  none"),
            }
        }
        println!();
    }
}

fn print_sample(stream: &[Jobs]) {
    let host = host(stream, &doubling(stream.len().max(1)));
    let run = run(
        stream,
        &host,
        Policy::Scheduled(Schedule::Priced),
        PRICES[2],
    );
    println!(
        "\nA causal prediction and its score, the recorded week, surprise loop at {} bits a notice:",
        PRICES[2]
    );
    println!(
        "minute | host's split before the minute, parts | jobs that arrived | bits a job: held, host"
    );
    let mut held = Split::even();
    let mut sent = run.notices.iter().peekable();
    for (now, jobs) in stream.iter().enumerate() {
        if sent.next_if_eq(&&now).is_some() {
            held = host.models[now];
        }
        if now == 0 || !now.is_multiple_of(week::DAY + 1) {
            continue;
        }
        let parts = |split: &Split| {
            let cells = Partition::from_ends(&split.ends).expect("rising ends");
            let widths =
                (0..K).map(|class| cells.range(class).map_or(0, |cell| cell.end - cell.start));
            widths
                .map(|width| width.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let count: u64 = jobs.iter().sum();
        let each = |bits: Bits| bits as f64 / (1u64 << FRACTION) as f64 / count.max(1) as f64;
        println!(
            "{now:>6} | {:<37} | {:<17} | {:.3} {:.3}",
            parts(&host.models[now]),
            jobs.map(|jobs| jobs.to_string()).join(" "),
            each(held.bill(jobs)),
            each(host.bills[now])
        );
    }
}

fn print_ladders(streams: [&[Jobs]; 3]) {
    println!(
        "\nThe host's window lengths. Each rung is one split kept and billed a minute. The host's own bill, bits:"
    );
    println!(
        "ladder                     | rungs | recorded |   steady | a change | window splits billed"
    );
    let limit = streams[0].len().max(1);
    let ladders = [
        ("doubling 1 2 4 8", doubling(limit)),
        ("golden 1 2 3 5 8", golden(limit)),
        ("plastic 1 2 3 4 5 7 9", plastic(limit)),
        ("one rung: the last minute", vec![1]),
        ("one rung: all the past", vec![limit]),
    ];
    for (name, rungs) in ladders {
        let hosts = streams.map(|stream| host(stream, &rungs));
        print!("{name:<26} | {:>5} |", rungs.len());
        for host in &hosts {
            print!(" {:>8} |", whole(host.bills.iter().sum()));
        }
        println!(" {:>20}", hosts[0].work);
    }
}

/// Same recorded jobs and fitted host for every policy. No news is a legal fixed rival.
fn price_grid(stream: &[Jobs]) {
    let gaps = doubling(stream.len());
    let host = host(stream, &gaps);
    trial::compare(
        &PRICES,
        gaps.iter().copied().filter_map(std::num::NonZeroUsize::new),
        "bits",
        std::num::NonZeroU128::new(1 << FRACTION).unwrap(),
        0,
        |price, schedule| run(stream, &host, Policy::Scheduled(schedule), price).total(price),
    );
}

fn revision(week: &[Jobs]) {
    let host = host(week, &doubling(week.len()));
    println!(
        "Recorded notice host: {} jobs, {} rung scores plus {} selected scores.",
        week.iter().flatten().sum::<u64>(),
        host.work,
        week.len()
    );
    println!(
        "One settled held-model score per minute; balance {} bytes. Columns: total bits | notices at prices {PRICES:?}.",
        std::mem::size_of::<balance::Balance>()
    );
    for (name, policy) in [
        ("hold", Policy::Scheduled(Schedule::Hold)),
        ("original loop", Policy::Scheduled(Schedule::Priced)),
        ("revise if different", Policy::Changed),
    ] {
        let runs = PRICES.map(|price| run(week, &host, policy, price));
        print_row(name, runs.each_ref());
    }
}

const USAGE: &str = "Usage: notice [MODE]
No arguments: compare notice policies over the prepared Google week.
  --guide [BITS]    Start with three minutes. Should you send a forecast?
  --battery [BITS]  Follow a change across four desks to eight service slots.
  --slots           What can a desk learn from one more bit?
  --scales          Compare local and global changes of scale.
  --price-grid      Compare prices against fixed schedules.
  --revision        Count notices and costs on the recorded week.
  --chain           Compare four receivers in series.
Except --guide and --scales, reports use target/replay/trace/submits.tsv.
BITS is a positive whole number of bits per notice.";

fn main() {
    let mut args = std::env::args_os().skip(1);
    let week = || week::minutes().collect::<Vec<_>>();
    let report = match (args.next(), args.len()) {
        (None, _) => print_week,
        (Some(m), 0) if m == "--chain" => chain::report,
        (Some(m), 0) if m == "--help" || m == "-h" => return println!("{USAGE}"),
        (Some(m), 0) if m == "--slots" => return slots::print(),
        (Some(m), 0) if m == "--scales" => return scales::print(),
        (Some(m), 0) if m == "--revision" => return revision(&week()),
        (Some(m), 0) if m == "--price-grid" => return price_grid(&week()),
        (Some(m), _) if m == "--guide" => return guide::print(guide::price("--guide", args)),
        (Some(m), _) if m == "--battery" => {
            let price = guide::price("--battery", args).unwrap_or(16);
            return chain::battery::print(u64::from(price));
        }
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    let week = week();
    let all = sums(&week);
    let steady = drawn(&week, Split::of(*all.last().unwrap()), usize::MAX);
    let turn = week.len() / 2;
    let change = drawn(&week, Split::of(*all.last().unwrap()), turn);
    report(&week, &steady, &change, turn);
}

fn print_week(week: &[Jobs], steady: &[Jobs], change: &[Jobs], turn: usize) {
    println!("When should a host re-send its model of what arrives?");
    println!();
    println!("The host sees every job and keeps a split over the job classes. The receiver");
    println!("of each job holds the split it was last sent, at first an even one. A job of");
    println!("a class the held split gives a share p costs the receiver -log2 p bits. A");
    println!("notice re-sends the host's split and costs its price in bits. At most one");
    println!("notice is sent before each minute. Every job is handed over and billed under");
    println!("every policy; a total is the jobs' bits plus the notices'. Each policy bills");
    println!("the held split once a minute. The loop subtracts the host's bill, adds the");
    println!("difference to its balance, floors at zero and compares with the notice price.");
    println!();
    println!("This signal is a proxy: bits under a held split of recorded job classes. It");
    println!("is not a measurement of any agent's surprise.");
    println!();
    println!("never            no notice: the receiver keeps the even split");
    println!("once             one notice after the first day, then none");
    println!("always           a notice before every minute");
    println!("recent error     a notice when the last minute cost more than the one before");
    println!("surprise loop    send when the reflected balance reaches the price; reset on send");
    println!("shuffled signal  freeze that causal run's signed excess at each minute, shuffle");
    println!(
        "                 only its order ({LOTS} lots), bill actual jobs under the held split."
    );
    println!("                 This timing control reads a completed run; it cannot run live.");
    println!("best fixed gap   a notice every 1, 2, 4 ... minutes, the gap picked afterwards");
    let cases = [
        print_stream("The recorded week", week, None),
        print_stream(
            "Steady: the week's jobs a minute, classes by lot from the week's mix",
            steady,
            None,
        ),
        print_stream(
            "A change: the same, with the classes in the opposite order from the middle",
            change,
            Some(turn),
        ),
    ];
    let all = cases.len() * PRICES.len();
    println!(
        "\nIn all {all} cases the surprise loop cost at most {:+.2}% against the least other row.",
        cases.iter().map(|case| case.0).fold(f64::MIN, f64::max)
    );
    println!(
        "It cost less than never, always and recent error in {} of {all}.",
        cases.iter().map(|case| case.1).sum::<usize>()
    );
    println!(
        "Worst threshold ladder gap to the least other row across {all} cases: {:+.2}%.",
        cases
            .iter()
            .map(|case| case.2)
            .fold(f64::NEG_INFINITY, f64::max)
    );
    print_sample(week);
    print_ladders([week, steady, change]);
    println!();
    println!("Numbers the caller set: 0.");
    println!(
        "Fixed by hand inside: one more job a class in every split; window lengths that double;"
    );
    println!(
        "the lots' seeds 1 to {LOTS}. Shown as a grid and not asked for: the price of a notice, {} bits.",
        PRICES.map(|price| price.to_string()).join(" ")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: u64 = 1 << FRACTION;

    #[test]
    fn the_logarithm_is_exact_at_powers_of_two_and_close_between() {
        let log2 = log_bits::log2::<FRACTION>;
        assert_eq!(log2(1), 0);
        assert_eq!(log2(2), ONE);
        assert_eq!(log2(1 << 40), 40 * ONE);
        assert_eq!(log2(u64::MAX) >> FRACTION, 63);
        // log2 3 = 1.584962500721156..., rounded down in each squaring.
        let three = 1.584_962_500_721_156 * ONE as f64;
        assert!((log2(3) as f64 - three).abs() < 64.0);
        assert!((1..2000).all(|x| log2(x) <= log2(x + 1)));
    }

    #[test]
    fn the_even_split_bills_two_bits_a_job() {
        assert_eq!(Split::even().bill(&[3, 0, 5, 1]), 9 * 2 * u128::from(ONE));
        assert_eq!(Split::even().bill(&[0; K]), 0);
    }

    #[test]
    fn an_empty_stream_bills_nothing_and_sends_nothing() {
        let host = host(&[], &doubling(1));
        for policy in [
            Policy::Scheduled(Schedule::Hold),
            Policy::Once(3),
            Policy::Always,
            Policy::Scheduled(Schedule::Priced),
            Policy::Frozen(&[]),
        ] {
            assert_eq!(run(&[], &host, policy, 16), Run::default());
        }
        assert_eq!(best_gap(&[], &host, &[1, 2], 16), (1, 0));
    }

    fn stream(minutes: usize, turn: usize) -> Vec<Jobs> {
        let minute = |now: usize| {
            if now < turn {
                [9, 1, 0, 0]
            } else {
                [0, 0, 1, 9]
            }
        };
        (0..minutes).map(minute).collect()
    }

    #[test]
    fn a_notice_carries_the_split_the_host_built_before_that_minute() {
        let stream = stream(40, 20);
        let host = host(&stream, &doubling(40));
        let always = run(&stream, &host, Policy::Always, 1);
        assert_eq!(always.notices, (1..40).collect::<Vec<_>>());
        assert_eq!(always.bills[1..], host.bills[1..]);
        // The first minute is billed under the even split by both.
        assert_eq!(always.bills[0], host.bills[0]);
    }

    #[test]
    fn the_cheaper_host_can_cost_its_receiver_more() {
        // B | AA | A | C. Both receivers still hold the even split through A.
        let jobs = [[0, 1, 0, 0], [2, 0, 0, 0], [1, 0, 0, 0], [0, 0, 1, 0]];
        let last = host(&jobs, &[1]);
        let past = host(&jobs, &[jobs.len()]);
        let bit = Bits::from(ONE);
        let log = |n| Bits::from(log_bits::log2::<FRACTION>(n));
        assert_eq!(last.bills, [2 * bit, 2 * log(5), bit, log(5)]);
        assert_eq!(past.bills, [2 * bit, 2 * log(5), log(7) - log(3), 3 * bit]);

        let priced = Policy::Scheduled(Schedule::Priced);
        let sent = run(&jobs, &last, priced, 1);
        let held = run(&jobs, &past, priced, 1);
        assert_eq!(sent.bills[2] - last.bills[2], bit);
        assert!(held.bills[2] - past.bills[2] < bit);
        assert_eq!(sent.notices, [3]);
        assert!(held.notices.is_empty());
        // The notice carries the split after A, not the one that predicted A.
        assert_eq!(sent.bills[3], log(5));
        assert_eq!(held.bills[3], 2 * bit);
        assert_eq!(sent.total(1), 8 * bit + bit + log(5));
        assert_eq!(held.total(1), 10 * bit);
    }

    #[test]
    fn no_policy_uses_a_minute_that_has_not_arrived() {
        let (long, short) = (stream(60, 30), stream(60, 30)[..45].to_vec());
        let mut other = long.clone();
        other[45..].iter_mut().for_each(|jobs| *jobs = [1, 1, 1, 1]);
        let rungs = doubling(60);
        for policy in [
            Policy::Recent,
            Policy::Scheduled(Schedule::Priced),
            Policy::Scheduled(Schedule::Every(NonZeroUsize::new(4).unwrap())),
        ] {
            let whole = run(&long, &host(&long, &rungs), policy, 16);
            let changed = run(&other, &host(&other, &rungs), policy, 16);
            let cut = run(&short, &host(&short, &rungs), policy, 16);
            let before = |run: &Run| -> Vec<usize> {
                run.notices.iter().copied().filter(|&at| at <= 45).collect()
            };
            assert_eq!(before(&whole), before(&changed));
            assert_eq!(before(&whole), before(&cut));
            assert_eq!(whole.bills[..45], changed.bills[..45]);
        }
    }

    #[test]
    fn at_no_price_the_surprise_loop_is_the_always_policy() {
        let stream = stream(50, 25);
        let host = host(&stream, &doubling(50));
        let (free, always) = (
            run(&stream, &host, Policy::Scheduled(Schedule::Priced), 0),
            run(&stream, &host, Policy::Always, 0),
        );
        assert_eq!(free, always);
    }

    #[test]
    fn permuting_the_frozen_signal_does_not_permute_the_jobs_or_recompute_the_error() {
        let stream = [[9, 0, 0, 0], [0, 0, 0, 9], [9, 0, 0, 0], [0, 0, 0, 9]];
        let host = host(&stream, &[1]);
        let bit = i128::from(ONE);
        let original = [-bit, bit, bit, 0];
        let mut signal = original;
        shuffle(&mut signal, 1);
        let mut sorted = signal;
        sorted.sort();
        assert_eq!(sorted, [-bit, 0, bit, bit]);
        let delayed = run(&stream, &host, Policy::Frozen(&original), 2);
        assert_eq!(delayed.notices, [3]);
        assert_eq!(delayed.bills[1], Split::even().bill(&stream[1]));
        assert_eq!(delayed.bills[3], host.models[3].bill(&stream[3]));
    }

    #[test]
    fn update_prices_depend_on_the_receivers_delivery_clock() {
        #[derive(Clone, Copy, Debug)]
        enum Rule {
            Hold,
            Raw,
            Weighted,
            Periodic,
            Accumulated,
        }

        let jobs = [
            [1, 0],
            [2, 0],
            [2, 0],
            [2, 0],
            [0, 4],
            [0, 2],
            [0, 2],
            [3, 0],
            [4, 0],
            [5, 0],
            [2, 0],
            [2, 0],
            [2, 0],
            [2, 0],
            [2, 0],
        ];
        let even = Split::even();
        let a = Split::of([3, 1, 0, 0]);
        let b = Split::of([1, 3, 0, 0]);
        let models = [even, a, a, a, b, b, b, a, a, a, a, a, a, a, a];
        let price = 4i128;
        let replay = |rule, late| {
            let mut held = even;
            let mut pending = None;
            let mut balance = balance::Balance::default();
            let (mut last, mut old) = (0, 0);
            let (mut sends, mut reads, mut stale, mut bits, mut excess) = (0, 0, 0, 0, 0);
            for (minute, (model, [a, b])) in models.into_iter().zip(jobs).enumerate() {
                let due = match rule {
                    Rule::Hold => false,
                    Rule::Raw => last >= price,
                    Rule::Weighted => 2 * last + old >= 3 * price,
                    Rule::Periodic => minute > 0 && minute % 3 == 0,
                    Rule::Accumulated => balance.due(price as u128),
                };
                let send = if due {
                    sends += 1;
                    if matches!(rule, Rule::Accumulated) {
                        balance.committed();
                    }
                    Some(model)
                } else {
                    None
                };
                let arrived = if late {
                    std::mem::replace(&mut pending, send)
                } else {
                    send
                };
                if let Some(model) = arrived {
                    held = model;
                }
                let jobs = [a, b, 0, 0];
                let bill = (held.bill(&jobs) >> FRACTION) as i128;
                let gap = bill - (model.bill(&jobs) >> FRACTION) as i128;
                bits += bill;
                stale += i128::from(!held.same_shares(model));
                excess += gap;
                if minute + 1 < models.len() {
                    match rule {
                        Rule::Raw => last = gap,
                        Rule::Weighted => (old, last) = (last, gap),
                        Rule::Accumulated => balance.observe(gap),
                        Rule::Hold | Rule::Periodic => continue,
                    }
                    reads += 1;
                }
            }
            [
                sends,
                reads,
                stale,
                excess,
                4 * (bits + price * sends) + reads,
            ]
        };
        for (rule, sync, late) in [
            (Rule::Hold, [0, 0, 14, 36, 296], [0, 0, 14, 36, 296]),
            (Rule::Raw, [2, 14, 6, 17, 266], [3, 14, 8, 24, 310]),
            (Rule::Weighted, [1, 14, 9, 26, 286], [1, 14, 10, 28, 294]),
            (Rule::Periodic, [4, 0, 6, 17, 284], [4, 0, 9, 26, 320]),
            (Rule::Accumulated, [3, 14, 5, 15, 274], [4, 14, 7, 19, 306]),
        ] {
            assert_eq!(replay(rule, false), sync, "{rule:?}, shared tick");
            assert_eq!(replay(rule, true), late, "{rule:?}, late");
        }
    }

    #[test]
    #[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
    fn a_single_day_one_notice_beats_the_loop_at_the_recorded_high_price() {
        let jobs: Vec<_> = week::minutes().collect();
        let host = host(&jobs, &doubling(jobs.len()));
        let once = run(&jobs, &host, Policy::Once(1440), 4096);
        let looped = run(&jobs, &host, Policy::Scheduled(Schedule::Priced), 4096);
        assert_eq!(once.notices, [1440]);
        assert_eq!(looped.notices.len(), 3);
        assert_eq!(
            (whole(once.total(4096)), whole(looped.total(4096))),
            (259_386, 265_547)
        );
    }

    #[test]
    fn between_notices_the_loop_s_stale_bits_stay_under_the_price_and_one_minute_more() {
        let stream = stream(400, 200);
        let host = host(&stream, &doubling(400));
        for price in [1, 16, 256] {
            let looped = run(&stream, &host, Policy::Scheduled(Schedule::Priced), price);
            let over = |now: usize| looped.bills[now] as i128 - host.bills[now] as i128;
            let most = (0..stream.len()).map(over).max().unwrap_or(0);
            let mut from = 0;
            for &to in looped.notices.iter().chain([&stream.len()]) {
                let held: i128 = (from..to).map(over).sum();
                assert!(
                    held <= (i128::from(price) << FRACTION) + most,
                    "{from}..{to}"
                );
                from = to;
            }
            assert!(!looped.notices.is_empty());
        }
    }

    #[test]
    fn the_surprise_loop_sends_after_a_change_and_the_never_policy_pays_for_it() {
        let stream = stream(400, 200);
        let host = host(&stream, &doubling(400));
        let (looped, never) = (
            run(&stream, &host, Policy::Scheduled(Schedule::Priced), 16),
            run(&stream, &host, Policy::Scheduled(Schedule::Hold), 16),
        );
        let after = looped.notices.iter().find(|&&at| at >= 200);
        assert!(after.is_some_and(|&at| at < 210), "{:?}", looped.notices);
        assert!(looped.total(16) < never.total(16));
        // Every job is billed under both.
        assert_eq!(looped.bills.len(), never.bills.len());
    }

    #[test]
    fn the_ladders_rise_by_their_rules_and_stop_at_the_limit() {
        assert_eq!(doubling(20), [1, 2, 4, 8, 16]);
        assert_eq!(golden(20), [1, 2, 3, 5, 8, 13]);
        assert_eq!(plastic(20), [1, 2, 3, 4, 5, 7, 9, 12, 16]);
        assert_eq!(doubling(1), [1]);
    }

    #[test]
    fn a_drawn_stream_keeps_each_minute_s_jobs_and_turns_the_classes() {
        let base = stream(30, 30);
        let mix = Split::of([10, 0, 0, 0]);
        let turned = drawn(&base, mix, 15);
        assert!(turned.iter().all(|jobs| jobs.iter().sum::<u64>() == 10));
        assert!(turned[..15].iter().all(|jobs| jobs[0] == 10));
        assert!(turned[15..].iter().all(|jobs| jobs[K - 1] == 10));
    }
}
