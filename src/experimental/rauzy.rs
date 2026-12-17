//! Grow dots in the planar `b`-tile of the plastic substitution
//! `a → b, b → c, c → ab`. Let β be the nonreal plastic root with positive
//! imaginary part. The tile equations give `B = β³ B ∪ (1 + β² B)`:
//! two smaller, rotated copies, disjoint in area but not at every boundary.
//! Each new mark follows the periodic child address `011011…` in its own
//! cell. A split retains the old mark in the child its address specifies.
//! That address divides by `1 − β⁷ = −2β⁴`: the first mark is
//! `(1 − β − β²)/2`, and every mark is half a member of `ℤ[β]`, never a member.
//!
//! This changes the number of samples, not the dimension or the clock.
//! Masses below are exact powers; planar coordinates are binary64 readouts.

use core::cmp::Reverse;
use std::{collections::BinaryHeap, vec, vec::Vec};

const RHO: f64 = crate::ring::Plastic::RHO;

fn product([a, b]: [f64; 2], [c, d]: [f64; 2]) -> [f64; 2] {
    [a * c - b * d, a * d + b * c]
}

// Child 0 maps z to β³z; child 1 maps it to 1+β²z.
fn child(bit: bool, z: [f64; 2], powers: &[[f64; 2]]) -> [f64; 2] {
    let [x, y] = product(powers[if bit { 2 } else { 3 }], z);
    [x + u8::from(bit) as f64, y]
}

/// One currently occupied cell. Its normalized area is `ρ^(-exponent)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    /// Root is 1; appending bit 0 or 1 identifies the two child cells.
    pub address: u128,
    /// Nonnegative exponent of the reciprocal plastic unit.
    pub exponent: u32,
    /// Mark in the conjugate plane, with the prefix of letter `a` at `(1,0)`.
    pub place: [f64; 2],
}

/// A largest-area-first cut of one tile. Equal areas split in slot order.
/// Growing never moves an existing mark. Slot identity names the persistent
/// sample; its address names the current cell and gains a bit on refinement.
///
/// **Proved: the live cells count plastic's clock.** Let `R` be the plastic
/// number, `R³ = R + 1`. A cut `N` is complete when every cell of exponent
/// below `N` has split. Let `A`, `B`, `C` count the cells of exponent `N`,
/// `N + 1` and `N + 2`. Then `R^(N+5) = (A + C) + (A + B + C)R + (A + B)R²`.
/// Proof: the masses sum to one. Multiply `1 = AR^−N + BR^−(N+1) + CR^−(N+2)`
/// by `R^(N+5)` and reduce `R⁵`, `R⁴` and `R³`. Inside a cut, count the cells
/// of exponent `N + 3` as `D`. Each split moves `(A, B, C, D)` by
/// `(−1, 0, 1, 1)`, so `(A + C, A + B + C, A + B + D)` stays put: the count
/// of cells moves at every split, the clock only when a cut completes.
///
/// A first member `u + v/R + w/R²` of plastic's ring then has
/// `(u + v + w)A + (u + v)B + (u + w)C` as entry `N + 5` of its list of gaps
/// on the flat page. With `L` the cells at cut `N` and `c = A` the cells
/// split in it, entry `N + 6` is `L + c` by powers and `2L − c` for the
/// rounder pair `3/R − 1`. These are **candidate gaps, not closest pairs**.
/// The counts do not tell whether an entry is positive, whether its whole
/// numbers are the nearest, or whether a closest pair on the square takes
/// it.
pub struct Cover {
    dots: Vec<Dot>,
    next: BinaryHeap<Reverse<(u32, usize, usize)>>,
    sibling_offset: [[f64; 2]; 3],
    // All cells at exponent e have the same orientation and scale β^e.
    powers: Vec<[f64; 2]>,
}

impl Default for Cover {
    fn default() -> Self {
        let re = -RHO * 0.5;
        let beta = [re, (RHO.recip() - re * re).sqrt()];
        let mut powers = vec![[1.0, 0.0], beta];
        for i in 2..=7 {
            powers.push(product(powers[i - 1], beta));
        }
        // Fixed point of 011: m = β³(1+β²) + β⁷m.
        let offset = child(
            false,
            child(true, child(true, [0.0; 2], &powers), &powers),
            &powers,
        );
        let [a, b] = powers[7];
        let inv = ((1.0 - a).powi(2) + b * b).recip();
        let mark = product(offset, [(1.0 - a) * inv, b * inv]);
        let last = child(true, mark, &powers);
        let phases = [mark, child(true, last, &powers), last];
        let sibling_offset = core::array::from_fn(|i| {
            let other = child(i == 0, mark, &powers);
            [other[0] - phases[i][0], other[1] - phases[i][1]]
        });
        Self {
            dots: vec![Dot {
                address: 1,
                exponent: 0,
                place: mark,
            }],
            next: BinaryHeap::from([Reverse((0, 0, 0))]),
            powers,
            sibling_offset,
        }
    }
}

impl Cover {
    /// All current dots in stable insertion order. Starts with one mark.
    pub fn dots(&self) -> &[Dot] {
        &self.dots
    }

    /// Split one cell. Returns the old slot; the sibling is appended.
    /// No other cell changes. Child masses sum to the
    /// parent's exactly because `ρ⁻³ + ρ⁻² = 1`.
    pub fn split(&mut self) -> usize {
        let mut top = self.next.peek_mut().unwrap();
        let Reverse((e, slot, phase)) = *top;
        while self.powers.len() <= e as usize {
            self.powers
                .push(product(*self.powers.last().unwrap(), self.powers[1]));
        }
        let dot = &mut self.dots[slot];
        // With N slots the largest mass ρ^-e ≥ 1/N. Even for N = 2^64,
        // e < 159 and the depth is ≤ e/2, well below 127 address bits.
        let bit = u32::from(phase != 0);
        dot.address = (dot.address << 1) | bit as u128;
        dot.exponent = e + 3 - bit;
        let offset = product(self.powers[e as usize], self.sibling_offset[phase]);
        let sibling = Dot {
            address: dot.address ^ 1,
            exponent: e + 2 + bit,
            place: core::array::from_fn(|k| dot.place[k] + offset[k]),
        };
        *top = Reverse((dot.exponent, slot, (phase + 1) % 3));
        drop(top);
        self.next
            .push(Reverse((sibling.exponent, self.dots.len(), 0)));
        self.dots.push(sibling);
        slot
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{closest::closest_pair, cover, experimental::layered::cover_ball, ring::Plastic};

    #[test]
    fn growing_preserves_lineage_positions_and_exact_area() {
        let mut cover = Cover::default();
        let one = Plastic([1, 0, 0]);
        let inv = Plastic([-1, 0, 1]); // (ρ²−1)ρ = 1
        for _ in 1..128 {
            let old = cover.dots().to_vec();
            let slot = cover.split();
            let new = cover.dots();
            assert_eq!(new.len(), old.len() + 1);
            assert_eq!(
                old[slot].exponent,
                old.iter().map(|p| p.exponent).min().unwrap()
            );
            for (i, dot) in old.iter().enumerate() {
                if i != slot {
                    assert_eq!(*dot, new[i]);
                }
            }
            let parent = old[slot];
            let right = new.last().unwrap();
            assert_eq!(new[slot].address >> 1, parent.address);
            assert_eq!(right.address, new[slot].address ^ 1);
            assert_eq!(new[slot].place, parent.place);
            let mass = |p: &Dot| (0..p.exponent).fold(one, |v, _| v.checked_mul(inv).unwrap());
            assert_eq!(
                mass(&new[slot]).checked_add(mass(right)),
                Some(mass(&parent))
            );
        }
    }

    type V = [f64; 3];

    fn dot(a: V, b: V) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn scale(k: f64, v: V) -> V {
        v.map(|x| k * x)
    }

    fn add(a: V, b: V) -> V {
        [0, 1, 2].map(|i| a[i] + b[i])
    }

    fn near(x: f64, y: f64) {
        assert!((x - y).abs() < 1e-13, "{x} != {y}");
    }

    fn same(a: V, b: V) {
        for (x, y) in a.into_iter().zip(b) {
            near(x, y);
        }
    }

    // Shortest rotation between unit vectors in the positive octant.
    fn turn(from: V, to: V, v: V) -> V {
        let k = |x| add(scale(dot(from, x), to), scale(-dot(to, x), from));
        add(add(v, k(v)), scale(1.0 / (1.0 + dot(from, to)), k(k(v))))
    }

    fn advance(v: V, g: V) -> V {
        let u = [0, 1, 2].map(|i| v[i] * g[i].sqrt());
        scale(dot(u, u).sqrt().recip(), u)
    }

    fn cubic_gains() -> [f64; 9] {
        use crate::cubic::{CubicStep, Orientation::*};
        [
            (-2., Forward),
            (-1., Forward),
            (0., Forward),
            (1., Forward),
            (2., Forward),
            (-2., Reciprocal),
            (-1., Reciprocal),
            (1., Reciprocal),
            (2., Reciprocal),
        ]
        .map(|(q, dir)| CubicStep::new(q, dir).unwrap().scale().factor().unwrap())
    }

    #[test]
    fn plastic_boundary_keeps_both_cuts_but_not_three_lengths_in_one_view() {
        let axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
        let w = [3, 4, 5].map(|d| RHO.powi(-d).sqrt());
        let leg = |i: usize, v| scale(w[i], turn(w, axes[i], v));
        let [a, b, c] = [0, 1, 2].map(|i| leg(i, w));
        same(add(a, add(b, c)), w);
        near(dot(a, a), RHO.powi(-3));
        near(dot(add(b, c), add(b, c)), RHO.powi(-2));
        near(dot(add(a, b), add(a, b)), RHO.recip());
        near(dot(c, c), RHO.powi(-5));

        // Subdivide B, then walk the identical seam from the other end.
        let path = [a, leg(1, a), leg(1, b), leg(1, c), c];
        for start in [[0.; 3], [-1., 3., 2.]] {
            let mut point = add(start, w);
            for i in (0..path.len()).rev() {
                point = add(point, scale(-1., path[i]));
                same(point, path[..i].iter().copied().fold(start, add));
            }
        }

        let project = |v, n| add(v, scale(-dot(v, n), n));
        let balanced = [1. / 3_f64.sqrt(); 3];
        for v in [a, b, c] {
            let p = project(v, balanced);
            near(dot(p, p) / dot(v, v), 2. / 3.);
            let [x, y, _] = project(v, axes[2]);
            let [_, _, z] = project(v, axes[0]);
            same([x, y, z], v);
        }
        for i in 0..3 {
            let (mut prev, mut curr) = (w, leg(i, w));
            same(curr, scale(w[i], axes[i]));
            for _ in 0..8 {
                let next = leg(i, curr);
                let forecast = scale(w[i] * w[i], add(scale(2., curr), scale(-1., prev)));
                same(next, forecast);
                (prev, curr) = (curr, next);
            }
        }
        // Same first two readings along the parent; different next child.
        assert!((dot(w, leg(0, a)) - dot(w, leg(0, b))).abs() > 0.01);

        // Install any of the nine scalar actions on each squared leg.
        let gains = cubic_gains();
        for x in gains {
            for y in gains {
                for z in gains {
                    let g = [x, y, z];
                    let next = advance(w, g);
                    let inverse = g.map(f64::recip);
                    same(advance(next, inverse), w);
                    same(advance(w, scale(2., g)), next);
                    let legs = [0, 1, 2].map(|i| {
                        let axis = turn(next, w, axes[i]);
                        same(turn(w, next, axis), axes[i]);
                        scale(next[i], axis)
                    });
                    same(legs.into_iter().fold([0.; 3], add), w);
                    let drift = add(advance(next, g), scale(-1., w));
                    let phase = add(next, scale(-1., advance(w, inverse)));
                    assert_eq!(dot(drift, drift) < 1e-24, x == y && y == z);
                    assert_eq!(dot(phase, phase) < 1e-24, x == y && y == z);
                }
            }
        }
    }

    #[test]
    fn plastic_boundary_projective_shares_keep_the_split_not_the_scale() {
        let chart = |x: V| {
            let total = x.iter().sum::<f64>();
            (total != 0.).then(|| (scale(total.recip(), x), total))
        };
        assert_eq!(chart([0.; 3]), None);
        assert_eq!(chart([1., -1., 0.]), None);
        for x in [[2., 3., 5.], [2., 3., 0.], [2., 0., 0.]] {
            let (p, total) = chart(x).unwrap();
            same(chart(scale(2., x)).unwrap().0, p);
            for g in cubic_gains() {
                let gains = [g, g.recip(), 1.];
                let raw = [0, 1, 2].map(|i| x[i] * gains[i]);
                let w = advance(p.map(f64::sqrt), gains);
                let next = w.map(|v| v * v);
                same(next, chart(raw).unwrap().0);
                same(scale(total * dot(p, gains), next), raw);
                assert_eq!(next.map(|v| v == 0.), p.map(|v| v == 0.));
            }
        }

        // At rank one these frames have the same only visible leg.
        // Reopening from the saved frame places the next join differently.
        let edge = [1., 0., 0.];
        let flip = |[x, y, z]: V| [x, -y, -z];
        same(flip(edge), edge);
        let w = [3, 4, 5].map(|d| RHO.powi(-d).sqrt());
        let join = turn(w, edge, scale(w[0], edge));
        same(flip(turn(w, edge, w)), edge);
        assert!(join[1] * flip(join)[1] < 0.);
    }

    #[test]
    fn plastic_boundary_returning_shares_can_reverse_the_next_join() {
        let cross = |[x, y, z]: V, [a, b, c]: V| [y * c - z * b, z * a - x * c, x * b - y * a];
        let w = [3, 4, 5].map(|d| RHO.powi(-d).sqrt());
        let join = [w[0], 0., 0.];
        let side = cross(w, join);
        let roll = |angle: f64, v| {
            let (s, c) = angle.sin_cos();
            let tangent = cross(w, v);
            add(add(v, scale(s, tangent)), scale(1. - c, cross(w, tangent)))
        };
        for g in cubic_gains() {
            let b = advance(w, [g, 1., 1.]);
            let c = advance(b, [1., g, 1.]);
            same(advance(c, [1., 1., g]), w);
            same(advance(w, [1., 1., g.recip()]), c);
            same(advance(c, [1., g.recip(), 1.]), b);
            same(advance(b, [g.recip(), 1., 1.]), w);

            // Compose on the right. Compare the carried join against the
            // signed angle computed directly from the three share vectors.
            let carry = |b, c, v| turn(b, w, turn(c, b, turn(w, c, v)));
            let den = 1. + dot(w, b) + dot(b, c) + dot(c, w);
            let angle = -2. * dot(w, cross(b, c)).atan2(den);
            let forward = carry(b, c, join);
            let reverse = carry(c, b, join);
            same(forward, roll(angle, join));
            same(reverse, roll(-angle, join));
            same(carry(c, b, forward), join);
            if g == 1. {
                same(forward, join);
            } else {
                assert!(dot(side, forward) < 0. && dot(side, reverse) > 0.);
            }

            // Recover the added spin from the transverse displacement at
            // each stop. Compare uniform correction with a late correction.
            let path = [w, b, c, w];
            let cost = |fractions: [f64; 3]| {
                let mut last = 0.;
                let mut energy = 0.;
                let mut mark = join;
                for (i, fraction) in fractions.into_iter().enumerate() {
                    let frame = |mut v| {
                        for k in (0..=i).rev() {
                            v = turn(path[k + 1], path[k], v);
                        }
                        v
                    };
                    let correct = |v| roll(-fraction * angle, frame(v));
                    same(correct(path[i + 1]), w);
                    mark = correct(scale(path[i + 1][0], [1., 0., 0.]));
                    let u = cross(w, frame(join));
                    let v = cross(w, mark);
                    let spin = dot(w, cross(u, v)).atan2(dot(u, v));
                    energy += (spin - last).powi(2);
                    last = spin;
                }
                same(mark, join);
                energy
            };
            near(cost([1. / 3., 2. / 3., 1.]), angle * angle / 3.);
            near(cost([0., 0., 1.]), angle * angle);
        }
    }

    #[test]
    fn plastic_phase_germ_measures_overlap_and_unresolved_detail() {
        let near = |x: f64, y: f64| assert!((x - y).abs() < 128.0 * f64::EPSILON, "{x} != {y}");
        let norm = |[x, y]: [f64; 2]| x * x + y * y;
        let add = |[x, y]: [f64; 2], [u, v]: [f64; 2]| [x + u, y + v];
        let (p, q) = (RHO.powi(-3), RHO.powi(-2));
        let s = (p * q).sqrt();
        let (a, c) = ([p, -s], [q, s]);
        near(norm(a), p);
        near(norm(c), q);
        let [re, im] = add(a, c);
        near(re, 1.0);
        near(im, 0.0);
        let [re, im] = product(a, [0.0, RHO.sqrt()]);
        near(re, c[0]);
        near(im, c[1]);

        // Build the three depth-two displacements of a non-axial chord.
        let aa = product(a, a);
        let ac = product(a, c);
        let cc = product(c, c);
        let (x, z) = (-1.0, [1.0, 2.0]);
        let [[u, v], [w, y], [r, t]] = [aa, ac, cc].map(|k| product(k, z));
        let det = p * p * (w * t - y * r) - p * q * (u * t - v * r) + q * q * (u * y - v * w);
        near(x * det, s.powi(3) * x * norm(z));
        near(
            norm(aa) + norm(add(ac, product(c, a))) + norm(cc),
            1.0 + 2.0 * p * q,
        );

        // Heap order: seven independent signs, eight leaves. Integrate the
        // complex prefix products directly, including their imaginary parts.
        const N: usize = 8;
        const COUNT: usize = 1 << (N - 1);
        let mut gram = [[[0.0; 2]; N + 1]; N + 1];
        let mut chord = [[0.0; 2]; 2 * N];
        chord[1] = [1.0, 0.0];
        let mut regrouped = 0.0;
        for mask in 0..COUNT {
            for j in 1..N {
                let turn = if mask & (1 << (j - 1)) == 0 { -s } else { s };
                chord[2 * j] = product(chord[j], [p, -turn]);
                chord[2 * j + 1] = product(chord[j], [q, turn]);
            }
            // A | (B + C) has widths p | (q² + pq). Keep the same
            // chords and ask for (A + B) | C, the other plastic split.
            let (a, b, c) = (chord[2], chord[7], chord[6]);
            near(norm(add(b, c)), q);
            near(norm(c), RHO.powi(-5));
            let ab = norm(add(a, b));
            near((ab - RHO.recip()).abs(), 2.0 * p * q);
            regrouped += ab;
            let mut prefix = [[0.0; 2]; N + 1];
            for i in 0..N {
                prefix[i + 1] = add(prefix[i], chord[N + i]);
            }
            for (row, z) in gram.iter_mut().zip(prefix) {
                for (entry, [x, y]) in row.iter_mut().zip(prefix) {
                    *entry = add(*entry, product(z, [x, -y]));
                }
            }
        }
        near(regrouped / COUNT as f64, RHO.recip());

        // The last assignment is the fixed drawing. Interpolate the older
        // coefficients at each join, then add that join's one new power.
        let mut coeff = [[[0.0; 2]; N]; N + 1];
        coeff[N][0] = [1.0, 0.0];
        for (j, &[x, y]) in chord.iter().enumerate().take(N).skip(1) {
            let width = N >> j.ilog2();
            let l = (j * width) - N;
            let mid = l + width / 2;
            let [left, join, right] = coeff.get_disjoint_mut([l, mid, l + width]).unwrap();
            for (term, (&u, &v)) in join[..j].iter_mut().zip(left.iter().zip(right.iter())) {
                *term = add(product([q, 0.0], u), product([p, 0.0], v));
            }
            join[j] = [s * y, -s * x];
        }
        let time = coeff.each_ref().map(|row| row[0][0]);
        let mut drawn = [0.0; 2];
        for (row, &edge) in coeff[1..].iter().zip(&chord[N..]) {
            drawn = add(drawn, edge);
            let value = row.iter().copied().fold([0.0; 2], add);
            near(value[0], drawn[0]);
            near(value[1], drawn[1]);
        }
        for (i, row) in gram.iter().enumerate() {
            for (j, &[x, y]) in row.iter().enumerate() {
                near(x / COUNT as f64, time[i.min(j)]);
                near(y / COUNT as f64, 0.0);
            }
        }
        for leaves in [1, 2, 4] {
            let stride = N / leaves;
            for start in (0..N).step_by(stride) {
                let (l, r) = (time[start], time[start + stride]);
                for i in start..=start + stride {
                    let missing = coeff[i][leaves..].iter().copied().map(norm).sum();
                    near(missing, (time[i] - l) * (r - time[i]) / (r - l));
                }
            }
        }
    }

    #[test]
    fn plastic_phase_germ_restarts_from_three_boundary_arrows() {
        let (p, q) = (RHO.powi(-3), RHO.powi(-2));
        let s = (p * q).sqrt();
        let leg = |[x, y, z]: [f64; 3], r, turn| {
            let [u, v] = product([y, z], [r, turn]);
            [r * x, u, v]
        };
        let short = |d| leg(d, p, -s);
        let long = |d| leg(d, q, s);
        let frame = |d| [d, short(d), short(short(d))];
        let near = |a: f64, b: f64| assert!((a - b).abs() < 128.0 * f64::EPSILON);

        // Read one component at a time from four marks in the same chart.
        for root in [[1., 1., 0.], [1., 0., 0.], [0., 1., 2.]] {
            for word in 1u32..128 {
                let mut d = root;
                for bit in 0..word.ilog2() {
                    d = if word >> bit & 1 == 0 {
                        short(d)
                    } else {
                        long(d)
                    };
                }
                let offset = f64::from(word % 5);
                let chart = |[x, y, z]: [f64; 3]| [y + offset, z - x, x + offset * z];
                for (i, origin) in chart([0.; 3]).into_iter().enumerate() {
                    let read = |v| chart(v)[i] - origin;
                    let [a, b, c] = frame(d).map(read);
                    let next = [b, c, 3. * p * c - p * (1. + 2. * p) * b + p * p * a];
                    let left = frame(short(d)).map(read);
                    let right = frame(long(d)).map(read);
                    for j in 0..3 {
                        near(next[j], left[j]);
                        near([a, b, c][j] - next[j], right[j]);
                    }
                    let axis = (c - 2. * p * b + p * a) / (p * q);
                    near(axis, read([d[0], 0., 0.]));
                    for (r, first, second) in [(p, b, c), (q, a - b, right[0] - right[1])] {
                        let z1 = first - r * axis;
                        let z2 = second - r * r * axis;
                        near(z2, 2. * r * z1 - r * (a - axis));
                        near(a - axis, 2. * z1 - z2 / r);
                    }
                }
            }
        }

        let d = [1., 1., 0.];
        let shear = |[x, y, z]: [f64; 3]| [x, y, z + (x - y)];
        for child in [short(d), long(d)] {
            assert_eq!(shear(child), child);
        }
        let joint = short(short(d));
        near(shear(joint)[2] - joint[2], p * q);
        // The middle legs start at different marks but carry the same frame.
        near(short(d)[0] - joint[0], p * q);
        assert_eq!(frame(long(short(d))), frame(short(long(d))));

        // Exchanging one short choice for a long one at fixed depth
        // multiplies the spiral by i√ρ; the axial width grows by ρ.
        let [width, u, v] = short(d);
        let [wide, x, y] = long(d);
        near(wide / width, RHO);
        near(x, -v * RHO.sqrt());
        near(y, u * RHO.sqrt());
    }

    fn legs(odds: crate::LogScale) -> [[f64; 2]; 2] {
        let [q, p] = crate::split::shares(odds);
        let s = (p * q).sqrt();
        [[p, -s], [q, s]]
    }

    #[test]
    fn plastic_phase_germ_switches_the_odds_on_each_leg() {
        let actions = cubic_gains().map(|g| legs(crate::LogScale::from_factor(g).unwrap()));
        // Compare the carried frame with independent complex products.
        let step = |[x, z, w]: V, [r, h]: [f64; 2]| [r * x, r * z + h * w, r * w - h * z];
        for first in actions.into_iter().flatten() {
            let parent = step([2., 3., -1.], first);
            for pair in actions {
                let [a, b] = pair.map(|leg| {
                    let [u, v] = product(product([3., 1.], first), leg);
                    let child = step(parent, leg);
                    same(child, [2. * first[0] * leg[0], u, -v]);
                    child
                });
                same(add(a, b), parent);
            }
        }
        for [a, b] in actions {
            let ratio = (b[0] / a[0]).sqrt();
            near(a[0] * ratio, b[1]);
            near(-a[1] * ratio, b[0]);
        }
        // Not perpendicular if the first choice changes the next law too.
        let [a, b] = legs(crate::LogScale::IDENTITY);
        let [c, _] = legs(crate::LogScale::from_factor(RHO).unwrap());
        let [x, y] = product(a, a);
        let [u, v] = product(b, c);
        assert!((x * u + y * v).abs() > 0.01);
    }

    #[test]
    fn plastic_phase_germ_prices_the_whole_boundary_from_level_angles() {
        use core::f64::consts::FRAC_PI_4;

        fn at(angle: f64) -> [[f64; 2]; 2] {
            legs(crate::LogScale::from_factor(angle.tan().powi(2)).unwrap())
        }

        // Independent route: split the actual unit chord at every address.
        fn change<const N: usize>(from: [f64; N], to: [f64; N]) -> f64 {
            let a = from.map(at);
            let b = to.map(at);
            let mut cost = 0.;
            for word in 0..1usize << N {
                let mut u = [1., 0.];
                let mut v = u;
                for i in 0..N {
                    let side = (word >> i) & 1;
                    u = product(u, a[i][side]);
                    v = product(v, b[i][side]);
                }
                cost += (u[0] - v[0]).powi(2) + (u[1] - v[1]).powi(2);
            }
            let delta: [f64; N] = core::array::from_fn(|i| to[i] - from[i]);
            let turn = delta.iter().sum::<f64>();
            let overlap = delta.map(f64::cos).iter().product::<f64>();
            assert!((cost - (2. - 2. * turn.cos() * overlap)).abs() < 1e-14);
            cost
        }

        let p = RHO.sqrt().atan();
        let even = FRAC_PI_4;
        let inverse = RHO.recip().sqrt().atan();
        let d = inverse - p;
        let start = [p, even];
        assert_eq!(change(start, start), 0.);
        // Opposite turns restore the phase but not all the arrows.
        assert!(change([p, inverse], [inverse, p]) > 0.);
        let mixed = |angle| product(at(angle)[0], at(2. * even - angle)[1]);
        let [a, b] = mixed(p);
        for angle in [p, even, inverse] {
            let [x, y] = mixed(angle);
            assert!((a * y - b * x).abs() < 1e-14);
            let width = 1. / (1. + angle.tan().powi(2));
            assert!((x * x + y * y - width * width).abs() < 1e-14);
        }

        // Keep one unoriented line per depth, not the lengths or signs.
        let dot = |[x, y]: [f64; 2], [u, v]: [f64; 2]| x * u + y * v;
        let mut parent = [1., 0.];
        let mut drawn = parent;
        for angle in [p, even, inverse] {
            drawn = product(drawn, at(angle)[0]);
            let line = drawn.map(|x| -3. * x);
            let scale = dot(parent, line) / dot(line, line);
            let first = line.map(|x| x * scale);
            let second = [parent[0] - first[0], parent[1] - first[1]];
            let odds = dot(second, second) / dot(first, first);
            assert!((odds - angle.tan().powi(2)).abs() < 1e-14);
            parent = first;
        }
        // A shear spoils orthogonality but not the sum. Projecting onto
        // the real axis then loses the split even with both lines.
        let [first, second] = at(p);
        let shear = |[x, y]: [f64; 2]| [x + y, y];
        let area = |[x, y]: [f64; 2], [u, v]: [f64; 2]| x * v - y * u;
        let u = shear(first).map(|x| -2. * x);
        let v = shear(second).map(|x| 3. * x);
        assert!(dot(u, v).abs() > 0.01);
        let scale = area(shear([1., 0.]), v) / area(u, v);
        for (x, y) in u.into_iter().zip(shear(first)) {
            assert!((x * scale - y).abs() < 1e-14);
        }
        assert_eq!(area([first[0], 0.], [second[0], 0.]), 0.);
        assert!(first[0] > 0. && second[0] > first[0]);
        assert!((at(inverse)[0][0] - second[0]).abs() < 1e-14);

        let locked = [inverse, even];
        let free = [inverse, p];
        assert!(change(locked, free) > 0.);
        change(
            [p, even, inverse],
            [inverse, even - d / 3., inverse - d / 3.],
        );

        // Price the whole trip by summing squared differences / elapsed time.
        let trip = |end: [f64; 2]| {
            let mut prev = start;
            let mut total = 0.;
            for tick in 1..=128 {
                let t = f64::from(tick) / 128.;
                let next = core::array::from_fn(|i| start[i] + t * (end[i] - start[i]));
                total += 128. * change(prev, next);
                prev = next;
            }
            total / (d * d)
        };
        assert!((trip(locked) - 2.).abs() < 1e-6);
        assert!((trip(free) - 1.5).abs() < 1e-6);
        assert!((trip([inverse, even - d]) - 2.).abs() < 1e-6);
    }

    #[test]
    fn plastic_phase_germ_routes_halfway_from_two_slope_gaps() {
        use crate::LogScale;

        let gaps = |odds, tilt: f64, gain: f64| {
            let [left, right] = legs(odds).map(|[x, y]| (tilt * x + gain * y) / x);
            [tilt - left, right - tilt]
        };
        let plastic = LogScale::from_factor(RHO).unwrap();
        let inverse = plastic.inverse();
        let gain = 11. / 128.;
        let tilt = 0.75;
        let forward = gaps(plastic, tilt, gain);
        let reverse = gaps(inverse, tilt, gain);
        let even = gaps(LogScale::IDENTITY, tilt, gain);
        assert!((forward[0] / forward[1] - RHO).abs() < 1e-14);
        assert!((forward[0] - gaps(inverse, 0., RHO * gain)[0]).abs() < 1e-14);
        assert!(forward[0] > forward[1] && reverse[0] < reverse[1]);
        assert_eq!(gaps(plastic, 0., 0.), gaps(inverse, 0., 0.));

        // Reported gaps in 1/128 units, each with closed error ±1.
        let fits = |[u, v]: [f64; 2], [a, b]: [i32; 2]| {
            (128. * u - f64::from(a)).abs() <= 1. && (128. * v - f64::from(b)).abs() <= 1.
        };
        let route = |d: f64, error: f64| {
            if d < -error {
                Some("first")
            } else if d >= error {
                Some("second")
            } else {
                None
            }
        };
        let owner = |[a, b]: [i32; 2]| route(f64::from(a - b), 2.);
        assert!(fits(forward, [12, 10]) && fits(even, [12, 10]));
        assert_eq!(owner([12, 10]), Some("second"));
        assert!(fits(reverse, [10, 12]) && fits(even, [10, 12]));
        assert_eq!(owner([10, 12]), None);
        assert!(fits(reverse, [9, 13]));
        assert_eq!(owner([9, 13]), Some("first"));

        // The same halfway score can hide a different cut at a quarter.
        let score = |[a, b]: [f64; 2], u: f64| u * a - (1. - u) * b;
        let cuts = [[3., 1.], [5., 3.]];
        assert_eq!(cuts.map(|g| score(g, 0.5)), [1., 1.]);
        assert_eq!(
            cuts.map(|g| route(score(g, 0.25), 0.)),
            [Some("second"), Some("first")]
        );

        // Independent slope errors, not independent errors on the two gaps.
        // Check the actual first width at every corner of the reported box.
        let weights = |[l, p, r]: [f64; 3], u: f64| [u * l, p, (1. - u) * r];
        for gaps @ [a, b] in [[13., 10.], [10., 13.], [11., 11.]] {
            let boxes = [[1., 1., 1.], [1., 0.5, 1.], [0.5, 0.5, 1.], [0.5, 1., 1.]];
            for slopes @ [l, p, r] in boxes {
                for tick in 0..16 {
                    let u = f64::from(tick) / 16.;
                    let mut first = false;
                    let mut second = false;
                    for left in [-a - l, -a + l] {
                        for parent in [-p, p] {
                            for right in [b - r, b + r] {
                                let width = (right - parent) / (right - left);
                                first |= u < width;
                                second |= u >= width;
                            }
                        }
                    }
                    let error = weights(slopes, u).iter().sum();
                    let decision = route(score(gaps, u), error);
                    assert_eq!(decision == Some("first"), !second);
                    assert_eq!(decision == Some("second"), !first);
                }
            }
        }

        // Compare the next-bit choice with every allocation of the same budget.
        for u in [0., 0.25, 0.5, 0.875] {
            let [l, p, r] = weights([1.; 3], u);
            let mut terms = [l, p, r];
            for bits in 0..=6 {
                let error = terms.iter().sum::<f64>();
                for i in 0..=bits {
                    for j in 0..=bits - i {
                        let k = bits - i - j;
                        let trial = l / 2_f64.powi(i) + p / 2_f64.powi(j) + r / 2_f64.powi(k);
                        assert!(error <= trial);
                    }
                }
                terms.sort_unstable_by(f64::total_cmp);
                terms[2] /= 2.;
            }
        }
    }

    fn apart<const D: usize>(points: &[[f64; D]], volume: f64) -> f64 {
        closest_pair(points) / (volume / points.len() as f64).powf(1.0 / D as f64)
    }

    #[test]
    fn closest_pair_at_every_count() {
        // R has unit area in the torus chart. The vectors 1, β map to
        // (t,t²−1), (t−1,t²); B takes fraction 1/(1+t+t²) of R.
        let t = RHO.recip();
        let area = (t - RHO * RHO / 4.0).sqrt() / ((t + t * t - 1.0) * (1.0 + t + t * t));
        let mut cover = Cover::default();
        let mut worst = [f64::INFINITY; 3];
        for n in 2..=96 {
            cover.split();
            let plane: Vec<_> = cover.dots().iter().map(|p| p.place).collect();
            let cube: Vec<_> = (0..n).map(|i| cover::plastic(i, n)).collect();
            let ball: Vec<_> = (0..n).map(|i| cover_ball::<3>(i, n).unwrap()).collect();
            let ratios = [
                apart(&plane, area),
                apart(&cube, 1.0),
                apart(&ball, 4.0 * core::f64::consts::PI / 3.0),
            ];
            for (w, r) in worst.iter_mut().zip(ratios) {
                *w = w.min(r);
            }
        }
        std::println!(
            "minimum separation / native spacing, counts 2–96: tile, cube, ball {worst:?}"
        );
        assert!(
            worst[0] > 0.48 && worst[1] > 0.86 && worst[2] > 0.71,
            "{worst:?}"
        );
    }

    /// `Plastic` is the ring `ℤ[x]/(x³ − x − 1)`; reading `x` as β evaluates it.
    fn at_beta(Plastic([a, b, c]): Plastic) -> [f64; 2] {
        let re = -RHO * 0.5;
        let beta = [re, (RHO.recip() - re * re).sqrt()];
        let [x, y] = product(beta, beta);
        [
            a as f64 + b as f64 * beta[0] + c as f64 * x,
            b as f64 * beta[1] + c as f64 * y,
        ]
    }

    struct Cell {
        address: u128,
        exponent: u32,
        phase: usize,
        corner: Plastic,
        twice_mark: Plastic,
        born: u32,
    }

    #[test]
    fn every_mark_is_half_a_whole_number_and_none_is_whole() {
        let add = |a: Plastic, b: Plastic| a.checked_add(b).unwrap();
        let mul = |a: Plastic, b: Plastic| a.checked_mul(b).unwrap();
        let (zero, two) = (Plastic::default(), Plastic([2, 0, 0]));
        let mut powers = vec![Plastic([1, 0, 0])];
        for i in 1..48 {
            powers.push(mul(powers[i - 1], Plastic([0, 1, 0])));
        }
        // Doubled, child 0 is W ↦ β³W and child 1 is W ↦ 2 + β²W.
        let one = |w| add(two, mul(powers[2], w));
        let root = Plastic([1, -1, -1]);
        assert_eq!(powers[7].checked_sub(powers[0]), Some(mul(two, powers[4])));
        assert_eq!(mul(powers[3], one(one(root))), root);
        let phases = [root, one(one(root)), one(root)];
        let mark = |corner, exponent: u32, phase: usize| {
            add(
                add(corner, corner),
                mul(powers[exponent as usize], phases[phase]),
            )
        };

        // A cell is a corner in ℤ[β] and an exponent. Child 0 keeps the
        // corner and adds 3; child 1 adds β^e to the corner and adds 2.
        let mut cells = vec![Cell {
            address: 1,
            exponent: 0,
            phase: 0,
            corner: zero,
            twice_mark: root,
            born: 0,
        }];
        for _ in 1..512 {
            let slot = (0..cells.len())
                .min_by_key(|&i| (cells[i].exponent, i))
                .unwrap();
            let cell = &mut cells[slot];
            let (e, bit) = (cell.exponent, u32::from(cell.phase != 0));
            let far = add(cell.corner, powers[e as usize]);
            let corner = if bit == 0 { far } else { cell.corner };
            if bit == 1 {
                cell.corner = far;
            }
            cell.address = (cell.address << 1) | bit as u128;
            cell.exponent = e + 3 - bit;
            cell.phase = (cell.phase + 1) % 3;
            let (address, exponent) = (cell.address ^ 1, e + 2 + bit);
            cells.push(Cell {
                address,
                exponent,
                phase: 0,
                corner,
                twice_mark: mark(corner, exponent, 0),
                born: exponent,
            });
        }

        let mut cover = Cover::default();
        for _ in 1..512 {
            cover.split();
        }
        assert_eq!(cells.len(), cover.dots().len());
        let mut classes = [None; 7];
        for (cell, dot) in cells.iter().zip(cover.dots()) {
            assert_eq!((cell.address, cell.exponent), (dot.address, dot.exponent));
            let [x, y] = at_beta(cell.twice_mark);
            assert!((x * 0.5 - dot.place[0]).hypot(y * 0.5 - dot.place[1]) < 1e-12);
            // A retained mark stays at the periodic point of its shrinking cell.
            assert_eq!(
                cell.twice_mark,
                mark(cell.corner, cell.exponent, cell.phase)
            );
            let class = cell.twice_mark.0.map(|k| k.rem_euclid(2));
            assert_ne!(class, [0; 3], "a mark is a whole number");
            let seen = classes[(cell.born % 7) as usize].get_or_insert(class);
            assert_eq!(*seen, class);
        }
        for (i, class) in classes.iter().enumerate() {
            assert!(class.is_some() && !classes[..i].contains(class));
        }
        // In the chart half as large a mark is the turns of the whole number
        // that is the coefficient sum of its double. Three marks share one.
        let number = |cell: &Cell| cell.twice_mark.0.iter().sum::<i128>();
        assert_eq!(cells[..3].iter().map(number).collect::<Vec<_>>(), [-1; 3]);
    }

    /// As sets `T(c) = βB` and `T(a) = β²B`, so a cover address lists the
    /// type of every piece around its cell: child 0 passes through `a` and
    /// `c` before the next `b`, child 1 through `c` alone.
    #[test]
    fn the_type_under_an_area_mark_forgets_its_parent_at_the_third_fold() {
        const DEPTH: usize = 24;
        let add = |a: Plastic, b: Plastic| a.checked_add(b).unwrap();
        let mul = |a: Plastic, b: Plastic| a.checked_mul(b).unwrap();
        let value = Plastic::value;
        let (zero, one) = (Plastic::default(), Plastic([1, 0, 0]));
        // share[k] = ρ^-k, since (ρ² − 1)ρ = 1.
        let mut share = vec![one];
        for k in 1..DEPTH + 4 {
            share.push(mul(share[k - 1], Plastic([-1, 0, 1])));
        }

        // Census of the cover's own cells: the area of B in each type of
        // piece, at every depth. Types a, b, c are 0, 1, 2.
        let mut cover = Cover::default();
        while cover
            .dots()
            .iter()
            .any(|dot| (dot.exponent as usize) < DEPTH)
        {
            cover.split();
        }
        let mut census = vec![[zero; 3]; DEPTH + 1];
        for dot in cover.dots() {
            let mut kinds = vec![1_usize];
            for i in (0..127 - dot.address.leading_zeros()).rev() {
                kinds.extend_from_slice(if (dot.address >> i) & 1 == 0 {
                    &[0, 2, 1][..]
                } else {
                    &[2, 1][..]
                });
            }
            assert_eq!(kinds.len(), dot.exponent as usize + 1);
            for (row, &kind) in census.iter_mut().zip(&kinds) {
                row[kind] = add(row[kind], share[dot.exponent as usize]);
            }
        }
        assert_eq!(census[0], [zero, one, zero]);

        // The same shares from the set equation: b splits into a and c with
        // shares ρ⁻³ and ρ⁻²; a becomes c and c becomes b.
        let step = [
            [zero, zero, one],
            [share[3], zero, share[2]],
            [zero, one, zero],
        ];
        let fixed = [share[3], one, one];
        for (z, &kept) in fixed.iter().enumerate() {
            let moved = (0..3).fold(zero, |sum, y| add(sum, mul(fixed[y], step[y][z])));
            assert_eq!(moved, kept);
        }
        let overlap = |p: &[Plastic; 3], q: &[Plastic; 3]| {
            (0..3).fold(zero, |sum, z| {
                add(
                    sum,
                    if value(p[z]) < value(q[z]) {
                        p[z]
                    } else {
                        q[z]
                    },
                )
            })
        };
        let apart = |p: &[Plastic; 3], q: &[Plastic; 3]| one.checked_sub(overlap(p, q)).unwrap();
        let mut rows = [[one, zero, zero], [zero, one, zero], [zero, zero, one]];
        let mut worst = Vec::new();
        for n in 1..=DEPTH {
            rows = core::array::from_fn(|x| {
                core::array::from_fn(|z| {
                    (0..3).fold(zero, |sum, y| add(sum, mul(step[x][y], rows[y][z])))
                })
            });
            // Area is conserved at every fold.
            for row in &rows {
                assert_eq!(row.iter().fold(zero, |sum, &x| add(sum, x)), one);
            }
            assert_eq!(rows[1], census[n]);
            // One child each: a is c after one fold and b after two; c is b
            // after one. Their later shares are the census of B, delayed.
            assert_eq!(rows[2], census[n - 1]);
            let from_a = if n == 1 { step[0] } else { census[n - 2] };
            assert_eq!(rows[0], from_a);
            let [a, b, c] = &rows;
            let distances = [apart(a, c), apart(a, b), apart(b, c)];
            match n {
                1 => assert_eq!([distances[0], distances[2]], [one; 2]),
                2 => assert_eq!(distances[0], one),
                3 => assert_eq!(distances, [share[2], share[3], share[5]]),
                _ => {}
            }
            worst.push(distances.map(value).into_iter().fold(0.0, f64::max));
        }
        for (n, &far) in (1..).zip(&worst) {
            assert!(far <= RHO.powi(-2 * (n / 3)) + 1e-12, "{n} {far}");
            // The other two eigenvalues, β/ρ and its conjugate, set the rate.
            let scaled = far * RHO.powf(1.5 * n as f64);
            assert!((1.05..2.36).contains(&scaled), "{n} {scaled}");
        }
        std::println!(
            "worst distance between parents after 3, 6, 12, 24 folds: {:.6} {:.6} {:.6} {:.6}",
            worst[2],
            worst[5],
            worst[11],
            worst[23]
        );
    }

    /// Four first members `u + v/R + w/R²` of the flat page's search table:
    /// powers, the rounder pair, norm 37 and norm 359.
    const FIRST_MEMBERS: [[i64; 3]; 4] = [[1, 0, 0], [-1, 3, 0], [0, 3, -2], [0, 8, -9]];

    #[test]
    fn live_cell_counts_recover_the_plastic_clock_and_every_rows_gaps() {
        // Multiplying by R sends x + yR + zR² to z + (x + z)R + yR².
        let tick = |[x, y, z]: [i64; 3]| [z, x + z, y];
        let mut clock = (0..5).fold([1, 0, 0], |power, _| tick(power));
        // Entry k of a list: the member applied to (y, z, x) of R^k.
        let entry = |[u, v, w]: [i64; 3], [x, y, z]: [i64; 3]| u * y + v * z + w * x;
        let read = |[a, b, c, d]: [i64; 4]| [a + c, a + b + c, a + b + d];
        // The flat page's lists from entry 5, by powers and for the rounder pair.
        let printed = [
            [1, 2, 2, 3, 4, 5, 7, 9, 12, 16, 21, 28, 37],
            [2, 1, 4, 3, 5, 7, 8, 12, 15, 20, 27, 35, 47],
        ];
        let mut cover = Cover::default();
        for n in 0..=39_u32 {
            let mut bins = [0_i64; 4];
            for dot in cover.dots() {
                bins[(dot.exponent - n) as usize] += 1;
            }
            assert_eq!((bins[3], read(bins)), (0, clock), "cut {n}");
            let [a, b, c, _] = bins;
            let gaps = FIRST_MEMBERS.map(|[u, v, w]| (u + v + w) * a + (u + v) * b + (u + w) * c);
            assert_eq!(gaps, FIRST_MEMBERS.map(|member| entry(member, clock)));
            if let Some(index) = Some(n as usize).filter(|&i| i < printed[0].len()) {
                assert_eq!([gaps[0], gaps[1]], printed.map(|list| list[index]));
            }
            if n == 39 {
                assert_eq!([a, b, c], [23_833, 31_572, 17_991]);
                assert_eq!(gaps, [73_396, 92_819, 82_567, 66_824]);
            }
            let leaves = a + b + c;
            for _ in 0..a {
                let slot = cover.split();
                let dots = cover.dots();
                let children = [dots[slot].exponent, dots[dots.len() - 1].exponent];
                assert_eq!(children.iter().min(), Some(&(n + 2)));
                bins[0] -= 1;
                for child in children {
                    bins[(child - n) as usize] += 1;
                }
                assert_eq!(read(bins), clock, "inside cut {n}");
            }
            clock = tick(clock);
            assert_eq!(
                [
                    entry(FIRST_MEMBERS[0], clock),
                    entry(FIRST_MEMBERS[1], clock)
                ],
                [leaves + a, 2 * leaves - a],
                "entry {} from cut {n}",
                n + 6
            );
        }
    }
}
