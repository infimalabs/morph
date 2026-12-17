//! Run one unattended shift against a fixed-pool control using the same line jobs.
//! Build sibling `clock_packet` in the same profile first. See `docs/examples/README.md`.
#[path = "night/shift.rs"]
mod shift;
#[path = "support/snapshot.rs"]
pub mod snapshot;
#[path = "night/work.rs"]
mod work;

use shift::Night;
use std::{
    error::Error,
    path::{Path, PathBuf},
    process::Command,
};

fn clock(bin: &Path, mode: &str, data: &str) -> Result<String, Box<dyn Error>> {
    let reply = Command::new(bin)
        .args([mode, "golden", "64", data])
        .output()
        .map_err(|e| {
            format!(
                "cannot launch {}: {e}; first build --example clock_packet in the same profile",
                bin.display()
            )
        })?;
    if !reply.status.success() {
        return Err(String::from_utf8_lossy(&reply.stderr).into_owned().into());
    }
    Ok(String::from_utf8(reply.stdout)?.trim_end().into())
}

fn verdict(holds: bool) -> &'static str {
    if holds { "held" } else { "BROKEN" }
}

fn report(
    label: &str,
    run: &Night,
    jobs: &[work::Job],
    paths: &[PathBuf],
    bin: &Path,
    shock: bool,
) -> Result<(), Box<dyn Error>> {
    let b = &run.book;
    let m = &run.meter;
    let found = &jobs[run.found];
    println!(
        "\n{label}: requested {}, growth stage ended at tick {}; peak {} committed identities",
        run.target, run.grown_at, m.peak
    );
    println!(
        "  {} lines issued by branch {:?}: {} succeeded ({} whitespace words), {} reported failed",
        b.issued, run.sent, b.ok, b.words, b.failed
    );
    println!(
        "  audit located {}:{}; search cost {} ticks; retired to {} in {} ticks (deadline 8)",
        paths[found.file].display(),
        found.line,
        run.cost,
        run.end_size,
        run.drained
    );
    println!(
        "  {} shift ticks, {} worker-ticks incl. warming, search and drain; {:.4} successful jobs/worker-tick",
        m.ticks,
        m.worker_ticks,
        b.ok as f64 / m.worker_ticks as f64
    );

    // A fixed-order record, one 64-bit exact-duration frame per total. Each receiver process
    // sees clock/width and the label word alone, never paths, counters, or original payload.
    let sent = [
        b.issued,
        b.ok,
        b.failed,
        b.words,
        m.worker_ticks,
        m.peak,
        run.cost,
        m.ticks,
    ];
    let mut received = [0usize; 8];
    for (&value, slot) in sent.iter().zip(&mut received) {
        let word = clock(bin, "--encode", &value.to_string())?;
        *slot = clock(bin, "--decode", &word)?.parse()?;
    }
    println!(
        "  receiver [issued, succeeded, failed, words, worker-ticks, peak, search ticks, shift ticks] = {received:?}"
    );
    let exact = m.accounted && b.complete() && b.ok + b.failed == jobs.len();
    let cap = m.cap_breach.is_none();
    let on_time = run.end_size == 1 && run.drained <= 8;
    let wire = sent == received;
    println!(
        "  exactly one terminal report/line: {}; worker cap: {}; growth quota conserved: {}; no committed work revoked: {}; planted fault located: {}; retirement deadline: {}; totals recovered: {}",
        verdict(exact),
        verdict(cap),
        verdict(m.permits),
        verdict(m.retained),
        verdict(run.fault_ok),
        verdict(on_time),
        verdict(wire)
    );
    if let Some((t, n, limit)) = m.cap_breach {
        println!("  first broken cap: tick {t}, {n} committed identities for {limit} slot");
    }
    if !(exact && cap != shock && m.permits && m.retained && run.fault_ok && on_time && wire) {
        return Err("unexpected invariant verdict".into());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if paths.is_empty() {
        paths.push(PathBuf::from("examples/support/snapshot/field-records.txt"));
    }
    let files: Vec<String> = paths.iter().map(snapshot::text).collect::<Result<_, _>>()?;
    let jobs = work::load(&files)?;
    let planted = jobs.len() / 3;
    let bin = std::env::current_exe()?
        .with_file_name(format!("clock_packet{}", std::env::consts::EXE_SUFFIX));
    println!(
        "Night shift: {} UTF-8 files, {} line jobs, cap {}; one damaged receipt; same per-line draws, branch failure thresholds [5,35,75] then [65,30,5] percent",
        paths.len(),
        jobs.len(),
        shift::LIMIT
    );
    let composed = shift::run(&jobs, planted, true, false);
    let plain = shift::run(&jobs, planted, false, false);
    report("composed", &composed, &jobs, &paths, &bin, false)?;
    report(
        "fixed pool, even shares, halving, immediate retirement",
        &plain,
        &jobs,
        &paths,
        &bin,
        false,
    )?;
    println!(
        "  Startup cost: composed {} ticks vs {} for the already-provisioned pool. Retirement ticks: {} immediate vs {} paced; both met the deadline.",
        composed.grown_at, plain.grown_at, plain.drained, composed.drained
    );
    report(
        "disturbance: lower cap to one at tick 1 and freeze new spawns",
        &shift::run(&jobs, planted, true, true),
        &jobs,
        &paths,
        &bin,
        true,
    )
}
