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

fn same_observations(a: &[[Tick; 2]; END], b: &[[Tick; 2]; END]) -> bool {
    a.iter()
        .zip(b)
        .all(|([t, _], [v, _])| t.observed == v.observed)
}

fn open(credit: Credit, first: Tape, trial: Trial) -> (Pair, [[Tick; 2]; END], Vec<Pair>) {
    let mut live = Pair::new(credit);
    let evidence = live.phase(first, trial);
    // A prior trial is replayed as delivered history; neither the chooser
    // nor the support filter sees the reference run's realized receipts.
    let possible = ALTERNATES[..2]
        .iter()
        .filter_map(|&tape| {
            let mut model = Pair::new(credit);
            same_observations(&model.phase(tape, trial), &evidence).then_some(model)
        })
        .collect();
    (live, evidence, possible)
}

fn project(worlds: &[Pair], trial: Trial, cost: i64) -> (i64, i64) {
    let mut peak = i64::MIN;
    let mut total = 0;
    for (world, tape) in worlds.iter().flat_map(|w| ALTERNATES.map(|t| (w, t))) {
        let mut next = world.clone();
        next.charge(cost);
        next.phase(tape, trial);
        peak = peak.max(next.peak);
        total += next.excess();
    }
    (peak, total)
}

fn reach_bridge(worlds: &mut [Pair], live: &mut Pair, quiet: bool) {
    live.bridge_start(quiet);
    for model in worlds {
        model.bridge_start(quiet);
    }
}

fn settle_bridge(
    worlds: &mut Vec<Pair>,
    live: &mut Pair,
    alignment: Option<Ticket>,
    restart: bool,
) -> [[Tick; 2]; END - 1] {
    let trace = live.bridge_finish(alignment, restart);
    worlds.retain_mut(|model| {
        model
            .bridge_finish(alignment, false)
            .iter()
            .zip(&trace)
            .all(|([predicted, _], [seen, _])| predicted.observed == seen.observed)
    });
    assert!(!worlds.is_empty());
    trace
}

pub(super) fn play(
    policy: Policy,
    quiet: bool,
    right: bool,
    price: i64,
    restart: bool,
    last_tape: Tape,
) -> Outcome {
    let prior = if matches!(policy, Policy::Rejoin | Policy::SameShare) {
        Trial::Side
    } else {
        Trial::Never
    };
    let (mut live, first, mut worlds) = open(Credit::EVEN, BASE, prior);
    reach_bridge(&mut worlds, &mut live, quiet);
    let alignment = if policy == Policy::Rejoin {
        agree(right, &worlds)
    } else {
        Err(Refusal::NotRequested)
    };
    let pending = alignment.ok().filter(|&order| {
        // Pay for a comparison, even if the offered override is too dear.
        live.charge(REVIEW);
        for world in &mut worlds {
            world.charge(REVIEW);
        }
        // If this promise cannot already afford its own fallback, don't try it.
        worlds.iter().all(|world| {
            let mut paired = world.clone();
            paired.charge(price);
            paired.bridge_finish(Some(order), false);
            project(std::slice::from_ref(&paired), Trial::Never, 0).0 <= CAP
        })
    });
    if pending.is_some() {
        live.charge(price);
        for world in &mut worlds {
            world.charge(price);
        }
    }
    let bridge = settle_bridge(&mut worlds, &mut live, pending, restart);
    let (fallback, held) = project(&worlds, Trial::Never, REVIEW);
    let (proposal, tried) = project(&worlds, Trial::Side, REVIEW);
    let guarded = matches!(policy, Policy::Rejoin | Policy::SameShare);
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
            if a.observed.sent.is_some()
                || b.observed.sent.is_some()
                || a.delivered.is_some()
                || b.delivered.is_some()
                || !a.observed.receipts.is_empty()
                || !b.observed.receipts.is_empty()
            {
                println!(
                    "  {phase}:{} issue {:?}/{:?} delivered {:?}/{:?} receipts {:?}/{:?}",
                    t + start,
                    a.observed.sent,
                    b.observed.sent,
                    a.delivered.map(Packet::from),
                    b.delivered.map(Packet::from),
                    a.observed.receipts,
                    b.observed.receipts
                );
            }
        }
    }
}

fn support_controls() {
    let (mut a, _, _) = open(Credit::EVEN, BASE, Trial::Side);
    let (mut b, _, _) = open(LOW, ALTERNATES[1], Trial::Side);
    a.bridge_start(false);
    b.bridge_start(false);
    println!("unresolved comparator: {:?}", agree(true, [&a, &b]));
    a.live
        .step_with(BASE, Trial::Never, REPLY_TICK, &[], Some(false));
    println!(
        "matching next head but unmatched flight: {:?}",
        agree(true, [&a])
    );
}

pub(super) fn demo() {
    println!(
        "dispatch rejoin: exact half grants, cap {CAP}, override {OVERRIDE}, review {REVIEW}; refresh unavailable"
    );
    for policy in [
        Policy::Rejoin,
        Policy::SameShare,
        Policy::FixedLast,
        Policy::Ordinary,
    ] {
        show(
            policy,
            &play(policy, false, true, OVERRIDE, true, ALTERNATES[1]),
        );
    }
    for (name, quiet, right, price) in [
        ("quiet bridge", true, true, OVERRIDE),
        ("denied", false, false, OVERRIDE),
        ("costly override", false, true, CAP),
    ] {
        println!("control: {name}");
        show(
            Policy::Rejoin,
            &play(Policy::Rejoin, quiet, right, price, true, ALTERNATES[1]),
        );
    }
    println!("control: missing last reply on A-tight tape");
    for policy in [Policy::Rejoin, Policy::SameShare] {
        show(
            policy,
            &play(policy, false, true, OVERRIDE, true, ALTERNATES[2]),
        );
    }
    support_controls();
}
