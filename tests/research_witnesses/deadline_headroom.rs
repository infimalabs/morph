#[path = "deadline_windows.rs"]
mod deadline_windows;

const DAYS: usize = 3;
type Buckets = [u8; DAYS];
type Margin = [i8; DAYS];

fn add(left: Buckets, right: Buckets) -> Buckets {
    std::array::from_fn(|i| left[i] + right[i])
}

fn prefix(deltas: Margin) -> Margin {
    let mut sum = 0;
    deltas.map(|delta| {
        sum += delta;
        sum
    })
}

fn suffix_min(mut values: Margin) -> Margin {
    for day in (0..DAYS - 1).rev() {
        values[day] = values[day].min(values[day + 1]);
    }
    values
}

fn headroom(slots: Buckets, due: Buckets) -> Margin {
    suffix_min(prefix(std::array::from_fn(|day| {
        slots[day] as i8 - due[day] as i8
    })))
}

fn tighten(saved: Margin, removed: Buckets) -> Margin {
    let cumulative = prefix(removed.map(|count| count as i8));
    suffix_min(std::array::from_fn(|day| saved[day] - cumulative[day]))
}

fn admit_compact(saved: &mut [u8; DAYS], batch: Buckets) -> bool {
    let candidate = tighten(saved.map(|byte| i8::from_le_bytes([byte])), batch);
    if candidate[0] < 0 {
        return false;
    }
    *saved = encode(candidate);
    true
}

fn encode(margin: Margin) -> [u8; DAYS] {
    margin.map(|value| value.to_le_bytes()[0])
}

// The ordinary due-date schedule pairs the kth earliest job with the kth
// earliest slot. The oracle below instead tries all injective assignments.
fn dates(buckets: Buckets) -> impl DoubleEndedIterator<Item = usize> + Clone {
    buckets
        .into_iter()
        .enumerate()
        .flat_map(|(day, count)| std::iter::repeat_n(day, usize::from(count)))
}

fn due_date_order(slots: Buckets, due: Buckets) -> bool {
    let mut slots = dates(slots);
    dates(due).all(|deadline| slots.next().is_some_and(|slot| slot <= deadline))
}

fn assign(mut jobs: impl Iterator<Item = u8> + Clone, slots: &mut [u8]) -> bool {
    let Some(dates) = jobs.next() else {
        return true;
    };
    for day in 0..slots.len() {
        if dates & (1 << day) != 0 && slots[day] > 0 {
            slots[day] -= 1;
            let found = assign(jobs.clone(), slots);
            slots[day] += 1;
            if found {
                return true;
            }
        }
    }
    false
}

fn oracle(mut slots: Buckets, due: Buckets) -> bool {
    assign(
        dates(due).rev().map(|deadline| (2 << deadline) - 1),
        &mut slots,
    )
}

fn calendars() -> impl Iterator<Item = Buckets> {
    (0..3_u8.pow(DAYS as u32)).map(|mut key| {
        std::array::from_fn(|_| {
            let count = key % 3;
            key /= 3;
            count
        })
    })
}

fn single(day: usize, count: u8) -> Buckets {
    let mut buckets = [0; DAYS];
    buckets[day] = count;
    buckets
}

#[test]
fn deadline_headroom_restart_and_tightening() {
    for slots in calendars() {
        for due in calendars() {
            let opening = headroom(slots, due);
            assert_eq!(opening[0] >= 0, oracle(slots, due));
            for batch in calendars() {
                let requested = add(due, batch);
                let feasible = oracle(slots, requested);
                assert_eq!(due_date_order(slots, requested), feasible);
                assert_eq!(tighten(opening, batch), headroom(slots, requested));
                let mut compact = encode(opening);
                assert_eq!(admit_compact(&mut compact, batch), feasible);
                let committed = if feasible { requested } else { due };
                assert_eq!(compact, encode(headroom(slots, committed)));
                for (day, capacity) in slots.into_iter().enumerate() {
                    for loss in 0..=capacity {
                        let taken = single(day, loss);
                        let mut reduced = slots;
                        reduced[day] -= loss;
                        let tightened = tighten(compact.map(|b| i8::from_le_bytes([b])), taken);
                        assert_eq!(tightened, headroom(reduced, committed));
                        let can_remove = oracle(reduced, committed);
                        assert_eq!(tightened[0] >= 0, can_remove);
                        let (calendar, saved) = if can_remove {
                            (reduced, encode(tightened))
                        } else {
                            (slots, compact)
                        };
                        // Only these bytes survive a restart. The full
                        // record is the actual due histogram, not H recached.
                        let raw_due = committed.map(|n| n.to_le_bytes()[0]);
                        for day in 0..DAYS {
                            let next = single(day, 1);
                            let mut resumed = saved;
                            let next_due = add(raw_due, next);
                            let expected = oracle(calendar, next_due);
                            assert_eq!(due_date_order(calendar, next_due), expected);
                            assert_eq!(admit_compact(&mut resumed, next), expected);
                            let due_after = if expected { next_due } else { raw_due };
                            assert_eq!(resumed, encode(headroom(calendar, due_after)));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn deadline_headroom_distinguishes_each_smaller_admission_limit() {
    for slots in calendars() {
        for left in calendars().filter(|&due| oracle(slots, due)) {
            for right in calendars().filter(|&due| oracle(slots, due)) {
                let a = headroom(slots, left);
                let b = headroom(slots, right);
                for day in 0..DAYS {
                    if a[day] < b[day] {
                        let at_limit = single(day, a[day] as u8);
                        let over = single(day, a[day] as u8 + 1);
                        assert!(oracle(slots, add(left, at_limit)));
                        assert!(!oracle(slots, add(left, over)));
                        assert!(oracle(slots, add(right, over)));
                    }
                }
            }
        }
    }
}

#[test]
fn deadline_headroom_loses_information_when_rights_change() {
    let slots = [1, 1, 0];
    let (late, mixed) = ([0, 2, 0], [1, 1, 0]);
    assert_eq!(headroom(slots, late), headroom(slots, mixed));
    assert!(oracle([0, 2, 0], late));
    assert!(!oracle([0, 2, 0], mixed));
    let early = single(0, 1);
    for (calendar, a, b) in [([1, 2, 0], late, mixed), (slots, [0, 1, 0], [1, 0, 0])] {
        assert!(oracle(calendar, add(a, early)));
        assert!(!oracle(calendar, add(b, early)));
    }

    // Same deadline counts, but X and Y exchange deadlines. Cancelling X
    // leaves different slack to admit one new early job.
    let cancel_x = |names: [usize; 2]| single(names[1], 1);
    assert!(oracle(slots, add(cancel_x([0, 1]), early)));
    assert!(!oracle(slots, add(cancel_x([1, 0]), early)));

    // One hoped-for slot is not one guaranteed slot; readiness at day 1
    // also strands the early slot even when that slot really exists.
    assert!(oracle([1, 0, 0], [0, 1, 0]));
    assert!(!oracle([0, 0, 0], [0, 1, 0]));
    assert!(!assign(std::iter::once(0b010), &mut [1, 0, 0]));
}
