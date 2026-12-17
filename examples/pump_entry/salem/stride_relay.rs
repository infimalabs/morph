use super::{Poly, apply, cartan, coxeter, coxeter_element, det, dot};
use morph::polynomial::{cadence, div_rem, stride};

const TURN: [i128; 3] = [1, 1, 1];
const TEN: [i128; 5] = [1, -1, 1, -1, 1];
type Packet = [i128; 2];

fn turn([a, b]: Packet) -> Packet {
    [-b, a - b]
}

/// Row values on the integral Krylov basis v,Cv,...,C^7v. In the cyclotomic
/// chart z=C, use ω=z^10 and η=z^3. Then z=−ωη²; the relay reads the
/// constant coefficient in η over Z[ω], using Φ10 for reduction.
fn packet_rows() -> [Poly; 2] {
    let mut rows: [Poly; 2] = std::array::from_fn(|_| Vec::with_capacity(8));
    let mut w = [1, 0];
    for k in 0..8 {
        let mut monomial = vec![0; 2 * k + 1];
        monomial[2 * k] = if k % 2 == 0 { 1 } else { -1 };
        let eta = div_rem(&monomial, &TEN).unwrap().1;
        for (row, coefficient) in rows.iter_mut().zip(w) {
            row.push(coefficient * eta.first().copied().unwrap_or(0));
        }
        w = turn(w);
    }
    rows
}

#[test]
fn e8_stride_packet_relay_is_integral_but_cannot_read_between_marks() {
    let law = coxeter(8);
    assert!(!div_rem(&law, &TURN).unwrap().1.is_empty());
    // Both factors are irreducible and distinct over Q; hence no native
    // commuting nonzero map. At stride ten the rational image can be full.
    let mut remaining = stride(&law, 10).unwrap();
    for _ in 0..4 {
        let (q, r) = div_rem(&remaining, &TURN).unwrap();
        assert!(r.is_empty());
        remaining = q;
    }
    assert_eq!(remaining, [1]);
    assert_eq!(cadence(&TURN, 3).unwrap(), Some((3, 1)));

    let c = coxeter_element(&cartan(8));
    let next = |v: &[i128]| apply(&c, v);
    let advance = |mut v: Poly, k| {
        for _ in 0..k {
            v = next(&v);
        }
        v
    };
    let basis = (0..8)
        .find_map(|i| {
            let mut v: Poly = (0..8).map(|j| i128::from(i == j)).collect();
            let b: Vec<_> = (0..8)
                .map(|_| {
                    let next = next(&v);
                    std::mem::replace(&mut v, next)
                })
                .collect();
            (det(b.clone()).abs() == 1).then_some(b)
        })
        .expect("a simple root gives an integral cyclic basis");

    let rows = packet_rows();
    let relay = |p: &[i128]| rows.each_ref().map(|row| dot(row, p));
    let shift = |p: &[i128], n| {
        let mut q = vec![0; n];
        q.extend(p);
        div_rem(&q, &law).unwrap().1
    };
    for (k, v) in basis.iter().enumerate() {
        let mut p = vec![0; k + 1];
        p[k] = 1;
        assert_eq!(relay(&shift(&p, 10)), turn(relay(&p)));
        let image = shift(&p, 10);
        let mut reconstructed = vec![0; 8];
        for (b, a) in basis.iter().zip(image) {
            for (r, x) in reconstructed.iter_mut().zip(b) {
                *r += a * x;
            }
        }
        assert_eq!(reconstructed, advance(v.clone(), 10));
        assert_eq!(advance(v.clone(), 30), *v);
    }
    assert_eq!(relay(&[1]), [1, 0]);
    assert_eq!(relay(&shift(&[1], 10)), [0, 1]);

    // Independently priced one-shot edge: reads at physical 10,20,30;
    // take an action at 10, then advance the receiver without new writes.
    for modulus in [2, 3, 5] {
        let mut observed = std::collections::BTreeSet::new();
        let mut cut = observed.clone();
        for a in 0..modulus {
            for b in 0..modulus {
                let mut p = shift(&[b], 10);
                p.resize(8, 0);
                p[0] += a;
                for (linked, set) in [(true, &mut observed), (false, &mut cut)] {
                    let mut receiver = [0, 0];
                    for t in 1..=30 {
                        receiver = turn(receiver);
                        if linked && t == 10 {
                            receiver = relay(&shift(&p, t));
                        }
                        if !linked || t < 10 {
                            assert_eq!(receiver, [0, 0]);
                        }
                    }
                    set.insert(receiver.map(|a| a.rem_euclid(modulus)));
                }
            }
        }
        assert_eq!(cut.len(), 1);
        assert_eq!(observed.len() as i128, modulus * modulus);
        println!(
            "mod {modulus}: {} new receiver states at physical tick 30; none before tick 10",
            observed.difference(&cut).count()
        );
    }

    let hidden = [0, 0, 0, 1]; // η, versus zero.
    assert!(
        [0, 10, 20, 30]
            .into_iter()
            .all(|t| relay(&shift(&hidden, t)) == [0, 0])
    );
    assert_eq!(relay(&shift(&hidden, 2)), [1, 1]); // −ω² = 1+ω.
}
