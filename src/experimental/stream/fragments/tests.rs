use super::{Check, Fragments, Unknown, Verdict};
use crate::experimental::stream::Reader;
use std::vec::Vec;

const ORDER: usize = 7;
const CYCLE: [i64; 7] = [3, 1, 4, 1, 5, 9, 2];

fn cycle(t: u64) -> i64 {
    CYCLE[(t % 7) as usize]
}

/// `early` from tick 0, `gap` lost ticks, then `late(t)` for twice the
/// order ceiling: the first tick at which a fresh fit can be taught.
fn tape(early: &[i64], gap: u64, late: impl Fn(u64) -> i64) -> Vec<Option<i64>> {
    let from = early.len() as u64 + gap;
    let mut tape: Vec<_> = early.iter().copied().map(Some).collect();
    tape.extend((0..gap).map(|_| None));
    tape.extend((from..from + 2 * ORDER as u64).map(|t| Some(late(t))));
    tape
}

/// Forecasts before every tick, and the first tick with any check.
fn play(f: &mut Fragments, tape: &[Option<i64>]) -> (Vec<Option<i64>>, Option<u64>) {
    let mut forecasts = Vec::new();
    let mut first = None;
    for (t, sample) in tape.iter().enumerate() {
        forecasts.push(f.forecast());
        match sample {
            Some(v) => {
                f.push(*v);
            }
            None => f.miss(),
        }
        if first.is_none() && !f.checks().is_empty() {
            first = Some(t as u64);
        }
    }
    (forecasts, first)
}

/// The same reader restarted at each lost tick, without retention.
fn plain(tape: &[Option<i64>]) -> Vec<Option<i64>> {
    let mut reader = Reader::new(ORDER, 0).unwrap();
    let mut forecasts = Vec::new();
    for sample in tape {
        forecasts.push(reader.forecast());
        match sample {
            Some(v) => {
                reader.push(*v);
            }
            None => reader = Reader::new(ORDER, 0).unwrap(),
        }
    }
    forecasts
}

fn checks(early: &[i64], gap: u64, late: impl Fn(u64) -> i64) -> Vec<Check> {
    let tape = tape(early, gap, late);
    let mut f = Fragments::new(ORDER, 2 * ORDER, 4).unwrap();
    let (forecasts, first) = play(&mut f, &tape);
    assert_eq!(forecasts, plain(&tape));
    // The evidence arrives with the fresh fit, not before.
    assert_eq!(first, Some(tape.len() as u64 - 1));
    assert!(f.checks().iter().all(|c| c.at == first.unwrap()));
    f.checks().to_vec()
}

#[test]
fn a_return_at_another_phase_fits_the_law_but_not_the_trajectory() {
    use Verdict::{Agrees, Contradicts};
    // Ten words cannot teach the seven-word cycle (fourteen can), but they
    // hold three complete windows. Five hold none.
    for (len, shift, law, phase) in [
        (10, 0, Agrees, Agrees),
        (10, 3, Agrees, Contradicts { tick: 9 }),
        (5, 0, Verdict::Unknown(Unknown::TooShort), Agrees),
        (
            5,
            3,
            Verdict::Unknown(Unknown::TooShort),
            Contradicts { tick: 4 },
        ),
    ] {
        let early: Vec<i64> = (0..len).map(cycle).collect();
        let [check] = checks(&early, 3, |t| cycle(t + shift))[..] else {
            panic!("one piece");
        };
        assert_eq!((check.start, check.law, check.phase), (0, law, phase));
    }
}

#[test]
fn a_fresh_start_after_whole_cycles_ties_with_continuation() {
    // The return starts the cycle afresh. Only the elapsed time modulo seven
    // separates it from a continuation.
    let early: Vec<i64> = (0..5).map(cycle).collect();
    for gap in 1..=16 {
        let back = 5 + gap;
        let [check] = checks(&early, gap, |t| cycle(t - back))[..] else {
            panic!("one piece");
        };
        assert_eq!(check.phase == Verdict::Agrees, back % 7 == 0, "gap {gap}");
    }
}

#[test]
fn retention_is_bounded_and_unsupported_reversal_is_unknown() {
    // Six short stretches between lost ticks, then the cycle returns.
    let mut tape = Vec::new();
    for len in [3, 5, 2, 6, 4, 5] {
        tape.extend((0..len).map(|_| None::<i64>));
        let t = tape.len() as u64;
        tape.extend((t..t + len).map(|t| Some(cycle(t))));
    }
    tape.push(None);
    let t = tape.len() as u64;
    let returning = |late: fn(u64) -> i64| {
        let mut tape = tape.clone();
        tape.extend((t..t + 2 * ORDER as u64).map(|t| Some(late(t))));
        tape
    };
    let same = returning(cycle);
    let changed = returning(|t| [2, 7, 1, 8, 2, 8, 1][(t % 7) as usize]);
    for (tape, phase) in [
        (&same, Verdict::Agrees),
        (&changed, Verdict::Contradicts { tick: 0 }),
    ] {
        let mut f = Fragments::new(ORDER, 2, 3).unwrap();
        let (forecasts, _) = play(&mut f, tape);
        assert_eq!(forecasts, plain(tape));
        let starts: Vec<u64> = f.kept().map(|p| p.start).collect();
        assert_eq!(starts, [26, 36, 45]);
        for piece in f.kept() {
            assert!(piece.head.len() <= 2 && piece.tail.len() <= 2);
            let ticks = piece.start as usize..(piece.start + piece.len) as usize;
            assert!(tape[ticks].iter().all(Option::is_some));
        }
        for c in f.checks() {
            assert_eq!(c.law, Verdict::Unknown(Unknown::TooShort));
            match phase {
                Verdict::Contradicts { .. } => {
                    assert!(matches!(c.phase, Verdict::Contradicts { .. }));
                }
                _ => assert_eq!(c.phase, phase),
            }
        }
        // Dropping every short stretch learns nothing about them.
        let mut dropped = Fragments::new(ORDER, 2, 0).unwrap();
        assert_eq!(play(&mut dropped, tape).0, forecasts);
        assert_eq!((dropped.kept().count(), dropped.checks()), (0, &[][..]));
    }

    // Doubling has no integer inverse; the free-phase law still decides.
    let [check] = checks(&[5, 6], 1, |t| 1 << (t - 3))[..] else {
        panic!("one piece");
    };
    assert_eq!(check.law, Verdict::Contradicts { tick: 1 });
    assert_eq!(check.phase, Verdict::Unknown(Unknown::NotInvertible));

    // Fibonacci runs back with alternating signs and exhausts i64 long
    // before two hundred lost ticks.
    let fibonacci = |t: u64| {
        let (mut a, mut b) = (1i64, 1i64);
        for _ in 202..t {
            (a, b) = (b, a + b);
        }
        a
    };
    let [check] = checks(&[1, 1], 200, fibonacci)[..] else {
        panic!("one piece");
    };
    assert_eq!(check.law, Verdict::Unknown(Unknown::TooShort));
    assert_eq!(check.phase, Verdict::Unknown(Unknown::Overflow));
}

#[test]
fn a_jitter_inside_a_run_leaves_no_fragment() {
    // One wrong word with no lost tick: whatever the reader does with its
    // known law, the words it relearns from are resolved, not kept.
    let tape: Vec<_> = (0..60u64)
        .map(|t| Some(cycle(t) + i64::from(t == 30)))
        .collect();
    let mut f = Fragments::new(ORDER, 2 * ORDER, 4).unwrap();
    let (forecasts, _) = play(&mut f, &tape);
    assert_eq!(forecasts, plain(&tape));
    assert_eq!(f.kept().count(), 0);
    assert!(forecasts[31 + 2 * ORDER..].iter().all(Option::is_some));
}
