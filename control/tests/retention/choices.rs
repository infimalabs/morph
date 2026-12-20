use morph_control::retention::{Entry, Refusal, Release, Selection, Slot, prepare};

const fn priced(bytes: usize, loss: u64, movement: u64) -> Entry {
    Entry {
        bytes: Some(bytes),
        release: Release::Priced { loss, movement },
    }
}

const fn held(bytes: usize) -> Entry {
    Entry {
        bytes: Some(bytes),
        release: Release::Hold,
    }
}

// Only the small oracle uses a subset mask. Score loss from the omitted
// entries directly and compare those flags in identity order.
fn exhaustive(entries: &[Entry], cap: usize, base: usize) -> Option<Vec<bool>> {
    (0..1 << entries.len())
        .filter_map(|mask| {
            let mut total = base as u128;
            let mut bill = 0;
            let omitted: Vec<_> = (0..entries.len()).map(|i| mask & (1 << i) == 0).collect();
            for (entry, &omit) in entries.iter().zip(&omitted) {
                if !omit {
                    total += entry.bytes.unwrap() as u128;
                } else if let Release::Priced { loss, movement } = entry.release {
                    bill += u128::from(loss) + u128::from(movement);
                } else {
                    return None;
                }
            }
            (total <= cap as u128).then_some((bill, omitted))
        })
        .min()
        .map(|(_, omitted)| omitted.into_iter().map(|omit| !omit).collect())
}

fn choose(entries: &[Entry], cap: usize, base: usize) -> Result<Vec<bool>, Refusal> {
    let prepared = prepare(entries, cap, base)?;
    let (slots, output) = prepared.storage();
    let mut scratch = vec![Slot::default(); slots];
    let mut flags = vec![false; output];
    Ok(
        match prepared.solve(&mut scratch, &mut flags, usize::MAX)? {
            Selection::All => vec![true; entries.len()],
            Selection::Chosen { keep, .. } => keep.to_vec(),
        },
    )
}

#[test]
fn exact_choices_match_independent_subsets() {
    for seed in 0..10 {
        let mut entries = [priced(0, 0, 0); 7];
        for (i, entry) in entries.iter_mut().enumerate() {
            *entry = if (i + seed) % 4 == 0 {
                held((i + seed) % 3)
            } else {
                priced((i * 3 + seed) % 8, ((i + seed) % 3) as u64, (i % 2) as u64)
            };
        }
        for reverse in [false, true] {
            if reverse {
                entries.reverse();
            }
            for cap in 0..=29 {
                let expected = exhaustive(&entries, cap, 2);
                let actual = choose(&entries, cap, 2);
                if let Some(keep) = expected {
                    assert_eq!(
                        actual,
                        Ok(keep),
                        "seed {seed}, reversed {reverse}, cap {cap}"
                    );
                } else {
                    let floor: usize = 2 + entries
                        .iter()
                        .filter(|e| e.release == Release::Hold)
                        .map(|e| e.bytes.unwrap())
                        .sum::<usize>();
                    assert_eq!(actual, Err(Refusal::MandatoryExcess((floor - cap) as u128)));
                }
            }
        }
    }
}

#[test]
fn full_scan_precedes_preference_even_near_limits() {
    let mut entries = [priced(1, u64::MAX, u64::MAX); 80];
    entries[79] = held(2);
    assert_eq!(
        prepare(&entries, 82, 1).unwrap().solve(&mut [], &mut [], 0),
        Ok(Selection::All)
    );
    let keep = choose(&entries, 4, 1).unwrap();
    assert_eq!(
        keep.iter()
            .enumerate()
            .filter_map(|(i, &b)| b.then_some(i))
            .collect::<Vec<_>>(),
        [0, 79]
    );
    assert_eq!(
        prepare(&entries, 2, 1).unwrap_err(),
        Refusal::MandatoryExcess(1)
    );

    // No narrowing of either accounting or score arithmetic.
    let entries = [
        priced(usize::MAX, u64::MAX, u64::MAX),
        priced(2, u64::MAX, 0),
        priced(1, u64::MAX, 1),
    ];
    assert_eq!(choose(&entries, usize::MAX, 0), Ok(vec![false, true, true]));
    assert_eq!(
        choose(&[held(usize::MAX), held(2)], usize::MAX, 1),
        Err(Refusal::MandatoryExcess(3))
    );
    let mut entries = [held(1); 80];
    entries[79].bytes = None;
    assert_eq!(
        prepare(&entries, 1, 0).unwrap_err(),
        Refusal::UnknownSize(79)
    );
    entries[79] = Entry {
        bytes: Some(1),
        release: Release::Coupled,
    };
    assert_eq!(prepare(&entries, 100, 0).unwrap_err(), Refusal::Coupled(79));
}

#[test]
fn incomplete_search_never_marks_a_victim() {
    let entries = [priced(1, 1, 0), priced(3, 10, 1), priced(0, 0, 0), held(1)];
    let prepared = prepare(&entries, 4, 0).unwrap();
    let mut slots = [Slot::default(); 2];
    let mut keep = [true; 4];
    assert_eq!(
        prepared.solve(&mut slots[..1], &mut keep, 100),
        Err(Refusal::Storage(2, 4))
    );
    assert_eq!(
        prepared.solve(&mut slots, &mut keep[..3], 100),
        Err(Refusal::Storage(2, 4))
    );
    assert_eq!(
        prepared.solve(&mut slots, &mut keep, 5),
        Err(Refusal::Work(5))
    );
    assert_eq!(keep, [true; 4]);
    let Selection::Chosen {
        keep: optimum,
        work,
    } = prepared.solve(&mut slots, &mut keep, 100).unwrap()
    else {
        panic!("constrained")
    };
    assert_eq!(optimum, [false, true, true, true]);
    assert_eq!(
        prepared.solve(&mut slots, &mut keep, work - 1),
        Err(Refusal::Work(work - 1))
    );
    assert_eq!(keep, [false, true, true, true]);
    assert_eq!(
        prepare(&entries, 1, 0)
            .unwrap()
            .solve(&mut [], &mut keep, 0),
        Ok(Selection::Chosen {
            keep: &[false, false, true, true],
            work: 0
        })
    );
}
