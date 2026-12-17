//! Three labeled pieces, one contraction, and a finite overlap certificate.
use super::{Exact, Plastic, apply, plastic_frame, shrink};
use std::collections::BTreeMap;

// Substitution in zero-based labels: 1 -> 2, 2 -> 3, 3 -> 12.
const WORDS: [&[usize]; 3] = [&[1], &[2], &[0, 1]];
const ZERO: Plastic = Plastic([0, 0, 0]);
const ONE: Plastic = Plastic([1, 0, 0]);
const X: Plastic = Plastic([0, 1, 0]);
const X_INV: Plastic = Plastic([-1, 0, 1]);

// For the tile equation of each letter: source tile and prefix translation
// in Z[α], where α is the complex embedding of X. The only nonempty prefix is 1.
type Pieces = [Vec<(usize, Plastic)>; 3];

fn pieces() -> Pieces {
    let mut edges = Pieces::default();
    for (source, word) in WORDS.into_iter().enumerate() {
        let mut prefix = ZERO;
        for &letter in word {
            edges[letter].push((source, prefix));
            prefix = prefix + [ONE, X, X * X][letter];
        }
    }
    edges
}

// Squared modulus under the complex embedding, evaluated in the real ring:
// α² = -ρ α - 1/ρ and α + ᾱ = -ρ, αᾱ = 1/ρ.
fn modulus_squared(Plastic([a, b, c]): Plastic) -> Plastic {
    let t = shrink(1);
    let a = Plastic::int(a) - Plastic::int(c) * t;
    let b = Plastic::int(b) - Plastic::int(c) * X;
    a * a - X * a * b + t * b * b
}

// For Ri ∩ (Rj + shift), follow both children under the common contraction.
// Identical tiles at zero shift are NOT roots of the overlap search.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Contact(usize, usize, [i128; 3]);

// One candidate per neighbour occurrence, in word order. Range, liveness and
// multiplicity belong to the caller; the shift is measured from the marked child.
fn child_contacts(
    (u, p): (usize, Plastic),
    shift: Plastic,
    neighbours: &[(usize, Plastic)],
) -> impl Iterator<Item = Contact> {
    neighbours
        .iter()
        .map(move |&(v, q)| Contact(u, v, ((shift + q - p) * X_INV).0))
}

fn in_range(shift: Plastic) -> bool {
    modulus_squared(shift).below(Plastic::int(64))
}

fn graph(pieces: &Pieces) -> (usize, Vec<Contact>, Vec<Vec<usize>>) {
    let mut states = Vec::new();
    let mut ids = BTreeMap::new();
    let mut intern = |key, states: &mut Vec<Contact>| {
        *ids.entry(key).or_insert_with(|| {
            let index = states.len();
            states.push(key);
            index
        })
    };
    // In the chart, e1 = 1−α², e2 = α−α². Every actual contact has
    // |shift'| < 8. Writing shift' = A + Bα gives |B| < 16, |A| < 19;
    // both coordinates of the chart images of 1 and α have modulus < 1.
    let e1 = ONE - X * X;
    let e2 = X - X * X;
    for m in -35..=35 {
        for n in -35..=35 {
            let shift = Plastic::int(m) * e1 + Plastic::int(n) * e2;
            if !in_range(shift) {
                continue;
            }
            for i in 0..3 {
                for j in 0..3 {
                    if shift != ZERO || i != j {
                        intern(Contact(i, j, shift.0), &mut states);
                    }
                }
            }
        }
    }

    // Termination: |shift'| < 8 in the complex place, and |shift| < 70
    // at the real place (division by ρ, adding at most 1). These simultaneous
    // bounds enclose finitely many vectors in the cubic Minkowski lattice.
    let roots = states.len();
    let mut edges = Vec::new();
    while let Some(&Contact(i, j, shift)) = states.get(edges.len()) {
        let mut children = Vec::new();
        for &child in &pieces[i] {
            for next in child_contacts(child, Plastic(shift), &pieces[j]) {
                if in_range(Plastic(next.2)) {
                    children.push(intern(next, &mut states));
                }
            }
        }
        edges.push(children);
    }
    (roots, states, edges)
}

// Delete dead ends, then certify B w <= (79/60) w on the surviving graph.
const GROWTH_NUMERATOR: u64 = 79;
const GROWTH_DENOMINATOR: u64 = 60;

fn contact_weights(edges: &[Vec<usize>]) -> Vec<u64> {
    let mut live: Vec<_> = (0..edges.len()).collect();
    let mut weights = vec![1_u64; edges.len()];
    loop {
        let before = live.len();
        live.retain(|&i| {
            let has_child = edges[i].iter().any(|&j| weights[j] != 0);
            if !has_child {
                weights[i] = 0;
            }
            has_child
        });
        if live.len() == before {
            break;
        }
    }
    let num = GROWTH_NUMERATOR;
    let den = GROWTH_DENOMINATOR;
    assert!(Plastic::int(i128::from(num)).below(Plastic::int(i128::from(den)) * X));

    let mut next = weights.clone();
    for _ in 0..1024 {
        let mut certified = true;
        for &i in &live {
            let total = den * edges[i].iter().map(|&j| weights[j]).sum::<u64>();
            certified &= total <= num * weights[i];
            next[i] = 1 + total.div_ceil(num);
        }
        if certified {
            return weights;
        }
        std::mem::swap(&mut weights, &mut next);
    }
    panic!("contact graph exceeded the rational growth certificate");
}

fn contact_bound(pieces: &Pieces) -> (usize, usize, usize, u64) {
    let (roots, _, edges) = graph(pieces);
    let weights = contact_weights(&edges);
    (
        roots,
        edges.len(),
        weights.iter().filter(|&&w| w > 0).count(),
        *weights.iter().max().expect("contacts"),
    )
}

#[cfg(test)]
#[path = "exterior.rs"]
mod exterior;

#[cfg(test)]
#[path = "incidence.rs"]
mod incidence;

// Check each occurrence, not sampled prefixes: from Lx, every tick adds
// the lift of the current label. The first levels form L(R); the other levels
// are disjoint from it off null ties by the tile-area and contact certificates.
fn certify_tower(pieces: &Pieces) -> [Plastic; 2] {
    let (v, l) = plastic_frame();
    let [t, u] = v;
    assert!((Plastic::int(64) * t).below(Plastic::int(49))); // |α| < 7/8
    assert!((ONE + X * X).below(Plastic::int(4) * t)); // Im(α) > 1/2
    assert!(Plastic::int(5).below(Plastic::int(4) * X));
    assert!((Plastic::int(3) * X).below(Plastic::int(4)));
    let q = [[t, u - ONE], [t - ONE, u], [t - ONE, u - ONE]];
    assert_eq!(q[0], apply(&l, [-ONE, ZERO]));
    for (source, word) in WORDS.into_iter().enumerate() {
        let mut position = [ZERO; 2];
        for (tick, &label) in word.iter().enumerate() {
            let digit = if tick == 0 { ZERO } else { ONE };
            assert!(pieces[label].contains(&(source, digit)));
            let offset = if digit == ZERO { [ZERO; 2] } else { q[0] };
            assert_eq!(position, offset);
            position = std::array::from_fn(|axis| position[axis] + q[label][axis]);
        }
        assert_eq!(position, apply(&l, q[source]));
    }
    assert_eq!([q[0][0] - q[2][0], q[0][1] - q[2][1]], [ONE, ZERO]);
    assert_eq!([q[1][0] - q[2][0], q[1][1] - q[2][1]], [ZERO, ONE]);

    // Relative tile areas (t², 1, t) obey the exact graph equations.
    let [[a, b], [c, d]] = l;
    let det = a * d - b * c;
    assert_eq!(det, t);
    let mass = [t * t, ONE, t];
    for (label, children) in pieces.iter().enumerate() {
        let balance = children.iter().fold(ZERO, |sum, &(i, _)| sum + mass[i]);
        assert_eq!(mass[label], det * balance);
    }
    let mut duration = [ZERO; 2];
    for (word, m) in WORDS.into_iter().zip(mass) {
        duration[word.len() - 1] = duration[word.len() - 1] + m;
    }
    let [one_tick, two_ticks] = duration;
    let total = one_tick + two_ticks;
    assert_eq!(det * (one_tick + Plastic::int(2) * two_ticks), total);
    let shares = [Plastic::int(2) - X, X - ONE];
    assert!(shares.iter().all(|&fraction| ZERO.below(fraction)));
    assert_eq!(shares.map(|fraction| total * fraction), duration);
    shares
}

pub(super) fn print() {
    let pieces = pieces();
    let [one_tick, two_ticks] = certify_tower(&pieces);
    let (roots, states, live, max_weight) = contact_bound(&pieces);
    let growth = GROWTH_NUMERATOR as f64 / GROWTH_DENOMINATOR as f64;
    let dimension = 2.0 * growth.ln() / X.approx().ln();
    println!("\nPlastic Rauzy domain: R1 = L R3; R2 = L R1 ∪ (L R3 + v − e2); R3 = L R2.");
    println!(
        "  L(R) returns after one, one, or two turns on L(R1), L(R2), or L(R3), off the ties."
    );
    println!(
        "  Conditional on L(R): one turn 2−rho ≈ {:.6}; two turns rho−1 ≈ {:.6}.",
        one_tick.approx(),
        two_ticks.approx()
    );
    println!(
        "  Contact certificate: {roots} seeds, {states} states, {live} live; growth ≤ {GROWTH_NUMERATOR}/{GROWTH_DENOMINATOR} (max weight {max_weight})."
    );
    println!(
        "  Area 1 by lattice coverage and null overlap; boundary dimension upper bound ≈ {dimension:.6}."
    );
}

#[test]
fn plastic_tile_contacts_and_return() {
    let pieces = pieces();
    certify_tower(&pieces);
    contact_bound(&pieces);
}

#[test]
fn planar_pieces_induce_both_rauzy_cover_children() {
    // In the positive-imaginary embedding X ↦ β, the Cover equations
    // express (T(a), T(b), T(c)) as these multiples of B = T(b).
    let scale = [X * X, ONE, X];
    let images = pieces().map(|children| {
        let mut images: Vec<_> = children
            .into_iter()
            .map(|(source, prefix)| (source, X * scale[source], prefix))
            .collect();
        images.sort_by_key(|&(source, _, _)| source);
        images
    });
    let [a, b, c] = images;
    assert_eq!(a, [(2, scale[0], ZERO)]);
    assert_eq!(c, [(1, scale[2], ZERO)]);
    // Return to B through a, then c (bit 0), or directly through c
    // (bit 1). Compare the entire affine maps, not just their scales.
    assert_eq!(b, [(0, ONE + X, ZERO), (2, X * X, ONE)]);
}

#[cfg(test)]
fn substitute<T: Copy + std::ops::Add<Output = T>>(counts: [T; 3], zero: T) -> [T; 3] {
    let mut next = [zero; 3];
    for (count, word) in counts.into_iter().zip(WORDS) {
        for &child in word {
            next[child] = next[child] + count;
        }
    }
    next
}

#[test]
fn plastic_composition_attenuates_without_damping_the_bulk() {
    let bulk = [ONE, X * X, X];
    assert_eq!(substitute(bulk, ZERO), bulk.map(|component| X * component));

    // Single letters, mixtures and signed differences. Compare exact field
    // identities (no square root, division, or fit of successive ratios).
    for a in -2..=2 {
        for b in -2..=2 {
            for c in -2..=2 {
                let counts = [a, b, c];
                let before = Plastic(counts);
                let after = Plastic(substitute(counts, 0));
                assert_eq!(after, X * before);
                let (q, q_next) = (modulus_squared(before), modulus_squared(after));
                assert_eq!(X * q_next, q);
                // Real reading times contrast is the norm: a whole number the
                // substitution keeps.
                let norm = a * a * a + b * b * b + c * c * c + 2 * a * a * c + a * c * c
                    - a * b * b
                    - b * c * c
                    - 3 * a * b * c;
                assert_eq!(before * q, Plastic::int(norm));
                assert_eq!(after * q_next, Plastic::int(norm));
                if counts != [0; 3] {
                    assert!(ZERO.below(q));
                    assert_ne!(norm, 0);
                    assert_eq!(X * X * X * q_next * before * before, q * after * after);
                }
            }
        }
    }
}

#[test]
fn boundary_counts_on_one_substitution_tick() {
    let (_, _, live, _) = contact_bound(&pieces());
    assert!(live > 0);
    // The graph proved B w <= (num/den) w with w positive. The golden
    // polynomial is negative at this rational > 1, hence the bound is < φ.
    let (a, b) = (GROWTH_NUMERATOR, GROWTH_DENOMINATOR);
    assert!(b < a && a * a < a * b + b * b);

    // Deliberately plant two disjoint substitutions; a coordinate sum is a
    // port (an observation), not a spatial boundary. Generate actual counts
    // from letter incidence, independently of the scalar predictors below.
    let (mut fib, mut pad) = ([1i64, 0], [1i64, 0, 0]);
    let records = std::array::from_fn::<_, 32, _>(|_| {
        let pair = [fib.iter().sum::<i64>(), pad.iter().sum::<i64>()];
        fib = [fib[0] + fib[1], fib[0]]; // a -> ab, b -> a
        pad = substitute(pad, 0);
        pair
    });
    // Prediction starts at tick 8. Seed from the prefix once; never feed
    // observed held-out words back into a predictor.
    let agrees = |trace: &[i64], taps: &[i64]| {
        let mut predicted = trace[8 - taps.len()..8].to_vec();
        for &actual in &trace[8..] {
            let y: i64 = predicted.iter().zip(taps).map(|(a, b)| a * b).sum();
            if actual != y {
                return false;
            }
            predicted.rotate_left(1);
            *predicted.last_mut().unwrap() = y;
        }
        true
    };
    let read = |trace: &[i64]| [agrees(trace, &[1, 1]), agrees(trace, &[1, 1, 0])];
    assert_eq!(read(&records.map(|r| r[0])), [true, false]);
    assert_eq!(read(&records.map(|r| r[1])), [false, true]);
    assert_eq!(read(&records.map(|[g, p]| g + p)), [false, false]);
    // Same golden population read in double ticks, not a second population.
    let slow = std::array::from_fn::<_, 16, _>(|i| records[2 * i][0]);
    assert_eq!(read(&slow), [false, false]);
    assert!(agrees(&slow, &[-1, 3]));
}
