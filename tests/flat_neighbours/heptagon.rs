/// One choice of which turns run backwards; each count and gap of a pair
/// that may be the closest and whose number is not a unit; and the counts
/// whose closest pair is over one spacing.
type Reading = ([bool; 2], &'static [[i128; 2]], &'static [i128]);

/// What the flat page's proof reads for one deal of the heptagon's ring.
/// Each figure is a rational the test holds against outward-rounded
/// brackets.
struct Units {
    /// The cubic of the three reciprocals, `x³ = a + bx + cx²`, and the
    /// trillionths under each of them, the dealt one first.
    law: Poly,
    roots: [i128; 3],
    basis: Basis,
    /// Over `h`, the first reading's lean across its coefficient of the gap.
    lean: I,
    /// Over the greatest size of the other two readings' product on the
    /// unit circle, and over that times the gap's coefficient: `1/F²`.
    wide: I,
    norm: I,
    /// From this count on a gap within one spacing has a norm under 7.
    from: i128,
    /// Under that count's power 3/2 and under the next count's.
    powers: [I; 2],
    /// Each smaller gap whose number is not a unit, with its norm and the
    /// last count where it is within one spacing.
    others: &'static [[i128; 3]],
    /// From this count on the closest pair on the square is at most `near`
    /// shares apart, and its gap's norm is under 7.
    settled: i128,
    near: I,
    /// Below `settled`, what each choice of direction read shows.
    read: &'static [Reading],
}

fn assert_heptagon_strip_bounds(
    [alpha, beta, gamma]: [I; 3],
    fourteen: bool,
    low: I,
    high: I,
    inner_cap: I,
) -> I {
    // For either relative sign the necessary quadratic is positive
    // outside (low, high), even with the more favourable cross term.
    let across = ((alpha - beta) * (alpha - gamma)).abs();
    assert!(n(5).above(across) && (across * frac(44, 100)).above(n(1)));
    if !fourteen {
        assert!((across * frac(44, 100)).above(inner_cap));
    }
    let (x, y) = (alpha + beta, alpha + gamma);
    let (a, d) = (n(1) + x.sq(), n(1) + y.sq());
    let (a, d) = if fourteen { (d, a) } else { (a, d) };
    let span = across * (beta - gamma).sq();
    let cross = n(2) * (n(1) + x * y).abs();
    assert!((span - cross).sq().above(n(4) * a * d));
    for edge in [low, high] {
        assert!((a * edge.sq() + d).above((span + cross) * edge));
    }
    assert!(d.above(a * low.sq()) && (a * high.sq()).above(d));
    across
}

// Enumerate the ideal powers inside the two strips in flat/turns.md.
// Carry the three readings together. This avoids subtracting large,
// nearly equal multiples of a turn to find a tiny offset.
fn heptagon_strip([alpha, beta, gamma]: [I; 3], fourteen: bool) {
    let reciprocal = |x: I| if x.0 > 0 { x.inv() } else { -(-x).inv() };
    let t = [alpha, beta, gamma].map(|x| {
        let y = reciprocal(x);
        if fourteen { -y } else { y }
    });
    let plus = t.map(|x| n(1) + x);
    let (outer, inner, low, high) = if fourteen {
        (t, plus, frac(41, 100), frac(203, 10))
    } else {
        (plus, t, frac(23, 100), frac(122, 10))
    };
    let ratio = |[_, u, v]: [I; 3]| {
        let (x, y) = if fourteen { (v, u) } else { (u, v) };
        x.abs() * y.abs().inv()
    };
    let (b, c) = (ratio(outer), ratio(inner));
    assert!(b.above(n(1)) && c.above(b) && c.above(n(4)));
    assert!((low * c.sq() * c).above(high));
    assert!(outer[0].abs().above(frac(18, 10)));
    let inner_cap = frac(5, 4);
    assert!(inner_cap.above(inner[0].abs().max(inner[0].abs().inv())));
    if fourteen {
        assert!(low.above(c.inv()) && n(1).above(inner[0].abs()));
    } else {
        assert!(outer[0].abs().above(inner_cap.sq() * inner_cap));
        assert!(inner[0].abs().above(n(1)));
    }
    let across = assert_heptagon_strip_bounds([alpha, beta, gamma], fourteen, low, high, inner_cap);
    let y = alpha + gamma;

    let last = 1 << 20;
    let multiply = |u: [I; 3], v: [I; 3]| [0, 1, 2].map(|i| u[i] * v[i]);
    let down = inner.map(reciprocal);
    let mut top = inner;
    if fourteen {
        top = multiply(top, inner);
    }
    assert!(high.above(ratio(top)) && (ratio(top) * c).above(high));
    let mut gaps = BTreeSet::new();
    while !top[0].abs().above(n(10 * last)) {
        let mut row = top;
        for _ in 0..3 {
            let [value, u, v] = row;
            if ratio(row).above(low) {
                let p = (u - v) * reciprocal(beta - gamma);
                let r = u + y * p;
                let q = ((value - r + (beta + gamma) * p).abs() * across.inv()).nearest();
                if (1..last).contains(&q) {
                    let length = n(q + 1) * (p.sq() + r.sq());
                    let largest = p.abs().max(r.abs());
                    if frac(1, 2).above(largest) && n(1).above(length) {
                        assert!(gaps.insert(q));
                    } else {
                        assert!(largest.above(frac(1, 2)) || length.above(n(1)));
                    }
                }
            } else {
                assert!(low.above(ratio(row)));
            }
            row = multiply(row, down);
        }
        top = multiply(top, outer);
        if ratio(top).above(high) {
            top = multiply(top, down);
        }
        assert!(high.above(ratio(top)) && (ratio(top) * c).above(high));
    }
    assert_eq!(gaps.len(), if fourteen { 50 } else { 48 });
    println!("ideal gaps: {gaps:?}");
}

fn heptagon_unit_deals(sevens: Poly) -> [Units; 4] {
    let reciprocals = [801937735804, -554958132088, -2246979603718];
    let from_two = [frac(2828, 1000), frac(5196, 1000)];
    [
        Units {
            law: sevens,
            roots: reciprocals,
            basis: BY_POWERS,
            lean: frac(7192, 10000),
            wide: frac(12267, 10000),
            norm: frac(5075, 1000),
            from: 2,
            powers: from_two,
            others: &[],
            settled: 900,
            near: frac(392, 10000),
            read: &[([false; 2], &[], &[2])],
        },
        Units {
            law: [-1, 1, 2],
            roots: [554958132087, 2246979603717, -801937735805],
            basis: BY_POWERS,
            lean: frac(7655, 10000),
            wide: frac(16863, 10000),
            norm: frac(3872, 1000),
            from: 2,
            powers: from_two,
            others: &[],
            settled: 64,
            near: frac(165, 1000),
            read: &[([false; 2], &[], &[4])],
        },
        Units {
            law: sevens,
            roots: reciprocals,
            basis: [[5, -6, 5], [2, -2, 1], [3, -3, 2]],
            lean: frac(2429, 100),
            wide: frac(2892, 1000),
            norm: frac(3515, 1000),
            from: 8,
            powers: [frac(2262, 100), n(27)],
            others: &[[1, 13, 3]],
            settled: 64,
            near: frac(165, 1000),
            read: &[([false; 2], &[[2, 1], [3, 1], [4, 1]], &[4])],
        },
        Units {
            law: sevens,
            roots: reciprocals,
            basis: [[4, 3, 2], [0, 0, 1], [-1, -1, -1]],
            lean: frac(1523, 100),
            wide: frac(6514, 1000),
            norm: frac(3504, 1000),
            from: 6,
            powers: [frac(1469, 100), frac(1852, 100)],
            others: &[],
            settled: 64,
            near: frac(165, 1000),
            read: &[
                ([false, false], &[], &[]),
                ([true, false], &[], &[2]),
                ([false, true], &[], &[]),
                ([true, true], &[], &[2]),
            ],
        },
    ]
}

fn assert_heptagon_unit_bound(deal: &Units, sevens: Poly, units: I, radius: I) -> (Basis, [I; 2]) {
    assert!(deal.settled * units.1 + (D << 11) < 1_i128 << 64);
    let [alpha, beta, gamma] = deal.roots.map(|k| root(k, D, deal.law));
    if deal.basis == BY_POWERS {
        heptagon_strip([alpha, beta, gamma], deal.law != sevens);
    }
    // The reciprocals' sum and the sum of their products in pairs.
    let [sum, pairs] = [deal.law[2], -deal.law[1]];
    let back = undone(deal.basis);
    // The page's `A` read at a reciprocal `x` is
    // `r − (sum − x)p + (pairs − sum·x + x²)q`: here its coefficients
    // of this basis's gap and two whole numbers.
    let reading = |x: I| {
        let row = [n(pairs) - n(sum) * x + x.sq(), x - n(sum), n(1)];
        [0, 1, 2].map(|j| (0..3).fold(n(0), |total, i| total + row[i] * n(back[i][j])))
    };
    let [first, second, third] = [alpha, beta, gamma].map(reading);
    let [whole, x, y] = deal.basis.map(|member| eval(member, alpha));
    let over = whole.inv();
    let turns = [x * over, y * over];
    // Each whole number is the gap's turn and a difference. That
    // leaves the first reading this coefficient of the gap and the
    // other two none.
    let across = (first[0] + first[1] * turns[0] + first[2] * turns[1]).abs();
    assert!((deal.lean.sq() * across.sq()).above(first[1].sq() + first[2].sq()));
    // On the unit circle two lines' product is at most half the size
    // of their inner product plus half the product of their lengths.
    let inner = (second[1] * third[1] + second[2] * third[2]).abs();
    let lengths = (second[1].sq() + second[2].sq()) * (third[1].sq() + third[2].sq());
    let rest = n(2) * deal.wide - inner;
    assert!(rest.above(n(0)) && rest.sq().above(lengths));
    assert!(deal.norm.above(across * deal.wide));

    // One spacing after storage means at most `radius` before.
    // The norm bound grows at most as its cube.
    let [at, after] = deal.powers;
    assert!(at.sq().1 <= n(deal.from.pow(3)).0);
    assert!(after.sq().1 <= n((deal.from + 1).pow(3)).0);
    let inflated = deal.norm * radius.sq() * radius;
    let held = frac(deal.from - 1, deal.from) + deal.lean * at.inv();
    assert!(n(7).above(held * inflated));
    assert!(n(7).above((n(1) + deal.lean * after.inv()) * inflated));
    (back, turns)
}

fn assert_heptagon_pairs(
    deal: &Units,
    shifted: impl Fn(i128) -> [I; 2],
    size: impl Fn(i128) -> i128,
) {
    // Below that every pair is measured, under each choice of direction
    // read. Running a turn backwards sends a nonzero share x to 1 - x.
    // Its whole numbers and its basis member change sign together, so a
    // gap's number does not change. One may be the closest when the
    // lower end of its squared distance is not over the least upper end.
    println!(
        "a gap within one spacing is a unit's from {} dots, others {:?}",
        deal.from, deal.others
    );
    for &(backwards, expect_odd, expect_over) in deal.read {
        let place = |dot: i128| {
            if dot == 0 {
                return [n(0); 2];
            }
            let turned = shifted(dot);
            [0, 1].map(|k| {
                let whole = turned[k].0.div_euclid(D);
                assert!(whole * D < turned[k].0 && turned[k].1 < (whole + 1) * D);
                if backwards[k] {
                    n(whole + 1) - turned[k]
                } else {
                    turned[k] - n(whole)
                }
            })
        };
        let dots: Vec<[I; 2]> = (0..deal.settled - 1).map(place).collect();
        let mut least = vec![i128::MAX; dots.len()];
        let (mut sure, mut odd, mut over) = (i128::MAX, Vec::new(), Vec::new());
        for last in 1..dots.len() {
            let here = dots[last];
            for (other, there) in dots[..last].iter().enumerate() {
                let square = (here[0] - there[0]).sq() + (here[1] - there[1]).sq();
                let gap = last - other;
                least[gap] = least[gap].min(square.0);
                sure = sure.min(square.1);
            }
            let count = last as i128 + 1;
            odd.extend(
                (1..=last)
                    .filter(|&gap| least[gap] <= sure && size(gap as i128) != 1)
                    .map(|gap| [count, gap as i128]),
            );
            let low = least[1..=last].iter().min().unwrap();
            if count * low > D {
                over.push(count);
            } else {
                assert!(count * sure <= D);
            }
        }
        assert_eq!((odd.as_slice(), over.as_slice()), (expect_odd, expect_over));
        println!(
            "turns backwards {backwards:?}, closest pairs read below {}: not units' {odd:?}, over one spacing at {over:?}",
            deal.settled
        );
    }
}

fn assert_heptagon_unit_deal(
    deal: &Units,
    sevens: Poly,
    units: I,
    error: I,
    radius: I,
    early: I,
    pi: I,
) {
    let (back, turns) = assert_heptagon_unit_bound(deal, sevens, units, radius);
    let [sum, pairs] = [deal.law[2], -deal.law[1]];
    // The size of the norm of a gap's number, and the gap's squared
    // length the short way round.
    let shifted = |gap: i128| turns.map(|turn| n(gap) * turn + early);
    let lift = |gap: i128| shifted(gap).map(I::nearest);
    let size = |gap: i128| {
        let [p, r] = lift(gap);
        let [q, p, r] = back.map(|[a, b, c]| a * gap + b * p + c * r);
        norm([r - sum * p + pairs * q, p - sum * q, q], deal.law).abs()
    };
    let wrapped = |gap: i128| {
        let [p, r] = lift(gap);
        let [x, y] = shifted(gap);
        (x - n(p)).sq() + (y - n(r)).sq()
    };
    // Below `from` dots every gap's number is a unit but the listed.
    let mut others = deal.others.iter();
    for gap in (1..deal.from - 1).filter(|&gap| size(gap) != 1) {
        let &[other, volume, last] = others.next().expect("a listed gap");
        assert_eq!([other, volume], [gap, size(gap)]);
        assert!(n(1).above(n(last) * wrapped(gap)));
        assert!((n(last + 1) * wrapped(gap)).above(n(1)));
    }
    assert!(others.next().is_none());

    // From `settled` dots on, discs as wide as the closest distance
    // `d` about the dots do not overlap and fit a square of side
    // `1 + d`: `nπd² ≤ 4(1 + d)²`, which fails for `d` over `near`.
    // For the ideal wrapped step t, sqrt(n)t <= 2(1+near)/sqrt(π)
    // plus `error`. This is at most `radius` times the first term.
    let room = (n(1) + deal.near).sq();
    assert!((n(deal.settled) * pi * deal.near.sq()).above(n(4) * room));
    let reach = deal.near + error;
    assert!(frac(1, 2).above(reach));
    let spare = (deal.lean * reach - n(1)).max(n(0)) * reach.sq();
    assert!(n(7).above((n(4) * pi.inv() * room * radius.sq() + spare) * deal.norm));
    assert_heptagon_pairs(deal, shifted, size);
}

// Seven's and fourteen's gaps within one spacing, and their closest pairs
// on the square, come from units, as do the heptagon's two pairs' but for
// the rounder pair's gap 1. See flat/fields.md, “Seven and fourteen: a unit
// for every such gap” and “The norm of a closest pair's gap”.
#[test]
fn the_heptagons_closest_gaps_come_from_units() {
    let sevens: Poly = [1, 1, -2];
    // Under π.
    let pi = frac(31415926, 10000000);
    // Both powers cost at most one word unit per step, the rounder pair
    // less than 1.06. A difference of two cuts costs under 2^11 more.
    // Scale the two coordinates by sqrt(n) <= 2^16 before enclosing. The
    // norm-167 pair is read for its ideal turns only: these only widen.
    let units = frac(106, 100);
    let error = frac(3, 100_000);
    assert!(error.above(frac(3, 2) * (units * frac(1, 1 << 16) + frac(1, 1 << 37))));
    let radius = n(1) + error;
    assert!(frac(5, 4).above(radius.sq())); // short of half a turn from five dots
    // Below 900 dots even one trillionth covers either a position or a
    // signed difference, including cuts. Widen before reducing modulo one.
    let early = I(-1, 1);
    for deal in heptagon_unit_deals(sevens) {
        assert_heptagon_unit_deal(&deal, sevens, units, error, radius, early, pi);
    }
}

const HEPT: Poly = [1, 2, -1];
fn roots() -> [I; 3] {
    [1246979, -445042, -1801938].map(|k| root(k, 1000000, HEPT))
}
#[test]
fn counted_strip_units_and_residue_classes() {
    let roots = roots();
    let caps = [168, 202, 151].map(|c| frac(c, 100));
    let ts = roots.map(I::abs);
    let us = roots.map(|r| (n(1) + r).abs());
    for a in [false, true] {
        for b in [false, true] {
            let mut bound = n(0);
            for j in 0..3 {
                let t = ts[j];
                let u = us[j];
                bound = bound + (if a { t.inv() } else { t }) * (if b { u.inv() } else { u }).sq();
            }
            assert!(frac(29, 10).sq().above(bound));
        }
    }
    for j in 0..3 {
        let t = ts[j];
        let u = us[j];
        assert!(caps[j].sq().above(t.max(t.inv()) * u.max(u.inv())));
    }
    for (basis, x, y) in [
        ([[1, 0], [0, 1]], frac(31, 10), n(5)),
        ([[5, 9], [1, 2]], n(26), frac(36, 100)),
    ] {
        let [[a, b], [c, d]] = basis;
        assert_eq!(a * d - b * c, 1);
        for (j, cap) in [(1, x), (2, y)] {
            let span = basis.iter().fold(n(0), |s, &[i, k]| {
                s + (eval([0, i, k], roots[j]) - eval([0, i, k], roots[0])).abs()
            });
            assert!(cap.above(span));
        }
    }
    let mut classes = BTreeSet::new();
    for [a, b, c] in triples(3) {
        let r = (a + 2 * b + 4 * c).rem_euclid(7);
        let residue = (r * r * r) % 7;
        assert_eq!(norm([a, b, c], HEPT).rem_euclid(7), residue);
        for m in -6i128..=6 {
            if m % 2 != 0 && m.rem_euclid(7) == residue {
                classes.insert((m, r));
            }
        }
    }
    assert!((0..2).all(|j: i128| (j.pow(3) + j * j - 2 * j - 1) % 2 != 0));
    assert_eq!(
        classes,
        BTreeSet::from([(-1, 3), (-1, 5), (-1, 6), (1, 1), (1, 2), (1, 4)])
    );
    let reps: Vec<_> = triples(7)
        .filter(|&v| {
            norm(v, HEPT).abs() == 1
                && (0..3).all(|j| {
                    let val = eval(v, roots[j]).abs();
                    val.0 <= caps[j].1 && val.1 >= caps[j].inv().0
                })
        })
        .collect();
    assert_eq!(reps, [[-1, 0, 0], [1, 0, 0]]);
    println!("heptagon (norm,class): {classes:?}; balanced units: {reps:?}");
}

#[test]
fn seven_ranked_addresses_including_tied_nearest_edges() {
    let t = roots()[0];
    let sign = |p: Poly| {
        if p == [0; 3] {
            Ordering::Equal
        } else {
            let v = eval(p, t);
            assert!(v.0 > 0 || v.1 < 0);
            v.0.cmp(&0)
        }
    };
    let sub = |a: Poly, b: Poly| std::array::from_fn(|i| a[i] - b[i]);
    let square = |[a, b, c]: Poly| {
        [
            a * a + 2 * b * c - c * c,
            2 * a * b + 4 * b * c - c * c,
            2 * a * c + b * b - 2 * b * c + 3 * c * c,
        ]
    };
    let mut pts = Vec::new();
    for i in -10..=10 {
        for j in -10..=10 {
            let x = [-2 * i + 3 * j, -i - j, i - 2 * j];
            let y = [i + 2 * j, -2 * i + j, -i - j];
            let dx = x.map(|v| 2 * v);
            if sign(sub(dx, [-1, 0, 0])).is_ge()
                && sign(sub(dx, [13, 0, 0])).is_lt()
                && sign(y).is_ge()
                && sign(sub(y, [18, 0, 0])).is_lt()
            {
                pts.push((i, j, x, y));
            }
        }
    }
    pts.sort_by(|a, b| sign(sub(a.3, b.3)));
    assert!(pts.len() >= 7);
    pts.truncate(7);
    let mut edges = Vec::new();
    for (a, &(i, j, x, _)) in pts.iter().enumerate() {
        let mut best = None;
        let mut ties = Vec::new();
        for (b, &(ii, jj, xx, _)) in pts.iter().enumerate() {
            if a == b {
                continue;
            }
            let (di, dj) = (ii - i, jj - j);
            let k = -eval([0, di, dj], t).nearest();
            let turn = square([k, di, dj]);
            let reach = square(sub(xx, x));
            let mut d: Poly = std::array::from_fn(|l| 49 * turn[l] + reach[l]);
            d[0] += (b as i128 - a as i128).pow(2);
            let order = best.map_or(Ordering::Less, |old| sign(sub(d, old)));
            if order.is_lt() {
                best = Some(d);
                ties.clear();
            }
            if order.is_le() {
                ties.push((a, b, (k + 2 * di + 4 * dj).rem_euclid(7)));
            }
        }
        edges.extend(ties);
    }
    assert_eq!(
        edges,
        [
            (0, 1, 4),
            (1, 0, 3),
            (1, 2, 4),
            (2, 1, 3),
            (3, 4, 4),
            (4, 3, 3),
            (5, 6, 4),
            (6, 5, 3)
        ]
    );
    println!("N=7 directed nearest (rank,rank,class): {edges:?}");
}
