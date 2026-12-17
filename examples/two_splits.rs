//! Does plastic's second way to split pay when blocks must split and rejoin?
//!
//! One allocator of whole units serves the same seeded requests on seven
//! ladders, and a plain allocator with no ladder serves them as the
//! reference. Every count is a whole number and nothing reads a clock.

#[path = "two_splits/control_streams.rs"]
mod control_streams;
#[path = "two_splits/price.rs"]
mod price;
#[path = "two_splits/report.rs"]
mod report;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Units in the arena every arm shares.
const CAPACITY: u64 = 100_000;
/// Requests in one stream; one arrives each tick.
const REQUESTS: usize = 20_000;
/// One stream for each: sizes are multiplied by this many 1,024ths. The
/// sixteen run from a half to nearly two in equal ratios, so that no
/// ladder's rungs sit on a workload's size limits in every stream.
const SCALES: [u64; 16] = [
    512, 558, 609, 664, 724, 790, 861, 939, 1024, 1117, 1218, 1328, 1448, 1579, 1722, 1878,
];
/// Units asked for at once on average, as a percent of the capacity.
const LOADS: [u64; 4] = [50, 70, 90, 110];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A whole number from `low` to `high`, both included.
    fn between(&mut self, low: u64, high: u64) -> u64 {
        let span = u128::from(high - low + 1);
        low + ((u128::from(self.next()) * span) >> 64) as u64
    }
}

/// What to do with a held rung when a smaller rung is needed.
#[derive(Clone, Copy)]
struct Plan {
    /// The rung finally held: the smallest this ladder can reach that fits.
    last: usize,
    splits: u32,
    /// The rung to keep and the rung to spare at the next split, if any.
    next: Option<(usize, usize)>,
}

struct Ladder {
    name: &'static str,
    laws: &'static str,
    sizes: Vec<u64>,
    /// For each rung, the larger and smaller lower rungs it may split into.
    splits: Vec<Vec<(usize, usize)>>,
    /// The rung two blocks make, by their larger and smaller rungs.
    joins: BTreeMap<(usize, usize), usize>,
    /// By rung needed, then by how far above it the held rung is.
    plans: Vec<Vec<Plan>>,
}

impl Ladder {
    /// Rungs grown by one law from that many ones, split by `laws`: each
    /// names how many places down the two parts of a rung sit.
    fn new(
        name: &'static str,
        words: &'static str,
        grow: (usize, usize),
        laws: &[(usize, usize)],
    ) -> Self {
        let mut raw = vec![1_u64; grow.1];
        while raw[raw.len() - 1] <= CAPACITY {
            let n = raw.len();
            raw.push(raw[n - grow.0] + raw[n - grow.1]);
        }
        let mut sizes = raw.clone();
        sizes.dedup();
        let rung = |units: u64| sizes.binary_search(&units).expect("a rung");
        let mut splits = vec![Vec::new(); sizes.len()];
        let mut joins = BTreeMap::new();
        for &(near, far) in laws {
            for n in far..raw.len() {
                assert_eq!(
                    raw[n - near] + raw[n - far],
                    raw[n],
                    "{name}: the law holds"
                );
                let pair = (rung(raw[n - near]), rung(raw[n - far]));
                let whole = rung(raw[n]);
                if !splits[whole].contains(&pair) {
                    splits[whole].push(pair);
                }
                joins.insert(pair, whole);
            }
        }
        let mut plans: Vec<Vec<Plan>> = Vec::with_capacity(sizes.len());
        for need in 0..sizes.len() {
            let mut row: Vec<Plan> = Vec::with_capacity(sizes.len() - need);
            for (held, ways) in splits.iter().enumerate().skip(need) {
                let mut plan = Plan {
                    last: held,
                    splits: 0,
                    next: None,
                };
                for &(large, small) in ways {
                    for (keep, spare) in [(large, small), (small, large)] {
                        if keep < need {
                            continue;
                        }
                        let below = row[keep - need];
                        if (below.last, below.splits + 1) < (plan.last, plan.splits) {
                            plan = Plan {
                                last: below.last,
                                splits: below.splits + 1,
                                next: Some((keep, spare)),
                            };
                        }
                    }
                }
                row.push(plan);
            }
            plans.push(row);
        }
        Self {
            name,
            laws: words,
            sizes,
            splits,
            joins,
            plans,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Placing {
    LeastWaste,
    SmallestBlock,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rejoining {
    Siblings,
    Neighbors,
}

type Rules = (Placing, Rejoining);

const RULES: [Rules; 4] = [
    (Placing::LeastWaste, Rejoining::Siblings),
    (Placing::LeastWaste, Rejoining::Neighbors),
    (Placing::SmallestBlock, Rejoining::Siblings),
    (Placing::SmallestBlock, Rejoining::Neighbors),
];

fn words(rules: Rules) -> &'static str {
    match rules {
        (Placing::LeastWaste, Rejoining::Siblings) => "least waste, siblings",
        (Placing::LeastWaste, Rejoining::Neighbors) => "least waste, neighbors",
        (Placing::SmallestBlock, Rejoining::Siblings) => "smallest block, siblings",
        (Placing::SmallestBlock, Rejoining::Neighbors) => "smallest block, neighbors",
    }
}

/// Something that lends whole units from one arena and takes them back.
trait Holder {
    /// Where the units sit and how many are held for them, or nothing.
    fn take(&mut self, units: u64) -> Option<(u64, u64)>;
    fn give(&mut self, offset: u64, held: u64);
    /// Splits and joins made so far.
    fn work(&self) -> (u64, u64);
    /// Called with everything given back: the arena must be whole again.
    fn settled(&self);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    Root,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Block {
    rung: usize,
    free: bool,
    side: Side,
    /// Side of the block whose split created this left boundary.
    /// Stays here even if the block to the right of the cut splits again.
    boundary: Side,
}

impl Block {
    fn root(rung: usize) -> Self {
        Self {
            rung,
            free: true,
            side: Side::Root,
            boundary: Side::Root,
        }
    }

    fn join(self, right: Self, ladder: &Ladder, rule: Rejoining) -> Option<Self> {
        // If the right sibling were still split, its first leaf would be a left child.
        if rule == Rejoining::Siblings && (self.side, right.side) != (Side::Left, Side::Right) {
            return None;
        }
        let pair = (self.rung.max(right.rung), self.rung.min(right.rung));
        Some(Self {
            rung: *ladder.joins.get(&pair)?,
            free: true,
            side: right.boundary,
            boundary: self.boundary,
        })
    }
}

struct Arena<'a> {
    ladder: &'a Ladder,
    rules: Rules,
    blocks: BTreeMap<u64, Block>,
    free: Vec<BTreeSet<u64>>,
    capacity: u64,
    work: (u64, u64),
}

impl<'a> Arena<'a> {
    /// The capacity cut into the largest rungs that fit, largest first.
    fn new(ladder: &'a Ladder, rules: Rules, capacity: u64) -> Self {
        let mut blocks = BTreeMap::new();
        let mut free = vec![BTreeSet::new(); ladder.sizes.len()];
        let mut offset = 0;
        for rung in (0..ladder.sizes.len()).rev() {
            while offset + ladder.sizes[rung] <= capacity {
                blocks.insert(offset, Block::root(rung));
                free[rung].insert(offset);
                offset += ladder.sizes[rung];
            }
        }
        assert_eq!(offset, capacity);
        Self {
            ladder,
            rules,
            capacity,
            blocks,
            free,
            work: (0, 0),
        }
    }
}

impl Holder for Arena<'_> {
    fn take(&mut self, units: u64) -> Option<(u64, u64)> {
        let sizes = &self.ladder.sizes;
        let need = sizes.partition_point(|&size| size < units);
        let plans = self.ladder.plans.get(need)?;
        let mut held = (need..sizes.len()).filter(|&rung| !self.free[rung].is_empty());
        let from = match self.rules.0 {
            Placing::SmallestBlock => held.next()?,
            Placing::LeastWaste => held.min_by_key(|&rung| (plans[rung - need].last, rung))?,
        };
        let offset = self.free[from].pop_first().expect("a free block");
        let mut block = self.blocks[&offset];
        block.free = false;
        while let Some((keep, spare)) = plans[block.rung - need].next {
            let mut right = Block::root(spare);
            if self.rules.1 == Rejoining::Siblings {
                right.boundary = block.side;
                right.side = Side::Right;
                block.side = Side::Left;
            }
            let beside = offset + sizes[keep];
            self.blocks.insert(beside, right);
            self.free[spare].insert(beside);
            block.rung = keep;
            self.work.0 += 1;
        }
        self.blocks.insert(offset, block);
        Some((offset, sizes[block.rung]))
    }

    fn give(&mut self, mut offset: u64, held: u64) {
        let mut block = self.blocks[&offset];
        assert_eq!(self.ladder.sizes[block.rung], held);
        block.free = true;
        loop {
            let end = offset + self.ladder.sizes[block.rung];
            let after = self.blocks.get(&end).map(|&block| (end, block));
            let before = self.blocks.range(..offset).next_back();
            let before = before.map(|(&at, &block)| (at, block));
            let joined = [after, before]
                .into_iter()
                .flatten()
                .filter(|side| side.1.free)
                .filter_map(|(at, other)| {
                    let (left, right) = if at < offset {
                        (other, block)
                    } else {
                        (block, other)
                    };
                    let whole = left.join(right, self.ladder, self.rules.1)?;
                    Some((at, other.rung, whole))
                })
                .max_by_key(|(_, _, whole)| whole.rung);
            let Some((other, rung, whole)) = joined else {
                break;
            };
            self.blocks.remove(&offset);
            self.blocks.remove(&other);
            self.free[rung].remove(&other);
            offset = offset.min(other);
            block = whole;
            self.work.1 += 1;
        }
        self.blocks.insert(offset, block);
        self.free[block.rung].insert(offset);
    }

    fn work(&self) -> (u64, u64) {
        self.work
    }

    fn settled(&self) {
        let mut offset = 0;
        for (&at, &block) in &self.blocks {
            assert_eq!(offset, at);
            assert!(block.free);
            if self.rules.1 == Rejoining::Siblings {
                let remaining = self.capacity - at;
                let root = self.ladder.sizes.partition_point(|&n| n <= remaining) - 1;
                assert_eq!(block, Block::root(root), "every split is undone");
            }
            offset += self.ladder.sizes[block.rung];
        }
        assert_eq!(offset, self.capacity);
    }
}

/// No ladder bookkeeping: free space is plain ranges, units come from the
/// low end of the smallest range that fits, and a freed range joins its
/// free neighbors. With no sizes it serves the exact size asked and is the
/// reference; with a ladder's sizes it rounds each request up to a rung.
struct Plain<'a> {
    sizes: &'a [u64],
    ranges: BTreeMap<u64, u64>,
    by_length: BTreeSet<(u64, u64)>,
    work: (u64, u64),
}

impl<'a> Plain<'a> {
    fn new(sizes: &'a [u64]) -> Self {
        Self {
            sizes,
            ranges: BTreeMap::from([(0, CAPACITY)]),
            by_length: BTreeSet::from([(CAPACITY, 0)]),
            work: (0, 0),
        }
    }
}

impl Holder for Plain<'_> {
    fn take(&mut self, units: u64) -> Option<(u64, u64)> {
        let units = if self.sizes.is_empty() {
            units
        } else {
            let rung = self.sizes.partition_point(|&size| size < units);
            *self.sizes.get(rung)?
        };
        let &(length, offset) = self.by_length.range((units, 0)..).next()?;
        self.by_length.remove(&(length, offset));
        self.ranges.remove(&offset);
        if length > units {
            self.ranges.insert(offset + units, length - units);
            self.by_length.insert((length - units, offset + units));
            self.work.0 += 1;
        }
        Some((offset, units))
    }

    fn give(&mut self, mut offset: u64, mut held: u64) {
        if let Some(after) = self.ranges.remove(&(offset + held)) {
            self.by_length.remove(&(after, offset + held));
            held += after;
            self.work.1 += 1;
        }
        let before = self.ranges.range(..offset).next_back();
        if let Some((&at, &length)) = before.filter(|&(&at, &length)| at + length == offset) {
            self.ranges.remove(&at);
            self.by_length.remove(&(length, at));
            (offset, held) = (at, held + length);
            self.work.1 += 1;
        }
        self.ranges.insert(offset, held);
        self.by_length.insert((held, offset));
    }

    fn work(&self) -> (u64, u64) {
        self.work
    }

    fn settled(&self) {
        assert_eq!(self.ranges, BTreeMap::from([(0, CAPACITY)]));
    }
}

struct Request {
    units: u64,
    ticks: u64,
}

/// Rungs of doubling, golden and plastic from 16 to about 1,000.
const ON_DOUBLING: [u64; 7] = [16, 32, 64, 128, 256, 512, 1024];
const ON_GOLDEN: [u64; 9] = [21, 34, 55, 89, 144, 233, 377, 610, 987];
const ON_PLASTIC: [u64; 16] = [
    16, 21, 28, 37, 49, 65, 86, 114, 151, 200, 265, 351, 465, 616, 816, 1081,
];

struct Workload {
    name: &'static str,
    /// For the request at this place in the stream, at this scale: its
    /// units, how many times the usual life it lives, and which part of
    /// the stream it is in.
    draw: fn(usize, u64, &mut Rng) -> (u64, u64, usize),
}

/// A whole number of units between two sizes, at a scale in 1,024ths.
fn sized(rng: &mut Rng, low: u64, high: u64, scale: u64) -> u64 {
    rng.between((low * scale / 1024).max(1), high * scale / 1024)
}

fn one_of(rng: &mut Rng, sizes: &[u64]) -> u64 {
    sizes[rng.between(0, sizes.len() as u64 - 1) as usize]
}

/// The first four follow the stream's scale; the last three ignore it.
const SCALED: usize = 4;
const WORKLOADS: [Workload; 7] = [
    Workload {
        name: "even sizes",
        draw: |_, scale, rng| (sized(rng, 16, 1024, scale), 1, 0),
    },
    Workload {
        name: "mostly small sizes",
        draw: |_, scale, rng| {
            let low = 16 << rng.between(0, 5);
            (sized(rng, low, 2 * low, scale), 1, 0)
        },
    },
    Workload {
        name: "nine small and long-lived to one large",
        draw: |_, scale, rng| {
            if rng.between(1, 10) == 1 {
                (sized(rng, 512, 1024, scale), 1, 0)
            } else {
                (sized(rng, 16, 64, scale), 4, 0)
            }
        },
    },
    Workload {
        name: "sizes change halfway, small to large",
        draw: |place, scale, rng| {
            if place < REQUESTS / 2 {
                (sized(rng, 16, 128, scale), 1, 0)
            } else {
                (sized(rng, 256, 1024, scale), 1, 1)
            }
        },
    },
    Workload {
        name: "sizes on doubling's rungs",
        draw: |_, _, rng| (one_of(rng, &ON_DOUBLING), 1, 0),
    },
    Workload {
        name: "sizes on golden's rungs",
        draw: |_, _, rng| (one_of(rng, &ON_GOLDEN), 1, 0),
    },
    Workload {
        name: "sizes on plastic's rungs",
        draw: |_, _, rng| (one_of(rng, &ON_PLASTIC), 1, 0),
    },
];

/// One stream. Lives are set so that the units asked for at once average
/// `load` percent of the capacity in each part of the stream.
fn stream(workload: &Workload, load: u64, scale: u64, seed: u64) -> Vec<Request> {
    let mut rng = Rng(seed);
    let drawn: Vec<_> = (0..REQUESTS)
        .map(|place| (workload.draw)(place, scale, &mut rng))
        .collect();
    let mut weight = [0_u64; 2];
    let mut count = [0_u64; 2];
    for &(units, lives, part) in &drawn {
        weight[part] += units * lives;
        count[part] += 1;
    }
    let drawn = drawn.into_iter().map(|(units, lives, part)| {
        let usual = (load * CAPACITY * count[part] + 50 * weight[part]) / (100 * weight[part]);
        Request {
            units,
            ticks: lives * rng.between(1, 2 * usual.max(1) - 1),
        }
    });
    drawn.collect()
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Bill {
    asked: u64,
    refused: u64,
    /// Units held, summed over the ticks of the stream.
    held: u64,
    /// Of those, the units nobody asked for.
    waste: u64,
    splits: u64,
    joins: u64,
}

impl Bill {
    fn add(&mut self, other: Bill) {
        self.asked += other.asked;
        self.refused += other.refused;
        self.held += other.held;
        self.waste += other.waste;
        self.splits += other.splits;
        self.joins += other.joins;
    }
}

fn serve(holder: &mut dyn Holder, requests: &[Request]) -> Bill {
    let mut bill = Bill::default();
    let mut leaving: BTreeMap<u64, Vec<(u64, u64, u64)>> = BTreeMap::new();
    let (mut holding, mut spare) = (0, 0);
    for (tick, request) in (0_u64..).zip(requests) {
        for (offset, held, asked) in leaving.remove(&tick).unwrap_or_default() {
            holder.give(offset, held);
            holding -= held;
            spare -= held - asked;
        }
        bill.asked += request.units;
        if let Some((offset, held)) = holder.take(request.units) {
            assert!(held >= request.units);
            holding += held;
            spare += held - request.units;
            let leaves = leaving.entry(tick + request.ticks).or_default();
            leaves.push((offset, held, request.units));
        } else {
            bill.refused += request.units;
        }
        assert!(holding <= CAPACITY);
        bill.held += holding;
        bill.waste += spare;
    }
    (bill.splits, bill.joins) = holder.work();
    for (offset, held, _) in leaving.into_values().flatten() {
        holder.give(offset, held);
    }
    holder.settled();
    bill
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Arm {
    /// The reference: exact sizes from plain free ranges.
    Plain,
    /// A ladder's sizes from plain free ranges.
    Sizes(usize),
    /// A ladder under a placement rule and a rejoining rule.
    Ladder(usize, Rules),
}

type Cell = BTreeMap<Arm, Bill>;

/// Every arm on the sixteen streams of one workload at one load.
fn cell(ladders: &[Ladder], arms: &[Arm], workload: usize, load: u64) -> Cell {
    let streams: Vec<_> = (0_u64..)
        .zip(SCALES)
        .map(|(index, scale)| {
            let seed = 1 + index + 100 * load + 10_000 * workload as u64;
            stream(&WORKLOADS[workload], load, scale, seed)
        })
        .collect();
    let bills = arms.iter().map(|&arm| {
        let mut bill = Bill::default();
        for requests in &streams {
            bill.add(match arm {
                Arm::Plain => serve(&mut Plain::new(&[]), requests),
                Arm::Sizes(ladder) => serve(&mut Plain::new(&ladders[ladder].sizes), requests),
                Arm::Ladder(ladder, rules) => {
                    serve(&mut Arena::new(&ladders[ladder], rules, CAPACITY), requests)
                }
            });
        }
        (arm, bill)
    });
    bills.collect()
}

fn percent(part: u64, whole: u64) -> f64 {
    100.0 * part as f64 / whole as f64
}

fn main() {
    let ladders = [
        Ladder::new("doubling", "two of the rung below", (1, 1), &[(1, 1)]),
        Ladder::new("golden", "one and two rungs down", (1, 2), &[(1, 2)]),
        Ladder::new(
            "plastic, first law",
            "two and three rungs down",
            (2, 3),
            &[(2, 3)],
        ),
        Ladder::new(
            "plastic, second law",
            "one and five rungs down",
            (2, 3),
            &[(1, 5)],
        ),
        Ladder::new(
            "plastic, both laws",
            "either way",
            (2, 3),
            &[(2, 3), (1, 5)],
        ),
        Ladder::new(
            "the 1.4656 ladder",
            "one and three rungs down",
            (1, 3),
            &[(1, 3)],
        ),
        Ladder::new(
            "the degree-four ladder",
            "three and four rungs down",
            (3, 4),
            &[(3, 4)],
        ),
        Ladder::new(
            "the 1.3803 ladder",
            "one and four rungs down",
            (1, 4),
            &[(1, 4)],
        ),
        Ladder::new(
            "the 1.2852 ladder",
            "one and six rungs down",
            (1, 6),
            &[(1, 6)],
        ),
    ];
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--control-streams")) {
        control_streams::run(&ladders);
        return;
    }
    let [_, _, both] = PLASTIC_ARMS;
    for (ladder, rungs) in [(0, &ON_DOUBLING[..]), (1, &ON_GOLDEN), (both, &ON_PLASTIC)] {
        assert!(
            rungs
                .iter()
                .all(|size| ladders[ladder].sizes.contains(size))
        );
    }
    print_ladders(&ladders);
    let (arms, jobs, cells) = run_cells(&ladders);
    report::print(&ladders, &jobs, &cells, &arms);
}

const PLASTIC_ARMS: [usize; 3] = [2, 3, 4];
type Job = (usize, u64);

fn print_ladders(ladders: &[Ladder]) {
    println!("1. The ladders");
    println!(
        "  capacity {CAPACITY} units; {REQUESTS} requests a stream, one each tick; {} streams summed for each workload and load",
        SCALES.len()
    );
    for ladder in ladders {
        let top = ladder.sizes.len() - 1;
        let ways = ladder.splits.iter().map(Vec::len).max().unwrap_or(0);
        let shown = ladder
            .sizes
            .iter()
            .filter(|&&size| (16..=128).contains(&size));
        println!(
            "  {}: a rung splits {}; {} rungs up to {}; its top two rungs stand as {:.4} to one; at most {} ways to split a rung; rungs from 16 to 128: {:?}",
            ladder.name,
            ladder.laws,
            ladder.sizes.len(),
            ladder.sizes[top],
            ladder.sizes[top] as f64 / ladder.sizes[top - 1] as f64,
            ways,
            shown.collect::<Vec<_>>()
        );
    }
}

fn run_cells(ladders: &[Ladder]) -> (Vec<Arm>, Vec<Job>, Vec<Cell>) {
    let [_, _, both] = PLASTIC_ARMS;

    let mut arms = vec![Arm::Plain];
    arms.extend([0, 1, both, 5, 6, 7, 8].map(Arm::Sizes));
    for rules in RULES {
        arms.extend((0..ladders.len()).map(|ladder| Arm::Ladder(ladder, rules)));
    }
    let jobs: Vec<Job> = (0..WORKLOADS.len())
        .flat_map(|workload| LOADS.map(|load| (workload, load)))
        .collect();
    // The cells do not depend on one another, so threads only shorten the
    // wait: each cell's bills are the same however many run.
    let done: Vec<Mutex<Option<Cell>>> = jobs.iter().map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| {
                loop {
                    let job = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(workload, load)) = jobs.get(job) else {
                        break;
                    };
                    let bills = cell(ladders, &arms, workload, load);
                    *done[job].lock().expect("no thread failed") = Some(bills);
                }
            });
        }
    });
    let cells: Vec<Cell> = done
        .into_iter()
        .map(|cell| {
            cell.into_inner()
                .expect("no thread failed")
                .expect("every job ran")
        })
        .collect();
    (arms, jobs, cells)
}

#[test]
fn same_row_different_siblings() {
    let ladder = Ladder::new("plastic", "both laws", (2, 3), &[(2, 3), (1, 5)]);
    for rules in RULES {
        let mut arena = Arena::new(&ladder, rules, 37);
        for left_pair in [false, true] {
            if left_pair {
                assert_eq!(arena.take(28), Some((0, 28)));
                assert_eq!(arena.take(9), Some((28, 9)));
                arena.give(0, 28);
            }
            assert_eq!(arena.take(16), Some((0, 16)));
            assert_eq!(arena.take(12), Some((16, 12)));
            if !left_pair {
                assert_eq!(arena.take(9), Some((28, 9)));
            }
            arena.give(0, 16);
            arena.give(16, 12);
            let fits = left_pair || rules.1 == Rejoining::Neighbors;
            assert_eq!(arena.take(28), fits.then_some((0, 28)));
            if fits {
                arena.give(0, 28);
            }
            arena.give(28, 9);
            arena.settled();
            assert_eq!(arena.take(37), Some((0, 37)));
            arena.give(0, 37);
        }
    }
}

#[test]
fn only_a_whole_subtree_can_return_as_one_block() {
    let ladder = Ladder::new("doubling", "halves", (1, 1), &[(1, 1)]);
    let mut arena = Arena::new(&ladder, (Placing::SmallestBlock, Rejoining::Siblings), 8);
    for start in 0..8 {
        for end in start + 1..=8 {
            for at in 0..8 {
                assert_eq!(arena.take(1), Some((at, 1)));
            }
            for at in start..end {
                arena.give(at, 1);
            }
            let width: u64 = end - start;
            let aligned = width.is_power_of_two() && start.is_multiple_of(width);
            assert_eq!(arena.take(width), aligned.then_some((start, width)));
            if aligned {
                arena.give(start, width);
            }
            for at in (0..start).chain(end..8) {
                arena.give(at, 1);
            }
            arena.settled();
        }
    }
}
