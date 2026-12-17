//! Only the scorer knows the boundaries. The learner gets one number at a time.
use super::super::ordered::{fresh, sample};
use super::{Score, Settings, Stream, score};

fn bank() -> Stream {
    Stream::new(&Settings::default(), &[1.0], 1).unwrap()
}

// Report offsets within this slice, including the first word of the first
// whole correct period under one law (which can only be confirmed later).
fn listen(
    reader: &mut Stream,
    label: &str,
    words: impl Iterator<Item = i64>,
    period: usize,
) -> Score {
    let mut total = Score::default();
    let mut miss = None;
    let mut first = None;
    let mut last = None;
    let mut run = 0;
    for (i, word) in words.enumerate() {
        let issued = reader.pending;
        let outcome = score(issued.map(|(_, value)| value), word);
        total.add(outcome);
        if outcome < 0 {
            miss.get_or_insert(i);
        }
        let hit = issued.filter(|_| outcome > 0).map(|(law, _)| law);
        if hit != last || hit.is_none() {
            run = 0;
        }
        if let Some(law) = hit {
            run += 1;
            if run == period {
                first.get_or_insert((i + 1 - period, law));
            }
        }
        last = hit;
        reader.push(word);
    }
    let first = first.map(|(i, law)| (i, &reader.laws[law]));
    println!("{label}: {total:?}, first miss {miss:?}, first sustained (offset, law) {first:?}");
    total
}

#[test]
fn scalar_three_phase_sum_hides_live_inputs() {
    for start in [bank, fresh] {
        let (mut sum, mut off) = (start(), start());
        for t in 0..60 {
            let phases = sample(t);
            assert_ne!(phases, [0; 3]);
            sum.push(phases.into_iter().sum());
            off.push(0);
            assert_eq!(sum.pending, off.pending);
            assert_eq!(sum.marks[t].verdict, off.marks[t].verdict);
            assert_eq!(sum.laws, off.laws);
        }
        assert_eq!(sum.words(), off.words());
        // The same gain change on two physically different histories.
        let gain = |t| {
            let [a, b, c] = sample(t);
            2 * a + b + c
        };
        let gained = listen(&mut sum, "twice A after balance", (60..120).map(gain), 6);
        let silent = listen(
            &mut off,
            "twice disconnected A",
            std::iter::repeat_n(0, 60),
            6,
        );
        assert!(gained.right >= 36);
        assert_eq!(silent.wrong, 0);
        let (law, next) = sum.pending.unwrap();
        assert_eq!(next, gain(120));
        assert_eq!(sum.laws[law], [1, -1, 1]);
        assert_eq!(law < sum.given, sum.given == 3);

        // A second, independent five-tick clock. No hint to split the sum.
        let composite = (0..120).map(|t| gain(t) + [1, 3, -2, 2, -4][t % 5]);
        let mut mixed = start();
        let result = listen(&mut mixed, "six plus five", composite, 30);
        assert!(result.right >= 90);
        let (law, _) = mixed.pending.unwrap();
        // (x² − x + 1)(1 + x + x² + x³ + x⁴).
        assert_eq!(mixed.laws[law], [1, 0, 1, 1, 1, 0, 1]);
        assert!(law >= mixed.given);
    }
}

#[test]
fn scalar_three_phase_interleave_keeps_the_clock_through_a_missing_leg() {
    for mut reader in [bank(), fresh()] {
        println!("seeds {:?}", reader.laws);
        for (stage, gain, impulse) in [
            ("balanced", 1, 0),
            ("twice B", 2, 0),
            ("one impulse", 2, 7),
            ("B disconnected", 0, 0),
            ("clean return", 1, 0),
        ] {
            let words = (0..48).flat_map(|t| {
                let [a, b, c] = sample(t);
                [a + if t == 0 { impulse } else { 0 }, gain * b, c]
            });
            let result = listen(&mut reader, stage, words, 18);
            assert!(result.right >= 108, "{stage}: {result:?}");
            if stage != "balanced" {
                assert!(result.wrong > 0, "{stage}");
            }
            let (law, next) = reader.pending.unwrap();
            assert_eq!(next, sample(0)[0]);
            assert!(law >= reader.given);
            assert_eq!(reader.laws[law], [1, 0, 0, -1, 0, 0, 1]);
        }
    }
}
