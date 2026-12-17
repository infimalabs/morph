use super::*;

const CAL: u32 = 1701;
const TEST: u32 = 9017;
const WINDOWS: usize = 32;
const CASES: [&str; 11] = [
    "sparse",
    "cancel-in-half",
    "two-same-sign",
    "phase-drift",
    "lost-second",
    "outside-label",
    "quiet",
    "late-seal",
    "denied-last",
    "no-grant",
    "null",
];

#[derive(Clone, Copy)]
struct Frame {
    counts: Delta,
    outside: bool,
    complete: bool,
    lost: Option<usize>,
    cap: usize,
}

// Frozen, synthetic episodes; family and actual counts are scorer-only. A leaf
// is a labeled phase bin. In drift, one event moves to its adjacent time bin.
fn frames(seed: u32, case: usize) -> impl Iterator<Item = Frame> {
    let mut state = seed + case as u32;
    (0..WINDOWS).map(move |t| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let i = (state >> 30) as usize;
        let s = if state & (1 << 28) == 0 { -1 } else { 1 };
        let mut f = Frame {
            counts: [1; 4],
            outside: false,
            complete: true,
            lost: None,
            cap: CAP,
        };
        match CASES[case] {
            "sparse" => f.counts[i] += s,
            "cancel-in-half" => {
                f.counts[i] += s;
                f.counts[i ^ 1] -= s;
            }
            "two-same-sign" => {
                f.counts[i] += s;
                f.counts[(i + 1) % 4] += s;
            }
            "phase-drift" => {
                let phase = (seed as usize + t / 3) % 4;
                f.counts[phase] -= 1;
                f.counts[(phase + 1) % 4] += 1;
            }
            "lost-second" => {
                f.counts[i] = 0;
                f.lost = Some(2);
            }
            "outside-label" => f.outside = true,
            "quiet" => {
                if t.is_multiple_of(8) {
                    f.counts[i] += s;
                }
            }
            "late-seal" => {
                f.counts[i] += s;
                f.complete = false;
            }
            "denied-last" => {
                f.counts[i] += s;
                f.cap = 2;
            }
            "no-grant" => {
                f.counts[i] += s;
                f.cap = 0;
            }
            "null" => (),
            _ => unreachable!(),
        }
        f
    })
}

#[derive(Clone, Copy, Default)]
struct Score {
    hits: usize,
    misses: usize,
    false_calls: usize,
    unknown: usize,
    last: usize,
    reads: usize,
    additions: usize,
}

impl Score {
    fn add(&mut self, s: Self) {
        self.hits += s.hits;
        self.misses += s.misses;
        self.false_calls += s.false_calls;
        self.unknown += s.unknown;
        self.last = self.last.max(s.last);
        self.reads += s.reads;
        self.additions += s.additions;
    }

    fn print(self, family: &str, p: Policy) {
        let Self {
            hits,
            misses,
            false_calls,
            unknown,
            last,
            reads,
            additions,
        } = self;
        println!(
            "{family:14} {p:?} {hits:4} {misses:4} {false_calls:4} {unknown:4} {last:2} {reads:4} {additions:5}"
        );
    }
}

fn score(w: &Worlds, f: Frame, trace: Transcript, additions: usize) -> Score {
    let mut s = Score {
        reads: trace.len,
        additions,
        ..Score::default()
    };
    let mut set = ALL;
    let mut answer = [None; 4];
    for (k, &r) in trace.log[..trace.len].iter().enumerate() {
        set = w.narrow(set, r);
        let next = w.decode(set);
        for i in 0..4 {
            if answer[i].is_none() && matches!(next[i], Some(-1 | 1)) {
                if next[i] == Some(f.counts[i] - 1) {
                    s.hits += 1;
                    s.last = k + 1;
                } else {
                    s.false_calls += 1;
                }
            }
        }
        answer = next;
    }
    // An outside event never reaches these four registered counters. Its ID
    // is not in the receiver's vocabulary. Count it as a miss, not a clean bill.
    s.misses = f.counts.iter().filter(|&&x| x != 1).count() + usize::from(f.outside) - s.hits;
    s.unknown = answer.iter().filter(|a| a.is_none()).count();
    s
}

fn family(w: &Worlds, rights: &[u8], p: Policy, seed: u32, case: usize) -> Score {
    let mut total = Score::default();
    for (tick, f) in frames(seed, case).enumerate() {
        let store = Store::seal(f.counts, rights, f.complete);
        let trace = observe(p, &store, f.cap, f.lost, tick);
        if matches!(p, Policy::Local) {
            assert_eq!(
                trace,
                observe(Policy::FlatConditional, &store, f.cap, f.lost, tick)
            );
        }
        total.add(score(w, f, trace, store.additions));
    }
    total
}

fn totals(w: &Worlds, rights: &[u8], p: Policy, seed: u32, print: bool) -> Score {
    let mut total = Score::default();
    for (i, &name) in CASES.iter().enumerate() {
        let s = family(w, rights, p, seed, i);
        total.add(s);
        if print {
            s.print(name, p);
        }
    }
    if print {
        total.print("ALL", p);
    }
    total
}

pub(super) fn protocol() {
    println!(
        "Frozen synthetic replay: calibration seed {CAL}, held-out seed {TEST}; {WINDOWS} consecutive windows per family. Four phase bins with unit reference. No service action."
    );
    println!(
        "One sealed window, deadline 3 read slots. Cap 3 except denied-last=2 / no-grant=0. Root then left half, descend left if nonzero else right; scout quiet nodes on even window indices. Direct leaves rotate from tick modulo 4, need no root."
    );
    println!(
        "Fit only the fixed pair on calibration: most timely signed leaves, then first ascending mask pair. Every decoder admits all 81 ternary residual vectors. Unseen labels have no coverage. No estimates across window boundaries."
    );
    println!(
        "Keep a conditional schedule only for strictly more held-out timely signed hits, no more false claims vs best ordinary non-twin at equal rights/cap. Flat twin must reproduce every read, so cannot favor a recursive implementation. Compare both rights sets; no public primitive."
    );
}

// Both worlds below have a deficit at bin 0, but only a delivered count of
// zero certifies it. Leave the failed read unresolved on the full support.
fn coverage_witness(w: &Worlds) {
    let store = Store::seal([0, 1, 1, 1], TREE, true);
    for lost in [None, Some(3)] {
        let t = observe(Policy::Local, &store, CAP, lost, 0);
        let set = t.log[..t.len].iter().fold(ALL, |s, &r| w.narrow(s, r));
        let answer = w.decode(set);
        assert_eq!(answer[0], if lost.is_none() { Some(-1) } else { None });
        println!(
            "Masked reads {:?} -> signed residuals {answer:?} (None=unknown)",
            &t.log[..t.len]
        );
    }
}

pub(super) fn run(w: &Worlds) {
    coverage_witness(w);
    for (rights, name) in [(TREE, "aligned"), (INTERVALS, "all contiguous")] {
        let mut best_hits = 0;
        let mut best = None;
        for (a, b) in pairs(rights) {
            let p = Policy::Fixed(a, b);
            let s = totals(w, rights, p, CAL, false);
            if best.is_none() || s.hits > best_hits {
                best = Some(p);
                best_hits = s.hits;
            }
        }
        let best = best.expect("nonempty query menu");
        println!(
            "\n{name}: {}/window stored counters; selected {best:?} on calibration ({best_hits} hits). Low bit=bin 0. Each sealed source bin contributes once to every covering counter; charged also when reader has no grant. No counters published for late-seal.",
            rights.len()
        );
        println!(
            "family policy timely-signed missed false-signed unknown-leaves worst-hit-slot reads-attempted source-additions (delay 0=no hits; misses not assigned finite latency)"
        );
        let local = totals(w, rights, Policy::Local, TEST, true);
        totals(w, rights, Policy::FlatConditional, TEST, true);
        let ordinary =
            [best, Policy::Leaves, Policy::RootOnly].map(|p| (p, totals(w, rights, p, TEST, true)));
        let &(p, control) = ordinary
            .iter()
            .max_by_key(|(_, s)| (s.hits, std::cmp::Reverse(s.false_calls)))
            .unwrap();
        let keep = local.hits > control.hits && local.false_calls <= control.false_calls;
        println!(
            "{name} conditional schedule vs strongest non-twin {p:?}: {} vs {} timely signed hits; {} vs {} false claims; keep={keep}. Flat twin has identical transcripts.",
            local.hits, control.hits, local.false_calls, control.false_calls
        );
    }
    println!(
        "Cost of the crossing anchor: all contiguous counters stored in this instrument (extra overlaps paid upstream). Distinct transcripts are not the number of individually identifiable worlds. Anchor assumes one changed leaf; held-out reports do not."
    );
}
