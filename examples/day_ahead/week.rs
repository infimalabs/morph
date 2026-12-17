//! Minute counts read as streams of different sizes.

use std::{fs, io, path::Path};

#[path = "../support/checkout.rs"]
mod checkout;
pub(crate) use checkout::root as checkout_root;

/// Minutes in a day.
pub const DAY: usize = 1_440;
/// Every job in this many makes a smaller stream.
pub const THIN: [u64; 3] = [4, 16, 64];

/// Read a minute stream of the given number of class counts per row.
pub fn counts(path: &Path, width: usize) -> io::Result<Vec<Vec<u64>>> {
    let text = fs::read_to_string(path)?;
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "{}:{}: expected {width} nonnegative 32-bit counts",
                    path.display(),
                    i + 1
                ),
            )
        };
        let row: Vec<_> = line
            .split_whitespace()
            .map(|word| word.parse::<u32>().map(u64::from).map_err(|_| invalid()))
            .collect::<io::Result<_>>()?;
        if row.len() != width {
            return Err(invalid());
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{}: no minute counts", path.display()),
        ));
    }
    Ok(rows)
}

pub fn load(path: &Path) -> io::Result<Vec<Vec<u64>>> {
    counts(path, 4)
}

/// A deterministic four-class week with quiet, busy and shifted periods.
pub fn generated() -> Vec<Vec<u64>> {
    (0..7 * DAY)
        .map(|minute| {
            let day = minute / DAY;
            let clock = minute % DAY;
            vec![
                u64::from((360..960).contains(&clock)) * (3 + (clock % 13) as u64),
                u64::from((540..1_140).contains(&clock)) * (1 + (clock % 7) as u64),
                if (clock + day * 13) % 37 < 6 { 19 } else { 0 },
                u64::from((clock + day * 11).is_multiple_of(121)),
            ]
        })
        .collect()
}

/// The four recorded class counts for each minute, in trace order.
pub fn minutes() -> impl Iterator<Item = [u64; 4]> {
    submits().into_iter().map(|jobs| jobs.try_into().unwrap())
}

pub fn recorded_path() -> std::path::PathBuf {
    checkout_root().join("target/replay/trace/submits.tsv")
}

/// Counts prepared by the corpus command for the recorded week recipes.
pub fn submits() -> Vec<Vec<u64>> {
    let path = recorded_path();
    load(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Every job in `every`, counted from the first minute: the jobs kept in
/// each minute.
pub fn thin(jobs: &[u64], every: u64) -> Vec<u64> {
    let mut before = 0u64;
    let kept = jobs.iter().map(|&jobs| {
        let after = before + jobs;
        let kept = after / every - before / every;
        before = after;
        kept
    });
    kept.collect()
}

/// SplitMix64 at a job's number: a repeatable lot, not independent entropy.
fn mixed(job: u64) -> u64 {
    let mut x = job.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// One job in `every` by lot, each job drawn by its number counted from
/// the first minute: the jobs kept in each minute.
pub fn drawn(jobs: &[u64], every: u64) -> Vec<u64> {
    let mut before = 0u64;
    let kept = jobs.iter().map(|&jobs| {
        let after = before + jobs;
        let kept = (before..after).filter(|&job| mixed(job).is_multiple_of(every));
        before = after;
        kept.count() as u64
    });
    kept.collect()
}

/// A stream of jobs: its name and the jobs that arrive each minute.
pub struct Stream {
    pub name: String,
    pub jobs: Vec<u64>,
}

/// The week as one stream, then every job in each of THIN, then one job
/// in each of THIN by lot, then each class alone.
pub fn streams(arrivals: &[Vec<u64>]) -> Vec<Stream> {
    let whole: Vec<u64> = arrivals.iter().map(|row| row.iter().sum()).collect();
    let thinned = THIN.map(|every| Stream {
        name: format!("every {every}th"),
        jobs: thin(&whole, every),
    });
    let lots = THIN.map(|every| Stream {
        name: format!("1 in {every}"),
        jobs: drawn(&whole, every),
    });
    let classes = (0..arrivals.first().map_or(0, Vec::len)).map(|class| Stream {
        name: format!("class {class}"),
        jobs: arrivals.iter().map(|row| row[class]).collect(),
    });
    let whole = Stream {
        name: "whole".to_string(),
        jobs: whole,
    };
    let parts = thinned.into_iter().chain(lots).chain(classes);
    [whole].into_iter().chain(parts).collect()
}
