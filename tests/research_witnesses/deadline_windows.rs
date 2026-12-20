use super::{Buckets, DAYS, assign};
use morph::partition::ordered::{CostCell, Span, minimum_cost};

const INTERVALS: usize = DAYS * (DAYS + 1) / 2;
const ALL_DATES: u8 = (1 << DAYS) - 1;
type Record = [u8; INTERVALS];

fn interval(first: usize, last: usize) -> u8 {
    ((2 << last) - 1) ^ ((1 << first) - 1)
}

fn cell(first: usize, last: usize) -> usize {
    last * (last + 1) / 2 + first
}

fn contained(jobs: &[u8], dates: u8) -> usize {
    jobs.iter().filter(|&&job| job & !dates == 0).count()
}

fn checkpoint(slots: Buckets, old: &[u8]) -> Option<Record> {
    let mut h = [0; INTERVALS];
    for last in (0..DAYS).rev() {
        for first in 0..=last {
            let capacity: u8 = slots[first..=last].iter().sum();
            let mut value = capacity.checked_sub(contained(old, interval(first, last)) as u8)?;
            if first > 0 {
                value = value.min(h[cell(first - 1, last)]);
            }
            if last + 1 < DAYS {
                value = value.min(h[cell(first, last + 1)]);
            }
            h[cell(first, last)] = value;
        }
    }
    Some(h)
}

fn limit(saved: &Record, dates: u8) -> u8 {
    let mut ordered = [0; DAYS];
    let mut count = 0;
    for day in 0..DAYS {
        if dates & (1 << day) != 0 {
            ordered[count] = day;
            count += 1;
        }
    }
    let ordered = &ordered[..count];
    let mut scratch = [CostCell::default(); DAYS];
    let cost = minimum_cost(count, &mut scratch, |start| {
        move |end| Span::Cost(u128::from(saved[cell(ordered[start], ordered[end - 1])]))
    })
    .unwrap();
    cost.try_into().unwrap() // Singletons cost at most the total slots on these dates.
}

fn accepts(saved: &Record, batch: &[u8]) -> bool {
    (1..=ALL_DATES).all(|dates| contained(batch, dates) <= usize::from(limit(saved, dates)))
}

fn oracle(mut slots: Buckets, old: &[u8], new: impl Iterator<Item = u8> + Clone) -> bool {
    assign(old.iter().copied().chain(new), &mut slots)
}

#[test]
fn ordered_windows_restore_mixed_batches_and_next_refusal() {
    let mut old_choices = [0; INTERVALS + 1]; // zero pads a short list; it is not a job.
    for last in 0..DAYS {
        for first in 0..=last {
            old_choices[1 + cell(first, last)] = interval(first, last);
        }
    }
    for slots in super::calendars() {
        for (i, &a) in old_choices.iter().enumerate() {
            for (j, &b) in old_choices.iter().enumerate().skip(i) {
                for &c in &old_choices[j..] {
                    let jobs = [a, b, c];
                    let old = &jobs[jobs.partition_point(|&job| job == 0)..];
                    let record = checkpoint(slots, old);
                    assert_eq!(record.is_some(), oracle(slots, old, std::iter::empty()));
                    if let Some(saved) = record {
                        compare_restarted(slots, old, &saved);
                    }
                }
            }
        }
    }
}

fn compare_restarted(slots: Buckets, old: &[u8], saved: &Record) {
    if old.iter().all(|&job| (job + 1).is_power_of_two()) {
        let mut due = [0; DAYS];
        for &job in old {
            due[job.count_ones() as usize - 1] += 1;
        }
        for (last, expected) in super::headroom(slots, due).into_iter().enumerate() {
            assert_eq!(saved[cell(0, last)], expected as u8);
        }
    }
    for dates in 1..=ALL_DATES {
        let maximum = usize::from(limit(saved, dates));
        assert!(oracle(slots, old, std::iter::repeat_n(dates, maximum)));
        assert!(!oracle(slots, old, std::iter::repeat_n(dates, maximum + 1)));
    }
    for first in 0..=ALL_DATES {
        for second in first..=ALL_DATES {
            let offers = [first, second];
            let batch = &offers[offers.partition_point(|&offer| offer == 0)..];
            let expected = oracle(slots, old, batch.iter().copied());
            assert_eq!(
                accepts(saved, batch),
                expected,
                "{slots:?} {old:?} {batch:?}"
            );
            if !expected {
                // Retry from the same six bytes. The refused jobs are not
                // passed to either the restored reader or the direct oracle.
                for next in 1..=ALL_DATES {
                    assert_eq!(
                        accepts(saved, &[next]),
                        oracle(slots, old, std::iter::once(next))
                    );
                }
            }
        }
    }
}

#[test]
fn overlapping_spans_and_holes_in_old_windows() {
    let slots = [1; DAYS];
    let ends = 0b101;
    // Singleton covers [0,1] and [1,2] both attain their saved minimum,
    // but their union leaves one slot, not the sum of their two minima.
    let old = [0b011, 0b110];
    let saved = checkpoint(slots, &old).unwrap();
    assert_eq!(limit(&saved, 0b001) + limit(&saved, 0b100), 2);
    assert_eq!(limit(&saved, ends), 1);
    assert!(oracle(slots, &old, std::iter::once(ends)));
    assert!(!oracle(slots, &old, [ends, ends].into_iter()));

    let whole = [ALL_DATES];
    let hole = [ends];
    let saved = checkpoint(slots, &whole).unwrap();
    assert_eq!(checkpoint(slots, &hole), Some(saved));
    assert!(accepts(&saved, &[ends, ends]));
    assert!(oracle(slots, &whole, [ends, ends].into_iter()));
    assert!(!oracle(slots, &hole, [ends, ends].into_iter()));

    let empty = [0; DAYS];
    let saved = checkpoint(empty, &[]).unwrap();
    assert_eq!(limit(&saved, 0), 0);
    assert!(accepts(&saved, &[]));
    assert!(!accepts(&saved, &[ends]));
}
