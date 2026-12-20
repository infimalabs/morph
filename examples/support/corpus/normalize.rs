//! Reduce verified upstream objects to the bytes read by the replays.
#[path = "motion.rs"]
mod motion;

use crate::cache::{
    derived, invalid,
    manifest::{Object, SEATTLE_MONTHS, Source},
};
use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, BufWriter, Read, Write},
    path::Path,
    process::{Command, Stdio},
};

const WEEK: usize = 7 * 24 * 60;
const DAY: usize = 24 * 60;

fn decoded<T>(
    mut command: Command,
    read: impl FnOnce(BufReader<std::process::ChildStdout>) -> io::Result<T>,
) -> io::Result<T> {
    let mut child = command.stdout(Stdio::piped()).spawn()?;
    let result = read(BufReader::new(child.stdout.take().unwrap()));
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    let value = result?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "archive decoder exited with {status}"
        )));
    }
    Ok(value)
}

fn gzip(path: &Path) -> Command {
    let mut command = Command::new("gzip");
    command.arg("-dc").arg(path);
    command
}

fn unzip(path: &Path, member: &str) -> Command {
    let mut command = Command::new("unzip");
    command.arg("-p").arg(path).arg(member);
    command
}

fn output(dir: &Path, name: &str) -> io::Result<BufWriter<File>> {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap())?;
    Ok(BufWriter::new(File::create_new(path)?))
}

fn write_counts(dir: &Path, name: &str, header: &str, counts: &[u32]) -> io::Result<()> {
    let mut out = output(dir, name)?;
    out.write_all(header.as_bytes())?;
    for count in counts {
        writeln!(out, "{count}")?;
    }
    out.flush()
}

fn int<T: std::str::FromStr>(s: &str) -> io::Result<T> {
    s.parse()
        .map_err(|_| invalid(format!("invalid count or time: {s}")))
}

fn trace(reader: impl BufRead, counts: &mut [[u32; 4]]) -> io::Result<()> {
    const START: u64 = 7_800_000_000;
    for line in reader.lines() {
        let line = line?;
        let mut fields = line.split(',');
        let (Some(time), Some(missing), Some("0")) = (fields.next(), fields.next(), fields.nth(1))
        else {
            continue;
        };
        if !missing.is_empty() {
            continue;
        }
        let time: u64 = int(time)?;
        if let Some(minute) = time.checked_sub(START).map(|time| time / 60_000_000)
            && minute < counts.len() as u64
        {
            let class: usize = int(fields
                .nth(1)
                .ok_or_else(|| invalid("missing scheduling class"))?)?;
            *counts[minute as usize]
                .get_mut(class)
                .ok_or_else(|| invalid("invalid scheduling class"))? += 1;
        }
    }
    Ok(())
}

fn minute(hour: &str, minute: &str) -> io::Result<usize> {
    let (hour, minute): (usize, usize) = (int(hour)?, int(minute)?);
    if hour >= 24 || minute >= 60 {
        return Err(invalid("invalid time of day"));
    }
    Ok(hour * 60 + minute)
}

fn helios(reader: impl BufRead, counts: &mut [u32]) -> io::Result<()> {
    let mut lines = reader.lines();
    if lines
        .next()
        .transpose()?
        .as_deref()
        .and_then(|line| line.split(',').nth(7))
        != Some("submit_time")
    {
        return Err(invalid("Helios submission timestamp column is missing"));
    }
    for line in lines {
        let line = line?;
        let time = line
            .split(',')
            .nth(7)
            .ok_or_else(|| invalid("missing Helios submit_time"))?;
        if ("2020-04-06 00:00:00".."2020-04-13 00:00:00").contains(&time) {
            let day: usize = int(&time[8..10])?;
            counts[(day - 6) * DAY + minute(&time[11..13], &time[14..16])?] += 1;
        }
    }
    Ok(())
}

fn nasa(
    mut reader: impl BufRead,
    month: &[u8],
    first_day: usize,
    counts: &mut [u32],
) -> io::Result<()> {
    let mut line = Vec::new();
    while reader.read_until(b'\n', &mut line)? != 0 {
        if let Some(open) = line.iter().position(|&byte| byte == b'[')
            && let Some(time) = line.get(open + 1..open + 28)
            && &time[2..12] == month
            && &time[20..] == b" -0400]"
        {
            let digits = |part| std::str::from_utf8(part).map_err(io::Error::other);
            let day: usize = int(digits(&time[..2])?)?;
            if let Some(day) = day.checked_sub(first_day)
                && day < counts.len() / DAY
            {
                counts[day * DAY + minute(digits(&time[12..14])?, digits(&time[15..17])?)?] += 1;
            }
        }
        line.clear();
    }
    Ok(())
}

fn seattle(reader: impl BufRead, month: &str, mut out: impl Write) -> io::Result<()> {
    let prefix = format!("2024-{month}-");
    let mut next = 0;
    let mut lines = reader.lines();
    if lines.next().transpose()?.as_deref()
        != Some(r#""date","fremont_bridge","fremont_bridge_nb","fremont_bridge_sb""#)
    {
        return Err(invalid("Seattle count columns are missing"));
    }
    for line in lines {
        let line = line?;
        let mut fields = line.split(',').map(|field| field.trim_matches('"'));
        let [Some(time), Some(count), Some(north), Some(south), None] =
            std::array::from_fn(|_| fields.next())
        else {
            return Err(invalid("invalid Seattle count row"));
        };
        let time = time
            .strip_prefix(&prefix)
            .filter(|time| time.len() == 15 && &time[5..] == ":00:00.000")
            .ok_or_else(|| {
                invalid("Seattle timestamp is not a local hour in the requested month")
            })?;
        let day: usize = int(&time[..2])?;
        let hour: usize = int(&time[3..5])?;
        if !(1..=21).contains(&day) || hour >= 24 {
            return Err(invalid("Seattle timestamp outside the requested window"));
        }
        let slot = (day - 1) * 24 + hour;
        if slot < next {
            return Err(invalid("duplicate or out-of-order Seattle hour"));
        }
        for _ in next..slot {
            writeln!(out, "?")?;
        }
        if count.is_empty() {
            writeln!(out, "?")?;
        } else {
            let count: u64 = int(count)?;
            if !north.is_empty()
                && !south.is_empty()
                && int::<u64>(north)?.checked_add(int(south)?) != Some(count)
            {
                return Err(invalid("Seattle directional counts do not match the total"));
            }
            writeln!(out, "{count}")?;
        }
        next = slot + 1;
    }
    for _ in next..504 {
        writeln!(out, "?")?;
    }
    out.flush()
}

pub(super) fn run(dir: &Path, source: Source, objects: &[Object]) -> io::Result<()> {
    let files = derived::outputs(source);
    match source {
        Source::Trace => {
            let mut counts = vec![[0; 4]; WEEK];
            for object in objects {
                decoded(gzip(&dir.join(&object.file)), |read| {
                    trace(read, &mut counts)
                })?;
            }
            let mut out = output(dir, files[0].0)?;
            out.write_all(TRACE_HEADER.as_bytes())?;
            for [a, b, c, d] in counts {
                writeln!(out, "{a} {b} {c} {d}")?;
            }
            out.flush()?;
        }
        Source::Helios => {
            let mut counts = vec![0; WEEK];
            decoded(
                unzip(&dir.join(&objects[0].file), "data/Earth/cluster_log.csv"),
                |read| helios(read, &mut counts),
            )?;
            write_counts(dir, files[0].0, HELIOS_HEADER, &counts)?;
        }
        Source::Nasa => {
            for (index, (month, first, weeks)) in [
                (b"/Jul/1995:", 1, &files[..2]),
                (b"/Aug/1995:", 5, &files[2..]),
            ]
            .into_iter()
            .enumerate()
            {
                let mut counts = vec![0; WEEK * weeks.len()];
                decoded(gzip(&dir.join(&objects[index].file)), |read| {
                    nasa(read, month, first, &mut counts)
                })?;
                for ((file, ..), counts) in weeks.iter().zip(counts.chunks_exact(WEEK)) {
                    write_counts(dir, file, "", counts)?;
                }
            }
        }
        Source::Seattle => {
            for ((object, month), &(file, ..)) in objects.iter().zip(SEATTLE_MONTHS).zip(files) {
                seattle(
                    BufReader::new(File::open(dir.join(&object.file))?),
                    month,
                    output(dir, file)?,
                )?;
            }
        }
        Source::Motion => {
            let zip = dir.join(&objects[0].file);
            for &(file, ..) in files {
                let member = format!("S01/Mocap/{}.c3d", file.trim_end_matches(".txt"));
                let bytes = decoded(unzip(&zip, &member), |mut read| {
                    let mut bytes = Vec::new();
                    read.read_to_end(&mut bytes)?;
                    Ok(bytes)
                })?;
                motion::write(&bytes, output(dir, file)?)?;
            }
        }
        _ => {}
    }
    Ok(())
}

const TRACE_HEADER: &str = "\
# Job submissions per minute in a public trace of a Google compute cluster, by scheduling class.
# Source: clusterdata-2011-2, John Wilkes and Charles Reiss, Google; made available under CC-BY 4.0.
# https://github.com/google/cluster-data/blob/HEAD/ClusterData2011_2.md
# Reduced from job_events/part-00001-of-00500.csv.gz to part-00122-of-00500.csv.gz of the bucket
# clusterdata-2011-2. Counted: rows whose event type is 0 (SUBMIT) and whose missing-info field is
# empty. Row m counts those with a trace timestamp from 7800 + 60 m seconds up to but not including
# 7800 + 60 (m + 1) seconds: the 10,080 minutes, seven days, from 21:00 EDT on Sunday 1 May 2011.
# Columns are scheduling classes 0, 1, 2 and 3. 150,331 rows are counted in all. Nothing else of
# the trace is used.
";
const HELIOS_HEADER: &str = "\
# SenseTime Helios Earth job trace, reduced to all submitted jobs per minute.
# S-Lab-System-Group/HeliosData @ 159f0caeec16600b9b6017862952a36aae01c43f
# https://github.com/S-Lab-System-Group/HeliosData ; https://doi.org/10.1145/3458817.3476223
# CC BY 4.0: https://creativecommons.org/licenses/by/4.0/
# [2020-04-06 00:00, 2020-04-13 00:00), source wall clock, UTC offset unspecified.
# One Earth cluster_log.csv row per submit_time, all states, GPUs and CPUs; empty bins are zero.
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_submissions_preserve_minute_edges_and_classes() {
        let rows = b"7799999999,,1,0,user,3,,\n7800000000,,2,0,user,1,,\n7859999999,,3,0,user,1,,\n7860000000,,4,0,user,3,,\n7860000001,1,5,0,user,1,,\n7860000002,,6,1,user,2,,\n7920000000,,7,0,user,0,,\n";
        let mut counts = [[0; 4]; 2];
        trace(&rows[..], &mut counts).unwrap();
        assert_eq!(counts, [[0, 2, 0, 0], [0, 0, 0, 1]]);
    }

    #[test]
    fn nasa_counts_requests_at_the_week_boundary_not_status_or_timezone_changes() {
        let rows = b"host - - [07/Jul/1995:23:59:59 -0400] \"GET /\" 200 0\n\
                     host - - [08/Jul/1995:00:00:03 -0400] \"GET /\" 404 0\n\
                     malformed\n\
                     host - - [08/Jul/1995:00:00:03 -0500] \"GET /\" 404 0\n";
        let mut counts = [0; DAY * 2];
        nasa(&rows[..], b"/Jul/1995:", 7, &mut counts).unwrap();
        assert_eq!(counts[DAY - 1..=DAY], [1, 1]);
        assert_eq!(counts.iter().sum::<u32>(), 2);
    }

    #[test]
    fn seattle_keeps_zero_distinct_from_an_unrecorded_hour() {
        let rows = b"\"date\",\"fremont_bridge\",\"fremont_bridge_nb\",\"fremont_bridge_sb\"\n\
                     \"2024-01-01T01:00:00.000\",\"0\",\"0\",\"0\"\n\
                     \"2024-01-01T02:00:00.000\",\"\",\"\",\"\"\n\
                     \"2024-01-01T03:00:00.000\",\"7\",\"3\",\"4\"\n";
        let mut out = Vec::new();
        seattle(&rows[..], "01", &mut out).unwrap();
        let out = std::str::from_utf8(&out).unwrap();
        assert_eq!(
            out.lines().take(5).collect::<Vec<_>>(),
            ["?", "0", "?", "7", "?"]
        );
        assert_eq!(out.lines().count(), 504);
        let mismatch = std::str::from_utf8(rows)
            .unwrap()
            .replace("\"3\",\"4\"", "\"3\",\"3\"");
        assert!(seattle(mismatch.as_bytes(), "01", io::sink()).is_err());
    }
}
