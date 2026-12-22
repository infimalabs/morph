//! Compare eager and demand-driven projection on identical ephemeral inputs.

#[path = "projection/patch.rs"]
mod patch;
// This trial uses Scratch and run, not the older consumer revision.
#[allow(dead_code)]
mod support;

use morph::partition::Partition;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use support::{Scratch, run};

const PIN: &str = "c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6";

fn replay(dir: &Path, filters: &[&str]) -> String {
    let mut cargo = Command::new(env!("CARGO"));
    if let Some(path) = env::var_os("MORPH_RUNNER_VENDOR") {
        let vendor = Path::new(&path).canonicalize().unwrap();
        cargo.args(["--config", "source.crates-io.replace-with='consumer'"]);
        cargo
            .arg("--config")
            .arg(format!("source.consumer.directory={vendor:?}"));
    }
    run(cargo
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env("CARGO_PROFILE_TEST_DEBUG", "0")
        .args([
            "test",
            "--locked",
            "--offline",
            "-p",
            "spice",
            "--bin",
            "spice",
            "--",
            "--nocapture",
            "--test-threads=1",
        ])
        .args(filters))
}

// An admission needs the first withheld width as well as the visible cut.
// None means buy another length, not end of input. The view includes text
// limits and resolved sources; a cursor is a host key, not a cached rank.
#[derive(Debug, PartialEq)]
struct Cut {
    shown: usize,
    spent: u64,
    next: Option<u64>,
}

struct Paid<'a> {
    view: u64,
    ends: Partition<'a>,
    population: usize,
}

impl Paid<'_> {
    fn cut(&self, view: u64, rows: usize, bytes: u64) -> Option<Cut> {
        if view != self.view {
            return None;
        }
        let shown = rows.min(self.ends.prefix_len(bytes));
        let spent = shown
            .checked_sub(1)
            .map_or(0, |i| self.ends.range(i).unwrap().end);
        let next = self.ends.range(shown).map(|range| range.end - range.start);
        if next.is_none() && shown < self.population {
            return None;
        }
        Some(Cut { shown, spent, next })
    }
}

fn scan(widths: &[u64], population: usize, rows: usize, bytes: u64) -> Option<Cut> {
    let mut spent = 0;
    for (shown, &width) in widths.iter().enumerate() {
        if shown == rows || width > bytes - spent {
            return Some(Cut {
                shown,
                spent,
                next: Some(width),
            });
        }
        spent += width;
    }
    (population == widths.len()).then_some(Cut {
        shown: population,
        spent,
        next: None,
    })
}

fn reprice(widths: &[u64], population: usize) {
    let mut total = 0_u64;
    let ends: Vec<_> = widths
        .iter()
        .map(|&n| {
            total = total.checked_add(n).unwrap();
            total
        })
        .collect();
    let paid = Paid {
        view: 1,
        ends: Partition::from_ends(&ends).unwrap(),
        population,
    };
    for &bytes in ends.iter().chain(ends.iter().rev()).chain([&0, &u64::MAX]) {
        for limit in [bytes, bytes.saturating_sub(1)] {
            for rows in [0, 1, widths.len(), population] {
                assert_eq!(
                    paid.cut(1, rows, limit),
                    scan(widths, population, rows, limit)
                );
            }
        }
    }
    assert_eq!(paid.cut(2, population, total), None);
}

#[test]
fn a_paid_boundary_is_not_a_complete_page() {
    reprice(&[], 0);
    reprice(&[2, 5], 3);
    reprice(&[2, 5], 2);
    let paid = Paid {
        view: 1,
        ends: Partition::from_ends(&[2, 7]).unwrap(),
        population: 3,
    };
    assert_eq!(paid.cut(1, 2, 7), None);
    assert_eq!(
        paid.cut(1, 2, 6),
        Some(Cut {
            shown: 1,
            spent: 2,
            next: Some(5)
        })
    );
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE and the pinned revision's offline dependencies"]
fn projection_pages() {
    let dir = env::temp_dir().join(format!("morph-projection-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    run(Command::new("git")
        .arg("-C")
        .arg(env::var_os("MORPH_RUNNER_SOURCE").unwrap())
        .args(["--no-replace-objects", "--no-lazy-fetch", "archive", "-o"])
        .arg(dir.join("pin.tar"))
        .arg(PIN));
    run(Command::new("tar").current_dir(dir).args(["xf", "pin.tar"]));
    let original = replay(
        dir,
        &[
            "session_command::context::tests::",
            "lanes_contribute_typed_records",
            "room_history_keeps_the_principal",
        ],
    );
    assert!(
        original.contains("lanes_contribute_typed_records")
            && original.contains("retained_context_reads"),
        "{original}"
    );
    patch::install(dir);
    let paired = replay(dir, &["projection_trial_"]);
    for name in ["context", "history", "decisions"] {
        assert!(
            paired.contains(&format!("projection_trial_{name}")),
            "{paired}"
        );
    }
    let mut pages = 0;
    for line in paired.lines() {
        if let Some((_, bill)) = line.split_once("projection bill: ") {
            println!("{bill}");
        }
        if let Some((_, lengths)) = line.split_once("paid widths: ") {
            let mut values = lengths.split_whitespace();
            let population = values.next().unwrap().parse().unwrap();
            let widths: Vec<u64> = values.map(|v| v.parse().unwrap()).collect();
            reprice(&widths, population);
            pages += 1;
        }
    }
    assert!(pages > 0, "{paired}");
    println!("{pages} page traces repriced from measured widths alone");
}
