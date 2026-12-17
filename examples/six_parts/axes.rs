//! Sum outer products, then choose which factor to read separately.
//! Bounded example: stop if any intermediate exceeds i64.

use morph::experimental::frame::SixRegister as R;

const ZERO: R = R([[0; 3]; 2]);
const ONE: R = R([[1, 0, 0], [0; 3]]);

fn basis(i: usize) -> R {
    let mut x = ZERO;
    x.0[i / 3][i % 3] = 1;
    x
}

fn add_scaled(out: &mut R, x: R, weight: i64) {
    for (a, b) in out.0.iter_mut().flatten().zip(x.0.into_iter().flatten()) {
        *a = a.strict_add(b.strict_mul(weight));
    }
}

// The product is shared. Each axis needs just the other five slices.
fn fold<const N: usize>(terms: &[[R; N]]) -> (R, [[R; 5]; N]) {
    let mut total = ZERO;
    let mut axes = [[ZERO; 5]; N];
    for term in terms {
        // Prefix and suffix products skip a factor without inverting it.
        let mut left = ONE;
        let prefixes = term.map(|x| {
            let before = left;
            left = left.checked_mul(x).unwrap();
            before
        });
        add_scaled(&mut total, left, 1);
        let mut right = ONE;
        for j in (0..N).rev() {
            let rest = prefixes[j].checked_mul(right).unwrap();
            for (out, &w) in axes[j].iter_mut().zip(term[j].0.iter().flatten().skip(1)) {
                add_scaled(out, rest, w);
            }
            if j != 0 {
                right = term[j].checked_mul(right).unwrap();
            }
        }
    }
    (total, axes)
}

fn open(mut total: R, slices: [R; 5]) -> [R; 6] {
    for (i, x) in slices.iter().enumerate() {
        add_scaled(&mut total, basis(i + 1).checked_mul(*x).unwrap(), -1);
    }
    let [b, c, d, e, f] = slices;
    [total, b, c, d, e, f]
}

pub(super) fn print() {
    let [one, p, g] = [0, 1, 3].map(basis);
    let (total, axes) = fold(&[[one, p, g], [g, one, p]]);
    // Change just the axis, not the requested coefficient or final lens.
    let readings = axes.map(|axis| open(total, axis)[1].checked_pairing(g).unwrap());
    println!("Read ρ on one axis, pair the rest with φ: {readings:?} (96 slots, not 216).");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Golden, Plastic, Six};

    fn wide(x: R) -> Six {
        Six(x.0.map(|row| row.map(i128::from)))
    }

    // Direct contraction on basis tensors uses only individual clock steps.
    #[test]
    fn late_axis_recovers_every_slice() {
        for i in 0..216 {
            let indices = [i / 36, i / 6 % 6, i % 6];
            let (total, axes) = fold(&[indices.map(basis)]);
            for (j, axis) in axes.into_iter().enumerate() {
                let mut rest = crate::ONE;
                for (k, a) in indices.into_iter().enumerate() {
                    if k != j {
                        if a >= 3 {
                            rest = rest.step(Golden);
                        }
                        for _ in 0..a % 3 {
                            rest = rest.step(Plastic);
                        }
                    }
                }
                let mut expected = [crate::ZERO; 6];
                expected[indices[j]] = rest;
                assert_eq!(open(total, axis).map(wide), expected);
            }
        }
    }

    #[test]
    fn late_axis_composes_from_either_side() {
        let a = R([[2, -1, 0], [0, 1, -2]]);
        let b = R([[1, 0, 1], [-1, 2, 1]]);
        let c = basis(4);
        let (p, [first, second]) = fold(&[[a, b], [b, c]]);
        let (q, [last]) = fold(&[[a], [c]]);
        let (total, axes) = fold(&[[a, b, a], [a, b, c], [b, c, a], [b, c, c]]);
        assert_eq!(total, p.checked_mul(q).unwrap());
        for (axis, (bank, gain)) in axes.into_iter().zip([(first, q), (second, q), (last, p)]) {
            assert_eq!(axis, bank.map(|x| x.checked_mul(gain).unwrap()));
        }
        // At order two the banks are transposes; no second bank is needed.
        let rows = open(p, first);
        let cols = open(p, second);
        for (i, row) in rows.into_iter().enumerate() {
            for (j, col) in cols.iter().enumerate() {
                assert_eq!(wide(row).part(j), wide(*col).part(i));
            }
        }
        let sum = wide(a).add(wide(c));
        let expected = std::array::from_fn(|i| Six::whole(sum.part(i)));
        assert_eq!(open(q, last).map(wide), expected);

        // Multiplying the last factor by ρ scales the other banks, but
        // changes the last bank by the same row move as a single register.
        let moved = [a, c].map(|x| x.plastic_step().unwrap());
        let (r, banks) = fold(&[
            [a, b, moved[0]],
            [a, b, moved[1]],
            [b, c, moved[0]],
            [b, c, moved[1]],
        ]);
        assert_eq!(r, total.plastic_step().unwrap());
        for j in 0..2 {
            assert_eq!(banks[j], axes[j].map(|x| x.plastic_step().unwrap()));
        }
        let [u, v, w, x, y, z] = open(total, axes[2]).map(wide);
        assert_eq!(
            open(r, banks[2]).map(wide),
            [w, u.add(w), v, z, x.add(z), y]
        );

        // A zero product does not imply a zero bank. Keep its own side.
        let minus = R([[-1, 0, 0], [0; 3]]);
        let (zero, banks) = fold(&[[ONE, c, a], [c, minus, a]]);
        assert_eq!(zero, ZERO);
        assert_eq!(banks[2], [ZERO; 5]);
        assert_eq!(open(zero, banks[0])[0], c.checked_mul(a).unwrap());
    }

    #[test]
    fn late_axis_is_not_two_open_axes() {
        let [o, p, g] = [0, 1, 3].map(basis);
        let left = [[o, p, g], [p, g, o], [g, o, p]];
        let right = left.map(|[x, y, z]| [x, z, y]);
        let (x, a) = fold(&left[..1]);
        let (y, b) = fold(&right[..1]);
        assert_eq!(open(x, a[0]), open(y, b[0]));
        assert_ne!(open(x, a[1]), open(y, b[1]));
        assert_eq!(fold(&left), fold(&right));
        let two = |terms: [[R; 3]; 3]| {
            let mut out = ZERO;
            for [x, y, z] in terms {
                add_scaled(&mut out, z, x.0[0][0] * y.0[0][1]);
            }
            out
        };
        assert_eq!((two(left), two(right)), (g, ZERO));
    }
}
