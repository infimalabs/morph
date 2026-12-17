//! Test whether simultaneous channel observations earn a better next alert.
//!
//! ```sh
//! cargo run --release --example joint_alert
//! ```

#[cfg(test)]
#[path = "joint_alert/acquisition.rs"]
mod acquisition;
#[path = "joint_alert/area.rs"]
mod area;
#[cfg(test)]
#[path = "joint_alert/learn.rs"]
mod learn;
#[path = "joint_alert/price.rs"]
mod price;

#[cfg(test)]
#[path = "joint_alert/online.rs"]
mod online;

#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

const DAY: usize = 1_440;
const RECORDED_TRAIN: usize = 2 * DAY;
const HIGH_TOTAL: u64 = 14;
const SYNTHETIC_TRAIN: usize = 2_048;
const SYNTHETIC_SCORE: usize = 4_096;
const TRAIN_SEED: u64 = 0x243f_6a88_85a3_08d3;
const EVAL_SEEDS: [u64; 8] = [
    0x1319_8a2e_0370_7344,
    0xa409_3822_299f_31d0,
    0x082e_fa98_ec4e_6c89,
    0x4528_21e6_38d0_1377,
    0xbe54_66cf_34e9_0c6c,
    0xc0ac_29b7_c97c_50dd,
    0x3f84_d5b5_b547_0917,
    0x9216_d5d9_8979_fb1b,
];
const READ_PRICE_DENOMINATOR: u64 = 64;
const STATE_LIMIT: usize = 640;
const UPDATE_LIMIT: usize = 128;

#[derive(Clone)]
struct Frame {
    channels: Vec<Option<bool>>,
    target: bool,
    score: bool,
    block: usize,
}

struct Family {
    name: &'static str,
    calibration: Vec<Frame>,
    scoring: Vec<Frame>,
    train_seed: Option<u64>,
    eval_seed: Option<u64>,
    note: &'static str,
}

#[derive(Clone, Copy)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn bit(&mut self) -> bool {
        self.next() >> 63 != 0
    }

    fn chance(&mut self, numerator: u64, denominator: u64) -> bool {
        self.next() % denominator < numerator
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Arm {
    Base,
    Persistence,
    TargetFour,
    MorphSixteen,
    PerChannel,
    JointRaw,
    JointSplit,
}

const ARMS: [Arm; 7] = [
    Arm::Base,
    Arm::Persistence,
    Arm::TargetFour,
    Arm::MorphSixteen,
    Arm::PerChannel,
    Arm::JointRaw,
    Arm::JointSplit,
];

impl Arm {
    fn name(self) -> &'static str {
        match self {
            Self::Base => "calibration base rate",
            Self::Persistence => "last target",
            Self::TargetFour => "last-four target table",
            Self::MorphSixteen => "frozen Morph 16-slot",
            Self::PerChannel => "independent channel histories",
            Self::JointRaw => "ordinary joint cross-lag table",
            Self::JointSplit => "same table, labelled Haar split",
        }
    }

    fn reads(self, channels: usize) -> u64 {
        match self {
            Self::Base => 0,
            Self::Persistence | Self::TargetFour | Self::MorphSixteen => 1,
            Self::PerChannel | Self::JointRaw | Self::JointSplit => channels as u64,
        }
    }

    fn warmup(self, channels: usize) -> usize {
        match self {
            Self::Base | Self::Persistence => 0,
            Self::TargetFour => 3,
            Self::MorphSixteen => 15,
            Self::PerChannel | Self::JointRaw | Self::JointSplit => channels,
        }
    }

    // Per-policy scalar slots, including the fallback, thresholds and both input frames.
    fn state(self, channels: usize) -> usize {
        match self {
            Self::Base => 1,
            Self::Persistence => 2,
            Self::TargetFour => 35, // 32 counts, fallback, aggregate threshold, packed history
            Self::MorphSixteen => 2, // aggregate threshold, 16-bit history
            Self::PerChannel => 1 + 11 * channels,
            Self::JointRaw | Self::JointSplit => 2 * (1usize << (2 * channels)) + 1 + 3 * channels,
        }
    }

    // Conservative primitive bounds: count scalar loads, comparisons (including missingness),
    // bit operations, arithmetic and table addressing. No heap keys or tree search.
    fn updates(self, channels: usize) -> usize {
        match self {
            Self::Base => 1,
            Self::Persistence => 3,
            Self::TargetFour => 12,
            Self::MorphSixteen => 5 * 20 + 5,
            Self::PerChannel => 20 * channels + 4,
            Self::JointRaw => 15 * channels + 8,
            Self::JointSplit => 24 * channels + 8,
        }
    }

    fn needs_tuple(self) -> bool {
        matches!(self, Self::PerChannel | Self::JointRaw | Self::JointSplit)
    }
}

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
struct SmallStats {
    decisions: u64,
    false_positive: u64,
    false_negative: u64,
    abstentions: u64,
}

impl SmallStats {
    fn loss(self) -> u64 {
        self.false_positive + self.false_negative + self.abstentions
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Stats {
    all: SmallStats,
    churn: SmallStats,
    churn_blocks: [SmallStats; 5],
    reads: u64,
    failed_reads: u64,
    blocks: [SmallStats; 5],
}

impl Stats {
    fn record(
        &mut self,
        prediction: Option<bool>,
        truth: bool,
        reads: u64,
        failed: u64,
        block: usize,
        churn: bool,
    ) {
        self.reads += reads;
        self.failed_reads += failed;
        let block = block.min(4);
        let parts = [
            &mut self.all,
            &mut self.blocks[block],
            &mut self.churn,
            &mut self.churn_blocks[block],
        ];
        for stats in parts.into_iter().take(if churn { 4 } else { 2 }) {
            stats.decisions += 1;
            match prediction {
                Some(true) if !truth => stats.false_positive += 1,
                Some(false) if truth => stats.false_negative += 1,
                None => stats.abstentions += 1,
                _ => {}
            }
        }
    }

    fn priced_units(&self) -> u64 {
        READ_PRICE_DENOMINATOR * self.all.loss() + self.reads
    }

    fn normalized_cost(&self) -> f64 {
        self.priced_units() as f64 / (READ_PRICE_DENOMINATOR * self.all.decisions.max(1)) as f64
    }
}

struct Fit {
    base: bool,
    target: [[u32; 2]; 16],
    per_channel: Vec<[[u32; 2]; 4]>,
    joint_raw: Vec<[u32; 2]>,
    joint_split: Vec<[u32; 2]>,
}

fn bit(value: bool) -> usize {
    usize::from(value)
}

fn split_pair(x: bool, y: bool) -> (i8, i8) {
    let (x, y) = (2 * x as i8 - 1, 2 * y as i8 - 1);
    (x + y, x - y)
}

// Rank the four distinct labelled coordinates, not an unlabelled magnitude.
fn digit(sum: i8, detail: i8) -> usize {
    match (sum, detail) {
        (-2, 0) => 0,
        (2, 0) => 1,
        (0, -2) => 2,
        (0, 2) => 3,
        _ => unreachable!("two signed bits"),
    }
}

fn address(previous: &Frame, current: &Frame, split: bool) -> Option<usize> {
    let mut key = 0;
    for frame in [previous, current] {
        for pair in frame.channels.chunks_exact(2) {
            let (x, y) = (pair[0]?, pair[1]?);
            let value = if split {
                let (s, d) = split_pair(x, y);
                digit(s, d)
            } else {
                2 * bit(x) + bit(y)
            };
            key = (key << 2) | value;
        }
    }
    Some(key)
}

fn target_context(frames: &[Frame], end: usize) -> usize {
    frames[end - 3..=end]
        .iter()
        .fold(0, |key, frame| (key << 1) | bit(frame.target))
}

fn choose(counts: [u32; 2], fallback: bool) -> bool {
    match counts[1].cmp(&counts[0]) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => fallback,
    }
}

fn fit(frames: &[Frame]) -> Fit {
    let channels = frames[0].channels.len();
    let mut labels = [0u32; 2];
    let mut target = [[0u32; 2]; 16];
    let mut per_channel = vec![[[0u32; 2]; 4]; channels];
    let mut joint_raw = vec![[0u32; 2]; 1usize << (2 * channels)];
    assert!(matches!(channels, 2 | 4));
    let mut joint_split = vec![[0u32; 2]; joint_raw.len()];

    for t in 0..frames.len() - 1 {
        labels[bit(frames[t + 1].target)] += 1;
        if t >= 3 {
            target[target_context(frames, t)][bit(frames[t + 1].target)] += 1;
        }
        if t == 0 {
            continue;
        }
        for (channel, counts) in per_channel.iter_mut().enumerate() {
            if let (Some(previous), Some(current)) =
                (frames[t - 1].channels[channel], frames[t].channels[channel])
            {
                let key = 2 * bit(previous) + bit(current);
                counts[key][bit(frames[t + 1].target)] += 1;
            }
        }
        if let (Some(raw), Some(split)) = (
            address(&frames[t - 1], &frames[t], false),
            address(&frames[t - 1], &frames[t], true),
        ) {
            let label = bit(frames[t + 1].target);
            joint_raw[raw][label] += 1;
            joint_split[split][label] += 1;
        }
    }

    let base = labels[1] > labels[0];
    // The product of the pair permutations is a permutation of the dense table.
    for (raw, counts) in joint_raw.iter().enumerate() {
        let split = (0..channels).fold(0, |key, i| {
            let pair = raw >> (2 * (channels - i - 1));
            let (s, d) = split_pair(pair & 2 != 0, pair & 1 != 0);
            (key << 2) | digit(s, d)
        });
        assert_eq!(*counts, joint_split[split]);
    }

    Fit {
        base,
        target,
        per_channel,
        joint_raw,
        joint_split,
    }
}

fn morph_predict(history: u16) -> bool {
    let mut best = (0, false);
    for lag in [1, 2, 3, 5, 8] {
        let n = 16 - lag;
        let mask = (1 << n) - 1;
        let differences = ((history ^ (history >> lag)) & mask).count_ones();
        let corr = n - 2 * differences as i32;
        // First maximum wins (smaller lag); +1 also admits zero correlation.
        if corr.unsigned_abs() + 1 > best.0 {
            let prior = (history >> (lag - 1)) & 1 != 0;
            best = (corr.unsigned_abs() + 1, prior ^ (corr < 0));
        }
    }
    best.1
}

fn predict(arm: Arm, fit: &Fit, previous: &Frame, current: &Frame, history: u16) -> Option<bool> {
    match arm {
        Arm::Base => Some(fit.base),
        Arm::Persistence => Some(history & 1 != 0),
        Arm::TargetFour => {
            let context = usize::from(history & 15);
            Some(choose(fit.target[context], fit.base))
        }
        Arm::MorphSixteen => Some(morph_predict(history)),
        Arm::PerChannel => {
            let mut score = 0i64;
            for (channel, (&a, &b)) in previous.channels.iter().zip(&current.channels).enumerate() {
                let counts = fit.per_channel[channel][2 * bit(a?) + bit(b?)];
                score += i64::from(counts[1]) - i64::from(counts[0]);
            }
            Some(if score == 0 { fit.base } else { score > 0 })
        }
        Arm::JointRaw | Arm::JointSplit => {
            let split = arm == Arm::JointSplit;
            let key = address(previous, current, split)?;
            let counts = if split {
                fit.joint_split[key]
            } else {
                fit.joint_raw[key]
            };
            Some(choose(counts, fit.base))
        }
    }
}

fn score(family: &Family, fit: &Fit) -> (Vec<Stats>, Stats) {
    let channels = family.scoring[0].channels.len();
    let mut results = vec![Stats::default(); ARMS.len()];
    // A later control sees exactly the 16-slot arm's history. Keep it out of
    // ARMS and its price envelope: those comparisons were declared first.
    let mut majority = Stats {
        reads: Arm::MorphSixteen.warmup(channels) as u64,
        ..Stats::default()
    };
    let mut history = family.calibration[family.calibration.len() - 15..]
        .iter()
        .fold(0u16, |bits, f| (bits << 1) | u16::from(f.target));
    // Start-up reads come from the end of calibration, charged once per policy.
    for (&arm, stats) in ARMS.iter().zip(&mut results) {
        stats.reads = arm.warmup(channels) as u64;
    }

    for t in 1..family.scoring.len() - 1 {
        let previous = &family.scoring[t - 1];
        let current = &family.scoring[t];
        history = (history << 1) | u16::from(current.target);
        let predictions = ARMS.map(|arm| predict(arm, fit, previous, current, history));
        assert_eq!(
            predictions[5], predictions[6],
            "raw and split transcripts differ"
        );
        let truth = family.scoring[t + 1].target;
        let failed = current
            .channels
            .iter()
            .filter(|value| value.is_none())
            .count() as u64;
        majority.record(
            Some(history.count_ones() > 8),
            truth,
            1,
            0,
            current.block,
            current.score,
        );
        for (index, &arm) in ARMS.iter().enumerate() {
            let failed = if arm.needs_tuple() { failed } else { 0 };
            results[index].record(
                predictions[index],
                truth,
                arm.reads(channels),
                failed,
                current.block,
                current.score,
            );
        }
    }
    // Independent tape ledger, including every decision opportunity, not only selected labels.
    let measured = &family.scoring[1..family.scoring.len() - 1];
    let attempted: usize = measured.iter().map(|f| f.channels.len()).sum();
    let failed = measured
        .iter()
        .flat_map(|f| &f.channels)
        .filter(|v| v.is_none())
        .count();
    assert!(family.scoring[0].channels.iter().all(Option::is_some));
    for (&arm, stats) in ARMS.iter().zip(&results) {
        let active = if arm.needs_tuple() {
            attempted
        } else if arm == Arm::Base {
            0
        } else {
            measured.len()
        };
        assert_eq!(stats.reads, (active + arm.warmup(channels)) as u64);
        assert_eq!(
            stats.failed_reads,
            if arm.needs_tuple() { failed as u64 } else { 0 }
        );
    }
    assert_eq!(majority.reads, results[3].reads);
    (results, majority)
}

fn load_recorded(path: &std::path::Path) -> std::io::Result<Vec<[u64; 4]>> {
    let rows = week::load(path)?;
    if rows.len() != 7 * DAY {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "joint_alert requires seven days of one-minute counts",
        ));
    }
    Ok(rows
        .into_iter()
        .map(|row| row.try_into().unwrap())
        .collect())
}

#[cfg(test)]
fn parse_recorded() -> Vec<[u64; 4]> {
    load_recorded(&week::recorded_path()).unwrap()
}

fn medians(rows: &[[u64; 4]]) -> [u64; 4] {
    std::array::from_fn(|channel| {
        let mut values: Vec<_> = rows.iter().map(|row| row[channel]).collect();
        values.sort_unstable();
        values[values.len() / 2]
    })
}

fn quantize(row: [u64; 4], thresholds: [u64; 4]) -> Vec<Option<bool>> {
    row.into_iter()
        .zip(thresholds)
        .map(|(value, threshold)| Some(value >= threshold))
        .collect()
}

fn rotate_rows(rows: &[[u64; 4]], offsets: [usize; 4]) -> Vec<[u64; 4]> {
    (0..rows.len())
        .map(|index| {
            std::array::from_fn(|channel| rows[(index + offsets[channel]) % rows.len()][channel])
        })
        .collect()
}

fn recorded_family(rows: &[[u64; 4]], name: &'static str, shifted: bool) -> Family {
    let thresholds = medians(&rows[..RECORDED_TRAIN]);
    let offsets = [0, 241, 683, 1_249];
    let observed_train = if shifted {
        rotate_rows(&rows[..RECORDED_TRAIN], offsets)
    } else {
        rows[..RECORDED_TRAIN].to_vec()
    };
    let observed_score = if shifted {
        rotate_rows(&rows[RECORDED_TRAIN..], offsets)
    } else {
        rows[RECORDED_TRAIN..].to_vec()
    };
    let target = |row: [u64; 4]| row.iter().sum::<u64>() > HIGH_TOTAL;
    let calibration = observed_train
        .iter()
        .enumerate()
        .map(|(index, &row)| Frame {
            channels: quantize(row, thresholds),
            target: target(rows[index]),
            score: false,
            block: 0,
        })
        .collect::<Vec<_>>();
    let mut scoring = vec![calibration.last().expect("recorded calibration").clone()];
    scoring.extend(observed_score.iter().enumerate().map(|(offset, &row)| {
        let index = RECORDED_TRAIN + offset;
        let changed = (0..4)
            .filter(|&channel| rows[index][channel] != rows[index - 1][channel])
            .count();
        Frame {
            channels: quantize(row, thresholds),
            target: target(rows[index]),
            score: changed >= 3,
            block: (offset / DAY).min(4),
        }
    }));
    let note = if shifted {
        "each channel is circularly shifted by 0/241/683/1249 within calibration and scoring separately; labels stay unshifted"
    } else {
        "all held-out minutes"
    };
    Family {
        name,
        calibration,
        scoring,
        train_seed: None,
        eval_seed: None,
        note,
    }
}

#[derive(Clone, Copy)]
enum SyntheticKind {
    Xor,
    Iid,
    Weak,
    Reversing,
    Intermittent,
    Multirate,
    Rotated,
    Missing,
}

impl SyntheticKind {
    fn name(self) -> &'static str {
        match self {
            Self::Xor => "planted lagged XOR",
            Self::Iid => "independent IID",
            Self::Weak => "weak XOR coupling",
            Self::Reversing => "reversing XOR/XNOR",
            Self::Intermittent => "intermittent XOR",
            Self::Multirate => "multirate returning regimes",
            Self::Rotated => "fixed independently rotated XOR tapes",
            Self::Missing => "lagged XOR with missing channel",
        }
    }

    fn note(self) -> &'static str {
        match self {
            Self::Xor => "target[t+1] = x[t] XOR y[t]",
            Self::Iid => "inputs and next target are independently generated",
            Self::Weak => "XOR is flipped independently with probability 42/100",
            Self::Reversing => "calibration is XOR; scoring changes from XOR to XNOR halfway",
            Self::Intermittent => "three 23-tick coupled blocks alternate with one IID block",
            Self::Multirate => {
                "17- and 43-tick clocks revisit XOR, XNOR and x-only regimes; predictors receive no regime label"
            }
            Self::Rotated => {
                "x and y are circularly shifted by 127 and 509 within calibration and scoring separately; labels stay aligned to the original tapes"
            }
            Self::Missing => {
                "every seventeenth scoring y read is missing; it is never replaced by zero"
            }
        }
    }
}

fn synthetic_partition(
    kind: SyntheticKind,
    length: usize,
    seed: u64,
    calibration: bool,
) -> Vec<Frame> {
    let mut rng = Rng(seed);
    let mut channels: Vec<[bool; 2]> = (0..length).map(|_| [rng.bit(), rng.bit()]).collect();
    let mut targets = vec![rng.bit(); length];
    for t in 0..length - 1 {
        let xor = channels[t][0] ^ channels[t][1];
        targets[t + 1] = match kind {
            SyntheticKind::Xor | SyntheticKind::Rotated | SyntheticKind::Missing => xor,
            SyntheticKind::Iid => rng.bit(),
            SyntheticKind::Weak => xor ^ rng.chance(42, 100),
            SyntheticKind::Reversing => {
                if calibration || t < (length - 1) / 2 {
                    xor
                } else {
                    !xor
                }
            }
            SyntheticKind::Intermittent => {
                if (t / 23) % 4 < 3 {
                    xor
                } else {
                    rng.bit()
                }
            }
            SyntheticKind::Multirate => match ((t / 17) + (t / 43)) % 3 {
                0 => xor,
                1 => !xor,
                _ => channels[t][0],
            },
        };
    }
    if matches!(kind, SyntheticKind::Rotated) {
        let original = channels.clone();
        for t in 0..length {
            channels[t][0] = original[(t + 127) % length][0];
            channels[t][1] = original[(t + 509) % length][1];
        }
    }
    channels
        .into_iter()
        .enumerate()
        .map(|(t, values)| Frame {
            channels: values.into_iter().map(Some).collect(),
            target: targets[t],
            score: true,
            block: (5 * t / length).min(4),
        })
        .collect()
}

fn synthetic_family(kind: SyntheticKind, ordinal: usize) -> Family {
    let train_seed = TRAIN_SEED ^ (ordinal as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let eval_seed = EVAL_SEEDS[ordinal];
    let calibration = synthetic_partition(kind, SYNTHETIC_TRAIN, train_seed, true);
    let mut scoring = vec![calibration.last().expect("synthetic calibration").clone()];
    let mut evaluation = synthetic_partition(kind, SYNTHETIC_SCORE + 1, eval_seed, false);
    if matches!(kind, SyntheticKind::Missing) {
        for t in (0..evaluation.len()).step_by(17) {
            evaluation[t].channels[1] = None;
        }
    }
    scoring.extend(evaluation);
    Family {
        name: kind.name(),
        calibration,
        scoring,
        train_seed: Some(train_seed),
        eval_seed: Some(eval_seed),
        note: kind.note(),
    }
}

fn exact_witness() {
    println!("EXACT POSITIVE CONTROL (identity, not learning or a Morph-specific gain)");
    println!("x y | raw XOR | labelled (sum,difference) | detail^2/2");
    for x in [-1i32, 1] {
        for y in [-1i32, 1] {
            let raw = x != y;
            let from_detail = (x - y).pow(2) / 4;
            assert_eq!(i32::from(raw), from_detail);
            let bits = [x == 1, y == 1];
            let split = split_pair(bits[0], bits[1]);
            assert_eq!(
                ((split.0 + split.1) / 2, (split.0 - split.1) / 2),
                (x as i8, y as i8)
            );
            println!(
                "{x:+} {y:+} | {:>7} | ({:+},{:+}) | {from_detail}",
                u8::from(raw),
                split.0,
                split.1
            );
        }
    }
    println!(
        "d=(x-y)/sqrt(2), so d^2/2=(x-y)^2/4=(1-xy)/2. Zero stays in its labelled sum or difference coordinate.\n"
    );
}

// A descriptive diagnostic on the high-churn decisions, outside the paid mix.
fn churn_diagnostic(rows: &[[u64; 4]], rotated: bool) {
    let mut table = [[0u32; 2]; 16];
    let mut history = 0u16;
    let mut counts = [0; 4];
    let mut n = 0;
    for (t, pair) in rows.windows(2).enumerate() {
        let label = |r: &[u64; 4]| r.iter().sum::<u64>() > HIGH_TOTAL;
        history = (history << 1) | u16::from(label(&pair[0]));
        let context = usize::from(history & 15);
        let next = label(&pair[1]);
        if t >= 3 && t + 1 < RECORDED_TRAIN {
            table[context][bit(next)] += 1;
        } else if t >= RECORDED_TRAIN + 15
            && rows[t - 1]
                .iter()
                .zip(&pair[0])
                .filter(|(a, b)| a != b)
                .count()
                >= 3
        {
            n += 1;
            for (errors, prediction) in counts.iter_mut().zip([
                false,
                history & 1 != 0,
                morph_predict(history),
                choose(table[context], false),
            ]) {
                *errors += usize::from(prediction != next);
            }
        }
    }
    println!(
        "Churn diagnostic (not pooled), rotated={rotated}: {n} high-churn decisions; errors low/persistence/Morph/last-four = {counts:?}."
    );
}

#[derive(Default)]
struct Aggregate {
    decisions: u64,
    loss: u64,
    reads: u64,
    worst: f64,
}

impl Aggregate {
    fn include(&mut self, stats: &Stats) {
        self.decisions += stats.all.decisions;
        self.loss += stats.all.loss();
        self.reads += stats.reads;
        self.worst = self.worst.max(stats.normalized_cost());
    }
}

fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next();
    let rows = match (
        mode.as_deref().and_then(std::ffi::OsStr::to_str),
        args.next(),
        args.next(),
    ) {
        (None, None, None) if mode.is_none() => None,
        (Some("--area" | "--recorded"), Some(path), None) => {
            let path = std::path::Path::new(&path);
            let rows = load_recorded(path)?;
            println!("Caller-supplied minute counts: {}", path.display());
            if mode.as_deref() == Some(std::ffi::OsStr::new("--area")) {
                area::run(&rows);
                return Ok(());
            }
            Some(rows)
        }
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "usage: joint_alert [--recorded COUNTS.tsv | --area COUNTS.tsv]",
            ));
        }
    };
    println!("JOINT OBSERVATION FOR THE NEXT ALERT");
    println!(
        "Chronology: at completed tick t, use only observations and revealed targets through t; freeze one prediction for the same target at t+1; reveal truth afterward."
    );
    if rows.is_some() {
        println!(
            "Recorded calibration: days 1-2. Scoring: days 3-7. Target is total submissions strictly above {HIGH_TOTAL}. Channel quantizers are upper calibration medians (ties are high) and then frozen."
        );
    }
    println!(
        "Synthetic calibration seed base {TRAIN_SEED:#018x}; evaluation seeds are predeclared below and never used for fitting."
    );
    println!(
        "Prices fixed before scoring: FP=1, FN=1, abstention=1; each attempted scalar read costs 1/{READ_PRICE_DENOMINATOR} error unit. Break-even read prices are reported after scoring, never selected from it."
    );
    println!(
        "Common inference rights: <=4 scalar reads, <={STATE_LIMIT} persistent scalars, <={UPDATE_LIMIT} logical value reads/arithmetic, <=1 action per tick. Frozen calibration tables count as persistent state."
    );
    println!(
        "The full-tuple arms pay for every channel. A failed read is charged; a missing channel forces abstention. The table and rules freeze after calibration; no regime label or evaluation update is available.\n"
    );
    exact_witness();

    report_families(&families(rows.as_deref()));
    Ok(())
}

fn families(rows: Option<&[[u64; 4]]>) -> Vec<Family> {
    let mut families = Vec::new();
    if let Some(rows) = rows {
        churn_diagnostic(rows, false);
        let mut rotated = rotate_rows(&rows[..RECORDED_TRAIN], [0, 241, 683, 1249]);
        rotated.extend(rotate_rows(&rows[RECORDED_TRAIN..], [0, 241, 683, 1249]));
        churn_diagnostic(&rotated, true);
        families.push(recorded_family(
            rows,
            "recorded all held-out minutes",
            false,
        ));
        families.push(recorded_family(
            rows,
            "rotated observations with original next target",
            true,
        ));
    }
    for (ordinal, kind) in [
        SyntheticKind::Xor,
        SyntheticKind::Iid,
        SyntheticKind::Weak,
        SyntheticKind::Reversing,
        SyntheticKind::Intermittent,
        SyntheticKind::Multirate,
        SyntheticKind::Rotated,
        SyntheticKind::Missing,
    ]
    .into_iter()
    .enumerate()
    {
        families.push(synthetic_family(kind, ordinal));
    }

    families
}

fn report_families(families: &[Family]) {
    let mut aggregate: Vec<Aggregate> = (0..ARMS.len()).map(|_| Aggregate::default()).collect();
    let mut majority = Aggregate::default();
    let mut raw_split_ties = 0usize;
    println!("HELD-OUT RESULTS");
    println!(
        "family / arm | n | FP FN abstain | loss | scalar reads (failed) | state/update rights | actions | priced cost | five chronological block losses"
    );
    println!(
        "Each tape is billed once on every tick. Setup from calibration: base/persistence 0 reads, last-four 3, Morph 15, channel arms one tuple. Costs include setup; offline training is common and not priced. Conditional churn rows show errors only; they do not enter the mix again."
    );
    for family in families {
        let seeds = match (family.train_seed, family.eval_seed) {
            (Some(train), Some(eval)) => format!("train={train:#018x} eval={eval:#018x}"),
            _ => "fixed recorded trace; no seed".to_string(),
        };
        println!("\n{} | {} | {}", family.name, seeds, family.note);
        let fit = fit(&family.calibration);
        let (results, control) = score(family, &fit);
        assert_eq!(results[5], results[6]);
        raw_split_ties += 1;
        let channels = family.scoring[0].channels.len();
        for (index, (&arm, result)) in ARMS.iter().zip(&results).enumerate() {
            assert!(arm.reads(channels) <= 4);
            assert!(arm.state(channels) <= STATE_LIMIT);
            assert!(arm.updates(channels) <= UPDATE_LIMIT);
            let blocks = result
                .blocks
                .iter()
                .map(|block| format!("{}/{}", block.loss(), block.decisions))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "  {} | {} | {} {} {} | {} | {} ({}) | {}/{} {}/{} | {} | {:.3} | {}",
                arm.name(),
                result.all.decisions,
                result.all.false_positive,
                result.all.false_negative,
                result.all.abstentions,
                result.all.loss(),
                result.reads,
                result.failed_reads,
                arm.state(channels),
                STATE_LIMIT,
                arm.updates(channels),
                UPDATE_LIMIT,
                result.all.decisions - result.all.abstentions,
                result.normalized_cost(),
                blocks,
            );
            if family.eval_seed.is_none() {
                let s = result.churn;
                let blocks = result.churn_blocks.map(|b| (b.loss(), b.decisions));
                println!(
                    "    churn: {} | {} | {} {} {} | {} | daily errors/n {blocks:?}",
                    arm.name(),
                    s.decisions,
                    s.false_positive,
                    s.false_negative,
                    s.abstentions,
                    s.loss()
                );
            }
            aggregate[index].include(result);
        }

        let bill = |i: usize| price::Bill {
            loss: results[i].all.loss(),
            reads: results[i].reads,
        };
        price::report(std::array::from_fn(bill), bill(5));
        majority.include(&control);
        println!(
            "  Retrospective control (outside verdict): strict majority of 16, {} errors, {} reads.",
            control.all.loss(),
            control.reads
        );
    }
    report_decision(&aggregate, &majority, raw_split_ties);
}

fn report_decision(aggregate: &[Aggregate], majority: &Aggregate, raw_split_ties: usize) {
    println!("\nAGGREGATE PREDECLARED DECISION");
    println!(
        "arm | total loss/decisions | reads | total priced units/64 | worst-family normalized cost"
    );
    for (&arm, total) in ARMS.iter().zip(aggregate) {
        let priced = READ_PRICE_DENOMINATOR * total.loss + total.reads;
        println!(
            "{} | {}/{} | {} | {}/64 | {:.3}",
            arm.name(),
            total.loss,
            total.decisions,
            total.reads,
            priced,
            total.worst
        );
    }
    let bill = |i: usize| price::Bill {
        loss: aggregate[i].loss,
        reads: aggregate[i].reads,
    };
    let best_nonjoint = price::report(std::array::from_fn(bill), bill(5));
    let ordinary = &aggregate[5];
    let nonjoint = &aggregate[best_nonjoint];
    let joint_useful = READ_PRICE_DENOMINATOR * ordinary.loss + ordinary.reads
        < READ_PRICE_DENOMINATOR * nonjoint.loss + nonjoint.reads
        && ordinary.worst <= nonjoint.worst;
    println!(
        "Joint-observation verdict: {}. Ordinary joint versus best affordable nonjoint {} at fixed read price 1/{READ_PRICE_DENOMINATOR}: pooled {} vs {} units/64, worst {:.3} vs {:.3}.",
        if joint_useful { "KEEP" } else { "DROP" },
        ARMS[best_nonjoint].name(),
        READ_PRICE_DENOMINATOR * ordinary.loss + ordinary.reads,
        READ_PRICE_DENOMINATOR * nonjoint.loss + nonjoint.reads,
        ordinary.worst,
        nonjoint.worst,
    );
    println!(
        "Morph-specific verdict: DROP. Raw joint and exactly invertible labelled-split tables tied on all {raw_split_ties} families with identical predictions, reads, state and actions; the split spends more arithmetic. Credit any gain to simultaneous observation, not to its coordinates."
    );
    println!(
        "Scope: the XOR row is an exact identifiability witness; all rankings are replay simulation. Archive regrouping, open-loop cell coverage and this future-label decision are different tasks. No general change-detector claim, public API or default change.\n"
    );
    println!(
        "Retrospective majority of 16: {}/{} errors, {} reads, {}/64 pooled, worst {:.3}.",
        majority.loss,
        majority.decisions,
        majority.reads,
        majority.loss * READ_PRICE_DENOMINATOR + majority.reads,
        majority.worst
    );
}
