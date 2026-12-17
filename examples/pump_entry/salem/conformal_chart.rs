#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Ray<const N: usize> {
    x: [i128; N],
    u: i128,
    v: i128,
}

fn dot<const N: usize>(x: [i128; N], y: [i128; N]) -> i128 {
    x.into_iter().zip(y).map(|(x, y)| x * y).sum()
}

impl<const N: usize> Ray<N> {
    const INFINITY: Self = Self {
        x: [0; N],
        u: 0,
        v: 1,
    };

    fn lift(n: [i128; N], d: i128) -> Self {
        assert_ne!(d, 0);
        Self {
            x: n.map(|p| p * d),
            u: d * d,
            v: dot(n, n),
        }
    }

    fn form(self) -> i128 {
        dot(self.x, self.x) - self.u * self.v
    }

    fn invert(self) -> Self {
        Self {
            x: self.x,
            u: self.v,
            v: self.u,
        }
    }

    fn translate(self, a: [i128; N]) -> Self {
        Self {
            x: core::array::from_fn(|i| self.x[i] + self.u * a[i]),
            u: self.u,
            v: self.v + 2 * dot(a, self.x) + self.u * dot(a, a),
        }
    }

    fn shift(self, a: [i128; N]) -> Self {
        self.invert().translate(a).invert()
    }

    fn same_chart(self, n: [i128; N], d: i128) -> bool {
        self.u != 0 && d != 0 && self.x.into_iter().zip(n).all(|(x, y)| x * d == y * self.u)
    }

    fn has_unit_sphere_read(self) -> bool {
        let scale = self.u + self.v;
        scale > 0 && 4 * dot(self.x, self.x) + (self.v - self.u).pow(2) == scale.pow(2)
    }
}

fn exact_chart<const N: usize>() {
    let a: [i128; N] = core::array::from_fn(|i| (i + 1) as i128);
    let neg = a.map(|x| -x);
    let a2 = dot(a, a);
    let zero = Ray::lift([0; N], 1);
    let pole = Ray::lift(neg, a2);
    assert_eq!(zero.invert(), Ray::INFINITY);
    assert_eq!(Ray::INFINITY.invert(), zero);
    assert_eq!(zero.shift(a), zero);
    assert_eq!(Ray::INFINITY.translate(a), Ray::INFINITY);
    assert!(Ray::INFINITY.shift(a).same_chart(a, a2));
    assert!(Ray::INFINITY.shift(neg).same_chart(neg, a2));
    let at_infinity = pole.shift(a);
    assert_eq!((at_infinity.x, at_infinity.u), ([0; N], 0));
    assert!(at_infinity.v > 0 && at_infinity.has_unit_sphere_read());
    assert_eq!(at_infinity.shift(neg), pole);

    for mut code in 0..5_usize.pow(N as u32) {
        let n: [i128; N] = core::array::from_fn(|_| {
            let digit = (code % 5) as i128 - 2;
            code /= 5;
            digit
        });
        for d in [1, 2, 3] {
            let point = Ray::lift(n, d);
            let translated = point.translate(a);
            let shifted = point.shift(a);
            let n2 = dot(n, n);
            assert!(translated.same_chart(core::array::from_fn(|i| n[i] + d * a[i]), d));
            assert!(shifted.same_chart(
                core::array::from_fn(|i| d * n[i] + n2 * a[i]),
                d * d + 2 * d * dot(a, n) + a2 * n2,
            ));
            for ray in [point, point.invert(), translated, shifted] {
                assert_eq!(ray.form(), 0);
                assert!(ray.has_unit_sphere_read());
            }
            assert_eq!(translated.translate(neg), point);
            assert_eq!(shifted.shift(neg), point);
        }
        // Off the light cone this is still a linear isometry, not a
        // normalization rule that merely forces the output to be null.
        let off_cone = Ray { x: n, u: 2, v: 17 };
        assert_eq!(off_cone.invert().form(), off_cone.form());
        assert_eq!(off_cone.translate(a).form(), off_cone.form());
        assert_eq!(off_cone.shift(a).form(), off_cone.form());
    }
}

#[test]
fn conformal_chart_invert_translate_invert_on_s2_and_s3() {
    exact_chart::<2>();
    exact_chart::<3>();
}

impl<const N: usize> Ray<N> {
    fn times(self, k: i128) -> Self {
        Self {
            x: self.x.map(|x| k * x),
            u: k * self.u,
            v: k * self.v,
        }
    }

    fn plus(self, other: Self) -> Self {
        Self {
            x: core::array::from_fn(|i| self.x[i] + other.x[i]),
            u: self.u + other.u,
            v: self.v + other.v,
        }
    }

    // Minus twice the inner product; integral even for an odd pairing.
    fn gap(self, other: Self) -> i128 {
        self.u * other.v + self.v * other.u - 2 * dot(self.x, other.x)
    }
}

fn centre([a, b, c]: [Ray<2>; 3]) -> Option<Ray<2>> {
    let sum = a
        .times(b.gap(c))
        .plus(b.times(c.gap(a)))
        .plus(c.times(a.gap(b)));
    (sum.form() < 0).then_some(sum)
}

#[test]
fn a_boost_fixes_both_rays_but_moves_their_sum() {
    let a = Ray::lift([0, 0], 1);
    let b = Ray::INFINITY;
    let rest = a.plus(b);
    // Three times the boost of rapidity log 3, clearing its denominator.
    let boost = |p: Ray<2>| Ray {
        x: p.x.map(|x| 3 * x),
        u: p.u,
        v: 9 * p.v,
    };
    assert_eq!(boost(a), a);
    assert_eq!(boost(b), b.times(9));
    let moving = boost(rest);
    assert_eq!(moving, a.plus(b.times(9)));
    assert_eq!(moving.form(), -9);
    assert_eq!(moving.v - moving.u, 8); // not at rest in the old frame
    assert_eq!(boost(moving.invert()).invert(), rest.times(9));

    // Mark heights 1 and 9. In the unit lift their sum gives height 3.
    let high = boost(moving);
    assert_eq!(high.form(), -81);
    assert_eq!(rest.times(9).plus(high), moving.times(10));
    // Its squared chart height -Q/u² differs from (9/5)².
    assert_ne!(-25 * moving.form(), 81 * moving.u.pow(2));
}

#[test]
fn an_asymmetric_triple_balances_after_independent_rescaling() {
    let rays = [[1, 0], [-2, 1], [3, -3]].map(|x| Ray::lift(x, 1));
    let [a, b, c] = rays;
    let w = centre(rays).unwrap();
    assert!(w.u + w.v > 0);
    assert_eq!(centre([c, b, a]), Some(w));
    let scaled = [a.times(2), b.times(3), c.times(5)];
    assert_eq!(centre(scaled), Some(w.times(30)));
    let translated = rays.map(|p| p.translate([1, -4]));
    assert_eq!(centre(translated), Some(w.translate([1, -4])));
    assert_eq!(centre([a, a.times(2), c]), None);
    assert_eq!(centre([a; 3]), None);

    // Unit spatial bearing of p in w's frame, multiplied by sqrt(-Q(w)).
    let bearings = rays.map(|p| {
        let numerator = -2 * w.form();
        assert_eq!(numerator % w.gap(p), 0);
        p.times(numerator / w.gap(p)).plus(w.times(-1))
    });
    for (i, p) in bearings.into_iter().enumerate() {
        assert_eq!(p.gap(w), 0);
        assert_eq!(p.form(), -w.form());
        assert_eq!(p.gap(bearings[(i + 1) % 3]), p.form()); // cos = -1/2
    }
    let [x, y, z] = bearings;
    assert_eq!(x.plus(y).plus(z), w.times(0));
}

#[test]
fn a_complex_turn_carries_the_centre_and_scales_its_height() {
    let triple = |z| [Ray::lift([0, 0], 1), Ray::INFINITY, Ray::lift(z, 1)];
    let rays = triple([3, 4]);
    let w = centre(rays).unwrap();
    assert!(w.same_chart([3, 4], 2));
    assert_eq!(-4 * w.form(), 3 * 25 * w.u.pow(2));
    // Multiply by 2+i. This representative scales Q by five.
    let turn = |p: Ray<2>| {
        let [x, y] = p.x;
        Ray {
            x: [2 * x - y, x + 2 * y],
            u: p.u,
            v: 5 * p.v,
        }
    };
    let carried = turn(w);
    assert!(carried.same_chart([2, 11], 2));
    assert_eq!(carried.form(), 5 * w.form());
    assert_eq!(centre(rays.map(turn)), Some(carried.times(5)));
    assert_eq!(centre(triple([2, 11])), Some(carried));
}

fn mirror<const N: usize>(x: [i128; N]) -> Ray<N> {
    Ray::lift(x, 1).plus(Ray::INFINITY.times(-2))
}

fn reflect<const N: usize>(v: Ray<N>, r: Ray<N>) -> Ray<N> {
    v.plus(r.times(v.gap(r) / 2))
}

#[test]
fn moving_contact_breaks_opposite_translations() {
    let zero = [0; 5];
    let a = [1, 1, 0, 0, 0];
    let b = [-1, 0, 1, 0, 0];
    let c = [0, -1, -1, 0, 0];
    let pair = |p: [i128; 5], r: [i128; 5]| {
        [-1, 1].map(|sign| mirror(std::array::from_fn(|i| p[i] + sign * r[i])))
    };
    // Five integer axes in E8 plus the two null axes. Double infinity
    // so that every reflection coefficient is integral in this chart.
    let mut basis = [Ray::<5>::INFINITY.times(0); 7];
    for (i, e) in basis[..5].iter_mut().enumerate() {
        e.x[i] = 1;
    }
    basis[5].u = 1;
    basis[6].v = 2;
    for x in basis {
        for p in [zero, a] {
            let closed = [a, b, c].into_iter().flat_map(|r| pair(p, r));
            assert_eq!(closed.fold(x, reflect), x);
        }
    }

    // Compare the active quartic with traces of the actual lap and its
    // square, removing the three untouched transverse axes.
    for (d, trace, middle) in [
        (zero, 4, 6),
        ([1, -1, 0, 0, 0], 4, 6),
        ([0, 0, 2, 0, 0], 36, 70),
        (a, 36, 70),
        (b, 12, -26),
        ([1, 0, 1, 1, 1], 44, -26),
    ] {
        let first = pair(zero, a);
        let second = pair(d, a.map(|x| -x));
        let lap = |x| first.into_iter().chain(second).fold(x, reflect);
        let mut traces = [-3; 2];
        for (i, x) in basis.into_iter().enumerate() {
            let y = lap(x);
            if d == zero {
                assert_eq!(y, x);
            }
            for (t, z) in traces.iter_mut().zip([y, lap(y)]) {
                *t += match i {
                    5 => z.u,
                    6 => z.v / 2,
                    _ => z.x[i],
                };
            }
        }
        assert_eq!(traces, [trace, trace * trace - 2 * middle]);
        if trace == 4 && d != zero {
            let x = basis[6];
            let y = lap(x);
            let second_difference = lap(y).plus(y.times(-2)).plus(x);
            assert_ne!(second_difference, x.times(0));
            assert_eq!(lap(second_difference), second_difference);
        }
    }
}

#[test]
fn four_mirrors_with_the_same_pair_periods_have_four_lap_laws() {
    let o = [0; 4];
    let a = [1, -1, 0, 0];
    let b = [1, 0, -1, 0];
    let c = [0, -1, 1, 0];
    let wide = [o, [2, 1, 1, 0], [1, 2, -1, 0], [1, 1, 0, 2]];
    for (centers, trace, middle) in [
        ([o, a, b, [1, 0, 0, -1]], -1, 1),
        ([o, a, b, c], 1, -3),
        ([o, b, a, c], 3, 1),
        (wide, 7, -15),
    ] {
        let roots = centers.map(mirror);
        let lap = |v| roots.into_iter().fold(v, reflect);
        for r in roots {
            for s in roots {
                if r != s {
                    let pair = |v| reflect(reflect(v, r), s);
                    assert_ne!(pair(r), r);
                    assert_eq!(pair(pair(pair(r))), r);
                }
            }
            // Evaluate the proposed quartic on the actual lifted orbit.
            let mut v = r;
            for coefficient in [-trace, middle, -trace, 1] {
                v = lap(v).plus(r.times(coefficient));
            }
            assert_eq!(v, r.times(0));
        }
        if trace == -1 {
            continue;
        }

        let partner = |v| {
            let back = roots.into_iter().rev().fold(v, reflect);
            lap(v).plus(back).times(2).plus(v.times(-trace))
        };
        let discriminant = trace * trace - 4 * (middle - 2);
        for r in roots {
            assert_eq!(partner(partner(r)), r.times(discriminant));
        }

        // Descend in the chart itself, without reading residues from the lift.
        let mut basis = roots;
        if centers != wide {
            if trace == 3 {
                basis.swap(1, 2);
            }
            basis[0] = basis[1].plus(basis[0].times(-1));
            basis[1] = basis[1].times(-1);
        }
        let total = basis.into_iter().reduce(Ray::plus).unwrap();
        let contact = |omit: usize| total.plus(basis[omit].times(-1));
        let reduce = |mut x: Ray<4>| {
            while let Some(r) = basis.into_iter().find(|&r| x.gap(r) < 0) {
                x = reflect(x, r);
            }
            x
        };
        for omit in 0..if centers == wide { 4 } else { 1 } {
            let x = contact(omit);
            let y = partner(x);
            assert_eq!((x.form(), y.form()), (0, 0));
            assert!(x.gap(y) > 0);
            assert_eq!(partner(lap(x)), lap(y));
            let end = reduce(y);
            if centers == wide {
                assert_eq!(end, contact((omit + 2) % 4).times(3));
                if omit == 3 {
                    let [a, b, c, d] = roots;
                    let mate = a.times(7).plus(b.times(3)).plus(c).plus(d.times(4));
                    assert_eq!(y, mate.times(3));
                    assert_eq!([a, d, b].into_iter().fold(y, reflect), end);
                }
            } else {
                assert!(end.u > 0);
                assert_eq!(end, x.times(end.u));
            }
        }
    }

    let [r, s, t, fourth] = wide.map(mirror);
    let face = |v| [r, s, t].into_iter().fold(v, reflect);
    let contact = r.plus(s).plus(t);
    assert_eq!(contact.form(), 0);
    assert_eq!(face(contact), contact);
    assert_eq!(face(face(r)), r.plus(contact.times(-3)));
    assert_ne!(reflect(contact, fourth), contact);
}
