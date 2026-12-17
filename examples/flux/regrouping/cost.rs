//! One capture, then independent late pair queries on warm local files.
use std::fs;
use std::hint::black_box;
use std::io;
use std::path::Path;
use std::time::Instant;

use super::capture::{self, Archive, Layout, MINUTES, PAIRS, invalid};
use super::{BANDS, Ladder, Measure, Rung, audit, query};

// Two sweep algorithms share the same Gram capture. Conversely direct and
// Gram-derived pooled totals produce the same bytes and share a query timing.
const CAPTURES: [Layout; 4] = [
    Layout::Gram,
    Layout::SixPairs,
    Layout::GramToSix,
    Layout::Pair01,
];
const NAMES: [&str; 5] = [
    "packed Gram",
    "conditional Gram",
    "six pooled",
    "Gram to six",
    "known pair 0+1",
];
const CAPTURE: [usize; 5] = [0, 0, 1, 2, 3];
const READER: [usize; 5] = [0, 1, 2, 2, 3];
const BATCHES: usize = 8;
type Times = [f64; BATCHES];
type Answers = [Option<u64>; BANDS];

#[derive(Clone, Copy)]
enum Reader {
    Packed,
    Conditional,
    Pooled,
    Known,
}
const READERS: [Reader; 4] = [
    Reader::Packed,
    Reader::Conditional,
    Reader::Pooled,
    Reader::Known,
];

impl Reader {
    fn sweep(
        self,
        path: &Path,
        mut visit: impl FnMut(usize, usize, Answers, usize) -> io::Result<()>,
    ) -> io::Result<()> {
        let layout = match self {
            Self::Packed | Self::Conditional => Layout::Gram,
            Self::Pooled => Layout::SixPairs,
            Self::Known => Layout::Pair01,
        };
        let mut file = Archive::open_layout(path, &[layout])?;
        let pairs = if matches!(self, Self::Known) {
            1
        } else {
            PAIRS.len()
        };
        for w in 0..file.windows {
            for (p, &(i, j)) in PAIRS[..pairs].iter().enumerate() {
                if matches!(self, Self::Conditional) {
                    let menu = query(&mut file, w, p)?;
                    let fetched = menu.iter().any(|r| matches!(r, Rung::Cross(_)));
                    visit(w, p, menu.map(Rung::workers), 4 + usize::from(fetched))?;
                    continue;
                }
                let (total, fields) = if matches!(self, Self::Packed) {
                    let bytes = file.read::<160>(w, 0)?;
                    let word =
                        |k: usize| u128::from_le_bytes(bytes[k * 16..][..16].try_into().unwrap());
                    (capture::pooled(word(i), word(j), word(4 + p))?, 10)
                } else {
                    (u128::from_le_bytes(file.read(w, p)?), 1)
                };
                let menu = Ladder::Proportions
                    .multiples()
                    .map(|r| Measure::checked_rms_workers(total, MINUTES as u128, r));
                visit(w, p, menu, fields)?;
            }
        }
        Ok(())
    }
}

fn median(mut samples: Times) -> f64 {
    samples.sort_unstable_by(f64::total_cmp);
    (samples[BATCHES / 2 - 1] + samples[BATCHES / 2]) / 2.
}

fn elapsed(f: impl FnOnce() -> io::Result<()>) -> io::Result<f64> {
    let start = Instant::now();
    f()?;
    Ok(start.elapsed().as_secs_f64() * 1e6)
}

fn compare(dir: &Path, source: Option<&Path>) -> io::Result<()> {
    let paths = ["gram", "six", "derived", "one"].map(|name| dir.join(name));
    for (path, layout) in paths.iter().zip(CAPTURES) {
        capture::seal(path, source, layout)?;
    }
    let mut full = Archive::open(&paths[0])?;
    println!(
        "Source: {}. Untimed verification against pooled raw minutes:",
        full.source
    );
    let mut reference = Vec::with_capacity(full.windows * PAIRS.len());
    audit(&mut full, source, |menu| reference.push(menu))?;
    let mut fields = [0u64; 5];
    let mut sizes = [0; 5];
    for k in 0..5 {
        let path = &paths[CAPTURE[k]];
        sizes[k] = fs::metadata(path)?.len();
        let mut menus = 0;
        READERS[READER[k]].sweep(path, |w, p, menu, n| {
            let expected = reference
                .get(w * PAIRS.len() + p)
                .ok_or_else(|| invalid("extra sealed window"))?;
            for (r, (&want, got)) in expected.iter().zip(menu).enumerate() {
                if got != Some(want) {
                    return Err(invalid(format!(
                        "{}: raw mismatch at window {w}, pair {:?}, rung {r}",
                        NAMES[k], PAIRS[p]
                    )));
                }
            }
            menus += 1;
            fields[k] += n as u64;
            Ok(())
        })?;
        if menus
            != if k == 4 {
                full.windows
            } else {
                reference.len()
            }
        {
            return Err(invalid("incomplete query sweep"));
        }
    }

    let mut captures = [[0.; BATCHES]; 4];
    let mut queries = [[0.; BATCHES]; 4];
    let output = dir.join("timed-capture");
    for b in 0..BATCHES {
        // Rotate the first layout in both phases. Timed readers reopen the
        // immutable files that passed parity, not the transient capture copy.
        for j in 0..4 {
            let i = (b + j) % 4;
            captures[i][b] = elapsed(|| capture::seal(&output, source, CAPTURES[i]))?;
            fs::remove_file(&output)?;
        }
        for j in 0..4 {
            let i = (b + j) % 4;
            let path = &paths[[0, 0, 1, 3][i]];
            queries[i][b] = elapsed(|| {
                READERS[i].sweep(path, |_, _, menu, _| {
                    black_box(menu);
                    Ok(())
                })
            })?;
        }
    }
    report(&captures, &queries, fields, sizes, full.windows);
    Ok(())
}

fn report(c: &[Times; 4], q: &[Times; 4], fields: [u64; 5], sizes: [u64; 5], windows: usize) {
    println!(
        "{}-{}, {} build, {BATCHES} rotated batches; median elapsed microseconds. One sweep = {} independent window/pair lookups, five rungs each (known pair: {windows} lookups).",
        std::env::consts::OS,
        std::env::consts::ARCH,
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
        windows * PAIRS.len()
    );
    println!(
        "Capture includes reading minutes, computing summaries, creating/flushing/closing a new local file; no fsync. Sweep includes one header/label read and open/close. No remote tier or fallback. Payload fields/bytes are file requests, not physical I/O."
    );
    println!(
        "layout | retained bytes incl. header | payload fields / bytes requested per sweep | capture us | sweep us | capture + one sweep us"
    );
    let totals: [f64; 5] = std::array::from_fn(|k| {
        let cap = c[CAPTURE[k]];
        let scan = q[READER[k]];
        let total = median(std::array::from_fn(|b| cap[b] + scan[b]));
        println!(
            "{} | {} | {} / {} | {:.2} | {:.2} | {:.2}",
            NAMES[k],
            sizes[k],
            fields[k],
            fields[k] * 16,
            median(cap),
            median(scan),
            total
        );
        total
    });
    let best = (0..4)
        .min_by(|&a, &b| totals[a].total_cmp(&totals[b]))
        .unwrap();
    println!(
        "Lowest measured time for one capture + one sweep, equal rights: {}. Known pair cannot answer later regroupings. Storage bytes not converted into time.",
        NAMES[best]
    );
    // Only call a positive crossing supported if the paired differences have
    // opposite directions consistently; otherwise do not extrapolate noise.
    for other in (0..4).filter(|&k| k != best) {
        let delta_c: Times = std::array::from_fn(|b| c[CAPTURE[best]][b] - c[CAPTURE[other]][b]);
        let delta_q: Times = std::array::from_fn(|b| q[READER[best]][b] - q[READER[other]][b]);
        let less = |d: Times| d.iter().all(|v| *v < 0.);
        let more = |d: Times| d.iter().all(|v| *v > 0.);
        if (less(delta_c) && more(delta_q)) || (more(delta_c) && less(delta_q)) {
            let crossings: Times = std::array::from_fn(|b| -delta_c[b] / delta_q[b]);
            let above = if less(delta_q) { best } else { other };
            println!(
                "{} vs {}: estimated crossing {:.2} full sweeps per capture (median paired); {} cheaper above.",
                NAMES[best],
                NAMES[other],
                median(crossings),
                NAMES[above]
            );
        } else {
            println!(
                "{} vs {}: no positive query-volume crossing supported across batches.",
                NAMES[best], NAMES[other]
            );
        }
    }
}

pub(super) fn print(source: Option<&Path>) -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("morph-regroup-cost-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let result = compare(&dir, source);
    result.and(fs::remove_dir_all(dir))
}
