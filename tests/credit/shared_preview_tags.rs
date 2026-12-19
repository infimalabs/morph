use super::{Masses, audit, balanced, project, seed_mass, shared};

#[test]
fn shared_preview_public_tag_prices_distinct_states() {
    let (rows, three) = shared::<7>(5, &[&[2, 3], &[4, 5], &[6]]);
    audit(5, &rows, &three, None);
    assert!(balanced(&rows, &project(&three, |_| [1, 1])));
    assert!(!balanced(
        &rows,
        &project(&three, |s| { [[1, 1], [1, 1], [2, 0]][s] })
    ));

    let (_, four) = shared::<7>(5, &[&[2, 2, 3, 3], &[4, 4, 5, 5], &[6], &[6]]);
    let split = project(&four, |s| [[1, 1], [1, 1], [2, 0], [0, 2]][s]);

    let (one_rows, one) = shared::<6>(3, &[&[3, 4, 5]]);
    assert!(balanced(&one_rows, &project(&one, |_| [1, 2])));
    let (_, six) = shared::<7>(5, &[&[2, 3], &[4, 5], &[6], &[2, 3], &[4, 5], &[6]]);
    let deterministic = project(&six, |s| [[2, 0], [0, 2]][s / 3]);
    for tagged in [&split, &deterministic] {
        assert!(balanced(&rows, tagged));
        for row in 0..rows.len() {
            let mass = seed_mass(tagged, 0, row);
            assert!(mass > 0);
            assert_eq!(mass, seed_mass(tagged, 1, row));
        }
    }
}

#[test]
fn shared_preview_early_tag_allows_both_actors_to_swap_roles() {
    let (rows, fixed) = shared::<5>(3, &[&[2, 2, 3], &[3, 4, 4]]);
    let channel = |seed| [[2, 1], [1, 2]][seed];
    assert!(!balanced(&rows, &project(&fixed, channel)));

    let (_, biased) = shared::<5>(3, &[&[2, 3], &[4]]);
    audit(3, &rows, &biased, None);
    let by_tag: [Masses<5>; 2] = std::array::from_fn(|tag| {
        biased
            .iter()
            .map(|(&(role, tr), mass)| ((role ^ tag, tr), mass.clone()))
            .collect()
    });
    for (tag, paths) in by_tag.iter().enumerate() {
        for row in 0..rows.len() {
            let unit = seed_mass(paths, tag ^ 1, row);
            assert!(unit > 0);
            for seed in 0..2 {
                assert_eq!(seed_mass(paths, seed, row), channel(seed)[tag] * unit);
            }
        }
        assert!(balanced(&rows, &project(paths, |_| [1])));
    }
}
