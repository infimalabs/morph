//! Query sealed arrivals without the source; check against raw arrivals only in audit mode.
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::Path;

use super::capture::{self, Archive, MINUTES, PAIRS, invalid};
use super::live_rule::{BANDS, Ladder, Measure};
use super::recording;

pub(super) mod certificate;
mod cost;
mod ranges;
use certificate::{Decision, certify};

const USAGE: &str = "usage: flux --regroup seal [marginals] ARCHIVE [SOURCE] | show ARCHIVE | query ARCHIVE WINDOW CLASS CLASS | audit ARCHIVE [SOURCE] | cost [SOURCE] | ranges";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Rung {
    Marginals(u64),
    Cross(u64),
    MissingCross,
    OutsideDomain,
}

impl Rung {
    fn workers(self) -> Option<u64> {
        match self {
            Self::Marginals(workers) | Self::Cross(workers) => Some(workers),
            Self::MissingCross | Self::OutsideDomain => None,
        }
    }
}

impl fmt::Display for Rung {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Marginals(workers) => write!(f, "{workers} (marginals)"),
            Self::Cross(workers) => write!(f, "{workers} (cross sum)"),
            Self::MissingCross => f.write_str("unavailable (cross sum absent)"),
            Self::OutsideDomain => {
                f.write_str("unavailable (inconsistent or out-of-range evidence)")
            }
        }
    }
}

fn conditional_menu(
    squares: [u128; 2],
    cross: impl FnOnce() -> io::Result<Option<u128>>,
) -> io::Result<[Rung; BANDS]> {
    let ratios = Ladder::Proportions.multiples();
    let preview = ratios.map(|ratio| certify(squares, MINUTES as u128, ratio, None));
    let cross = if preview.contains(&Decision::NeedCross) {
        cross()?
    } else {
        None
    };
    Ok(std::array::from_fn(|band| match preview[band] {
        Decision::Certified(workers) => Rung::Marginals(workers),
        Decision::Unresolved => Rung::OutsideDomain,
        Decision::NeedCross => match cross {
            None => Rung::MissingCross,
            Some(value) => match certify(squares, MINUTES as u128, ratios[band], Some(value)) {
                Decision::Certified(workers) => Rung::Cross(workers),
                _ => Rung::OutsideDomain,
            },
        },
    }))
}

pub(super) fn query(
    archive: &mut Archive,
    window: usize,
    pair: usize,
) -> io::Result<[Rung; BANDS]> {
    let &(i, j) = PAIRS
        .get(pair)
        .ok_or_else(|| invalid("pair outside archive"))?;
    let squares = archive.squares(window)?;
    conditional_menu([squares[i], squares[j]], || archive.cross(window, pair))
}

fn print_query(path: &Path, window: usize, first: usize, second: usize) -> io::Result<()> {
    let classes = (first.min(second), first.max(second));
    let pair = PAIRS
        .iter()
        .position(|&p| p == classes)
        .ok_or_else(|| invalid("expected two distinct classes in 0..=3"))?;
    let mut archive = Archive::open(path)?;
    let menu = query(&mut archive, window, pair)?;
    let start = window as u128 * MINUTES as u128;
    println!(
        "source: {}; window {window}, minutes [{start}, {}); classes {}+{}",
        archive.source,
        start + MINUTES as u128,
        classes.0,
        classes.1,
    );
    for (band, ((a, b), result)) in Ladder::Proportions
        .multiples()
        .into_iter()
        .zip(menu)
        .enumerate()
    {
        println!("rung {band} ({a}/{b}): {result}");
    }
    Ok(())
}

fn audit(
    archive: &mut Archive,
    source: Option<&Path>,
    mut verified: impl FnMut([u64; BANDS]),
) -> io::Result<()> {
    let ratios = Ladder::Proportions.multiples();
    let (mut window, mut used) = (0, 0);
    let mut totals = [0_u128; PAIRS.len()];
    let visit = |row: [u64; 4]| -> io::Result<()> {
        if window == archive.windows {
            return Err(invalid("raw recording extends past the archive's windows"));
        }
        for (sum, (i, j)) in totals.iter_mut().zip(PAIRS) {
            let pooled = u128::from(row[i]) + u128::from(row[j]);
            *sum = pooled
                .checked_mul(pooled)
                .and_then(|square| sum.checked_add(square))
                .ok_or_else(|| {
                    invalid(format!(
                        "raw pooled sum out of range at window {window}, pair {i}+{j}"
                    ))
                })?;
        }
        used += 1;
        if used == MINUTES {
            for (pair, ((i, j), sum)) in PAIRS.into_iter().zip(totals).enumerate() {
                let menu = query(archive, window, pair)?;
                for (rung, (ratio, actual)) in ratios.into_iter().zip(menu).enumerate() {
                    let location = || format!("window {window}, pair {i}+{j}, rung {rung}");
                    let expected = Measure::checked_rms_workers(sum, MINUTES as u128, ratio)
                        .ok_or_else(|| {
                            invalid(format!("raw reserve out of range at {}", location()))
                        })?;
                    if actual.workers() != Some(expected) {
                        return Err(invalid(format!(
                            "audit mismatch at {}: raw {expected}, sealed {actual}",
                            location()
                        )));
                    }
                }
                verified(menu.map(|result| result.workers().unwrap()));
            }
            window += 1;
            used = 0;
            totals = [0; PAIRS.len()];
        }
        Ok(())
    };
    match source {
        Some(path) => recording::walk(path, visit),
        None => recording::walk(&crate::week::checkout_root().join(recording::TRACE), visit),
    }?;
    if used != 0 || window != archive.windows {
        return Err(invalid(format!(
            "raw recording has {window} complete windows and {used} trailing minutes; archive has {} complete windows",
            archive.windows
        )));
    }
    println!(
        "audit passed: {window} windows, {} unordered pairs, {BANDS} rungs, {} decisions",
        PAIRS.len(),
        window * PAIRS.len() * BANDS,
    );
    Ok(())
}

fn number(arg: Option<OsString>) -> io::Result<usize> {
    arg.as_deref()
        .and_then(|word| word.to_str())
        .and_then(|word| word.parse().ok())
        .ok_or_else(|| invalid(USAGE))
}

pub(crate) fn run(args: impl Iterator<Item = OsString>) -> io::Result<()> {
    let mut args = args.peekable();
    let command = args.next().ok_or_else(|| invalid(USAGE))?;
    if command == "ranges" && args.peek().is_none() {
        return ranges::print();
    }
    if command == "cost" {
        let source = args.next();
        if args.next().is_some() {
            return Err(invalid(USAGE));
        }
        return cost::print(source.as_deref().map(Path::new));
    }
    let paired = command != "seal" || args.next_if(|word| word == "marginals").is_none();
    let path = args.next().ok_or_else(|| invalid(USAGE))?;
    let path = Path::new(&path);
    match command.to_str() {
        Some("seal" | "audit") => {
            let source = args.next();
            if args.next().is_some() {
                return Err(invalid(USAGE));
            }
            let source = source.as_deref().map(Path::new);
            if command == "seal" {
                let layout = if paired {
                    capture::Layout::Gram
                } else {
                    capture::Layout::Marginals
                };
                capture::seal(path, source, layout)
            } else {
                audit(&mut Archive::open(path)?, source, |_| {})
            }
        }
        Some("show") if args.next().is_none() => capture::show(path),
        Some("query") => {
            let (window, first, second) = (
                number(args.next())?,
                number(args.next())?,
                number(args.next())?,
            );
            if args.next().is_some() {
                return Err(invalid(USAGE));
            }
            print_query(path, window, first, second)
        }
        _ => Err(invalid(USAGE)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_inconsistent_overlap_keeps_only_proven_rungs() {
        let squares = [576, 576];
        assert_eq!(
            conditional_menu(squares, || Ok(None)).unwrap(),
            [
                Rung::Marginals(1),
                Rung::MissingCross,
                Rung::MissingCross,
                Rung::MissingCross,
                Rung::MissingCross,
            ],
        );
        assert_eq!(
            conditional_menu(squares, || Ok(Some(577))).unwrap(),
            [
                Rung::Marginals(1),
                Rung::OutsideDomain,
                Rung::OutsideDomain,
                Rung::OutsideDomain,
                Rung::OutsideDomain,
            ],
        );
        assert_eq!(
            conditional_menu(squares, || Ok(Some(0))).unwrap(),
            [
                Rung::Marginals(1),
                Rung::Cross(1),
                Rung::Cross(2),
                Rung::Cross(3),
                Rung::Cross(4),
            ],
        );
    }
}
