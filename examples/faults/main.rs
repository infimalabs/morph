//! RTE’s [digital fault recordings](https://github.com/rte-france/digital-fault-recording-database),
//! Corentin Presvôts and Thibault Prevost, Réseau de Transport d'Electricité, 2024,
//! [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
//! The publisher describes 12,053 faults on 90 kV lines without fault labels.
//! Each channel (v1, v2, v3, i1, i2, i3) has 21,000 samples at 6,400 Hz, or
//! 128 per 50 Hz cycle. Stated range: −32,767 to 32,767 at 18.310 V or 4.314 A per count.
//!
//! From the checkout root, choose a cache directory `ROOT`. The first command
//! requests only the first 4 MiB of `DATA_S.npz` over HTTP. The reader requires a
//! verified cache, stops at the last whole record and refuses non-16-bit counts.
//!
//! ```sh
//! cargo run --locked --offline --example corpus -- sync ROOT faults &&
//! cargo run --locked --offline --release --example faults -- ROOT
//! ```
//!
//! In those 24 records no sample was missing or at either limit. Five repeated
//! to the end. In the other 19 the first voltage difference above 64 counts
//! (about 1.2 kV) from one cycle earlier fell between ticks 805 and 18,901.
//! First-cycle voltage peaks were at most 343 counts in records 4, 10 and 19,
//! and 4,375–4,926 elsewhere. Those live peaks exceed the expected phase peak
//! (90 kV × √(2/3), or 4,013 counts) by 9–23%. The counts neither confirm nor
//! rule out the voltage scale and cannot check the current scale.
//!
//! The full archive told a different story. Its 2,046,096,841 bytes matched
//! the repository MD5 and Git LFS SHA-256. The sole member, `DATA_S.npy`, inflated
//! to 12,149,424,128 bytes with the expected CRC-32 and shape (12053, 6, 21000).
//! All little-endian 64-bit floats were whole, none missing (NaN) or at either
//! limit. Two exceeded the range: 1,623,057 on v1 at tick 5,400 of records
//! 4,797 and 5,406. To repeat the sample check with the full archive:
//!
//! ```sh
//! cargo test --release --locked --offline --example faults whole_member_samples -- --ignored --nocapture < DATA_S.npz
//! ```
#[path = "../support/corpus.rs"]
#[allow(dead_code)] // This consumer only needs the faults manifest and its path.
mod cache;
mod npz;

use cache::manifest::FAULTS;
use std::{fs::File, io::BufReader, ops::ControlFlow, path::Path, process::ExitCode};

const NAMES: [&str; 6] = ["v1", "v2", "v3", "i1", "i2", "i3"];
/// Samples in one nominal 50 Hz cycle at 6,400 Hz.
const CYCLE: usize = 128;
/// How far a voltage may differ from one cycle back and still repeat, in
/// counts: 1.2 kV at 18.310 V a count, 1.6% of a 90 kV line's phase peak.
const TOLERANCE: i64 = 64;
/// A 90 kV line's phase-to-ground peak, 90 kV × √(2/3), in counts at 18.310 V.
const PEAK: f64 = 90_000.0 * 0.816_496_580_927_726 / 18.310;
/// The publisher's description of `DATA_S`: faults, channels, samples.
const DESCRIBED: (usize, usize, usize) = (12_053, 6, 21_000);

/// The first tick where some present voltage differs from its value one
/// cycle back by more than [`TOLERANCE`]. Ticks missing either value are
/// passed over, not filled.
fn first_break(voltages: &[Vec<Option<i64>>]) -> Option<usize> {
    (CYCLE..voltages[0].len()).find(|&t| {
        voltages.iter().any(|v| match (v[t - CYCLE], v[t]) {
            (Some(a), Some(b)) => (b - a).abs() > TOLERANCE,
            _ => false,
        })
    })
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [root] = args.as_slice() else {
        eprintln!("usage: faults ROOT");
        return ExitCode::from(2);
    };
    let root = Path::new(root);
    let dir = match cache::path(root, FAULTS) {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!(
                "No verified recording under {} ({e}).\nRun `cargo run --locked --offline \
                 --example corpus -- sync ROOT faults` first, passing the same cache directory \
                 as one argument for ROOT. Nothing is generated in its place.",
                root.display()
            );
            return ExitCode::FAILURE;
        }
    };
    let file = match File::open(dir.join(&FAULTS.objects()[0].file)) {
        Ok(file) => BufReader::new(file),
        Err(e) => {
            eprintln!("faults: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("Data: {}", FAULTS.license);
    println!(
        "Voltages repeat while every present v1-v3 sample is within {TOLERANCE} counts of its \
         value {CYCLE} ticks back. A 90 kV line's phase peak is {PEAK:.0} counts."
    );
    let mut failed = None;
    let read = npz::records(file, "DATA_S.npy", |shape, index, record| {
        let counts: Result<Vec<_>, _> = (0..shape.channels).map(|c| record.counts(c)).collect();
        let counts = match counts {
            Ok(counts) => counts,
            Err(e) => {
                failed = Some(format!("record {index}: {e}"));
                return ControlFlow::Break(());
            }
        };
        let ranges: Vec<String> = counts
            .iter()
            .zip(NAMES)
            .map(|(channel, name)| {
                let present = channel.iter().flatten();
                let (low, high) = (present.clone().min(), present.max());
                let missing = channel.iter().filter(|s| s.is_none()).count();
                let pinned = channel
                    .iter()
                    .flatten()
                    .filter(|s| s.abs() == 32_767)
                    .count();
                let mut text = match (low, high) {
                    (Some(low), Some(high)) => format!("{name} {low}..{high}"),
                    _ => format!("{name} none present"),
                };
                if missing > 0 {
                    text += &format!(" ({missing} missing)");
                }
                if pinned > 0 {
                    text += &format!(" ({pinned} at ±32,767)");
                }
                text
            })
            .collect();
        let peaks: Vec<i64> = counts[..3]
            .iter()
            .map(|v| {
                v[..CYCLE]
                    .iter()
                    .flatten()
                    .map(|s| s.abs())
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        let repeat = match first_break(&counts[..3]) {
            Some(t) => format!("stop repeating at tick {t}"),
            None => "repeat to the end".into(),
        };
        println!(
            "record {index}: {} rows; {}; first-cycle voltage peaks {peaks:?}; voltages {repeat}",
            shape.len,
            ranges.join(", ")
        );
        ControlFlow::Continue(())
    });
    if let Some(e) = failed {
        eprintln!("faults: {e}");
        return ExitCode::FAILURE;
    }
    match read {
        Ok(summary) => {
            let shape = summary.shape;
            let declared = (shape.records, shape.channels, shape.len);
            let agrees = if declared == DESCRIBED {
                "as the publisher describes"
            } else {
                "unlike the publisher's (12053, 6, 21000)"
            };
            println!(
                "DATA_S.npy declares shape {declared:?}, {agrees}, stored as little-endian \
                 64-bit floats; the {} pinned bytes hold {} whole records ({:?}).",
                FAULTS.size, summary.whole, summary.end
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("faults: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// Every stored sample of a whole `DATA_S.npz` on stdin, by channel:
    /// least and greatest, missing (NaN), not whole, beyond ±32,767 and at it,
    /// and where each sample that is not a 16-bit count lies.
    #[test]
    #[ignore = "reads the whole 2 GB DATA_S.npz on stdin; run in release"]
    fn whole_member_samples() {
        let mut tally = [(f64::INFINITY, f64::NEG_INFINITY, 0u64, 0u64, 0u64, 0u64); 6];
        let mut strays = Vec::new();
        let summary = npz::records(io::stdin().lock(), "DATA_S.npy", |_, index, record| {
            for (c, (low, high, missing, fraction, beyond, pinned)) in tally.iter_mut().enumerate()
            {
                for (tick, &x) in record.channel(c).iter().enumerate() {
                    if x.is_nan() {
                        *missing += 1;
                        continue;
                    }
                    *low = low.min(x);
                    *high = high.max(x);
                    *fraction += u64::from(x.fract() != 0.0);
                    *beyond += u64::from(x.abs() > 32_767.0);
                    *pinned += u64::from(x.abs() == 32_767.0);
                    if x.fract() != 0.0 || x.abs() > 32_767.0 {
                        strays.push((index, NAMES[c], tick, x));
                    }
                }
            }
            ControlFlow::Continue(())
        })
        .unwrap();
        println!("{summary:?}");
        for (name, (low, high, missing, fraction, beyond, pinned)) in NAMES.iter().zip(tally) {
            println!(
                "{name}: {low}..{high}; {missing} missing, {fraction} not whole, \
                 {beyond} beyond ±32,767, {pinned} at it"
            );
        }
        for (index, name, tick, x) in strays {
            println!("record {index} {name} tick {tick}: {x}");
        }
        assert!(matches!(summary.end, npz::End::Complete { .. }));
        assert_eq!(summary.whole, DESCRIBED.0);
    }
}
