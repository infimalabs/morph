//! Exact ten-turn origin and meeting-pair numerators. No lattice truncation.
#[path = "counts/closure.rs"]
mod closure;
#[path = "counts/natural.rs"]
mod natural;
#[path = "../../src/test_support/sha256.rs"]
mod sha256;

use closure::Walk;
use natural::{Count, Sum};
use std::io::{self, BufWriter, Write};

const DEFAULT_LIMIT: u32 = 32_768;
const SMALL: usize = 24;
const PRIMES: [u32; 4] = [13, 17, 19, 23];
const USAGE: &str = "--counts [--limit NONNEGATIVE_U32] [--hex]";

fn winding_counts() -> [u128; SMALL + 1] {
    let mut binomial = [[0u128; SMALL + 1]; SMALL + 1];
    for n in 0..=SMALL {
        binomial[n][0] = 1;
        binomial[n][n] = 1;
        for k in 1..n {
            binomial[n][k] = binomial[n - 1][k - 1] + binomial[n - 1][k];
        }
    }
    // A return has the same net winding in all five lift coordinates.
    // Count one coordinate at a time, choosing its positions in the interleave.
    let mut counts = [0; SMALL + 1];
    for winding in 0..=SMALL / 5 {
        let mut ways = [0; SMALL + 1];
        ways[0] = 1;
        for _ in 0..5 {
            let mut next = [0; SMALL + 1];
            for (n, count) in ways.into_iter().enumerate().filter(|&(_, v)| v != 0) {
                for s in (winding..=SMALL - n).step_by(2) {
                    next[n + s] += count * binomial[n + s][s] * binomial[s][(s - winding) / 2];
                }
            }
            ways = next;
        }
        for (out, x) in counts.iter_mut().zip(ways) {
            *out += if winding == 0 { x } else { 2 * x };
        }
    }
    counts
}

fn digit_check(mut n: u32, prime: u32, small: &[u128; SMALL + 1]) -> u32 {
    let p = u128::from(prime);
    let mut residue = 1;
    while n != 0 {
        residue = (residue * small[(n % prime) as usize]) % p;
        n /= prime;
    }
    residue as u32
}

fn direct_meeting(n: u32, counts: &[u128; SMALL + 1]) -> u128 {
    (1..=n)
        .flat_map(|i| (1..=n).map(move |j| i + j))
        .map(|s| counts[s as usize] * 10u128.pow(2 * n - s))
        .sum()
}

#[derive(Default)]
struct Meetings {
    total: Count,
    weighted: Count,
    half_total: Count,
    half_weighted: Count,
    previous: Count,
    sum: Sum,
}

impl Meetings {
    fn observe(&mut self, m: u32, origin: &Count) -> Option<(&Count, Count)> {
        let t = i64::from(m);
        self.sum.add(10, &self.total);
        self.sum.add(1, origin);
        self.sum.store(&mut self.total);
        self.sum.add(10, &self.weighted);
        self.sum.add(t, origin);
        self.sum.store(&mut self.weighted);
        if !m.is_power_of_two() {
            return None;
        }
        if m == 1 {
            self.half_total.clone_from(&self.total);
            self.half_weighted.clone_from(&self.weighted);
            return None;
        }
        let n = m / 2;
        // Weight m'−1 for m'≤n and 2n+1−m' thereafter. Bring the saved
        // half-prefix and the preceding dyadic mean to denominator 10^m.
        self.sum.add(t + 2, &self.half_total);
        self.sum.add(-2, &self.half_weighted);
        let mut correction = Count::default();
        self.sum.store(&mut correction);
        correction.scale10(n);
        self.sum.add(-1, &correction);
        self.sum.add(t + 1, &self.total);
        self.sum.add(-1, &self.weighted);
        self.previous.scale10(n);
        self.sum.add(-1, &self.previous);
        let mut increment = Count::default();
        self.sum.store(&mut increment);
        self.sum.add(1, &self.previous);
        self.sum.add(1, &increment);
        self.sum.store(&mut self.previous);
        self.half_total.clone_from(&self.total);
        self.half_weighted.clone_from(&self.weighted);
        Some((&self.previous, increment))
    }
}

fn replay(mut out: impl Write, limit: u32, hex: bool) -> io::Result<()> {
    let small = winding_counts();
    let mut walk = Walk::new();
    let mut meetings = Meetings::default();
    for m in 0..=limit {
        if m != 0 {
            walk.step(m);
        }
        let count = walk.origin();
        if let Some(&oracle) = small.get(m as usize) {
            assert_eq!(*count, Count::from(oracle), "winding at step {m}");
        }
        if hex {
            writeln!(out, "return {m} {count:x}")?;
        }
        if m == 0 {
            continue;
        }
        if let Some((mean, increment)) = meetings.observe(m, count) {
            let n = m / 2;
            if n <= SMALL as u32 / 2 {
                let expected = direct_meeting(n, &small);
                let previous = direct_meeting(n / 2, &small) * 10u128.pow(n);
                assert_eq!(*mean, Count::from(expected), "mean at {n}");
                assert_eq!(
                    increment,
                    Count::from(expected - previous),
                    "increment at {n}"
                );
            }
            if hex {
                writeln!(out, "meeting {n} {mean:x} {increment:x}")?;
            } else {
                writeln!(
                    out,
                    "n={n:5} mean={:.9} increment={:.9}",
                    mean.over_pow10(m),
                    increment.over_pow10(m)
                )?;
            }
        }
        if matches!(m, 250 | 501 | 2000) || m == limit {
            for p in PRIMES {
                assert_eq!(
                    count.modulo(p),
                    digit_check(m, p, &small),
                    "base {p} at step {m}"
                );
            }
            if !hex {
                let probability = format!("{:.12e}", count.over_pow10(m));
                let (mantissa, exponent) = probability.split_once('e').unwrap();
                let exponent: i32 = exponent.parse().unwrap();
                write!(
                    out,
                    "m={m} p={mantissa}e{exponent:+03} count-bits={} sha256=",
                    count.bits()
                )?;
                for byte in sha256::digest(&count.bytes()) {
                    write!(out, "{byte:02x}")?;
                }
                writeln!(out)?;
            }
        }
    }
    out.flush()
}

pub(super) fn report(mut args: impl Iterator<Item = String>) {
    let mut limit = DEFAULT_LIMIT;
    let mut hex = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "{USAGE}\nDefault: --limit {DEFAULT_LIMIT}. --hex streams the exact numerators."
                );
                return;
            }
            "--limit" => {
                limit = args
                    .next()
                    .and_then(|x| x.parse().ok())
                    .unwrap_or_else(|| usage_error("--limit must be nonnegative and fit in u32"));
            }
            "--hex" => hex = true,
            _ => usage_error("unrecognized register-counts option"),
        }
    }
    replay(BufWriter::new(io::stdout().lock()), limit, hex).expect("write exact register report");
}

fn usage_error(message: &str) -> ! {
    eprintln!("{message}\nUsage: {USAGE}");
    std::process::exit(2);
}

#[cfg(test)]
#[test]
fn small_exact_report_and_independent_witnesses() {
    let mut out = Vec::new();
    replay(&mut out, SMALL as u32, true).unwrap();
    let out = std::str::from_utf8(&out).unwrap();
    assert!(out.starts_with("return 0 1\nreturn 1 0\nreturn 2 a\nmeeting 1 a a\nreturn 3 0\nreturn 4 10e\nmeeting 2 4f6 10e\n"));
}
