//! Independent demand dials, one measured whole, two ways to place the slots.
#[path = "rates/allocation.rs"]
mod allocation;
#[path = "rates/witness.rs"]
mod witness;
use allocation::{Rule, issue, movement};
use morph::LogScale;
use std::{array::from_fn, error::Error, path::Path};

#[derive(Clone, Copy)]
enum Step {
    Rate(LogScale),
    Seed(f64), // measured arrival or removal, not multiplication out of zero
}

struct Replay {
    demand: [Option<LogScale>; 4],
    policies: [Policy; 10],
    prev_scale: f64, // convert a previous slot back into unconstrained demand
}

struct Policy {
    rule: Rule,
    tree: bool,
    grants: [u64; 4],
    residual: [f64; 4],
    peak: f64,
}

impl Replay {
    fn new() -> Self {
        let rules = [
            Rule::Dial,
            Rule::Rounded,
            Rule::Carry,
            Rule::First,
            Rule::Equal,
        ];
        Self {
            demand: [None; 4],
            policies: from_fn(|i| Policy {
                rule: rules[i % 5],
                tree: i >= 5,
                grants: [0; 4],
                residual: [0.0; 4],
                peak: 0.0,
            }),
            prev_scale: 1.0,
        }
    }

    fn tick(
        &mut self,
        name: impl std::fmt::Display,
        steps: [Step; 4],
        cap: u64,
    ) -> Result<(), String> {
        let w: [f64; 4] = from_fn(|i| {
            self.demand[i] = match steps[i] {
                Step::Seed(0.0) => None,
                Step::Seed(x) => Some(LogScale::from_factor(x).unwrap()),
                Step::Rate(r) => self.demand[i].map(|d| d.compose(r).unwrap()),
            };
            self.demand[i].map_or(0.0, |d| d.factor().unwrap())
        });
        let sum: f64 = w.iter().sum();
        let slots = cap.min(sum.round_ties_even() as u64);
        assert!(slots > 0, "the replay uses positive operating budgets");
        let ideal = w.map(|x| slots as f64 * x / sum);
        println!("{name}: demand={sum:.3} budget={slots}/{cap} ideal={ideal:.3?}");
        for p in &mut self.policies {
            let weights = match p.rule {
                Rule::Rounded | Rule::Carry => from_fn(|i| match steps[i] {
                    Step::Seed(_) => w[i],
                    Step::Rate(r) => {
                        let issued = p.grants[i] as f64;
                        let old = if p.rule == Rule::Carry {
                            issued + p.residual[i]
                        } else {
                            issued
                        };
                        r.apply(old * self.prev_scale).unwrap()
                    }
                }),
                _ => w,
            };
            let layout = if p.tree { "tree" } else { "list" };
            if p.rule == Rule::Rounded && weights == [0.0; 4] {
                return Err(format!(
                    "{name}: {layout} Rounded has no positive weight for budget {slots}"
                ));
            }
            let new = issue(weights, slots, p.tree, p.rule);
            let used: u64 = new.iter().sum();
            assert_eq!(used, slots);
            if p.rule == Rule::Carry {
                let total: f64 = weights.iter().sum();
                p.residual = from_fn(|i| slots as f64 * weights[i] / total - new[i] as f64);
            }
            let error = (0..4)
                .map(|i| (new[i] as f64 - ideal[i]).abs())
                .fold(0.0, f64::max);
            p.peak = p.peak.max(error);
            let (row, free) = movement(p.grants, new);
            println!(
                "  {layout} {:?} {new:?} used={used}/{cap} maxerr={error:.3} peak={:.3} moves(row/free)={row}/{free}",
                p.rule, p.peak
            );
            p.grants = new;
        }
        self.prev_scale = sum / slots as f64;
        Ok(())
    }
}

fn synthetic() -> Result<(), String> {
    println!("Synthetic: two forks (A,B) and (C,D); D starts empty.");
    let mut r = Replay::new();
    r.tick("start", [12., 2., 4., 0.].map(Step::Seed), 32)?;
    for t in 1..=12 {
        let groups: [f64; 2] = if t <= 6 {
            [1.125, 0.875]
        } else {
            [0.875, 1.125]
        };
        let leaves = [0.95, 1.375, 1.125, 1.25];
        let mut steps = from_fn(|i| {
            Step::Rate(
                LogScale::from_factor(groups[i / 2])
                    .unwrap()
                    .compose(LogScale::from_factor(leaves[i]).unwrap())
                    .unwrap(),
            )
        });
        if t == 5 {
            steps[3] = Step::Seed(2.0);
        }
        r.tick(format_args!("tick {t}"), steps, if t < 8 { 32 } else { 17 })?;
    }
    Ok(())
}

fn samples(text: &str) -> Result<(), Box<dyn Error>> {
    println!("Demand samples: 1 demand unit per KiB, cap 1024 slots.");
    let mut r = Replay::new();
    let mut prev = [0.0; 4];
    let mut samples = 0;
    for (line_no, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let invalid = || {
            format!(
                "input line {}: expected a label and four byte counts",
                line_no + 1
            )
        };
        let mut fields = line.split_whitespace().skip(1);
        let mut sizes = [0.0; 4];
        for size in &mut sizes {
            *size = fields
                .next()
                .and_then(|field| field.parse::<u64>().ok())
                .ok_or_else(invalid)? as f64
                / 1024.0;
        }
        if fields.next().is_some() {
            return Err(invalid().into());
        }
        if sizes.iter().sum::<f64>() <= 0.5 {
            return Err(format!("input line {}: demand rounds to zero slots", line_no + 1).into());
        }
        let steps = from_fn(|i| {
            if prev[i] == 0.0 || sizes[i] == 0.0 {
                Step::Seed(sizes[i])
            } else {
                Step::Rate(LogScale::from_factor(sizes[i] / prev[i]).unwrap())
            }
        });
        samples += 1;
        r.tick(format_args!("sample {samples}"), steps, 1024)?;
        prev = sizes;
    }
    if samples == 0 {
        return Err("input has no samples".into());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next();
    if args.next().is_some() {
        return Err("usage: rates [SAMPLE_FILE]".into());
    }
    let text = path
        .as_deref()
        .map(Path::new)
        .map(|path| {
            std::fs::read_to_string(path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))
        })
        .transpose()?;
    witness::show();
    synthetic()?;
    if let Some(text) = text {
        samples(&text)?;
    }
    Ok(())
}

#[test]
fn rounded_feedback_loses_the_only_surviving_branch() {
    let error = samples("first 1024 1 0 0\nsecond 0 1024 0 0").unwrap_err();
    assert!(error.to_string().contains("sample 2: list Rounded"));
}
