use super::*;

const REVIEW: i64 = 1;
const OVERRIDE: i64 = 1;
const CAP: i64 = 2 * FEE as i64 + 2 * REVIEW + OVERRIDE;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Policy {
    Rejoin,
    SameShare,
    FixedLast,
    Ordinary,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Outcome {
    pub(super) alignment: Result<Ticket, Refusal>,
    pub(super) applied: Option<Ticket>,
    pub(super) first: [[Tick; 2]; END],
    pub(super) bridge: [[Tick; 2]; END - 1],
    pub(super) last: [[Tick; 2]; END],
    pub(super) fallback: i64,
    pub(super) proposal: i64,
    pub(super) bought: bool,
    pub(super) effort: i64,
    pub(super) excess: i64,
    pub(super) peak: i64,
}

fn same_observations(a: &[[Tick; 2]], b: &[[Tick; 2]]) -> bool {
    a.iter()
        .zip(b)
        .all(|([t, _], [v, _])| t.observed == v.observed)
}

fn open(credit: Credit, first: Tape, trial: Trial) -> (Pair, [[Tick; 2]; END], Pair) {
    let mut live = Pair::new(credit);
    let evidence = live.phase(first, trial);
    // Here either the timely probe or B's eventual ack identifies the tape.
    let mut possible = [EARLY_A, EARLY_B].into_iter().filter_map(|tape| {
        let mut model = Pair::new(credit);
        same_observations(&model.phase(tape, trial), &evidence).then_some(model)
    });
    let model = possible.next().unwrap();
    assert!(possible.next().is_none());
    (live, evidence, model)
}

fn project(world: &Pair, trial: Trial, cost: i64) -> (i64, i64) {
    let mut peak = i64::MIN;
    let mut total = 0;
    for tape in ALTERNATES {
        let mut next = world.clone();
        next.charge(cost);
        next.phase(tape, trial);
        peak = peak.max(next.peak);
        total += next.excess();
    }
    (peak, total)
}

pub(super) fn play(
    policy: Policy,
    quiet: bool,
    right: bool,
    price: i64,
    restart: bool,
    last_tape: Tape,
) -> Outcome {
    let guarded = matches!(policy, Policy::Rejoin | Policy::SameShare);
    let prior = if guarded { Trial::Side } else { Trial::Never };
    let (mut live, first, mut model) = open(Credit::EVEN, EARLY_A, prior);
    live.bridge_start(quiet);
    model.bridge_start(quiet);
    let alignment = if policy == Policy::Rejoin {
        agree(right, [&model])
    } else {
        Err(Refusal::NotRequested)
    };
    let pending = alignment.ok().filter(|_| {
        // Pay for a comparison, even if the offered override is too dear.
        live.charge(REVIEW);
        model.charge(REVIEW);
        // An exact ticket equalizes every remaining fallback charge.
        model.excess() + price <= CAP
    });
    if pending.is_some() {
        live.charge(price);
        model.charge(price);
    }
    let bridge = live.bridge_finish(pending, restart);
    let predicted = model.bridge_finish::<{ END - 1 }>(pending, false);
    assert!(same_observations(&predicted, &bridge));
    let (fallback, held) = project(&model, Trial::Never, REVIEW);
    let (proposal, tried) = project(&model, Trial::Side, REVIEW);
    if guarded && fallback <= CAP {
        live.charge(REVIEW);
    }
    let bought = policy == Policy::FixedLast
        || (guarded && fallback <= CAP && proposal <= CAP && tried < held);
    let last = live.phase(last_tape, if bought { Trial::Side } else { Trial::Never });
    Outcome {
        alignment,
        applied: pending,
        first,
        bridge,
        last,
        fallback,
        proposal,
        bought,
        effort: live.effort,
        excess: live.excess(),
        peak: live.peak,
    }
}

fn show(policy: Policy, out: &Outcome) {
    let [a, b] = &out.last[END - 1];
    println!(
        "{policy:?}: certificate={:?} applied={} fallback-peak={} trial-peak={} bought={} effort={} live={:?} ordinary={:?} excess={} settled-peak={}",
        out.alignment,
        out.applied.is_some(),
        out.fallback,
        out.proposal,
        out.bought,
        out.effort,
        a.bill,
        b.bill,
        out.excess,
        out.peak,
    );
    for (phase, trace) in [&out.first[..], &out.bridge[..], &out.last[..]]
        .into_iter()
        .enumerate()
    {
        let start = usize::from(phase == 1);
        for (t, [a, b]) in trace.iter().enumerate() {
            show_tick(phase, t + start, a, b);
        }
    }
}

fn support_controls() {
    let (mut a, _, _) = open(Credit::EVEN, EARLY_A, Trial::Side);
    let (mut b, _, _) = open(LOW, ALTERNATES[1], Trial::Side);
    a.bridge_start(false);
    b.bridge_start(false);
    println!("unresolved comparator: {:?}", agree(true, [&a, &b]));
    a.live
        .step_with(EARLY_A, Trial::Never, REPLY_TICK, &[], |_| Some(false));
    println!(
        "matching next head but unmatched flight: {:?}",
        agree(true, [&a])
    );
}

const SECOND: usize = 3;
const DECIDED: usize = SECOND + 1;

// The first reply identifies the old tape. Both new deadlines remain possible
// when the ticket is sealed; their express packets carry no deadline signal.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Fork {
    pub(super) prefix: [[Tick; 2]; DECIDED],
    pub(super) ticket: Option<Ticket>,
    pub(super) sealed: i64,
    pub(super) suffix: [[Tick; 2]; END - DECIDED],
    pub(super) peak: i64,
}

pub(super) fn overlap(first: Tape, right: bool, advisory: bool, restart: bool) -> [Fork; 2] {
    let opening = burst(0, first.urgent_b);
    let mut worlds = [false, true].map(|second_b| {
        let next = burst(SECOND, second_b).map(|job| Job {
            id: job.id + opening.len(),
            ..job
        });
        let mut pair = Pair::new(Credit::EVEN);
        let prefix: [_; DECIDED] = std::array::from_fn(|now| {
            let arrivals: &[Job] = match now {
                0 => &opening,
                SECOND => &next,
                _ => &[],
            };
            // The first unforced tie from EVEN would serve A.
            pair.step(first, Trial::Side, now, arrivals, |reply| {
                reply.filter(|&b| !advisory || b)
            })
        });
        (pair, prefix)
    });
    let seen = &worlds[0].1;
    assert!(same_observations(seen, &worlds[1].1));
    let ticket = if right
        && !advisory
        && seen[REPLY_TICK][0].observed.receipts == [Receipt::Probe(Some(false))]
    {
        for (pair, _) in &mut worlds {
            pair.charge(REVIEW);
        }
        Some(agree(true, worlds.iter().map(|(pair, _)| pair)).unwrap())
    } else {
        None
    };
    worlds.map(|(mut pair, prefix)| {
        if ticket.is_some() {
            pair.charge(OVERRIDE);
        }
        let sealed = pair.excess();
        let suffix = pair.bridge_finish(ticket, restart);
        Fork {
            prefix,
            ticket,
            sealed,
            suffix,
            peak: pair.peak,
        }
    })
}

pub(super) fn admit(rights: &[bool], advisory: bool, limit: i64) -> (i64, Trial) {
    let mut cap = 0;
    for &right in rights {
        for first in [EARLY_A, EARLY_B] {
            for fork in overlap(first, right, advisory, true) {
                cap = cap.max(fork.peak);
            }
        }
    }
    let trial = if cap <= limit {
        Trial::Side
    } else {
        Trial::Never
    };
    (cap, trial)
}

pub(super) fn demo() {
    for (name, rights, advisory) in [
        ("guaranteed", &[true][..], false),
        ("possible denial", &[true, false], false),
        ("advisory", &[true, false], true),
    ] {
        let (reserve, trial) = admit(rights, advisory, CAP);
        println!("before drain: {name} reserve={reserve} cap={CAP} choose={trial:?}");
    }
    println!(
        "dispatch rejoin: exact half grants, cap {CAP}, override {OVERRIDE}, review {REVIEW}; refresh unavailable"
    );
    use Policy::*;
    let missing = ALTERNATES[2];
    for (policy, quiet, right, price, tape) in [
        (Rejoin, false, true, OVERRIDE, EARLY_B),
        (SameShare, false, true, OVERRIDE, EARLY_B),
        (FixedLast, false, true, OVERRIDE, EARLY_B),
        (Ordinary, false, true, OVERRIDE, EARLY_B),
        (Rejoin, true, true, OVERRIDE, EARLY_B),
        (Rejoin, false, false, OVERRIDE, EARLY_B),
        (Rejoin, false, true, CAP, EARLY_B),
        (Rejoin, false, true, OVERRIDE, missing),
        (SameShare, false, true, OVERRIDE, missing),
    ] {
        println!("quiet={quiet} right={right} price={price} last={tape:?}");
        show(policy, &play(policy, quiet, right, price, true, tape));
    }
    support_controls();
}
