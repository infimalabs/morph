//! Two readers hear only B. The scorer has the clean wave and the offsets.
use super::super::{ORDER, strides::shuffle};
use super::{fresh, sample};
use morph::experimental::stream::{Decision, Reader, Reason};

pub(super) fn disturbance(t: usize) -> i64 {
    ((17 * t + 3) % 5) as i64 - 2
}

const RUN: usize = 48;

fn shuffled() -> [i64; RUN] {
    let mut offsets = std::array::from_fn(disturbance);
    shuffle(&mut offsets, &mut 1);
    // No delay gives even two complete repeats across this record.
    for lag in 1..=RUN / 2 {
        assert_ne!(offsets[lag..], offsets[..RUN - lag]);
    }
    offsets
}

fn score_parts(reader: &Reader, wave: i64, dirt: i64) {
    let split = reader.split().unwrap();
    assert_eq!(split.law(), [1, 0, 1, 1, 1, 0, 1]);
    assert_eq!(split.blocks().len(), 2);
    let mut parts = reader.parts();
    let mut total = 0;
    for block in split.blocks() {
        let expected = match block.power() {
            [1, -1, 1] => wave,
            [1, 1, 1, 1, 1] => dirt,
            other => panic!("unexpected block {other:?}"),
        };
        let part = parts.next().unwrap();
        assert_eq!(part.value, part.scale * i128::from(expected));
        total += part.value / part.scale;
    }
    assert!(parts.next().is_none());
    assert_eq!(total, i128::from(wave + dirt));
    assert_eq!(reader.forecast(), Some(wave + dirt));
}

#[test]
fn the_disturbance_is_a_second_learned_recurrence() {
    let mut original = fresh();
    let mut reader = Reader::new(ORDER, 0).unwrap();
    for gain in [1, 2] {
        for t in 0..RUN {
            let b = gain * sample(t)[1];
            original.push(b);
            reader.push(b);
        }
    }
    let mut baseline = [0; 3];
    let mut joint = [0; 3];
    let mut pairs = 0;
    let mut admitted = false;
    for t in 0..RUN {
        let wave = sample(t)[1];
        let dirt = disturbance(t);
        let word = wave + dirt;
        let score = |issued| match issued {
            Some(value) if value == word => 0,
            Some(_) => 1,
            None => 2,
        };
        baseline[score(original.pending.map(|(_, value)| value))] += 1;
        joint[score(reader.forecast())] += 1;
        // Do not count the forecast that qualifies the proposal as admitted.
        if admitted {
            score_parts(&reader, wave, dirt);
            pairs += 1;
        }
        original.push(word);
        let event = reader.push(word);
        match t + 1 {
            1 => assert_eq!(
                event,
                Decision::Rejoined {
                    since: 96,
                    reason: Reason::JointMiss
                }
            ),
            2..=15 => assert!(matches!(event, Decision::Learning(_))),
            16 => assert_eq!(event, Decision::Proposed),
            17 => {
                assert_eq!(event, Decision::Admitted);
                admitted = true;
            }
            _ => assert_eq!(event, Decision::Tracking),
        }
    }
    println!(
        "B right/wrong/withheld: Stream {baseline:?}, assembler {joint:?}, admitted pairs {pairs}"
    );
    assert_eq!(baseline[1], 1);
    assert_eq!(joint, [32, 1, 15]);
    assert_eq!(pairs, 31);

    // The same shuffled block, both from scratch and after admission. No
    // reset or boundary marker for the reader carrying the split.
    let mut cold = Reader::new(ORDER, 0).unwrap();
    let mut miss = None;
    let mut revoked = None;
    for (t, offset) in shuffled().into_iter().enumerate() {
        let word = sample(t)[1] + offset;
        assert!(cold.forecast().is_none());
        assert!(matches!(cold.push(word), Decision::Learning(_)));
        if miss.is_none() {
            let forecast = reader.forecast().unwrap();
            if forecast != word {
                miss = Some(t);
            }
        } else {
            assert_eq!(reader.forecast(), None);
        }
        let event = reader.push(word);
        if let Some(first) = miss {
            assert!(reader.parts().next().is_none());
            if let Decision::Rejoined { since, reason } = event {
                assert_eq!(since, (3 * RUN + first) as u64);
                assert_eq!(reason, Reason::NoFit);
                assert_eq!(t, first + 4);
                revoked = Some(t);
            }
            if revoked.is_some() {
                assert!(reader.split().is_none());
            }
        }
    }
    println!("shuffle: cold silent, carried miss {miss:?}, revoked {revoked:?} (zero-based)");
    assert!(revoked.is_some());
}
