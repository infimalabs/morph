//! Replay causal replacement of missing CMU ARCTIC speech.
#[path = "../support/corpus/acquire.rs"]
mod acquire;
#[path = "../support/corpus.rs"]
#[allow(dead_code)] // This consumer only needs the Arctic manifest and digest.
mod cache;
mod corpus;
#[path = "../support/mt19937.rs"]
mod mt19937;
mod pitch;

use cache::manifest::{ARCTIC, Manifest, PER_SPEAKER};
use corpus::Clip;
use mt19937::Random;
use pitch::{BURST, Bank, FRAME, HISTORY, History, errors, identical_prefix};
use std::{
    ffi::OsString,
    hint::black_box,
    io::{self, Write},
    ops::Range,
    path::{Path, PathBuf},
    process::ExitCode,
    time::Instant,
};

fn received(start: usize, previous_end: usize) -> Option<Range<usize>> {
    let first = start.checked_sub(HISTORY)?;
    (first >= previous_end).then(|| first * FRAME..start * FRAME)
}

struct Loss<'a> {
    history: &'a History,
    missing: Range<usize>,
    clip: &'a Clip,
}

fn losses(clips: &[Clip]) -> impl Iterator<Item = Loss<'_>> {
    clips.iter().flat_map(|clip| {
        let mut rng = Random::integer(8603 + clip.utt as i64);
        let start = 3 + rng.below(4) as usize;
        let mut previous_end = 0;
        (start..)
            .step_by(BURST + HISTORY)
            .take_while(move |&s| s + BURST <= clip.samples.len() / FRAME)
            .map(move |s| {
                let h = received(s, previous_end).expect("history overlaps a previous erasure");
                previous_end = s + [1, BURST][rng.below(2) as usize];
                Loss {
                    history: clip.samples[h].try_into().unwrap(),
                    missing: s * FRAME..previous_end * FRAME,
                    clip,
                }
            })
    })
}

fn fit(bank: &Bank, clips: &[Clip]) -> (usize, [f64; 3]) {
    let mut costs = [[0.0; 21]; 3];
    let mut count = 0;
    for loss in losses(clips) {
        let choice = bank.predict(loss.history);
        let err = errors(&loss.clip.samples[loss.missing], &choice);
        for (row, score) in costs.iter_mut().zip(choice.scores) {
            for (i, cost) in row.iter_mut().enumerate() {
                *cost += err[usize::from(score < i as f64 / 20.0)];
            }
        }
        count += 1;
    }
    (
        count,
        costs.map(|row| {
            row.iter()
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(b.1))
                .unwrap()
                .0 as f64
                / 20.0
        }),
    )
}

#[derive(Default)]
struct Cell {
    losses: usize,
    error: [f64; 5],
}

fn report(clips: &[Clip], measured: bool, digest: &str, mut out: impl Write) -> io::Result<()> {
    let bank = Bank::new();
    let (tune, test) = clips.split_at(2 * PER_SPEAKER);
    let (trained, thresholds) = fit(&bank, tune);
    let mut cells: [[Cell; 3]; 2] = Default::default();
    let mut repeat = [0; 5];
    let mut times = Vec::new();
    for loss in losses(test) {
        let tick = measured.then(Instant::now);
        let choice = bank.predict(loss.history);
        let [p, d, r] = std::array::from_fn(|i| usize::from(choice.scores[i] < thresholds[i]));
        let actions = [0, 1, p, d, r];
        // Deliver five first-frame views to the replay sink before inspecting any scorer data.
        black_box(actions.map(|a| &choice.candidates[a][..FRAME]));
        if let Some(tick) = tick {
            times.push(tick.elapsed().as_nanos() as u64);
        }
        let class = loss.clip.group(loss.missing.start, loss.missing.end);
        let cell = &mut cells[usize::from(loss.missing.len() == BURST * FRAME)][class];
        cell.losses += 1;
        let err = errors(&loss.clip.samples[loss.missing], &choice);
        for (i, a) in actions.into_iter().enumerate() {
            repeat[i] += usize::from(a == 0);
            cell.error[i] += err[a];
        }
    }
    let n: usize = cells.iter().flatten().map(|cell| cell.losses).sum();
    writeln!(out, "corpus sha256 (ordered WAV/LAB digests): {digest}")?;
    writeln!(
        out,
        "tune losses={trained} held-out losses={n} thresholds={thresholds:?}"
    )?;
    writeln!(
        out,
        "repeat choices: {} {} {} {} {}",
        repeat[0], repeat[1], repeat[2], repeat[3], repeat[4]
    )?;
    writeln!(
        out,
        "frames; class; losses; MSE in 1e-3 of squared full scale: repeat fade pitch dyadic plastic"
    )?;
    for (frames, row) in [1, BURST].into_iter().zip(cells) {
        for (name, cell) in ["continuation", "consonant onset", "other"]
            .into_iter()
            .zip(row)
        {
            assert!(cell.losses > 0);
            let [a, b, c, d, e] = cell
                .error
                .map(|s| 1000.0 * s / (cell.losses * frames * FRAME) as f64);
            writeln!(
                out,
                "{frames}; {name}; {}; {a:.6} {b:.6} {c:.6} {d:.6} {e:.6}",
                cell.losses
            )?;
        }
    }
    if measured {
        times.sort_unstable();
        // Exclusive 19th ventile (1-based rank), as in the original report.
        let rank = 19 * (n + 1);
        let i = rank / 20 - 1;
        let p95 = times[i] as f64 + (rank % 20) as f64 / 20.0 * (times[i + 1] - times[i]) as f64;
        let misses = times.iter().filter(|&&ns| ns > 20_000_000).count();
        writeln!(
            out,
            "shared compute p95={:.3} ms; over 20 ms: {misses}/{n}",
            p95 / 1e6
        )?;
    }
    writeln!(
        out,
        "identical-prefix worst-case MSE lower bound={:.8}",
        identical_prefix(&bank)
    )
}

fn replay(
    args: &[OsString],
    manifest: Manifest,
    sync: impl FnOnce(&Path, Manifest) -> io::Result<PathBuf>,
    out: impl Write,
) -> ExitCode {
    let (args, measured) = match args.split_last() {
        Some((flag, rest)) if flag == "--untimed" => (rest, false),
        _ => (args, true),
    };
    let result = match args {
        [flag, dir] if flag == "--cache" => corpus::load(Path::new(dir), manifest.sha256),
        [flag, root] if flag == "--fetch" => sync(Path::new(root), manifest)
            .map_err(|e| e.to_string())
            .and_then(|dir| corpus::load(&dir, manifest.sha256)),
        _ => {
            eprintln!("usage: conceal (--cache DIR | --fetch ROOT) [--untimed]");
            return ExitCode::from(2);
        }
    };
    match result
        .and_then(|clips| report(&clips, measured, manifest.sha256, out).map_err(|e| e.to_string()))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    replay(&args, ARCTIC, acquire::sync, io::stdout().lock())
}

#[cfg(test)]
mod admission;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erasures_exclude_their_last_frame_from_the_next_history() {
        let start = 3;
        let end = start + BURST;
        assert_eq!(received(start + 4, end), None);
        assert_eq!(
            received(start + 5, end),
            Some(end * FRAME..(start + 5) * FRAME)
        );
        assert_eq!(received(1, 0), None);
    }

    #[test]
    fn equally_possible_continuations_bound_every_causal_choice() {
        assert_eq!(
            format!("{:.8}", identical_prefix(&Bank::new())),
            "0.01017720"
        );
    }
}
