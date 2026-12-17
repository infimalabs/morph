//! Prepared public inputs, never acquired by a replay.
use super::capture;
use crate::{DAY, read_counts};
use std::io::{self, BufReader};
use std::path::Path;

const MINUTES: usize = 7 * DAY;
pub(crate) const TRACE: &str = "target/replay/trace/submits.tsv";
pub(crate) const HELIOS: &str = "target/replay/helios/helios-earth.tsv";
pub(crate) const JULY: [&str; 2] = [
    "target/replay/nasa/nasa-july/01-07.tsv",
    "target/replay/nasa/nasa-july/08-14.tsv",
];
pub(crate) const AUGUST: [&str; 3] = [
    "target/replay/nasa/nasa-august/05-11.tsv",
    "target/replay/nasa/nasa-august/12-18.tsv",
    "target/replay/nasa/nasa-august/19-25.tsv",
];

fn check_length(rows: usize) -> Result<(), String> {
    if rows == MINUTES {
        Ok(())
    } else {
        Err(format!("expected {MINUTES} minutes, got {rows}"))
    }
}

pub(crate) fn counts(path: &str) -> Result<Vec<u64>, String> {
    let jobs = read_counts(&crate::week::checkout_root().join(path))?;
    check_length(jobs.len()).map_err(|error| format!("{path}: {error}"))?;
    Ok(jobs)
}

pub(crate) fn walk(path: &Path, visit: impl FnMut([u64; 4]) -> io::Result<()>) -> io::Result<()> {
    let read = || capture::rows(BufReader::new(std::fs::File::open(path)?), visit);
    read().map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))
}

pub(crate) fn trace<T>(project: impl Fn([u64; 4]) -> T) -> io::Result<Vec<T>> {
    let mut rows = Vec::with_capacity(MINUTES);
    let mut total = 0_u64;
    walk(&crate::week::checkout_root().join(TRACE), |row| {
        total = row
            .into_iter()
            .try_fold(total, u64::checked_add)
            .ok_or_else(|| capture::invalid("total arrivals exceed u64 capacity"))?;
        rows.push(project(row));
        Ok(())
    })?;
    check_length(rows.len()).map_err(|error| capture::invalid(format!("{TRACE}: {error}")))?;
    Ok(rows)
}
