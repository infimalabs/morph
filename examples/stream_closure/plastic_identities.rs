//! Paid, stamped samples only. Fixture labels and unread targets are scorer-only.
use morph::experimental::{
    joining::{long_checked_order, short_next},
    rank::{infer, next_word},
};

const N: usize = 42;
const EDGE: usize = 18;
const WINDOW: usize = 11;
const BUDGET: usize = 72;
const CUBIC: &[i64] = &[-1, -1, 0, 1];
const QUINTIC: &[i64] = &[-1, 0, 0, 0, -1, 1];
const TURN: &[i64] = &[1, -1, 1];
const ARMS: [&str; 4] = [
    "fixed cubic",
    "fixed quintic",
    "ordinary fit",
    "identity tap",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tape {
    Cubic,
    Turn,
    Drift,
    HiddenTurn,
    CoarseCubic,
    HoleAtTurn,
}

impl Tape {
    fn words(self) -> [i64; N] {
        let mut cubic = [1, 2, 4];
        let tone = [0, 1, 1, 0, -1, -1];
        std::array::from_fn(|t| {
            let a = cubic[0];
            cubic = short_next(cubic).expect("fixture fits i64");
            let disturbance = match self {
                Self::HiddenTurn => tone[t % tone.len()],
                Self::Turn | Self::HoleAtTurn if t >= EDGE => tone[(t - EDGE + 1) % tone.len()],
                Self::Drift if t >= EDGE => 7,
                _ => 0,
            };
            a + disturbance
        })
    }

    fn delivered(self, tick: usize) -> bool {
        match self {
            Self::HiddenTurn | Self::CoarseCubic => tick.is_multiple_of(3),
            Self::HoleAtTurn => tick != EDGE,
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Evidence {
    Gap,
    Building,
    RejectsBoth,
    RejectsLong,
    Admits(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    physical: usize,
    paid: Option<i64>,
    issued: [Option<i64>; 4],
    evidence: Evidence,
    debits: [usize; 4],
}

/// The current receipt does not help form the forecast it settles. A gap
/// invalidates the same native-tick window in every arm.
fn replay(reads: impl IntoIterator<Item = (usize, Option<i64>)>) -> Vec<Row> {
    let mut words = [0; WINDOW];
    let mut count = 0;
    let mut last = None;
    let mut next = [None; 4];
    reads
        .into_iter()
        .map(|(physical, paid)| {
            let consecutive = last.is_some_and(|t| physical.checked_sub(1) == Some(t));
            let issued = if consecutive { next } else { [None; 4] };
            last = Some(physical);
            next = [None; 4];
            let mut debits = [0; 4];
            let evidence = if let Some(value) = paid {
                if !consecutive {
                    count = 0;
                }
                words.rotate_left(1);
                words[WINDOW - 1] = value;
                count = (count + 1).min(WINDOW);
                let history = &words[WINDOW - count..];
                let forecast = |law: &[i64]| next_word(law, history);
                for (i, law) in [CUBIC, QUINTIC].into_iter().enumerate() {
                    if history.len() >= law.len() - 1 {
                        debits[i] += law.len();
                        next[i] = forecast(law);
                    }
                }
                if history.len() == WINDOW {
                    debits[2] += WINDOW * 6;
                    if let Ok(fit) = infer(history, 5) {
                        debits[2] += fit.law.len();
                        next[2] = if fit.law.len() == 1 {
                            Some(0)
                        } else {
                            forecast(&fit.law)
                        };
                    }
                }
                // The control and tap share calculations in this replay but
                // the tap pays independently for both native forecasts.
                debits[3] = debits[0] + debits[1];
                if count < 6 {
                    Evidence::Building
                } else if issued[0].is_some_and(|x| x != value)
                    && issued[1].is_some_and(|x| x != value)
                {
                    Evidence::RejectsBoth
                } else if let Some(order) =
                    long_checked_order(history[history.len() - 6..].try_into().unwrap())
                {
                    // One fresh word tested the long forecast of the earlier five;
                    // the resulting quotient read proposes—not certifies—the order.
                    debits[3] += 18;
                    let law = match order {
                        0 => &[][..],
                        2 => TURN,
                        3 => CUBIC,
                        5 => QUINTIC,
                        _ => unreachable!("the two quotient factors have dimensions two and three"),
                    };
                    debits[3] += law.len();
                    next[3] = if order == 0 { Some(0) } else { forecast(law) };
                    Evidence::Admits(order)
                } else {
                    debits[3] += 3;
                    Evidence::RejectsLong
                }
            } else {
                count = 0;
                Evidence::Gap
            };
            assert!(debits.into_iter().all(|d| d <= BUDGET));
            Row {
                physical,
                paid,
                issued,
                evidence,
                debits,
            }
        })
        .collect()
}

#[derive(Default, Debug)]
struct Score {
    exact: usize,
    wrong: usize,
    refused: usize,
    pre_edge_wrong: usize,
    first_miss: Option<usize>,
    credits: usize,
}

fn run(tape: Tape) -> Vec<Row> {
    let words = tape.words();
    let rows = replay(
        words
            .into_iter()
            .enumerate()
            .map(|(t, word)| (t, tape.delivered(t).then_some(word))),
    );
    let mut scores: [Score; 4] = Default::default();
    for row in &rows {
        for (i, (score, &issued)) in scores.iter_mut().zip(&row.issued).enumerate() {
            score.credits += row.debits[i];
            match issued {
                Some(f) if f == words[row.physical] => score.exact += 1,
                Some(_) => {
                    score.wrong += 1;
                    if row.physical < EDGE {
                        score.pre_edge_wrong += 1;
                    } else {
                        score.first_miss.get_or_insert(row.physical - EDGE);
                    }
                }
                None => score.refused += 1,
            }
        }
    }
    let first = |evidence| {
        rows.iter()
            .find(|r| r.physical >= EDGE && r.evidence == evidence)
            .map(|r| r.physical - EDGE)
    };
    let false_promotions = rows
        .iter()
        .filter(|r| {
            let true_turn = r.physical >= EDGE && matches!(tape, Tape::Turn | Tape::HoleAtTurn);
            !true_turn && r.evidence == Evidence::Admits(5)
        })
        .count();
    println!(
        "{tape:?}: {} paid reads, {N} scored ticks; order-five lag {:?}, both-invalid lag {:?}, false order-five proposals {false_promotions}",
        rows.iter().filter(|r| r.paid.is_some()).count(),
        first(Evidence::Admits(5)),
        first(Evidence::RejectsBoth)
    );
    for (arm, score) in ARMS.into_iter().zip(scores) {
        println!("  {arm}: {score:?}");
    }
    rows
}

#[test]
fn plastic_identities_compare_short_and_long_laws_on_fresh_marked_receipts() {
    let pure = run(Tape::Cubic);
    let turned = run(Tape::Turn);
    let drift = run(Tape::Drift);
    assert!(
        pure[EDGE..]
            .iter()
            .all(|r| r.evidence == Evidence::Admits(3))
    );
    assert!(
        turned[EDGE..]
            .iter()
            .any(|r| r.evidence == Evidence::Admits(5))
    );
    assert!(turned[EDGE..].iter().any(|r| {
        r.issued[0] != r.paid && r.issued[1] == r.paid && r.evidence == Evidence::Admits(5)
    }));
    assert_eq!(drift[EDGE].evidence, Evidence::RejectsBoth);
    // An abrupt offset can briefly pass the quintic without any turn.
    assert_eq!(drift[EDGE + 1].evidence, Evidence::Admits(5));
    assert!(
        drift[EDGE + 5..]
            .iter()
            .all(|r| r.evidence == Evidence::RejectsBoth)
    );
    assert_eq!(pure[..EDGE], turned[..EDGE]);
    // The commitment on the edge itself also precedes the distinguishing word.
    assert_eq!(pure[EDGE].issued, turned[EDGE].issued);
}

#[test]
fn plastic_identities_do_not_treat_missing_or_aliased_marks_as_confirmations() {
    let a = run(Tape::CoarseCubic);
    let b = run(Tape::HiddenTurn);
    assert_eq!(a, b);
    assert!(a.iter().all(|r| r.issued == [None; 4]));
    assert_ne!(Tape::CoarseCubic.words()[1], Tape::HiddenTurn.words()[1]);
    let after_hole = run(Tape::HoleAtTurn);
    assert_eq!(after_hole[EDGE].evidence, Evidence::Gap);
    assert!(
        after_hole[EDGE + 1..=EDGE + 5]
            .iter()
            .all(|r| r.evidence == Evidence::Building && r.issued[3].is_none())
    );
    assert_eq!(after_hole[EDGE + 6].evidence, Evidence::Admits(5));
}
