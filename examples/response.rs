//! Change observation history, response levels and clock phase independently.
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

#[derive(Clone, Copy)]
enum Sensor {
    Line(usize),
    Midpoint,
    Last,
    Golden,
    Plastic,
    Hold,
}

const SENSORS: [(&str, Sensor); 10] = [
    ("3-point", Sensor::Line(3)),
    ("4-point", Sensor::Line(4)),
    ("5-point", Sensor::Line(5)),
    ("7-point", Sensor::Line(7)),
    ("3+mid", Sensor::Midpoint),
    ("last", Sensor::Last),
    ("2-line", Sensor::Line(2)),
    ("gold sum", Sensor::Golden),
    ("plastic sum", Sensor::Plastic),
    ("hold", Sensor::Hold),
];

impl Sensor {
    fn samples(self) -> usize {
        match self {
            Self::Line(n) => n,
            Self::Midpoint | Self::Plastic => 3,
            Self::Golden => 2,
            Self::Last => 1,
            Self::Hold => 0,
        }
    }

    /// Predict rates at the centres of the next two half-minutes. The last
    /// full-bin sample is centred 3/4 and 5/4 minute before them respectively.
    fn forecast(self, recent: &[i64; 7], initial: i64) -> ([i64; 2], i64) {
        let n = self.samples();
        let single = match self {
            Self::Golden => recent[0] + recent[1],
            Self::Plastic => recent[1] + recent[2],
            Self::Last => recent[0],
            Self::Hold => initial,
            Self::Line(_) | Self::Midpoint => {
                // The equally spaced least-squares line is a fixed linear filter.
                let (mut total, mut moment) = (0, 0);
                let k = n as i64;
                for (j, &sample) in recent[..n].iter().enumerate() {
                    total += sample;
                    moment += (k - 1 - 2 * j as i64) * sample;
                }
                let squares = k * (k * k - 1) / 3;
                let base = 2 * squares * total + 2 * (k - 1) * k * moment;
                return (
                    [base + 3 * k * moment, base + 5 * k * moment],
                    2 * k * squares,
                );
            }
        };
        ([single; 2], 1)
    }
}

#[derive(Default)]
struct Bill {
    cost: i64,
    movement: i64,
    bend: i64,
    cliff: i64,
    forecast_error: f64,
    readings: usize,
    terms: usize,
    candidates: usize,
}

/// Doubled half-bin counts avoid rounding the average of two odd counts.
/// Commands have the same six-unit reach at every grade count. On ties move
/// least; no negative capacity is issued.
fn run(input: &[[i64; 2]], sensor: Sensor, levels: i64, initial: i64) -> Bill {
    let mut bill = Bill::default();
    let mut recent = [initial; 7];
    let (mut held, mut velocity, mut acceleration) = (initial, 0_i64, 0_i64);
    let half = levels / 2;
    for &[first, second] in input {
        let (mut pred, den) = sensor.forecast(&recent, initial);
        bill.terms += match sensor {
            Sensor::Plastic => 2,
            _ => sensor.samples(),
        };
        for (part, target) in [2 * first, 2 * second].into_iter().enumerate() {
            if part == 1 && matches!(sensor, Sensor::Midpoint) {
                // Correct the second forecast only after the first half has finished.
                pred[1] += 2 * first * den - pred[0];
                bill.readings += 1;
                bill.terms += 1;
            }
            let forecast = pred[part].max(0);
            let next = if matches!(sensor, Sensor::Hold) {
                held
            } else {
                bill.candidates += levels as usize;
                (-half..=half)
                    .map(|i| (held + i * (6 / half)).max(0))
                    .min_by_key(|&c| ((c * den - forecast).abs(), (c - held).abs()))
                    .unwrap()
            };
            let v = next - held;
            let a = v - velocity;
            bill.cost += next + 2 * (target - next).max(0) + v.abs();
            bill.movement += v.abs();
            bill.bend = bill.bend.max(a.abs());
            bill.cliff = bill.cliff.max((a - acceleration).abs());
            bill.forecast_error += (forecast - target * den).abs() as f64 / den as f64;
            (held, velocity, acceleration) = (next, v, a);
        }
        if sensor.samples() > 0 {
            bill.readings += 1;
            recent.copy_within(..sensor.samples() - 1, 1);
            recent[0] = first + second;
        }
    }
    bill
}

fn cases() -> Vec<(&'static str, Vec<[i64; 2]>)> {
    let full = |f: fn(usize) -> i64| (0..32).map(|t| [f(t); 2]).collect();
    let mut cases = vec![
        ("steady", full(|_| 4)),
        ("ramp", full(|t| 4 + t as i64)),
        ("step", full(|t| if t >= 8 { 10 } else { 4 })),
        ("spike", full(|t| if t == 8 { 10 } else { 4 })),
        (
            "minute alternation",
            full(|t| if t % 2 == 0 { 2 } else { 6 }),
        ),
        ("half alternation", vec![[2, 6]; 32]),
    ];
    // Real bins, unknown halves. These allocations preserve every recorded total.
    let bins = week::submits();
    for (label, skew) in [("recorded balanced", false), ("recorded late", true)] {
        let halves = bins
            .iter()
            .map(|row| {
                let n = row.iter().sum::<u64>() as i64;
                let first = if skew { 0 } else { n / 2 };
                [first, n - first]
            })
            .collect();
        cases.push((label, halves));
    }
    cases
}

/// Compare *received* observations, not just whether a coarse actuator moved.
fn collisions(data: &[(&str, Vec<[i64; 2]>)]) {
    for (name, sensor) in SENSORS {
        let hidden: Vec<_> = data[..6]
            .iter()
            .skip(1)
            .filter(|(_, halves)| {
                matches!(sensor, Sensor::Hold)
                    || halves.iter().all(|&[a, b]| {
                        a + b == 8 && (!matches!(sensor, Sensor::Midpoint) || a == 4)
                    })
            })
            .map(|(s, _)| *s)
            .collect();
        println!(
            "{name}: constructed alternatives giving exactly the steady readings: {}",
            if hidden.is_empty() {
                "none".into()
            } else {
                hidden.join(", ")
            }
        );
    }
}

fn impulse() {
    for (label, lasting) in [("spike", false), ("step", true)] {
        println!(
            "{label}: full-bin reading changes from 8 to 20 at minute 0; predictions are made BEFORE that minute's reading. Excess over each predictor's steady forecast:"
        );
        for (name, sensor) in [("gold", Sensor::Golden), ("plastic", Sensor::Plastic)] {
            let mut history = [8; 7];
            let values: [i64; 6] = std::array::from_fn(|t| {
                let (forecast, _) = sensor.forecast(&history, 8);
                history.rotate_right(1);
                history[0] = if t == 0 || lasting { 20 } else { 8 };
                forecast[0] - 16
            });
            println!("  {name} {values:?}");
        }
    }
}

fn main() {
    let data = cases();
    let levels = [3, 5, 7];
    let mut worst = [[0_f64; 3]; SENSORS.len()];
    println!(
        "Doubled half-bin units: rent 1, shortage 2, movement 1. All arms start at 8 with a flat past and two decision slots per minute; reach ±6 per slot. Reads, forecast terms and candidate commands count work, not time or bill. No caller settings or fitted hyperparameters."
    );
    for (case, input) in &data {
        let results = SENSORS.map(|(_, s)| levels.map(|levels| run(input, s, levels, 8)));
        let least = results.iter().flatten().map(|b| b.cost).min().unwrap();
        println!(
            "{case}: {} minutes, least listed bill {least}. sensor / levels | bill delta-from-3-level | move max-bend max-cliff | forecast MAE | reads terms candidates",
            input.len()
        );
        for (i, (name, _)) in SENSORS.iter().enumerate() {
            for (j, level) in levels.iter().enumerate() {
                let b = &results[i][j];
                let gap = 100.0 * (b.cost as f64 / least as f64 - 1.0);
                worst[i][j] = worst[i][j].max(gap);
                println!(
                    "{name:11} {level} | {} {:+} | {} {} {} | {:.3} | {} {} {}",
                    b.cost,
                    b.cost - results[i][0].cost,
                    b.movement,
                    b.bend,
                    b.cliff,
                    b.forecast_error / (2 * input.len()) as f64,
                    b.readings,
                    b.terms,
                    b.candidates
                );
            }
        }
        let marginal = |what, a: &Bill, b: &Bill| {
            println!(
                "{case}, {what}: saving {:+}, extra reads {}, terms {}, candidates {}",
                a.cost - b.cost,
                b.readings - a.readings,
                b.terms - a.terms,
                b.candidates - a.candidates
            );
        };
        marginal("3 to 5 points at 5 levels", &results[0][1], &results[2][1]);
        marginal("5 to 7 points at 5 levels", &results[2][1], &results[3][1]);
        marginal(
            "first-half reading at 5 levels",
            &results[0][1],
            &results[4][1],
        );
        marginal("3 to 5 levels at 7 points", &results[3][0], &results[3][1]);
        marginal("5 to 7 levels at 7 points", &results[3][1], &results[3][2]);
    }
    println!(
        "Worst percentage gap to the least listed bill known afterwards in each input (3 / 5 / 7 levels):"
    );
    for ((name, _), [a, b, c]) in SENSORS.iter().zip(worst) {
        println!("{name}: {a:.2} / {b:.2} / {c:.2}");
    }
    collisions(&data);
    impulse();
}
