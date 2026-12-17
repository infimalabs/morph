use super::*;
use crate::experimental::icosian::Chart;
use std::{collections::BTreeSet, vec::Vec};

fn tape(mut q: Icosian) -> [i64; 15] {
    std::array::from_fn(|_| {
        let y = q.unit_reading();
        q = q.tick().unwrap();
        y
    })
}

fn keep(y: &[i64; 15], mask: u16) -> [Option<i64>; 15] {
    std::array::from_fn(|i| (mask & (1 << i) != 0).then_some(y[i]))
}

#[test]
fn eight_read_masks_restore_all_basis_states_or_hide_a_cycle() {
    let basis: [_; 8] = std::array::from_fn(|j| {
        let v = std::array::from_fn(|i| i32::from(i == j));
        let q = Icosian::from_roots(v, Chart::Tick).unwrap();
        (q, tape(q))
    });
    let mut trees = 0;
    for mask in (0u16..1 << 15).filter(|m| m.count_ones() == 8) {
        let unique = restore(keep(&basis[0].1, mask)).is_ok();
        trees += usize::from(unique);
        for (q, y) in &basis {
            let restored = restore(keep(y, mask));
            if unique {
                let fixed = restored.unwrap();
                assert_eq!((fixed.state, fixed.readings), (*q, *y));
            } else {
                assert_eq!(restored, Err(Error::Ambiguous));
            }
        }
    }
    assert_eq!(trees, 2025);

    // No rectangle, but 0–6–1–7–2–5 is a six-cycle. Tick 3 is a leaf.
    let cycle = Icosian::from_unit_readings([1, -1, 1, 0, 0, 1, -1, 1]).unwrap();
    let mask = 0x7fff ^ 0b1110_1111;
    assert_eq!(keep(&tape(cycle), mask), keep(&[0; 15], mask));
    assert_eq!(restore(keep(&tape(cycle), mask)), Err(Error::Ambiguous));
}

#[test]
fn seven_times_can_separate_the_roots_but_not_the_whole_lattice() {
    let roots: Vec<_> = Icosian::shell(1).map(tape).collect();
    let mut collides = [false; 1 << 15];
    for (i, x) in roots.iter().enumerate() {
        for y in &roots[..i] {
            let mut agree = 0;
            for t in 0..15 {
                agree |= usize::from(x[t] == y[t]) << t;
            }
            collides[agree] = true;
        }
    }
    // A pair which agrees on a set also agrees on every subset.
    for t in 0..15 {
        let bit = 1 << t;
        for block in collides.chunks_exact_mut(2 * bit) {
            let (without, with) = block.split_at_mut(bit);
            for (a, b) in without.iter_mut().zip(with) {
                *a |= *b;
            }
        }
    }
    let mut seven = 0;
    for (mask, &collision) in collides.iter().enumerate() {
        if !collision {
            assert!(mask.count_ones() >= 7);
            seven += usize::from(mask.count_ones() == 7);
        }
    }
    assert_eq!(seven, 135);
    assert!(collides[0x7f]);
    let mask = 0b1_1101_0111; // 0, 1, 2, 4, 6, 7, 8.
    assert!(!collides[mask]);
    assert_eq!(restore(keep(&roots[0], mask as u16)), Err(Error::Ambiguous));
}

#[test]
fn a_later_lap_can_test_a_retained_fragment_without_proving_continuity() {
    // Pick two genuine histories still tied after the first six observations.
    let prefix = |q| keep(&tape(q), 0b1101_0111);
    let mut seen = std::collections::BTreeMap::new();
    let (x, y) = Icosian::shell(1)
        .find_map(|q| seen.insert(prefix(q), q).map(|old| (old, q)))
        .unwrap();
    let saved = prefix(x);
    let mut survivors = std::collections::BTreeMap::new();
    for q in Icosian::shell(1) {
        let y = tape(q);
        if keep(&y, 0b1101_0111) == saved {
            assert!(survivors.insert(-y[8], q).is_none());
        }
    }
    // Tick 8 was missed. At 23 the sign is reversed. Switching to the
    // second state inside the gap would be indistinguishable from y all along.
    for q in [x, y] {
        let returned = (0..23).fold(q, |state, _| state.tick().unwrap());
        assert_eq!(survivors.get(&returned.unit_reading()), Some(&q));
    }
    // A different lawful return at the same position can also rule out
    // every retained candidate. The old words are not replaced by a fit.
    assert!(Icosian::shell(1).any(|q| !survivors.contains_key(&q.unit_reading())));
}

#[test]
fn circular_correlations_recover_the_metric_not_just_a_root_count() {
    let check = |q: Icosian| {
        let y = tape(q);
        let z: [_; 15] = std::array::from_fn(|t| signed(t, i128::from(y[t])));
        let c = |j: usize| (0..15).map(|t| z[t] * z[(t + j) % 15]).sum::<i128>();
        let [a, b] = q.norm().0;
        let energy = c(0);
        assert_eq!(17 * energy - 8 * c(1) - 14 * c(2) + 12 * c(3), 30 * (a + b));
        energy
    };
    let mut counts = [0; 11];
    for root in Icosian::shell(1) {
        counts[check(root) as usize] += 1;
    }
    assert_eq!(counts, [0, 0, 0, 0, 30, 0, 60, 0, 90, 0, 60]);
    // Singles and pair sums determine the entire quadratic form.
    for i in 0..8 {
        let mut v = [0; 8];
        v[i] = 1;
        check(Icosian::from_roots(v, Chart::Tick).unwrap());
        for j in 0..i {
            v[j] = 1;
            check(Icosian::from_roots(v, Chart::Tick).unwrap());
            v[j] = 0;
        }
    }
}

#[test]
fn even_roots_need_nine_for_detection_and_fourteen_for_correction() {
    let roots: Vec<_> = Icosian::shell(1).map(tape).collect();
    assert_eq!(roots.len(), 240);
    let mut rectangles = BTreeSet::new();
    for (i, x) in roots.iter().enumerate() {
        for y in &roots[..i] {
            let mut support = 0u16;
            for t in 0..15 {
                support |= u16::from(x[t] != y[t]) << t;
            }
            assert!(support.count_ones() >= 4);
            if support.count_ones() == 4 {
                rectangles.insert(support);
            }
        }
    }
    // Zero margins force any four-cell support to be a rectangle.
    assert_eq!(rectangles.len(), 30);
    let mut detectors = BTreeSet::new();
    for mask in 0u16..1 << 15 {
        let distance = rectangles
            .iter()
            .map(|r| (mask & r).count_ones())
            .min()
            .unwrap();
        let observed = keep(&roots[0], mask);
        // If a clean tape also admits an undetected single error, correct
        // must refuse it. Otherwise a nonzero error must fail the exact fit.
        assert_eq!(correct(observed).is_ok(), distance >= 2);
        if distance < 2 {
            continue;
        }
        assert!(mask.count_ones() >= 9);
        if mask.count_ones() == 9 {
            detectors.insert(mask);
        }
        let mut always_corrects = true;
        for (t, sample) in observed.iter().enumerate() {
            if let Some(y) = sample {
                let mut damaged = observed;
                damaged[t] = Some(y - 17);
                assert_eq!(restore(damaged), Err(Error::Inconsistent));
                match correct(damaged) {
                    Ok(fixed) => {
                        assert_eq!(fixed.error, Some((t, -17)));
                        assert_eq!(fixed.readings, roots[0]);
                    }
                    Err(Error::Ambiguous) => always_corrects = false,
                    other => panic!("mask {mask}, tick {t}: {other:?}"),
                }
            }
        }
        assert_eq!(always_corrects, distance >= 3);
        assert_eq!(always_corrects, mask.count_ones() >= 14);
    }
    assert_eq!(detectors.len(), 15);
    for centre in 0..15 {
        let mut mask = 0;
        for t in 0..15 {
            if (t % 3 == centre % 3) == (t % 5 == centre % 5) {
                mask |= 1 << t;
            }
        }
        assert!(detectors.contains(&mask));
    }
}

// C^15 = −I. The symmetric three-step reading uses this sign at either end.
fn golden(y: [i64; 15]) -> [i64; 15] {
    std::array::from_fn(|t| {
        let back = if t < 3 { -y[t + 12] } else { y[t - 3] };
        let ahead = if t >= 12 { -y[t - 12] } else { y[t + 3] };
        back + ahead
    })
}

#[test]
fn one_more_receipt_settles_the_fault_and_revises_two_golden_readouts() {
    let q = Icosian::ONE;
    let y = tape(q);
    let mut wrong = y;
    wrong[0] += 7;
    let mut observed = wrong.map(Some);
    observed[1] = None;
    observed[10] = None;
    // Another lawful tape differs from these 13 words only at tick 6.
    let mut other = y;
    for t in [1, 6, 10] {
        other[t] -= 7;
    }
    other[0] += 7;
    let alternative = restore(other.map(Some)).unwrap();
    assert_ne!(alternative.state, q);
    assert_eq!(tape(alternative.state), other);
    assert_eq!(correct(observed), Err(Error::Ambiguous));
    observed[10] = Some(y[10]);
    let fixed = correct(observed).unwrap();
    assert_eq!(fixed.state, q);
    assert_eq!(fixed.error, Some((0, 7)));
    assert_eq!(fixed.readings, y);
    let old = golden(wrong);
    let new = golden(fixed.readings);
    let twice = golden(new);
    for t in 0..15 {
        assert_eq!(twice[t], new[t] + y[t]);
        let revision = match t {
            3 => -7,
            12 => 7,
            _ => 0,
        };
        assert_eq!(new[t] - old[t], revision);
    }
}

#[test]
fn damaged_words_do_not_narrow_before_the_repair() {
    let mut y = tape(Icosian::ONE).map(Some);
    y[0] = Some(i64::MIN);
    let fixed = correct(y).unwrap();
    assert_eq!(fixed.error, Some((0, i128::from(i64::MIN) - 2)));
    y[1] = Some(i64::MAX);
    assert_eq!(correct(y), Err(Error::Inconsistent));
    let mut large = [None; 15];
    large[..8].fill(Some(0));
    large[7] = Some(1 << 30);
    assert_eq!(restore(large), Err(Error::OutOfRange));
}
