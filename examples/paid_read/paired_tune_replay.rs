use super::*;
use std::fmt::Write as _;

pub(super) const CAP: u64 = 132;
const PHASE: usize = 32;

#[derive(Clone, Copy, Debug)]
pub(super) enum Tape {
    Change,
    Quiet,
    Shuffled,
}

fn row(
    text: &mut String,
    prefix: impl std::fmt::Display,
    [older, newer]: [Tick; 2],
    index: usize,
    sync: bool,
) {
    let old = (index / 2) % 2;
    let urgent = (index / 4) % 2;
    let a = index.is_multiple_of(2);
    let p = a == sync;
    writeln!(
        text,
        "{prefix} {} {} - {}:{} {}:{}",
        if a { 1 } else { 3 },
        if p { 1 } else { 3 },
        if old == 0 { older } else { newer },
        if urgent == 0 { "urgent" } else { "normal" },
        if old == 1 { older } else { newer },
        if urgent == 1 { "urgent" } else { "normal" }
    )
    .unwrap();
}

pub(super) fn fixture(tape: Tape) -> String {
    let mut out = format!("desk {tape:?} 20 2 1 1 -\n");
    for i in 0..8 {
        row(&mut out, "train 1", [14, 19], i ^ 6, true);
    }
    for i in 0..3 * PHASE {
        let source = if matches!(tape, Tape::Shuffled) {
            i * 29 % (3 * PHASE)
        } else {
            i
        };
        let sync = matches!(tape, Tape::Quiet) || source / PHASE != 1;
        let tag = match i / PHASE {
            0 => "hold",
            1 => "change",
            _ => "return",
        };
        row(
            &mut out,
            format_args!("run {tag}/{i}"),
            [16, 20],
            source,
            sync,
        );
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Bill {
    pub(super) attempts: u64,
    pub(super) canceled_surveys: u64,
    pub(super) withheld: u64,
    pub(super) fees: u128,
    pub(super) mistakes: u64,
    pub(super) reviews: u128,
    pub(super) switches: u128,
    pub(super) arrivals: usize,
    pub(super) late: usize,
    pub(super) drain_audits: usize,
}

impl Bill {
    pub(super) fn total(self) -> u128 {
        self.fees + u128::from(self.mistakes * MISTAKE) + self.reviews + self.switches
    }
}

pub(super) fn trained(case: &Case, fees: [i64; 2]) -> bool {
    let clock = case.desk.clock;
    let mut total = 0;
    let mut first = 0;
    let mut both = 0;
    for row in &case.training {
        if row.count != 2 {
            continue;
        }
        let timely = [0, 1].map(|i| {
            let issued = clock.epoch + i as Tick;
            let deadline = if i == 0 {
                clock.epoch + SECOND
            } else {
                clock.deadline
            };
            matches!(
                (Clock { deadline, ..clock }).receive(issued, row.ports[i], || row.marks[i]),
                Reply::Fresh(_, Mark::Slot(Some(_)))
            )
        });
        let mass = i64::from(row.mass);
        total += mass;
        first += mass * i64::from(timely[0]);
        both += mass * i64::from(timely[0] && timely[1]);
    }
    profitable(total, first, both, fees)
}

pub(super) fn issue(tuner: &mut Tuner, case: &Case, jobs: &Snapshot, fees: [u16; 2]) {
    let clock = case.desk.clock;
    if tuner.meter.pending.unwrap().plan == Plan::Skip {
        return;
    }
    let id = tuner.meter.requests;
    tuner
        .meter
        .accept(read(jobs, clock, id, Tap::Age, clock.epoch), fees[0]);
    if let Some(at) = tuner.meter.pending.unwrap().priority_at(clock) {
        tuner
            .meter
            .accept(read(jobs, clock, id, Tap::Priority, at), fees[1]);
    }
}

pub(super) fn mature(
    tuner: &mut Tuner,
    due: usize,
    labels: Vec<Audit>,
    out: &mut impl Write,
) -> io::Result<usize> {
    let mut settled = 0;
    for label in labels {
        let fresh = tuner.settle(label);
        settled += usize::from(fresh);
        writeln!(
            out,
            "audit at row {due}: order {} {:?} {}",
            label.id,
            label.signal,
            if fresh { "settled" } else { "ignored" }
        )?;
    }
    Ok(settled)
}

fn observe(order: &Order, jobs: &Snapshot, clock: Clock, bill: &mut Bill) {
    bill.mistakes += u64::from(order.review() != jobs.eligible(clock.epoch));
    for receipt in order.slots.iter().flatten() {
        if let Some(at) = receipt.arrival {
            bill.arrivals += 1;
            let cut = if receipt.tap == Tap::Age {
                clock.epoch + SECOND
            } else {
                clock.deadline
            };
            bill.late += usize::from(at > cut);
        }
    }
}

pub(super) fn play(
    case: &Case,
    cap: u64,
    rule: Rule,
    out: &mut impl Write,
    mut record: impl FnMut(Plan, Order),
) -> io::Result<Bill> {
    let clock = case.desk.clock;
    let fees = [case.desk.fees[0].unwrap(), case.desk.fees[1].unwrap()];
    let quote_fees = fees.map(i64::from);
    let initial = matches!(
        rule,
        Rule::Trained | Rule::Patrol | Rule::Causal | Rule::Matched | Rule::Reuse
    ) && trained(case, quote_fees);
    let mut tuner = Tuner::new(cap, clock.epoch, initial);
    let mut arrivals = BTreeMap::<usize, Vec<Audit>>::new();
    let mut bill = Bill::default();
    writeln!(
        out,
        "{} {rule:?} attempts cap {cap} cutoff {}",
        case.name, clock.deadline
    )?;
    for (i, (name, jobs)) in case.trials.iter().enumerate() {
        if let Some(receipts) = arrivals.remove(&(i + 1)) {
            mature(&mut tuner, i + 1, receipts, out)?;
        }
        let before = tuner.active;
        let want = tuner.choose(rule, jobs.jobs.len(), quote_fees);
        tuner.open(want, rule);
        issue(&mut tuner, case, jobs, fees);
        let (order, audit) = tuner.close();
        if let Some(audit) = audit {
            bill.canceled_surveys += u64::from(order.slots[1].is_none());
            let lag = if audit.id.is_multiple_of(2) { 1 } else { 3 };
            let due = audit.id + lag;
            arrivals.entry(due).or_default().push(audit);
            arrivals.entry(due + 2).or_default().push(audit);
        }
        observe(&order, jobs, clock, &mut bill);
        writeln!(
            out,
            "row {} {name} {want:?}->{:?} ask {before}->{} refused={} {} slots {:?} decision={} fees={} mistakes={} reviews={} switches={}",
            order.id,
            order.plan,
            tuner.active,
            jobs.jobs.len() != 2,
            if order.plan == Plan::Ask && order.slots[1].is_none() {
                "second canceled"
            } else {
                ""
            },
            order.slots,
            order.review(),
            tuner.meter.fees,
            bill.mistakes,
            tuner.reviews,
            tuner.switches
        )?;
        record(want, order);
    }
    for (at, receipts) in arrivals {
        bill.drain_audits += mature(&mut tuner, at, receipts, out)?;
    }
    assert!(tuner.owed.is_empty());
    bill.attempts = cap - tuner.meter.remaining;
    bill.withheld = tuner.withheld;
    bill.fees = tuner.meter.fees;
    bill.reviews = tuner.reviews;
    bill.switches = tuner.switches;
    writeln!(out, "{bill:?} total={}", bill.total())?;
    Ok(bill)
}

fn compare(case: &Case, cap: u64, out: &mut impl Write) -> io::Result<()> {
    // Report differences to the scorer only. The tuner cannot see another
    // arm's choices, its training labels or its priority arrivals.
    let mut baseline = Vec::with_capacity(case.trials.len());
    for rule in RULES {
        let mut first = [None; 3];
        play(case, cap, rule, out, |_, order| {
            let actions = [
                order.slots[1].is_some(),
                order.plan != Plan::Skip,
                order.review(),
            ];
            match rule {
                Rule::Causal => baseline.push(actions),
                Rule::Matched | Rule::Reuse => {
                    for (i, action) in actions.into_iter().enumerate() {
                        if action != baseline[order.id - 1][i] {
                            first[i].get_or_insert(order.id);
                        }
                    }
                }
                _ => {}
            }
        })?;
        if matches!(rule, Rule::Matched | Rule::Reuse) {
            writeln!(
                out,
                "{rule:?} first change vs Causal [priority issue, admission, review]: {first:?}"
            )?;
        }
    }
    Ok(())
}

pub(crate) fn cli(args: &[String]) -> Result<(), Box<dyn Error>> {
    let mut out = io::stdout().lock();
    let (cap, args) = match args {
        [cap, file] => (cap.parse()?, std::slice::from_ref(file)),
        _ => (CAP, args),
    };
    let texts = match args {
        [] => vec![
            fixture(Tape::Change),
            fixture(Tape::Quiet),
            fixture(Tape::Shuffled),
        ],
        [file] if file == "-" => vec![io::read_to_string(io::stdin())?],
        [file] => vec![std::fs::read_to_string(file)?],
        _ => return Err("expected --paired-audit tune [[CAP] FILE|-]".into()),
    };
    for text in &texts {
        for case in input::read(text)? {
            writeln!(
                out,
                "\n{} snapshots; training captured separately",
                case.trials.len()
            )?;
            if case.desk.clock.deadline - case.desk.clock.epoch != 2 || case.desk.fees[2].is_some()
            {
                return Err("paired tuning needs a two-tick window and no direct port".into());
            }
            compare(&case, cap, &mut out)?;
        }
    }
    Ok(())
}
