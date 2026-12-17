use super::*;

pub(super) fn files(folders: &[String]) -> Result<(), Box<dyn Error>> {
    let (names, lines): (Vec<String>, Vec<Vec<u64>>) = load(folders)?.into_iter().unzip();
    if names.len() < 2 {
        return Err("need at least two text files with a line in them".into());
    }
    let sizes: Vec<f64> = lines
        .iter()
        .map(|file| file.iter().sum::<u64>() as f64)
        .collect();
    let total: u64 = lines.iter().flatten().sum();
    let cap = lines.iter().flatten().copied().max().unwrap_or(1);
    let burst = cap + BYTE_RATE - 1;
    println!(
        "\n{} text files, {total} bytes on disk, shares by bytes on disk. A call reads one line and",
        names.len()
    );
    println!(
        "costs its bytes, line ending included. {BYTE_RATE} bytes of allowance a tick; longest line {cap} bytes;"
    );
    println!(
        "burst cap {burst}. Without overdrawing, nothing can finish before tick {}.",
        total.div_ceil(BYTE_RATE)
    );
    for (index, name) in names.iter().enumerate() {
        println!(
            "  file {}: {name}, {} bytes in {} lines",
            index + 1,
            sizes[index],
            lines[index].len()
        );
    }
    let apart: Vec<usize> = (0..names.len()).collect();
    let together = vec![0; names.len()];
    let horizon = 100 * total.div_ceil(BYTE_RATE);
    let run = |admit, separate: bool, burst, ticks, zero| {
        let load = Load {
            weights: &sizes,
            groups: if separate { &apart } else { &together },
            calls: &|file, line| lines[file].get(line as usize).copied(),
            open: &|_, _| true,
            rate: &|_| BYTE_RATE,
            cap,
            burst,
            ticks,
        };
        simulate_with(admit, Rule::Owed(1), &load, zero)
            .ok_or("a share rounds to nothing or a balance left its range")
    };
    file_runs(run, names.len(), total, cap, burst, horizon)
}

fn file_runs(
    run: impl Fn(Admit, bool, u64, u64, Zero) -> Result<Report, &'static str>,
    files: usize,
    total: u64,
    cap: u64,
    burst: u64,
    horizon: u64,
) -> Result<(), Box<dyn Error>> {
    println!(
        "\n  {:<14}{:>9}{:>9}{:>9}{:>10}   longest wait of each file, in ticks",
        "", "finished", "excess", "tick", WINDOW
    );
    let mut reports = Vec::new();
    for (name, admit, separate) in ARRANGEMENTS {
        let report = run(admit, separate, burst, horizon, Zero::Kept)?;
        let finished = match end(&report) {
            End::Finished(tick) => tick.to_string(),
            End::CutOff(_) => "cut off".into(),
            End::Cannot => "cannot".into(),
        };
        println!(
            "  {name:<14}{finished:>9}{:>9}{:>9}{:>10}  {}",
            report.excess,
            report.tick_most,
            report.stretch_most,
            waits(&report)
        );
        reports.push((name, report));
    }
    println!(
        "  finished: the tick after which no line was left. A run is stopped at tick {horizon} at the latest;"
    );
    println!(
        "  one stopped with lines left reads cut off, and one that can never start some call reads cannot."
    );
    println!(
        "  {WINDOW}: the most read in any {WINDOW} consecutive ticks. A wait still open when a run stops is counted to there."
    );
    for (name, report) in reports.iter().filter(|(_, report)| report.ticks < WINDOW) {
        println!(
            "  {name} ran {} ticks: its figure under {WINDOW} is for that shorter stretch.",
            report.ticks
        );
    }

    let half = total.div_ceil(BYTE_RATE) / 2;
    println!("\nthe same files under reserve with one setting changed, to tell the endings apart:");
    for (label, burst, ticks) in [
        (format!("stopped at tick {half}"), burst, half),
        (format!("burst cap {}", cap - 1), cap - 1, horizon),
    ] {
        let report = run(Admit::Reserve, false, burst, ticks, Zero::Kept)?;
        println!("  {label:<20}{}", verdict(&report, total));
    }
    print_stretches(&reports);

    println!(
        "\na finished file keeps its balance in every table here. Beside it, the same lines with that"
    );
    println!(
        "balance handed on to the files still reading. Proved with the balance kept, for the three"
    );
    println!(
        "arrangements with one allowance: no file is ever more than {:.1} bytes behind or ahead.",
        pauses::limit(files, cap, 1) as f64 / 2.0
    );
    pauses::head("bytes");
    for (name, admit, separate) in ARRANGEMENTS {
        pauses::compare(name, |zero| run(admit, separate, burst, horizon, zero).ok())
            .ok_or("a share rounds to nothing or a balance left its range")?;
    }
    Ok(())
}

fn print_stretches(reports: &[(&str, Report)]) {
    println!(
        "\nbytes read in each complete stretch of {WINDOW} ticks from the start, in which {} arrive. A run that",
        WINDOW * BYTE_RATE
    );
    println!("ends inside a stretch has that shorter last stretch on a line of its own:");
    for (name, report) in reports {
        let (whole, last) = stretches(report);
        for (line, part) in whole.chunks(13).enumerate() {
            let cells: String = part.iter().map(|bytes| format!("{bytes:>7}")).collect();
            println!("  {:<14}{cells}", if line == 0 { name } else { "" });
        }
        if let Some((bytes, ticks)) = last {
            println!(
                "  {:<14}{bytes:>7} in a last stretch of {ticks} tick{}, in which {} arrive",
                if whole.is_empty() { name } else { "" },
                if ticks == 1 { "" } else { "s" },
                ticks * BYTE_RATE
            );
        }
    }
}
