use super::{
    Arm, BlockClock, Brackets, Charge, Even, GOLDEN, Grow, Nap, PLASTIC, Rule, Sparse, Tally,
    Warning, amended,
};

fn includes_ladder(mode: &str, kind: &str, stride: i32) -> bool {
    match mode {
        "--account=slack-timer" => matches!(kind, "golden" | "golden2" | "golden3" | "golden2a"),
        "--account=slack-twins" => matches!(kind, "golden" | "golden2" | "golden2a" | "golden2b"),
        "--account=slack-even" => matches!(
            kind,
            "golden" | "golden2" | "golden2a" | "golden2a+even" | "golden2aa" | "golden2aa-even"
        ),
        "--account=slack-strides" => !matches!(
            kind,
            "golden2a" | "golden2b" | "golden2a+even" | "golden2aa" | "golden2aa-even"
        ),
        _ => stride == 1 && kind == "golden",
    }
}

// The break-even hold, then for `--warned` golden at reach 2 as `doze`, a sleeping stepper that
// learns from every gap of a waking block, or for an account mode that stepper keeping the account
// of every rung by bracket, with slack grown by the ratio between its rungs or, where a rung takes
// the law more than once, by the ratio of the law. `--account=slack-strides` keeps it on the
// golden, plastic and doubling ladders and on every second and third rung of the golden and
// plastic ones, with both growths; `--account=slack-twins` on the golden ladder and, grown by the
// law, on every second golden rung counted from the break-even hold, from one step above it and
// from one step below it; `--account=slack-even` on the golden ladder, on every second golden rung
// from the break-even hold and from one step above it, and, with the break-even hold moved alone,
// on the second with that hold added and on every second golden rung counted from two steps above
// that hold, with it and without it; `--account=slack-timer` on the golden ladder and, grown by
// the law, on every second and third golden rung and the second from one step above.
pub(super) fn sparse_arms(even: Even, mode: &str) -> Vec<Arm> {
    let mut arms = Vec::new();
    let mut add = |name: String, rule| {
        arms.push(Arm {
            name,
            rule,
            quiet: None,
            carry: None,
            warning: Warning::Unheard,
        })
    };
    add(format!("hold-{}", even.hold), Rule::Fixed(even.hold));
    let strides = mode == "--account=slack-strides";
    let twins = mode == "--account=slack-twins";
    let evens = mode == "--account=slack-even";
    let timers = mode == "--account=slack-timer";
    let slack = strides || twins || evens || timers;
    assert!(slack || mode == "--warned", "unknown arm bank {mode}");
    for (kind, reach, law, stride) in [
        ("golden", 2, GOLDEN, 1),
        ("plastic", 3, PLASTIC, 1),
        ("doubling", 1, 2.0, 1),
        // every second and third rung of the golden and plastic ladders
        ("golden2", 2, GOLDEN, 2),
        ("golden3", 2, GOLDEN, 3),
        ("plastic2", 3, PLASTIC, 2),
        ("plastic3", 3, PLASTIC, 3),
        // the other every second rung of the golden ladder, counted from one step above the
        // break-even hold and from one below
        ("golden2a", 2, GOLDEN, 2),
        ("golden2b", 2, GOLDEN, 2),
        // that ladder from one step above with the break-even hold, every second rung counted
        // from two steps above it, and those rungs without it, for `evens` alone
        ("golden2a+even", 2, GOLDEN, 2),
        ("golden2aa", 2, GOLDEN, 2),
        ("golden2aa-even", 2, GOLDEN, 2),
    ] {
        if !includes_ladder(mode, kind, stride) {
            continue;
        }
        let ratio = law.powi(stride); // between the rungs of the ladder
        let (seed, amend) = amended(kind, even.hold);
        let tally = Tally {
            reach,
            amend,
            ..Tally::seed(seed)
        };
        let words: &[&str] = if slack {
            &["doze-slack-ladder", "doze-slack-law", "doze-slack-cross"]
        } else {
            &["doze"]
        };
        for &word in words {
            // Where a rung takes the law once, the ratio of the law is that of the ladder. The
            // twins and the ladders of the break-even hold are billed with the spacing grown by
            // the ratio of the law alone. Every second golden or plastic rung is also billed with
            // the spacing grown by the other ratio: one flavor between the rungs, the other in
            // the slack.
            if word == "doze-slack-law" && stride == 1
                || (twins || evens || timers) && word == "doze-slack-ladder" && stride > 1
                || word == "doze-slack-cross"
                    && !(strides && matches!(kind, "golden2" | "plastic2"))
            {
                continue;
            }
            let by = match word {
                "doze-slack-law" => law,
                "doze-slack-cross" if law == GOLDEN => PLASTIC,
                "doze-slack-cross" => GOLDEN,
                _ => ratio,
            };
            let billed = Tally {
                charge: Charge::Ledger,
                kept: slack.then(|| {
                    Box::new(Brackets {
                        slack: Some(Grow::Ladder(by)),
                        ..Default::default()
                    })
                }),
                ..tally.clone()
            };
            let sparse = Box::new(Sparse {
                stay: true,
                nap: Some(Nap {
                    clock: BlockClock::starting_at(billed.step.hold()),
                    blocks: 0,
                    woken: 0,
                    compared: 0,
                    slept: 0,
                }),
                ..Sparse::seed(billed, Grow::Never)
            });
            add(format!("{word}-reach-{reach}-{kind}"), Rule::Sparse(sparse));
        }
    }
    arms
}
