//! Detect planted scalar steps using raw meters of different widths.

// Each decoder carries its previous numerator; its denominator never changes.
const ARMS: [(&str, i32); 4] = [("H-L2", 1), ("H/3", 3), ("(H+L2)/5", 5), ("(H-L1)/2", 2)];
const THRESHOLD: i32 = 2;
const FLAT: [i32; 6] = [8; 6];
const STEPS: [i32; 6] = [8, 8, 12, 12, 8, 8];

type Errors = (i32, i32, i32); // common offset, low-channel error, high-channel error

fn readings(x: i32, (common, low, high): Errors) -> [i32; 3] {
    [
        x + common + low,
        2 * x + common + low,
        3 * x + common + high,
    ]
}

fn numerators([l1, l2, h]: [i32; 3]) -> [i32; 4] {
    [h - l2, h, h + l2, h - l1]
}

/// The change in a numerator, compared without rounding the decoded level.
fn alarm(delta: i32, denominator: i32) -> i32 {
    if delta.abs() >= THRESHOLD * denominator {
        delta.signum()
    } else {
        0
    }
}

#[derive(Clone, Copy, Default)]
struct Score {
    hits: usize,
    misses: usize,
    false_alarms: usize,
}

fn tape(signal: &[i32], errors: [Errors; 2], scores: &mut [Score; 4]) {
    let mut previous = numerators(readings(signal[0], errors[0]));
    for (t, pair) in signal.windows(2).enumerate() {
        let next = numerators(readings(pair[1], errors[(t + 1) % 2]));
        let truth = (pair[1] - pair[0]).signum(); // used only in scoring
        for (i, &(_, denominator)) in ARMS.iter().enumerate() {
            let call = alarm(next[i] - previous[i], denominator);
            let s = &mut scores[i];
            s.hits += usize::from(truth != 0 && call == truth);
            s.misses += usize::from(truth != 0 && call != truth);
            s.false_alarms += usize::from(call != 0 && call != truth);
        }
        previous = next;
    }
}

fn states(common: &[i32], separate: &[i32]) -> impl Iterator<Item = Errors> + Clone {
    common.iter().flat_map(move |&c| {
        separate
            .iter()
            .flat_map(move |&l| separate.iter().map(move |&h| (c, l, h)))
    })
}

pub(super) fn print() {
    println!(
        "Can a raw two/three difference tell a change in the signal from a change in the meter?"
    );
    println!(
        "Six ticks, starting at 0: flat {FLAT:?}; stepped {STEPS:?}, up at 2 and down at 4. Only the scorer sees the planted events."
    );
    println!(
        "At each tick the raw readings are L1=x+c+l, L2=2x+c+l and H=3x+c+h. The two low probes are alternatives at different widths under the same error, not extra information for a detector."
    );
    println!(
        "Clean: c=l=h=0. Common: c=-3 or +3. Separate: l,h=-1 or +1, all sign pairs. Both: combine them. Unlisted errors are zero. For every ordered pair A,B of allowed error states (including A=B), use the tape A,B,A,B,A,B. These are exhaustive transitions, not frequencies on a host."
    );
    println!(
        "First reading sets the level. A signed change of magnitude at least {THRESHOLD} is an alarm. Hit only on the step tick in the right direction; any other alarm is false; a wrong direction also misses the step."
    );
    println!(
        "Work per level: decoder | raw widths read | additions/subtractions to form numerator"
    );
    let work = [("2,3", 1), ("3", 0), ("2,3", 1), ("1,3", 1)];
    for ((name, _), (widths, ops)) in ARMS.into_iter().zip(work) {
        println!("  {name} | {widths} | {ops}");
    }
    println!(
        "All arms store one previous numerator after startup. Each compares one temporal subtraction against a fixed threshold in numerator units; no division in the alarm. Reads and arithmetic are not timings."
    );
    println!(
        "Keep H-L2 as a general recommendation only if it never has more misses or false alarms than any comparator in any row and strictly improves at least one count somewhere against each."
    );
    print!("stream | errors | tapes");
    for (name, _) in ARMS {
        print!(" | {name}");
    }
    println!(" (each: hits/misses/false)");
    let mut unbeaten = [true; 3];
    let mut better = [false; 3];
    for (stream, signal) in [("flat", &FLAT), ("steps", &STEPS)] {
        for (noise, common, separate) in [
            ("clean", &[0][..], &[0][..]),
            ("common", &[-3, 3], &[0]),
            ("separate", &[0], &[-1, 1]),
            ("both", &[-3, 3], &[-1, 1]),
        ] {
            let mut scores = [Score::default(); 4];
            let mut tapes = 0;
            let allowed = states(common, separate);
            for a in allowed.clone() {
                for b in allowed.clone() {
                    tape(signal, [a, b], &mut scores);
                    tapes += 1;
                }
            }
            let ours = scores[0];
            for (i, other) in scores[1..].iter().enumerate() {
                unbeaten[i] &=
                    ours.misses <= other.misses && ours.false_alarms <= other.false_alarms;
                better[i] |= ours.misses < other.misses || ours.false_alarms < other.false_alarms;
            }
            print!("  {stream} | {noise} | {tapes}");
            for s in scores {
                print!(" | {}/{}/{}", s.hits, s.misses, s.false_alarms);
            }
            println!();
        }
    }
    let keep = unbeaten.into_iter().zip(better).all(|(u, b)| u && b);
    println!(
        "General recommendation by the frozen test: {}.",
        if keep { "KEEP" } else { "DROP" }
    );
}
