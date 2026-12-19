//! Does a phase address earn the next read? Reference lookup and acquisition are separate trials.
#[path = "phase_read/fixture.rs"]
mod fixture;
#[path = "phase_read/gain_action.rs"]
mod gain_action;
#[path = "phase_read/observe.rs"]
mod observe;
#[path = "phase_read/sign_action.rs"]
mod sign_action;
#[path = "phase_read/view_action.rs"]
mod view_action;
use fixture::{C, CASES, Frame, N, Tape};
use observe::{Lookup, Reference, Scan, Score};

fn frames(tape: &Tape, held: bool, mut use_frame: impl FnMut(usize, &Frame)) {
    let (from, to, origins) = if held {
        (tape.train, tape.rows.len(), 1..4)
    } else {
        (tape.fit, tape.train, 0..1)
    };
    for start in (from..to).step_by(N) {
        let n = N.min(to - start);
        for origin in origins.clone() {
            for (i, &kind) in CASES.iter().enumerate() {
                use_frame(i, &Frame::new(tape, start, origin, kind, n));
            }
        }
    }
}

fn calibrate(tape: &Tape, model: &Reference) -> (Scan, Scan) {
    let candidates = [
        Scan::Cycle,
        Scan::Oldest,
        Scan::Shuffle,
        Scan::Stride(1, 0),
        Scan::Stride(1, 1),
        Scan::Stride(1, 2),
        Scan::Stride(1, 3),
        Scan::Stride(3, 0),
        Scan::Stride(3, 1),
        Scan::Stride(3, 2),
        Scan::Stride(3, 3),
    ];
    let mut scores = candidates.map(|_| Score::default());
    frames(tape, false, |_, f| {
        for (s, &a) in scores.iter_mut().zip(&candidates) {
            s.add(observe::replay(f, model, Lookup::Flat, a));
        }
    });
    let best = |start: usize| {
        let mut best = start;
        for i in start + 1..scores.len() {
            if scores[i].rank() > scores[best].rank() {
                best = i;
            }
        }
        candidates[best]
    };
    (best(3), best(0))
}

fn labels(tape: &Tape, f: &Frame) {
    for c in 0..C {
        let mut t = 0;
        while t < f.n {
            let sign = f.changed[t][c].signum();
            let first = t;
            while t < f.n && f.changed[t][c].signum() == sign {
                t += 1;
            }
            if sign != 0 {
                println!(
                    "truth | {} | {} | rotation {} | {:?} | channel {c} | {sign:+} | onset {} | duration {} | {}",
                    tape.name,
                    f.start,
                    f.origin,
                    f.kind,
                    f.start + first,
                    t - first,
                    if t == f.n {
                        "right boundary censored"
                    } else {
                        "closed"
                    }
                );
            }
        }
    }
}

fn fit_trial(tape: &Tape) -> (Reference, Scan, Scan) {
    let totals: [i64; C] = std::array::from_fn(|c| tape.rows.iter().map(|r| i64::from(r[c])).sum());
    println!(
        "\n{}: {} one-minute rows; original channel totals {:?}. Calibration only: [0,{}) for medians/radii, [{},{}) for stride & comparator. Held-out minutes [{},{}); disjoint blocks of at most {N}, re-used at rotations 1/2/3, training rotation 0.",
        tape.name,
        tape.rows.len(),
        totals,
        tape.fit,
        tape.fit,
        tape.train,
        tape.train,
        tape.rows.len()
    );
    let model = Reference::fit(tape);
    model.print();
    let (stride, base) = calibrate(tape, &model);
    println!(
        "Calibration chose fixed coprime schedule {stride:?}; strongest simple comparator frozen as {base:?}. All subsequent comparisons use that choice. Synthetic scheduled count per phase-matching source = {}; injected excess = {}; no other phase measurement.",
        tape.pilot, tape.addition
    );
    (model, stride, base)
}

fn arms(stride: Scan) -> [(&'static str, Lookup, Scan); 12] {
    use Lookup::*;
    [
        ("A same tape, pooled", Pooled, Scan::Cycle),
        ("A same tape, time only", Time, Scan::Cycle),
        ("A same tape, scrambled tag", Scrambled, Scan::Cycle),
        ("A same tape, indexed tag", Indexed, Scan::Cycle),
        (
            "A/B flat aligned, cyclic (oldest unattempted)",
            Flat,
            Scan::Cycle,
        ),
        ("B trained fixed stride", Flat, stride),
        ("B oldest delivered, rotated ties", Flat, Scan::Oldest),
        ("B seeded shuffled coverage", Flat, Scan::Shuffle),
        ("B plain 5/8 turn", Flat, Scan::Finite),
        ("B frozen position", Flat, Scan::Fixed),
        ("B golden", Flat, Scan::Golden),
        ("scorer only: full source + same detector", Flat, Scan::All),
    ]
}

fn trial(tape: &Tape, all_labels: bool) {
    let (model, stride, base) = fit_trial(tape);
    let arms = arms(stride);
    use Lookup::*;
    let mut scores = arms.map(|_| [Score::default(); CASES.len()]);
    let mut maintains = 0usize;
    let mut releases = 0usize;
    let mut episodes = 0;
    frames(tape, true, |case, f| {
        if all_labels {
            labels(tape, f);
        }
        maintains += C * f.n;
        releases += f.values[..f.n]
            .iter()
            .flatten()
            .map(|&v| v as usize)
            .sum::<usize>();
        episodes += 1;
        for ((_, lookup, scan), row) in arms.iter().zip(&mut scores) {
            row[case].add(observe::replay(f, &model, *lookup, *scan));
        }
    });
    let index = |which_lookup, which_scan| {
        arms.iter()
            .position(|&(_, lookup, scan)| lookup == which_lookup && scan == which_scan)
            .unwrap()
    };
    assert_eq!(
        scores[index(Indexed, Scan::Cycle)],
        scores[index(Flat, Scan::Cycle)]
    );
    let base_idx = index(Flat, base);
    let golden_idx = index(Flat, Scan::Golden);
    let sum = |row: &[Score]| {
        let mut s = Score::default();
        for &x in row {
            s.add(x);
        }
        s
    };
    let best = sum(&scores[base_idx]);
    let golden = sum(&scores[golden_idx]);
    let oracle = sum(&scores[index(Flat, Scan::All)]);
    assert!(
        arms.iter()
            .zip(scores.iter())
            .filter(|((_, _, s), _)| *s != Scan::All)
            .all(|(_, row)| sum(row).reads == best.reads)
    );
    assert_eq!(best.reads * C, oracle.reads);
    println!(
        "{episodes} replay windows (not independent); per arm source maintenance: {maintains} closed labelled counters, {releases} counted events including injected/pilot; not one free aggregate over unread leaves. Fit reads {} labelled counts; phase table 16 medians vs 4 pooled, plus 4 shared radii. On each accepted receipt one lookup/subtraction/test, timestamp and two-bit tag; one address calculation per active read. Shuffle column counts extra swaps. No policy updates an action or buys another probe.",
        tape.fit * C
    );
    println!(
        "arm | timely signed / eligible | misses by deadline | never identified | false alarms / unchanged complete channel-minutes / unchanged observed | wrong sign | source onset absolute error sum/n | receipt delay sum/n | offset receipt absolute error sum/n | worst blind minutes | attempts/delivered/stale | swaps"
    );
    for ((name, _, _), row) in arms.iter().zip(&scores) {
        print!("{name} | ");
        sum(row).print();
    }
    let prefer_golden = golden.timely > best.timely
        && golden.false_calls <= best.false_calls
        && golden.reads <= best.reads;
    report_families(base, &scores[golden_idx], &scores[base_idx], prefer_golden);
}

fn report_families(
    base: Scan,
    golden: &[Score; CASES.len()],
    simple: &[Score; CASES.len()],
    prefer_golden: bool,
) {
    println!(
        "Held-out family | signed targets | timely: golden / simple | false calls: golden / simple | misses (incl abstentions): golden / simple"
    );
    for (i, kind) in CASES.iter().enumerate() {
        let a = golden[i];
        let b = simple[i];
        println!(
            "{kind:?} | {} | {} / {} | {} / {} | {} / {}",
            a.eligible,
            a.timely,
            b.timely,
            a.false_calls,
            b.false_calls,
            a.eligible - a.timely,
            b.eligible - b.timely
        );
    }
    println!(
        "Golden targeting vs {base:?}: {}. Same-tape indexed and ordinary flat phase table match every family exactly. Full recorder is diagnostic, not a competitor or a perfect change detector.",
        if prefer_golden {
            "KEEP on this tape"
        } else {
            "DO NOT PREFER on this tape"
        }
    );
}

fn main() {
    let mut labels = false;
    let mut trace = None;
    let mut args = std::env::args_os().skip(1);
    let usage = || -> ! {
        eprintln!(
            "usage: phase_read [--view-action | --gain-action | --sign-action | [--trace PATH] [--episodes]]"
        );
        std::process::exit(2);
    };
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--view-action") if !labels && trace.is_none() && args.len() == 0 => {
                view_action::demo();
                return;
            }
            Some("--gain-action") if !labels && trace.is_none() && args.len() == 0 => {
                gain_action::demo();
                return;
            }
            Some("--sign-action") if !labels && trace.is_none() && args.len() == 0 => {
                sign_action::demo();
                return;
            }
            Some("--episodes") if !labels => labels = true,
            Some("--trace") if trace.is_none() => {
                let Some(path) = args.next() else {
                    usage();
                };
                trace = Some(path);
            }
            _ => usage(),
        }
    }
    let tape = trace
        .as_deref()
        .map_or_else(fixture::generated, |path| fixture::cluster(path.as_ref()));
    println!(
        "One paid read at each closed minute boundary, including silence. Fixed names: four source registers; no ID discovery. Source interval [t,t+1); compare source and delivery at closing boundaries. An independent opportunity clock advances on every minute, even failed attempts; late reports carry the original timestamp/tag, no retries or retroactive decisions. Arms start a new episode with the same origin, zero visits, and same deadline. No sub-minute readings."
    );
    println!(
        "Before scoring: a synthetic four-position stage tag is (tick+origin+slip) mod 4; no observed workload phase. The scheduled load adds counts at the tagged class. Cyclic scans oldest in attempted order; trained stride (1 or 3, offsets 0..3); shuffled permutations seed 0x5eed; plain Q64 turn 5/8; golden Q64 nearest odd increment; both select floor(4*position/2^64), starting at origin/4. Full recorder uses four source reads and bypasses failed consumer deliveries."
    );
    println!(
        "Detector fixed: signed deviation beyond the training channel’s lower 95th-percentile absolute residual from its stage median. Pool/time/scramble change the median lookup only. Calibrate comparator by most timely signed localizations, then fewest false calls, ties in order cyclic / oldest delivered / shuffle / stride 1 then 3 with ascending offsets. Oldest compares four ages at the previous boundary. Test: strictly more timely hits than this best simple baseline with no extra reads or false calls. Deadline: onset + 3 minutes, source timestamp inside the planted episode. Unknown is not normal."
    );
    println!(
        "Frozen plants per block: nominated channel (block/3+origin)%4, onset 6+(3*block+origin)%9. Pulse +1 minute, step +12, remove observed counts up to 6, exchange counts between two labels in one minute preserving total, pulse on a golden blind address, lost pulse, pulse delayed 2 minutes, excess in undelivered final 2 minutes, repeated excess [4,9) and [19,24). For removal/exchange choose first nonempty in next 8 minutes on nominated channel, cycling labels if needed. Quiet, jitter (+1 tag every 7th at residue 3) and drift (+1 per 11 minutes) plant no target. Score contiguous nonzero signed changes, not an attempted deletion of zero. --episodes prints every signed target/source onset/duration."
    );
    trial(&tape, labels);
    observe::witnesses(&tape);
}
