//! Mark a cell once even if several neighbours touch it. Cells with the same
//! label and set of surviving exterior partners have identical child rules.
use super::*;
use std::collections::BTreeSet;

#[test]
fn exterior_area() {
    let pieces = pieces();
    let (roots, states, edges) = graph(&pieces);
    let weights = contact_weights(&edges);
    let live: BTreeSet<_> = states
        .iter()
        .zip(&weights)
        .filter_map(|(&s, &w)| (w > 0).then_some(s))
        .collect();
    let mut cells = BTreeMap::new();
    let mut weight = 0;
    for i in 0..3 {
        let mut partners = Vec::new();
        for (&s, &w) in states[..roots].iter().zip(&weights) {
            if s.0 == i && s.2 != ZERO.0 && w > 0 {
                weight += w;
                partners.push(s);
            }
        }
        partners.sort_unstable();
        cells.insert((i, partners), 1_i64);
    }
    assert_eq!(weight, 36_852);
    let mass = |[a, b, c]: [i64; 3]| {
        Plastic::int(i128::from(a)) * X_INV * X_INV
            + Plastic::int(i128::from(b))
            + Plastic::int(i128::from(c)) * X_INV
    };
    let unit = mass([1; 3]); // Areas in units of |R₂|.
    let mut scale = ONE;
    let mut previous_mass = unit;
    let mut interior_seam = false;
    for k in 0..=64 {
        let mut all = [0; 3];
        let mut exterior = [0; 3];
        let mut children = BTreeMap::new();
        for ((i, partners), count) in cells {
            all[i] += count;
            if !partners.is_empty() {
                exterior[i] += count;
            } else if let &[(u, p), (v, q)] = pieces[i].as_slice() {
                // This entire parent is free of exterior. Its two children meet.
                interior_seam |= live.contains(&Contact(u, v, ((q - p) * X_INV).0));
            }
            if k == 64 {
                continue;
            }
            for &child in &pieces[i] {
                let mut next = Vec::new();
                for &Contact(_, j, d) in &partners {
                    next.extend(
                        child_contacts(child, Plastic(d), &pieces[j]).filter(|s| live.contains(s)),
                    );
                }
                next.sort_unstable();
                next.dedup();
                *children.entry((child.0, next)).or_default() += count;
            }
        }
        let bulk = std::array::from_fn(|i| all[i] - exterior[i]);
        let m = mass(exterior);
        let persistent = scale * mass(all);
        let flipped = scale * (mass(bulk) - m);
        assert_eq!(persistent, unit);
        assert_eq!(persistent - flipped, scale * (m + m));
        if k > 0 {
            assert!(!previous_mass.below(X_INV * m));
        }
        if k % 16 == 0 {
            println!(
                "depth {k}: affected area {:.6}",
                m.approx() / mass(all).approx()
            );
        }
        if k == 64 {
            assert!(exterior.iter().any(|&n| n > 0));
            assert!(bulk.iter().any(|&n| n > 0));
        }
        previous_mass = m;
        scale = scale * X_INV;
        cells = children;
    }
    assert!(interior_seam);
}
