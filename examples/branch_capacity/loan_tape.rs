use super::*;

pub(super) const DEMO: &str = "\
return 5 4
1 1 B 1 ? ? 5 0
2 2 A 3 2 1 2 1
2 3 A 2 1 0 1 0
2 4 B 1 ? ? 1 0
3 5 A 4 2 1 2 1
";

pub(super) struct Offer {
    pub release: usize,
    pub id: u64,
    pub crew: Crew,
    pub units: u32,
    pub bounds: Bounds,
    pub busy: usize,
    pub lag: usize,
}

pub(super) struct Tape {
    pub deadline: usize,
    pub cap: u64,
    pub jobs: Vec<Offer>,
}

const MAX_JOBS: usize = 64;

fn tick(word: &str) -> Result<usize, &'static str> {
    word.parse::<u8>()
        .map(usize::from)
        .map_err(|_| "expected tick in 0..=255")
}

fn bound(word: &str) -> Result<Option<usize>, &'static str> {
    (word != "?").then(|| tick(word)).transpose()
}

pub(super) fn parse(text: &str) -> Result<Tape, &'static str> {
    let mut rows = text
        .lines()
        .map(|s| s.split('#').next().unwrap().trim())
        .filter(|s| !s.is_empty());
    let mut header = rows.next().unwrap_or_default().split_whitespace();
    let (Some("return"), Some(date), Some(cap), None) =
        (header.next(), header.next(), header.next(), header.next())
    else {
        return Err("expected return DEADLINE CAP");
    };
    let deadline = tick(date)?;
    let cap = cap.parse().map_err(|_| "invalid cap")?;
    if deadline <= PEAK || !(2..=LIMIT).contains(&cap) {
        return Err("return at tick 3 or later; cap 2..=4");
    }
    let mut jobs = Vec::<Offer>::new();
    for line in rows {
        let mut fields = line.split_whitespace();
        let [
            Some(release),
            Some(id),
            Some(crew),
            Some(units),
            Some(b),
            Some(l),
            Some(actual),
            Some(delay),
            None,
        ] = std::array::from_fn(|_| fields.next())
        else {
            return Err("expected TICK ID A|B UNITS BUSY_BOUND ACK_BOUND BUSY ACK_LAG");
        };
        let release = tick(release)?;
        let id = id.parse().map_err(|_| "invalid job ID")?;
        let units = units.parse().map_err(|_| "invalid work units")?;
        let crew = match crew {
            "A" => Crew::A,
            "B" => Crew::B,
            _ => return Err("expected crew A or B"),
        };
        if jobs.len() == MAX_JOBS
            || release == 0
            || (release < PEAK && crew == Crew::A)
            || jobs
                .last()
                .is_some_and(|j| j.release > release || j.id >= id)
        {
            return Err(
                "at most 64 ordered releases from tick 1 (A from 2), IDs strictly increasing",
            );
        }
        let bounds = Bounds {
            busy: bound(b)?,
            lag: bound(l)?,
        };
        let busy = tick(actual)?;
        if units == 0 || busy == 0 || bounds.busy == Some(0) {
            return Err("units, service and declared busy limit must be positive");
        }
        jobs.push(Offer {
            release,
            id,
            crew,
            units,
            bounds,
            busy,
            lag: tick(delay)?,
        });
    }
    Ok(Tape {
        deadline,
        cap,
        jobs,
    })
}

fn report(tape: &Tape, rule: Rule, out: &Outcome) {
    let [issues, retired, transfers] = out.changes;
    println!(
        "{rule:?} return={:?} committed={} wait={} loan_ticks={} issues={issues} retirements={retired} transfers={transfers} checks={} drain={} bill={}",
        out.returned,
        out.committed,
        out.wait,
        out.loan_ticks,
        out.checks,
        out.drain,
        out.cost(tape)
    );
    for (j, s) in tape.jobs.iter().zip(&out.jobs) {
        print!(
            "  {} {:?} units={} release={} bounds={:?}",
            j.id, j.crew, j.units, j.release, j.bounds
        );
        if let Some(start) = s.start {
            let breached = j.bounds.busy.is_some_and(|b| j.busy > b)
                || j.bounds.lag.is_some_and(|l| j.lag > l);
            println!(
                " start={start} finish={} ack={} breach={breached}",
                start + j.busy,
                s.ack.unwrap()
            );
        } else {
            println!(" unstarted");
        }
    }
}

pub(super) fn run(text: &str) -> io::Result<()> {
    let tape = parse(text).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    println!(
        "(1,1) at tick 1; request peak at {PEAK}, return (0,2) by {}, cap {}; Transfer alone has one move",
        tape.deadline, tape.cap
    );
    for rule in [
        Rule::AdmitAll,
        Rule::Drain,
        Rule::BlockA,
        Rule::Dated,
        Rule::Transfer,
    ] {
        report(&tape, rule, &play(&tape, rule, true));
    }
    Ok(())
}
