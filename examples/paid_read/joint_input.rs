use super::*;
use std::fmt::Write as _;

fn field<'a>(words: &mut impl Iterator<Item = &'a str>) -> Result<&'a str, Box<dyn Error>> {
    words.next().ok_or_else(|| "short queue record".into())
}

fn snapshot<'a>(
    mut words: impl Iterator<Item = &'a str>,
    epoch: Tick,
) -> Result<Snapshot, Box<dyn Error>> {
    let mut ports = [None; PORTS];
    for port in &mut ports {
        let token = field(&mut words)?;
        if token == "-" {
            continue;
        }
        let (lag, sampled) = match token.split_once('@') {
            Some((lag, stamp)) => (lag, stamp.parse()?),
            None => (token, epoch),
        };
        let lag = lag.parse()?;
        if lag == 0 || sampled > epoch {
            return Err("need a positive lag and no future sample epoch".into());
        }
        *port = Some((lag, sampled));
    }
    let mut jobs = Vec::new();
    let mut old = false;
    let mut urgent = false;
    for token in words {
        let (at, kind) = token
            .split_once(':')
            .ok_or("need SUBMITTED:urgent|normal")?;
        let job = Job {
            submitted: at.parse()?,
            urgent: match kind {
                "urgent" => true,
                "normal" => false,
                _ => return Err("need urgent or normal".into()),
            },
        };
        let is_old = job.old_at(epoch);
        if job.submitted > epoch || (old && is_old) || (urgent && job.urgent) {
            return Err(
                "jobs must be present at the epoch, with at most one old and one urgent".into(),
            );
        }
        old |= is_old;
        urgent |= job.urgent;
        jobs.push(job);
    }
    Ok(Snapshot { jobs, ports })
}

pub(super) fn read(text: &str) -> Result<Vec<Case>, Box<dyn Error>> {
    let mut cases = Vec::<Case>::new();
    let mut mass = 0u32;
    for (line, text) in text.lines().enumerate() {
        let mut words = text.split('#').next().unwrap().split_ascii_whitespace();
        let Some(kind) = words.next() else { continue };
        let result = (|| -> Result<(), Box<dyn Error>> {
            if kind == "desk" {
                let name = field(&mut words)?.into();
                let epoch: Tick = field(&mut words)?.parse()?;
                let deadline = epoch
                    .checked_add(field(&mut words)?.parse()?)
                    .ok_or("deadline overflow")?;
                let fees = [
                    Some(field(&mut words)?.parse()?),
                    Some(field(&mut words)?.parse()?),
                    match field(&mut words)? {
                        "-" => None,
                        fee => Some(fee.parse()?),
                    },
                ];
                if words.next().is_some() {
                    return Err("extra desk fields".into());
                }
                mass = 0;
                cases.push(Case {
                    name,
                    desk: Desk {
                        clock: Clock { epoch, deadline },
                        fees,
                    },
                    training: Vec::new(),
                    trials: Vec::new(),
                });
                return Ok(());
            }
            let case = cases.last_mut().ok_or("begin with desk")?;
            let epoch = case.desk.clock.epoch;
            let id = field(&mut words)?;
            let queue = snapshot(words, epoch)?;
            match kind {
                "train" => {
                    if !case.trials.is_empty() {
                        return Err("train before run".into());
                    }
                    let weight: u32 = id.parse()?;
                    if weight == 0 {
                        return Err("zero training mass".into());
                    }
                    mass = mass.checked_add(weight).ok_or("training mass overflow")?;
                    case.training.push(Shadow::new(&queue, epoch, weight));
                }
                "run" => case.trials.push((id.into(), queue)),
                _ => return Err("expected desk, train or run".into()),
            }
            Ok(())
        })();
        result.map_err(|error| format!("joint queue line {}: {error}", line + 1))?;
    }
    if cases.is_empty() {
        return Err("need at least one desk".into());
    }
    Ok(cases)
}

pub(super) fn demo_text() -> String {
    let mut text = String::new();
    let uniform = [("1", "1")];
    for (settings, links, extra, trials) in [
        (
            "uniform 20 2 1 1 -",
            uniform.as_slice(),
            "",
            "run match 1 1 1 16:urgent 20:normal\nrun split 1 1 1 16:normal 20:urgent\n",
        ),
        (
            "early 20 2 1 2 -",
            &uniform,
            "train 1 1 1 1 20:normal 20:urgent\ntrain 1 1 1 1 20:normal\n",
            "run empty-age 1 1 1 20:normal 20:urgent\nrun one-job 1 1 1 20:normal\n",
        ),
        (
            "tie 20 2 2 2 -",
            &uniform,
            "",
            "run hold 1 1 1 16:urgent 20:normal\n",
        ),
        (
            "together 20 2 1 1 -",
            &[("1", "1"), ("3", "3")],
            "",
            "run on-time 1 1 1 16:urgent 20:normal\nrun late 3 3 1 16:urgent 20:normal\n",
        ),
        (
            "apart 20 2 1 1 -",
            &[("1", "3"), ("3", "1")],
            "",
            "run no-pair 1 3 1 16:urgent 20:normal\n",
        ),
        (
            "short 20 1 1 1 -",
            &uniform,
            "",
            "run no-time 1 1 1 16:urgent 20:normal\n",
        ),
        (
            "direct 20 2 1 1 1",
            &uniform,
            "",
            "run scan 1 1 1 16:urgent 20:normal\n",
        ),
        (
            "stale 20 2 1 1 -",
            &uniform,
            "",
            "run mixed 1 1@19 1 16:urgent 20:normal\n",
        ),
    ] {
        writeln!(text, "desk {settings}").unwrap();
        for &(age_lag, priority_lag) in links {
            for old in 0..2 {
                for urgent in 0..2 {
                    write!(text, "train 1 {age_lag} {priority_lag} 1").unwrap();
                    for i in 0..2 {
                        let at = if old == i { 16 } else { 20 };
                        let flag = if urgent == i { "urgent" } else { "normal" };
                        write!(text, " {at}:{flag}").unwrap();
                    }
                    text.push('\n');
                }
            }
        }
        text.push_str(extra);
        text.push_str(trials);
    }
    text
}

pub(super) fn demo(out: &mut impl io::Write) -> Result<(), Box<dyn Error>> {
    run(&demo_text(), out).map(|_| ())
}
