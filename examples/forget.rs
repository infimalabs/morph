//! A record's lifetime from its number, with a matched-budget replay and a 32-line memory.
#[path = "forget/adaptive.rs"]
mod adaptive;
#[path = "forget/compare.rs"]
mod compare;
#[path = "forget/policy.rs"]
mod policy;
#[path = "support/snapshot.rs"]
pub mod snapshot;
use compare::{CAP, HORIZONS};
use policy::*;
use std::{
    error::Error,
    io::{BufRead, BufReader},
    path::Path,
};

const DIAL: u32 = 12;

struct Peak {
    ratio: Factor,
    tick: u32,
}
impl Peak {
    fn new() -> Self {
        Self {
            ratio: Factor::ONE,
            tick: 1,
        }
    }
    fn see(&mut self, c: &Cover, t: u32) {
        if c.worst.cmp(self.ratio).is_gt() {
            self.ratio = c.worst;
            self.tick = t;
        }
    }
}

fn study() {
    let theta = u128::from(DIAL) * GRID;
    let mut rules = [
        Memory::new(golden, theta),
        Memory::new(reversed, theta),
        Memory::new(random, theta),
    ];
    let mut peaks = [Peak::new(), Peak::new(), Peak::new()];
    let mut first_random = None;
    let mut hard = Memory::new(golden, theta);
    let mut hard_peak = Peak::new();
    let mut max_kept = 0;
    let mut prev = Vec::with_capacity(CAP); // observer only, never supplies data to the policy
    let mut greedy = Greedy::new(CAP);
    for t in 1..=HORIZONS[2] {
        for (i, mem) in rules.iter_mut().enumerate() {
            mem.tick(t, None, || ());
            let c = mem.coverage(t);
            assert_eq!(c.oldest, t);
            peaks[i].see(&c, t);
            if i < 2 {
                let dispersion = if i == 0 { 3 } else { 2 };
                let max_per_band = 1 + DIAL * if i == 0 { 3 } else { 1 };
                assert!(!c.worst.cmp(Factor(DIAL, DIAL - dispersion)).is_gt());
                assert!(c.count as u32 <= (1 + t.ilog2()) * max_per_band);
            } else if c.worst.cmp(Factor(DIAL, DIAL - 3)).is_gt() {
                first_random.get_or_insert((t, c.worst));
            }
        }
        let old = hard.threshold;
        hard.tick(t, Some(CAP), || ());
        let c = hard.coverage(t);
        assert!(hard.threshold <= old && c.count <= CAP && c.oldest == t);
        // Every old ID in this snapshot was present at the preceding tick; both lists ordered.
        let mut before = prev.iter();
        for id in hard.ids() {
            assert!(id == t - 1 || before.any(|&j| j == id));
        }
        prev.clear();
        prev.extend(hard.ids());
        max_kept = max_kept.max(c.count);
        hard_peak.see(&c, t);
        greedy.tick(t);
        if HORIZONS.contains(&t) {
            compare::matched(t, &greedy);
            println!(
                "  fixed dial {DIAL} checkpoint counts [golden, reversed, random]: {:?}",
                rules.each_ref().map(|r| r.ids().count())
            );
            println!(
                "  online golden cap {CAP}: kept {}, peak count {max_kept}, dial {:.6}, factor now {:.4}, worst so far {}/{} at tick {}; no restorations",
                c.count,
                hard.threshold as f64 / GRID as f64,
                c.worst.value(),
                hard_peak.ratio.0,
                hard_peak.ratio.1,
                hard_peak.tick
            );
        }
    }
    println!(
        "\nEvery tick 1..={} inclusive, fixed dial {DIAL}; integer tests before decimal display:",
        HORIZONS[2]
    );
    for (name, peak) in [
        "golden (bound 4/3)",
        "bit reversal (bound 6/5)",
        "seeded random (no bound)",
    ]
    .into_iter()
    .zip(peaks)
    {
        println!(
            "  {name}: largest factor {}/{} = {:.6} at tick {}",
            peak.ratio.0,
            peak.ratio.1,
            peak.ratio.value(),
            peak.tick
        );
    }
    let (t, f) = first_random.expect("random control exceeds even the weaker bound");
    println!("  random first exceeds 4/3 at tick {t}: {}/{}", f.0, f.1);
}

fn thin(path: &Path) -> Result<(), Box<dyn Error>> {
    let mut memory = Memory::new(golden, u128::from(DIAL) * GRID);
    let mut input = BufReader::new(snapshot::open(path)?);
    let (mut line, mut t, mut topics) = (String::new(), 0u32, 0);
    while {
        line.clear();
        input.read_line(&mut line)? != 0
    } {
        t = t.checked_add(1).ok_or("input exceeds u32 tick range")?;
        let text = line
            .strip_suffix("\r\n")
            .or_else(|| line.strip_suffix('\n'))
            .unwrap_or(&line);
        topics += usize::from(text.contains("manual review"));
        memory.tick(t, Some(CAP), || text.to_owned());
    }
    let c = memory.coverage(t);
    println!(
        "\n{}: {} of {t} lines retained under cap {CAP}; printed numbers are one-based",
        path.display(),
        c.count
    );
    let mut retained = 0;
    for (id, text) in memory.records() {
        println!("{:6}: {text}", id + 1);
        retained += usize::from(text.contains("manual review"));
    }
    println!(
        "Lines containing 'manual review': {retained} retained of {topics} input; no content pin in this policy."
    );
    Ok(())
}
#[path = "stations/grid.rs"]
mod grid;
fn main() -> Result<(), Box<dyn Error>> {
    if grid::run(
        "forget worst age ratio (32 checkpoints at tick 1024)",
        |_, k| match compare::calibrated(1024, |id| k.wrapping_mul(id.into())) {
            Some((cover, _)) => format!("{:.4}", cover.worst.value()),
            None => String::from("tie"),
        },
    ) {
        return Ok(());
    }
    let mut args = std::env::args_os().skip(1).peekable();
    if args.next_if(|arg| arg == "--adaptive").is_some() {
        if args.next().is_some() {
            return Err("usage: forget --adaptive".into());
        }
        adaptive::print();
        return Ok(());
    }
    let path = args
        .next()
        .unwrap_or_else(|| "examples/support/snapshot/field-records.txt".into());
    if args.next().is_some() {
        return Err("usage: forget [UTF8_FILE]".into());
    }
    study();
    thin(Path::new(&path))
}
