use super::*;
use std::io::{BufRead, BufReader, Cursor};

pub(super) const DEMO: &str = "\
job 1 B 5
job 2 B 7
job 3 A 3
resize 1 1
restart 2
done 1 1
resize 1 0
job 4 B 2
done 2 1
done 2 1
done 2 2
resize 2 2
done 2 4
done 2 3
job 5 B 4
job 6 B 6
";

fn number<T: std::str::FromStr>(text: &str) -> Result<T, &'static str> {
    text.parse().map_err(|_| "expected unsigned integer")
}

fn parse(line: &str) -> Result<Option<Event>, &'static str> {
    let mut words = line.split('#').next().unwrap().split_whitespace();
    let Some(op) = words.next() else {
        return Ok(None);
    };
    let arg = words.next().ok_or("missing argument")?;
    if op == "restart" && words.clone().next().is_none() {
        return Ok(Some(Event::Restart(number(arg)?)));
    }
    let other = words.next().ok_or("missing argument")?;
    let event = match op {
        "job" => {
            let crew = match other {
                "A" => Crew::A,
                "B" => Crew::B,
                _ => return Err("expected crew A or B"),
            };
            let units = number(words.next().ok_or("missing work units")?)?;
            Event::Job(number(arg)?, crew, units)
        }
        "resize" => Event::Resize(number(arg)?, number(other)?),
        "done" => Event::Done(number(arg)?, number(other)?),
        _ => return Err("expected job, resize, done or restart"),
    };
    if words.next().is_some() {
        return Err("trailing arguments");
    }
    Ok(Some(event))
}

pub(super) fn read(input: impl BufRead) -> io::Result<Vec<Event>> {
    let mut events = Vec::new();
    for (row, line) in input.lines().enumerate() {
        if let Some(event) = parse(&line?).map_err(|e| {
            io::Error::new(io::ErrorKind::InvalidData, format!("line {}: {e}", row + 1))
        })? {
            events.push(event);
        }
    }
    Ok(events)
}

fn replay(events: &[Event], policy: Policy) {
    println!("{policy:?}: opening {OPENING:?}, crews A,B, epoch {FIRST_EPOCH}");
    let mut desk = Desk::new(policy);
    for (now, event) in events.iter().copied().enumerate() {
        println!("  {now}: {event:?}");
        desk = desk.step(now, event, |note| println!("    {note:?}"));
        println!(
            "    installed {:?}; next A,B {:?}",
            desk.saved.installed,
            desk.next()
        );
    }
    let bill = &desk.saved.totals;
    println!(
        "{policy:?} bill: owner changes={} slot starts={} slot stops={} job starts={} job completions={} completed units={} start wait={} resize wait={}",
        bill.moved,
        bill.added,
        bill.retired,
        bill.starts,
        bill.completed,
        bill.units,
        bill.job_wait,
        bill.resize_wait,
    );
    for job in desk.saved.jobs.iter().filter(|job| job.work != Work::Done) {
        println!(
            "    remaining {} {:?} {} units {:?}",
            job.id, job.crew, job.units, job.work
        );
    }
}

pub(super) fn run(path: Option<&Path>) -> io::Result<()> {
    let events = match path {
        Some(path) => read(BufReader::new(std::fs::File::open(path)?))?,
        None => read(Cursor::new(DEMO))?,
    };
    println!("Frozen opening queries (not installed):");
    for event in &events {
        if let Event::Resize(_, total) = *event {
            println!("  supply={total} -> {:?}", frozen(total));
        }
    }
    replay(&events, Policy::Install);
    replay(&events, Policy::Drain);
    Ok(())
}
