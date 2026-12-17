//! Offline causal neighbor comparison. See docs/research/phase/morphic-numbers.md.
use morph::cubic::{CubicStep, Orientation};
use std::{array, cmp::Ordering};

#[path = "pisot_neighbors/collisions.rs"]
mod collisions;
#[cfg(feature = "experimental")]
#[path = "pisot_neighbors/links.rs"]
mod links;
#[cfg(feature = "experimental")]
#[path = "pisot_neighbors/sliding.rs"]
mod sliding;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

const DAY: usize = 1440;
const SPLIT: usize = 2 * DAY;
const WARM: usize = 144;
const BLOCK: usize = DAY / 4;
const BLOCKS: usize = 20;
const NEAR: [usize; 4] = [16, 24, 32, 40];
const MIXED: [usize; 4] = [16, 32, 64, 128];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Reader {
    Still,
    Last,
    Raw,
    Ordinary,
    #[cfg(feature = "experimental")]
    GoldenAngle,
    Pisot,
    Matrix,
}
use Reader::*;

// A positive imaginary choice selects one of the two reciprocal conjugates.
fn spiral(reader: Reader) -> (f64, f64) {
    let rho = CubicStep::new(1., Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    let real = -rho * rho / 2.;
    let angle: f64 = match reader {
        Ordinary => 1.,
        #[cfg(feature = "experimental")]
        GoldenAngle => std::f64::consts::PI * (3. - 5f64.sqrt()),
        _ => return (real, (rho - real * real).sqrt()),
    };
    (rho.sqrt() * angle.cos(), rho.sqrt() * angle.sin())
}

fn kernel(w: usize, a: f64, b: f64) -> (Vec<[f64; 2]>, f64) {
    let (gain, angle) = (a.hypot(b), b.atan2(a));
    let weights: Vec<_> = (0..w as i32)
        .map(|j| {
            let (s, c) = (angle * f64::from(j)).sin_cos();
            [gain.powi(j) * c, gain.powi(j) * s]
        })
        .collect();
    let norm = (0..w as i32).map(|j| gain.powi(j)).sum::<f64>();
    (weights, norm)
}

fn dot(window: &[f64], weights: &[[f64; 2]]) -> [f64; 2] {
    window
        .iter()
        .zip(weights)
        .fold([0., 0.], |[u, v], (&y, &[r, i])| [u + y * r, v + y * i])
}
fn horner(window: &[f64], a: f64, b: f64) -> [f64; 2] {
    window
        .iter()
        .rev()
        .fold([0., 0.], |[u, v], &y| [a * u - b * v + y, b * u + a * v])
}
fn stamp(v: [f64; 2], norm: f64) -> [i64; 2] {
    v.map(|y| (y / norm * 1e9).round() as i64)
}

// Oldest power first. Rounding defines the recorded instrument, not the exact metric.
fn features(x: &[f64], w: usize, reader: Reader) -> Vec<[i64; 2]> {
    if matches!(reader, Still | Last | Raw) {
        return Vec::new();
    }
    let (a, b) = spiral(reader);
    let (weights, norm) = kernel(w, a, b);
    x.windows(w)
        .map(|window| {
            stamp(
                if reader == Matrix {
                    horner(window, a, b)
                } else {
                    dot(window, &weights)
                },
                norm,
            )
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pick {
    sign: Ordering,
    lag: usize,
}
fn choose(
    history: &[f64],
    projected: &[[i64; 2]],
    reader: Reader,
    w: usize,
    lags: &[usize; 4],
) -> Pick {
    let t = history.len() - 1;
    let sign = |t: usize| history[t].total_cmp(&history[t - 1]);
    let lag = match reader {
        Still => {
            return Pick {
                sign: Ordering::Equal,
                lag: 0,
            };
        }
        Last => {
            return Pick {
                sign: sign(t),
                lag: 0,
            };
        }
        Raw => {
            let window = |end| &history[end + 1 - w..=end];
            let distance = |lag| {
                window(t)
                    .iter()
                    .zip(window(t - lag))
                    .map(|(x, y)| (x - y).powi(2))
                    .sum::<f64>()
            };
            lags.iter()
                .copied()
                .map(|lag| (lag, distance(lag)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap()
                .0
        }
        _ => {
            let k = t + 1 - w;
            *lags
                .iter()
                .min_by_key(|&&lag| {
                    let [u, v] = array::from_fn(|i| {
                        i128::from(projected[k][i]) - i128::from(projected[k - lag][i])
                    });
                    u * u + v * v
                })
                .unwrap()
        }
    };
    Pick {
        sign: sign(t - lag + 1),
        lag,
    }
}

#[derive(Copy, Clone, Default)]
struct Ledger {
    n: u32,
    mistakes: u32,
    looks: u32,
    switches: u32,
}
impl Ledger {
    fn bill(self) -> i64 {
        1000 * i64::from(self.mistakes) + i64::from(self.looks) + 10 * i64::from(self.switches)
    }
    fn add(&mut self, r: Self) {
        self.n += r.n;
        self.mistakes += r.mistakes;
        self.looks += r.looks;
        self.switches += r.switches;
    }
}
type Blocks = [[Ledger; 2]; BLOCKS];
struct Run {
    w: usize,
    training: i64,
    blocks: Blocks,
}
impl Run {
    fn total(&self, s: usize) -> Ledger {
        self.blocks.iter().fold(Ledger::default(), |mut acc, b| {
            acc.add(b[s]);
            acc
        })
    }
}
fn replay(x: &[f64], w: usize, reader: Reader, lags: &[usize; 4], end: usize) -> Run {
    let projected = features(&x[..end], w, reader);
    let mut run = Run {
        w,
        training: 0,
        blocks: Default::default(),
    };
    let mut previous = 0;
    for target in WARM + 1..end {
        let known = &x[..target];
        let pick = choose(
            known,
            &projected[..projected.len().min(target + 1 - w)],
            reader,
            w,
            lags,
        );
        let truth = x[target].total_cmp(&x[target - 1]);
        let r = Ledger {
            n: 1,
            mistakes: u32::from(truth != pick.sign),
            looks: if pick.lag == 0 { 0 } else { 4 },
            switches: u32::from(previous != 0 && previous != pick.lag),
        };
        if target < SPLIT {
            run.training += r.bill()
        } else {
            run.blocks[(target - SPLIT) / BLOCK][usize::from(truth != Ordering::Equal)].add(r)
        }
        previous = pick.lag;
    }
    run
}
fn compare(a: &Run, b: &Run, s: usize) -> (f64, f64, bool) {
    let x = a.total(s);
    let y = b.total(s);
    let n = f64::from(x.n);
    if x.n == 0 {
        return (f64::NAN, f64::NAN, false);
    }
    let mean = (x.bill() - y.bill()) as f64 / n;
    let ss = a
        .blocks
        .iter()
        .zip(&b.blocks)
        .map(|(c, d)| ((c[s].bill() - d[s].bill()) as f64 - mean * f64::from(c[s].n)).powi(2))
        .sum::<f64>();
    let half = 2. * (ss * BLOCKS as f64 / (BLOCKS - 1) as f64).sqrt() / n / 1000.;
    let stressed = |r: Ledger| (0.2..=0.8).contains(&(f64::from(r.mistakes) / n));
    (
        mean / 1000.,
        half,
        x.n >= 100 && stressed(x) && stressed(y) && half <= 0.01,
    )
}

const ARMS: [(Reader, bool); 8] = [
    (Still, false),
    (Last, false),
    (Raw, false),
    (Raw, true),
    (Ordinary, false),
    (Ordinary, true),
    (Pisot, false),
    (Pisot, true),
];
fn trial(name: &str, x: &[f64]) {
    assert_eq!(x.len(), 7 * DAY);
    let runs = ARMS.map(|(reader, mixed)| {
        let lags = if mixed { &MIXED } else { &NEAR };
        let w = if matches!(reader, Still | Last) {
            4
        } else {
            [4, 8, 16]
                .into_iter()
                .min_by_key(|&w| replay(x, w, reader, lags, SPLIT).training)
                .unwrap()
        };
        if reader == Pisot {
            let z = features(x, w, Pisot);
            let m = features(x, w, Matrix);
            for t in WARM..x.len() - 1 {
                assert_eq!(
                    choose(&x[..=t], &z, Pisot, w, lags),
                    choose(&x[..=t], &m, Matrix, w, lags)
                );
            }
        }
        replay(x, w, reader, lags, x.len())
    });
    let best = (0..6).min_by_key(|&i| runs[i].training).unwrap();
    println!(
        "{name} training reference {:?} mixed={} (first fee tie wins)",
        ARMS[best].0, ARMS[best].1
    );
    for s in 0..2 {
        let stratum = ["steady", "change"][s];
        for (i, run) in runs.iter().enumerate() {
            let r = run.total(s);
            println!(
                "  {stratum} {:?} mixed={} W={} n={} wrong={} comparisons={} switches={} millibill={}",
                ARMS[i].0,
                ARMS[i].1,
                run.w,
                r.n,
                r.mistakes,
                r.looks,
                r.switches,
                r.bill()
            );
        }
        for (label, i) in [("near", 6), ("reference", best)] {
            let (d, h, resolved) = compare(&runs[7], &runs[i], s);
            println!("  {stratum} mixed-minus-{label}: {d:+.5} ± {h:.5} eligible={resolved}");
        }
    }
}
fn shuffle_days(x: &mut [f64]) {
    let mut seed = 20261203u64;
    for day in x.chunks_exact_mut(DAY) {
        for j in (1..DAY).rev() {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            day.swap(j, ((u128::from(seed) * (j + 1) as u128) >> 64) as usize);
        }
    }
}
fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1).peekable();
    let run: fn(&str, &[f64]) = match args.peek().and_then(|s| s.to_str()) {
        Some("--collisions" | "--handoff" | "--handoff-fibers") => {
            let mode = args.next().unwrap();
            if args.next().is_some() {
                return Err(usage());
            }
            match mode.to_str().unwrap() {
                "--collisions" => collisions::run(),
                "--handoff" => collisions::handoff::run(false),
                _ => collisions::handoff::run(true),
            }
            return Ok(());
        }
        #[cfg(feature = "experimental")]
        Some("--links") => {
            args.next();
            links::trial
        }
        #[cfg(feature = "experimental")]
        Some("--sliding") => {
            args.next();
            sliding::trial
        }
        _ => trial,
    };
    if args.peek().is_none() {
        let rows = week::generated();
        let mut x: Vec<_> = rows
            .iter()
            .map(|row| (row.iter().sum::<u64>() as f64).ln_1p())
            .collect();
        run("generated ordered", &x);
        shuffle_days(&mut x);
        run("generated shuffled", &x);
        return Ok(());
    }
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--recorded")) {
        return Err(usage());
    }
    let (Some(google), Some(helios), None) = (args.next(), args.next(), args.next()) else {
        return Err(usage());
    };
    for (name, file, width) in [("Google", google, 4), ("Helios", helios, 1)] {
        let path = std::path::Path::new(&file);
        let rows = week::counts(path, width)?;
        if rows.len() != 7 * DAY {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{}: expected seven days of minute counts", path.display()),
            ));
        }
        println!("Caller-supplied minute counts ({name}): {}", path.display());
        for column in 0..width {
            let mut x: Vec<_> = rows
                .iter()
                .map(|row| (row[column] as f64).ln_1p())
                .collect();
            run(&format!("{name}/{column} ordered"), &x);
            shuffle_days(&mut x);
            run(&format!("{name}/{column} shuffled"), &x);
        }
    }
    Ok(())
}

fn usage() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "usage: pisot_neighbors [--collisions | --handoff | --handoff-fibers | [--links | --sliding] [--recorded GOOGLE.tsv HELIOS.tsv]]",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pisot_return_need_not_repeat_the_input_window() {
        let [flat, rising] = collisions::plastic_pair()
            .map(|w| std::array::from_fn::<_, 4, _>(|i| f64::from((1_i32 << w[i]) - 1).ln_1p()));
        for reader in [Pisot, Matrix] {
            assert_eq!(features(&flat, 4, reader), features(&rising, 4, reader));
        }
        assert_ne!(features(&flat, 4, Ordinary), features(&rising, 4, Ordinary));
    }

    #[test]
    fn suffix_cannot_change_neighbor_or_forecast() {
        // Asymmetric repeats exercise a nonzero lag and both signs. Replace *all* unseen samples.
        let x: Vec<_> = (0..400).map(|i| f64::from((i * i + 3 * i) % 19)).collect();
        for (reader, mixed) in ARMS {
            let w = 8;
            let lags = if mixed { &MIXED } else { &NEAR };
            let complete = features(&x, w, reader);
            for t in WARM..200 {
                let mut other = x.clone();
                other[t + 1..].fill(9999.);
                let changed = features(&other, w, reader);
                assert_eq!(
                    choose(&x[..=t], &complete, reader, w, lags),
                    choose(&other[..=t], &changed, reader, w, lags)
                );
            }
        }
    }
    #[test]
    fn nearest_tie_uses_smaller_lag_and_already_observed_response() {
        let mut x = [0.; 200];
        x[184] = 3.; // target 200, window ending at 199; lag 16 ends at 183.
        for reader in [Raw, Ordinary, Pisot, Matrix] {
            assert_eq!(
                choose(&x, &features(&x, 4, reader), reader, 4, &MIXED),
                Pick {
                    sign: Ordering::Greater,
                    lag: 16
                }
            );
        }
    }
}
