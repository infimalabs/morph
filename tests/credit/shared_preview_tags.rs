use super::{
    Masses, audit, balanced, installed, interval, mask, notices, project, scheduled, seed_mass,
    shared, worst,
};

// Copies sharing a policy have the same conditional word likelihoods.
// Sum their joint seed/tag weights before visiting the installed words.
fn role_columns<const R: usize>(seeds: &[(usize, [usize; 2])]) -> [[usize; 2]; R] {
    let mut columns = [[0; 2]; R];
    for &(role, [yes, no]) in seeds {
        columns[role][0] += yes;
        columns[role][1] += no;
    }
    columns
}

#[test]
fn shared_preview_public_tag_prices_distinct_states() {
    let (rows, three) = shared::<7>(5, &[&[2, 3], &[4, 5], &[6]]);
    audit(5, &rows, &three, None);
    assert!(balanced(&rows, &project(&three, |_| [1, 1]), mask::<7>()));
    assert!(!balanced(
        &rows,
        &project(&three, |s| [[1, 1], [1, 1], [2, 0]][s]),
        mask::<7>()
    ));

    let split = role_columns::<3>(&[(0, [1, 1]), (1, [1, 1]), (2, [1, 0]), (2, [0, 1])]);

    let (one_rows, one) = shared::<6>(3, &[&[3, 4, 5]]);
    let (n, d) = audit(3, &one_rows, &one, None);
    assert_eq!(10 * n, d);
    assert!(balanced(&one_rows, &project(&one, |_| [1, 2]), mask::<6>()));
    let copies = [0, 1].map(|tag| [0, 1, 2].map(|role| (role, [tag, 1 - tag])));
    let deterministic = role_columns::<3>(copies.as_flattened());
    assert_eq!(split, deterministic); // Four and six seeds induce the same role law.
    let tagged = project(&three, |role| split[role]);
    assert!(balanced(&rows, &tagged, mask::<7>()));
    for row in 0..rows.len() {
        let mass = seed_mass(&tagged, 0, row);
        assert!(mass > 0);
        assert_eq!(mass, seed_mass(&tagged, 1, row));
    }
}

#[test]
fn shared_preview_early_tag_allows_both_actors_to_swap_roles() {
    let (rows, fixed) = shared::<5>(3, &[&[2, 2, 3], &[3, 4, 4]]);
    let channel = |seed| [[2, 1], [1, 2]][seed];
    assert!(!balanced(&rows, &project(&fixed, channel), mask::<5>()));

    let (_, biased) = shared::<5>(3, &[&[2, 3], &[4]]);
    audit(3, &rows, &biased, None);
    // Swapping roles preserves every public word after projecting the seed.
    for tag in 0..2 {
        for row in 0..rows.len() {
            let unit = seed_mass(&biased, 1, row);
            assert!(unit > 0);
            for seed in 0..2 {
                assert_eq!(
                    seed_mass(&biased, seed ^ tag, row),
                    channel(seed)[tag] * unit
                );
            }
        }
    }
}

#[test]
fn shared_preview_fixed_tag_needs_the_same_half_of_both_columns() {
    let (rows, paths) = scheduled::<7>(5, 1, 7, &[&[3, 4], &[5, 6]], false);
    super::check_prefixes(5, &paths);
    let eligible = interval(1, 7);
    let roles = [0, 1, 0];
    let law = [1, 2, 1];
    for (rates, balanced_law) in [([5, 10, 15], true), ([5, 12, 15], false)] {
        let joint =
            std::array::from_fn::<_, 3, _>(|s| [rates[s], 20 - rates[s]].map(|p| law[s] * p));
        let copies = std::array::from_fn::<_, 3, _>(|s| (roles[s], joint[s]));
        let columns = role_columns::<2>(&copies);
        let tagged = project(&paths, |role| columns[role]);
        assert_eq!(balanced(&rows, &tagged, eligible), balanced_law);
        if balanced_law {
            let (n, d) = worst(&tagged);
            assert_eq!(14 * n, d);
        }
        let half =
            |w: &[usize; 2]| (0..2).all(|tag| 2 * w[tag] == joint.iter().map(|c| c[tag]).sum());
        assert_eq!(joint.iter().any(half), balanced_law);
    }
}

#[test]
fn shared_preview_a_private_early_choice_breaks_the_surplus_partition_rule() {
    const D: usize = 3;
    let rows = notices::<D>(2);
    let mut paths = Masses::<D>::new();
    // The independent dispatcher coin picks a candidate other than the seed.
    // The public bit then selects either the seed or that candidate.
    for seed in 0..D {
        for other in (0..D).filter(|&i| i != seed) {
            for (row, &s) in rows.iter().enumerate() {
                let bit = usize::from(s & (1 << seed) == 0);
                let omit = [seed, other][bit];
                assert!(s & (1 << omit) != 0);
                let trace = installed(2, s, 1 << omit, omit, bit);
                paths
                    .entry((seed, trace))
                    .or_insert_with(|| vec![0; rows.len()])[row] += 1;
            }
        }
    }
    let public = project(&paths, |_| [1]);
    assert!(balanced(&rows, &public, mask::<D>()));
    let (n, d) = worst(&public);
    assert_eq!(2 * n, d);
    assert_eq!(public.len(), 2 * D); // Both symbols use every omission.
}
