use super::*;

const DEMO: &str = "desk sample 20 3 1 1 -
run age 1 2 - 16:urgent 20:normal
run pair - 2 - 16:normal 20:urgent
run ask 1 2 - 16:urgent 20:normal
run skip 1 1 - 16:urgent 20:normal
run early 1 3 - 16:urgent 20:normal
run ask 1@19 2 - 16:normal 20:urgent
run pair 1 3 - 16:urgent 20:normal
run pair 1 1 - 16:urgent 20:normal";
const CAP: u64 = 11;

pub(super) fn play(meter: &mut Meter, case: &Case, want: Plan, jobs: &Snapshot) -> Order {
    let actual = meter.open(want);
    let clock = case.desk.clock;
    let id = meter.requests;
    if actual != Plan::Skip {
        let age = read(jobs, clock, id, Tap::Age, clock.epoch);
        meter.accept(age, case.desk.fees[0].unwrap());
        if let Some(at) = meter.pending.unwrap().priority_at(clock) {
            let priority = read(jobs, clock, id, Tap::Priority, at);
            meter.accept(priority, case.desk.fees[1].unwrap());
        }
    }
    meter.close()
}

pub(super) fn run(text: &str, cap: u64, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    for case in input::read(text)? {
        let clock = case.desk.clock;
        if !case.training.is_empty() || clock.deadline - clock.epoch <= SECOND {
            return Err("need run rows only and wait >= 2".into());
        }
        let mut meter = Meter::new(cap);
        let mut loss = 0u128;
        writeln!(out, "{} cap={cap} deadline={}", case.name, clock.deadline)?;
        for (name, jobs) in &case.trials {
            let want = Plan::parse(name)?;
            let order = play(&mut meter, &case, want, jobs);
            let review = order.review();
            // The literal scan belongs only to the scorer, never the meter.
            loss += u128::from(review != jobs.eligible(clock.epoch)) * u128::from(MISTAKE);
            writeln!(
                out,
                "#{} {want:?}->{:?} review={review} bank={} left={} fees={}",
                order.id, order.plan, meter.bank, meter.remaining, meter.fees
            )?;
            for r in order.slots.iter().flatten() {
                writeln!(
                    out,
                    "  {:?}@{} arrival={:?} {:?}",
                    r.tap, r.issue, r.arrival, r.result
                )?;
            }
            let ranges = meter.counts.map(|b| (b.yes, b.possible));
            writeln!(out, "  identified age,priority@+1,both: {ranges:?}")?;
        }
        writeln!(
            out,
            "attempts={} fees={} loss={loss} total={}",
            cap - meter.remaining,
            meter.fees,
            meter.fees + loss
        )?;
    }
    Ok(())
}

pub(crate) fn cli(args: &[String]) -> Result<(), Box<dyn Error>> {
    if let [mode, rest @ ..] = args
        && mode == "tune"
    {
        return super::tune::cli(rest);
    }
    let mut out = io::stdout().lock();
    match args {
        [] => run(DEMO, CAP, &mut out),
        [cap, path] => {
            let text = if path == "-" {
                io::read_to_string(io::stdin())?
            } else {
                std::fs::read_to_string(path)?
            };
            run(&text, cap.parse()?, &mut out)
        }
        _ => Err("expected --paired-audit [CAP FILE|-] or tune [[CAP] FILE|-]".into()),
    }
}
