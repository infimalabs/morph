//! One measured scalar stream; forecasts are scored before the new word is used.
use morph::experimental::joining::{long_next, restore, short_next};
use morph::experimental::rank::{Abstain, AfterMiss, Reader, Verdict};

// Oldest word first: the turn x² − x + 1, the cubic x³ − x − 1 and their
// product, the parent quintic x⁵ − x⁴ − 1.
const TURN: usize = 0;
const CUBIC: usize = 1;
const QUINTIC: usize = 2;

// Six exact words: five to fit the parent and a sixth that must match it. A
// miss keeps only the refuting word, so five further observations requalify.
fn reader() -> Reader {
    let laws = vec![vec![1, -1, 1], vec![-1, -1, 0, 1], vec![-1, 0, 0, 0, -1, 1]];
    Reader::new(laws, 6, 0, AfterMiss::Restart).unwrap()
}

fn last(words: &[i64]) -> Verdict {
    let mut reader = reader();
    words.iter().map(|&w| reader.push(w)).last().unwrap()
}

pub fn report() {
    let s = [2, -3, 4];
    let lift = |v| restore(v, [0, 0]).unwrap();
    assert_eq!(lift(short_next(s).unwrap()), long_next(lift(s)).unwrap());
    // Same latest triple, different fifth-order continuation.
    assert_eq!(long_next([1, 0, 0, 0, 0]).unwrap()[4], 1);
    assert_eq!(long_next(lift([0; 3])).unwrap()[4], 0);
    // A turn history steps down to the turn; silence fits both factors and
    // selects neither; a sixth word off the parent fits nothing.
    assert!(matches!(
        last(&[1, 0, -1, -1, 0, 1]),
        Verdict::StepDown { law: TURN, .. }
    ));
    assert_eq!(last(&[0; 6]), Verdict::Abstain(Abstain::Several));
    assert_eq!(
        last(&[0, 0, 0, 0, 0, 1]),
        Verdict::Abstain(Abstain::Neither)
    );

    let mut reader = reader();
    let mut next = Verdict::Abstain(Abstain::TooFew);
    let mut tape = [0; 36];
    let mut cubic = [1, -2, 3];
    const POLICIES: [&str; 4] = [
        "checked handoff",
        "always cubic",
        "always quintic",
        "always withhold",
    ];
    let mut forecasts = [0; POLICIES.len()];
    let mut missed = Vec::new();
    let mut misses = [0; POLICIES.len()];
    for t in 0..tape.len() {
        let sample = cubic[0]
            + if (12..24).contains(&t) {
                [1, 0, -1, -1, 0, 1][t % 6]
            } else {
                0
            };
        cubic = short_next(cubic).unwrap();
        match next {
            Verdict::Forecast { value, .. } | Verdict::StepDown { value, .. } => {
                forecasts[0] += 1;
                if value != sample {
                    missed.push(t);
                }
            }
            Verdict::Overflow => panic!("fixture exceeds word range"),
            _ => {}
        }
        if t >= 3 {
            let prediction = short_next(tape[t - 3..t].try_into().unwrap()).unwrap()[2];
            forecasts[1] += 1;
            misses[1] += usize::from(prediction != sample);
        }
        if t >= 5 {
            let prediction = long_next(tape[t - 5..t].try_into().unwrap()).unwrap()[4];
            forecasts[2] += 1;
            misses[2] += usize::from(prediction != sample);
        }
        tape[t] = sample;
        next = reader.push(sample);
        match t {
            5 | 29 => assert!(matches!(next, Verdict::StepDown { law: CUBIC, .. })),
            17 => assert!(matches!(next, Verdict::Forecast { law: QUINTIC, .. })),
            _ => {}
        }
    }
    misses[0] = missed.len();
    assert_eq!(forecasts, [20, 33, 31, 0]);
    assert_eq!(missed, [12, 24]);
    // Price all ticks, including acquisition. Integer weights make ties exact.
    let loss = |miss: usize, abstain: usize| -> [usize; POLICIES.len()] {
        std::array::from_fn(|i| miss * misses[i] + abstain * (tape.len() - forecasts[i]))
    };
    assert_eq!(loss(1, 0), [2, 14, 8, 0]);
    assert_eq!(loss(20, 1), [56, 283, 165, 36]); // c = 1/20: withhold
    assert_eq!(loss(10, 1), [36, 143, 85, 36]); // withhold / handoff tie
    assert_eq!(loss(4, 1), [24, 59, 37, 36]); // c = 1/4: handoff
    assert_eq!(loss(11, 6), [118, 172, 118, 216]); // handoff / quintic tie
    assert_eq!(loss(1, 1), [18, 17, 13, 36]); // quintic
    assert_eq!(loss(1, 3), [50, 23, 23, 108]); // quintic / cubic tie
    assert_eq!(loss(1, 4), [66, 26, 28, 144]); // cubic
    for (i, name) in POLICIES.iter().enumerate() {
        println!(
            "{name}: {} forecasts / {} ticks, {} misses, {} withheld",
            forecasts[i],
            tape.len(),
            misses[i],
            tape.len() - forecasts[i]
        );
    }
    println!(
        "after ticks 5, 17, 29: 3, 5, 3 active forecast words; ticks 12 and 24 miss, five further observed counts to requalify"
    );
}

#[test]
fn delay_budget_separates_growth_from_settling() {
    // Clearing the denominator in 1 − x^(−a) − x^(−b) at x = p/q.
    // Each upper bracket isolates the minimizer even among noncoprime competitors.
    for (n, p, q) in [(2, 7_i64, 4_i64), (3, 4, 3), (4, 5, 4)] {
        for b in 2..=n {
            for a in 1..b {
                let residual = p.pow(b) - q.pow(a) * p.pow(b - a) - q.pow(b);
                let sign = if (a, b) == (n - 1, n) { 1 } else { -1 };
                assert_eq!(residual.signum(), sign, "delays {a},{b} at {p}/{q}");
            }
        }
    }

    // (1,4) settles but grows faster than plastic: 4/3 separates their rates.
    assert!(4_i64.pow(4) - 4_i64.pow(3) * 3 - 3_i64.pow(4) < 0);
    assert!(4_i64.pow(3) - 4 * 3_i64.pow(2) - 3_i64.pow(3) > 0);

    // At x = −3/4 the quartic is positive, at zero it is −1. Together
    // with the positive bound r < 5/4 this puts rs < 15/16 in Vieta's law.
    let quartic = |p: i64, q: i64| p.pow(4) - p * q.pow(3) - q.pow(4);
    assert!(quartic(-3, 4) > 0 && quartic(0, 1) < 0);
    assert!(quartic(1, 1) < 0 && quartic(5, 4) > 0);

    // Same plastic growth factor, but the five-slot clock admits a pure turn.
    let start = [1, 1, 0, -1, -1];
    let mut state = start;
    for expected in [0, 1, 1, 0, -1, -1] {
        state = long_next(state).unwrap();
        assert_eq!(state[4], expected);
    }
    assert_eq!(state, start);
}
