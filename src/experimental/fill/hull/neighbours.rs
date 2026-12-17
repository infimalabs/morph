#[cfg(test)]
use super::LATER_START;
use super::{
    BLUR, FAINT, Hull, NONE, Neighbours, Point, SLACK, Spot, TAME, Two, address_scale, dealt, deep,
    in_space_order, less2, product2, quotient2, root2, sum2, two_difference,
};
use core::cmp::Ordering;
use std::{vec, vec::Vec};

impl Neighbours {
    pub(in crate::experimental::fill) fn return_fans(points: &[[f64; 2]]) -> Option<Self> {
        dealt::neighbours(points)
    }

    /// The neighbours of each of `points` of the plane, which are finite.
    pub(in crate::experimental::fill) fn flat(points: &[[f64; 2]]) -> Self {
        Self::of(points, |i| {
            Some(Spot::new([points[i][0], 0.0], [points[i][1], 0.0]))
        })
    }

    /// The neighbours of each of `points` of the unit disk bent to
    /// curvature `k`, where `bend(i)` is point `i`'s own
    /// `mu = sqrt(1 - k |p|² / 4)`. The address `p / mu` is held to twice
    /// a float's width, since far below zero the dots crowd toward one
    /// circle of it and all that tells their depths apart is the tail. A
    /// point whose `mu` is zero is at the far pole of the closed sphere.
    ///
    /// The hull is exact for the dots. A sign is read from the addresses
    /// where their rounding cannot change it, and from homogeneous
    /// coordinates of the input where it can: two places that
    /// round to one address, or a dot on one line with a neighbour a
    /// float's step off on either side, which lies inside their circle
    /// with a third dot by less than the addresses round. When a site's
    /// squared stretch loses its additive one in binary64 the chart can
    /// lose the depth itself; every sign is then read from the input, and
    /// the rounded address serves only to order the search.
    pub(in crate::experimental::fill) fn bent(
        k: f64,
        points: &[[f64; 2]],
        bend: impl Fn(usize) -> f64,
    ) -> Self {
        Self::of_with_depth(points, Some(k), deep(k, points), |i| {
            Spot::bent(k, points[i], bend(i))
        })
    }

    /// The neighbours of each of `points` of a sphere about `centre`, each
    /// taken for its direction from there. The first point is the far dot,
    /// and a point's address is where the line from the first through it
    /// meets the plane through the centre square to the first's radius,
    /// in radii: for the point's part `c` along that radius and its part
    /// `t` across it, `t / (1 - c)`, which near the first point is taken
    /// as `t (1 + c) / |t|²` so that nothing cancels. Lengths, parts and
    /// address are all held to twice a float's width: a float's rounding
    /// of a direction is as large as the bend of the sphere between dots
    /// a few hundred millionths of a radius apart.
    pub(in crate::experimental::fill) fn on_sphere(points: &[Point], centre: Point) -> Self {
        type Ray = [Two; 3];
        let ray = |p: Point| -> Ray { [0, 1, 2].map(|x| two_difference(p[x], centre[x])) };
        let inner = |u: &Ray, v: &Ray| {
            sum2(
                sum2(product2(u[0], v[0]), product2(u[1], v[1])),
                product2(u[2], v[2]),
            )
        };
        let unit = |u: Ray| {
            let length = root2(inner(&u, &u));
            u.map(|v| quotient2(v, length))
        };
        let Some(&first) = points.first() else {
            return Self::from_pairs(0, &[], &[]);
        };
        // The pole's direction, the axis it leans on least less its part
        // along the pole, and the direction square to both.
        let up = unit(ray(first));
        let thin = (0..3)
            .min_by(|&a, &b| up[a][0].abs().total_cmp(&up[b][0].abs()))
            .unwrap_or(0);
        let across = unit([0, 1, 2].map(|x| {
            let axis = [f64::from(u8::from(x == thin)), 0.0];
            less2(axis, product2(up[x], up[thin]))
        }));
        let along: Ray = [0, 1, 2].map(|x| {
            let (y, z) = ((x + 1) % 3, (x + 2) % 3);
            less2(product2(up[y], across[z]), product2(up[z], across[y]))
        });
        Self::of(points, |i| {
            if points[i] == first {
                return None;
            }
            let v = ray(points[i]);
            let length = root2(inner(&v, &v));
            let rise = inner(&v, &up);
            let flat = [inner(&v, &across), inner(&v, &along)];
            let size = if rise[0] > 0.0 {
                let square = sum2(product2(flat[0], flat[0]), product2(flat[1], flat[1]));
                if square[0] == 0.0 {
                    return None;
                }
                quotient2(sum2(length, rise), square)
            } else {
                quotient2([1.0, 0.0], less2(length, rise))
            };
            Some(Spot::new(product2(flat[0], size), product2(flat[1], size)))
        })
    }

    /// Every dot a neighbour of every other: what a reading from the
    /// hull's neighbours is checked against.
    #[cfg(test)]
    pub(in crate::experimental::fill) fn every(count: usize) -> Self {
        let pairs = (0..count)
            .flat_map(|a| (0..count).filter(move |&b| b != a).map(move |b| [a, b]))
            .collect::<Vec<_>>();
        Self::from_pairs(count, &pairs, &[])
    }

    /// Whether each dot's neighbours are listed in the turn of its faces.
    pub(in crate::experimental::fill) fn turned(&self) -> bool {
        self.turned
    }

    /// Whether the addresses had lost the dots' depths, and the hull read
    /// every sign from the dots.
    pub(in crate::experimental::fill) fn deep(&self) -> bool {
        self.deep
    }

    /// The dot `i`'s neighbours.
    pub(in crate::experimental::fill) fn get(&self, i: usize) -> &[usize] {
        let [start, end] = self.spans[i];
        &self.list[start..end]
    }

    /// The ring of hull neighbours. Each consecutive pair (including the
    /// last and first) and `i` give an outward face, provided there are at
    /// least two neighbours. For a coplanar hull the two orders give the
    /// two supported sides. A true far pole is an ordinary index in this
    /// ring; there are no lower-face flags in that chart.
    ///
    /// The flat reader takes only pairs marked as lower faces. Its certified
    /// return fans carry these flags but do not describe the upper hull.
    /// An unturned list without flags is not a fan.
    pub(in crate::experimental::fill) fn fan(&self, i: usize) -> (&[usize], &[bool]) {
        if self.lower.is_empty() {
            return (if self.turned { self.get(i) } else { &[] }, &[]);
        }
        let [start, end] = self.spans[i];
        (&self.list[start..end], &self.lower[start..end])
    }

    /// The neighbours of the dots at `places`, dot `i` at `address(i)` or,
    /// without one, at the far pole. Dots at one place share their
    /// neighbours and do not list each other, as do all at the far pole.
    /// Distinct places at one address that is not a bent disk's are told
    /// apart no further: each has the address's neighbours, and they are
    /// joined in the order of their places.
    fn of<const D: usize>(places: &[[f64; D]], address: impl Fn(usize) -> Option<Spot>) -> Self {
        Self::of_with_depth(places, None, false, address)
    }

    /// one, whose hull reads no sign from the addresses if `deep`.
    fn of_with_depth<const D: usize>(
        places: &[[f64; D]],
        bent: Option<f64>,
        deep: bool,
        address: impl Fn(usize) -> Option<Spot>,
    ) -> Self {
        let n = places.len();
        let (spots, near, away, scale) = addresses(places, address);
        let (mut stand, heads, tied) = distinct(places, &spots, near, bent.is_some());
        for &i in away.iter().skip(1) {
            stand[i] = away[0];
        }
        // The hull is grown on its own copy of the addresses, in space
        // order, so that a corner's neighbours lie near it in memory too.
        let local = heads.iter().map(|&i| spots[i]).collect::<Vec<_>>();
        let chart = rounded_chart(places, &heads, &local, bent, scale);
        drop(spots);
        let corner = |j: usize| heads.get(j).copied().unwrap_or_else(|| away[0]);
        let distant = !away.is_empty();
        let count = heads.len() + usize::from(distant);
        let (mut pairs, mut lower) = (Vec::new(), Vec::new());
        let hull = || match &chart {
            Some((k, at, floor, tame)) => Hull {
                chart: Some((*k, at)),
                deep,
                wild: deep,
                floor,
                // Below flat every share is BLUR, so the largest
                // address already bounds every floor.
                tame: if *k > 0.0 && floor.iter().any(|floor| floor > tame) {
                    *tame
                } else {
                    f64::INFINITY
                },
                // The same bound more than covers the largest tail:
                // SLACK·TAME·BLUR = 2²²·ROUND, and even if the head
                // is subnormal the floor includes SLACK·FAINT.
                ..Hull::with_tail_bound(&local, distant, *tame)
            },
            None => Hull::new(&local, distant),
        };
        if count <= 3 {
            for a in 0..count {
                pairs.extend((0..count).filter(|&b| b != a).map(|b| [a, b]));
            }
        } else {
            hull().join(&mut pairs, &mut lower);
        }
        for pair in &mut pairs {
            *pair = pair.map(corner);
        }
        let mut own = Self::from_pairs(n, &pairs, &lower);
        if !distant && lower.is_empty() && !pairs.is_empty() {
            own.finish_lower(n, &heads, &hull(), local.len());
        }
        if !tied.is_empty() {
            for &[dot, before, head] in &tied {
                pairs.extend([[dot, before], [before, dot]]);
                for &other in own.get(head) {
                    pairs.extend([[dot, other], [other, dot]]);
                }
            }
            own = Self::from_pairs(n, &pairs, &[]);
        }
        own.turned = tied.is_empty();
        own.deep = deep;
        own.share(&stand);
        own
    }

    fn finish_lower(&mut self, count: usize, heads: &[usize], hull: &Hull<'_>, len: usize) {
        // No face was grown: three dots or fewer, or all on one line or
        // one circle. A dot between two others not on its line closes
        // with them the one face it has.
        self.lower = vec![false; self.list.len()];

        let mut at = vec![NONE; count];
        for (j, &i) in heads.iter().enumerate() {
            at[i] = j;
        }
        for &i in heads {
            let [start, end] = self.spans[i];
            if let &[x, y] = &self.list[start..end] {
                let turn = hull.side([at[i], at[x], at[y]], len);
                if turn != 0.0 {
                    self.lower[start + usize::from(turn > 0.0)] = true;
                }
            }
        }
    }

    fn share(&mut self, stand: &[usize]) {
        #[cfg(test)]
        if LATER_START.get() {
            for (i, _) in stand.iter().enumerate().filter(|&(i, &s)| i == s) {
                let [start, end] = self.spans[i];
                self.list[start..end].rotate_left(usize::from(end > start));
                if let Some(lower) = self.lower.get_mut(start..end) {
                    lower.rotate_left(usize::from(end > start));
                }
            }
        }
        for (i, &s) in stand.iter().enumerate() {
            self.spans[i] = self.spans[s];
        }
    }

    /// The lists the directed `pairs` give, each in the order its pairs
    /// come, with `lower` beside them if it is not empty.
    pub(super) fn from_pairs(n: usize, pairs: &[[usize; 2]], lower: &[bool]) -> Self {
        let mut spans = vec![[0, 0]; n];
        for &[a, _] in pairs {
            spans[a][1] += 1;
        }
        let mut start = 0;
        for span in &mut spans {
            let count = span[1];
            *span = [start, start];
            start += count;
        }
        let mut list = vec![0; pairs.len()];
        let mut sorted = vec![false; lower.len()];
        for (k, &[a, b]) in pairs.iter().enumerate() {
            list[spans[a][1]] = b;
            if let Some(&face) = lower.get(k) {
                sorted[spans[a][1]] = face;
            }
            spans[a][1] += 1;
        }
        Self {
            spans,
            list,
            lower: sorted,
            turned: false,
            deep: false,
        }
    }
}

fn addresses<const D: usize>(
    places: &[[f64; D]],
    address: impl Fn(usize) -> Option<Spot>,
) -> (Vec<Spot>, Vec<usize>, Vec<usize>, f64) {
    let n = places.len();
    let mut spots = Vec::with_capacity(n);
    let (mut near, mut away) = (Vec::with_capacity(n), Vec::new());
    for i in 0..n {
        let spot = address(i);
        if spot.is_some() {
            near.push(i);
        } else {
            away.push(i);
        }
        spots.push(spot.unwrap_or(Spot::new([0.0; 2], [0.0; 2])));
    }
    // A power of two brings the largest address near one, so that no
    // product of them overflows. It keeps every address but one it
    // brings below the least normal float, beside a dot 2¹⁰²² times as
    // far from the origin: that one rounds to the floats there.
    // A pole has a zero placeholder; it changes neither the scale
    // nor the scaled array. Walk the addresses in storage order.
    let scale = address_scale(spots.iter().map(|spot| spot.at));
    if scale != 1.0 {
        for Spot { at, tail } in &mut spots {
            for d in 0..2 {
                let head = at[d] * scale;
                let low = tail[d] * scale;
                // Scaling preserves |head| >= |low| even if low
                // rounds into the subnormals. FastTwoSum restores
                // the nearest head in that case.
                let sum = head + low;
                at[d] = sum + 0.0;
                tail[d] = (low - (sum - head)) + 0.0;
            }
        }
    }
    let tie = |i: usize, j: usize| {
        let place = |i: usize| places[i].map(|v| v + 0.0);
        (spots[i].order(&spots[j]))
            .then_with(|| {
                let (p, q) = (place(i), place(j));
                (p.iter().zip(&q)).fold(Ordering::Equal, |so, (a, b)| so.then(a.total_cmp(b)))
            })
            .then(i.cmp(&j))
    };
    in_space_order(&spots, &mut near, &mut Vec::new(), &tie);
    (spots, near, away, scale)
}

fn distinct<const D: usize>(
    places: &[[f64; D]],
    spots: &[Spot],
    near: Vec<usize>,
    bent: bool,
) -> (Vec<usize>, Vec<usize>, Vec<[usize; 3]>) {
    let n = places.len();
    // Each dot stands for the dots at its place. The first dot at an
    // address is the address's corner of the hull; a dot at another
    // place there is tied to the one before it and to that corner's
    // neighbours.
    let mut stand = (0..n).collect::<Vec<_>>();
    let mut heads = Vec::with_capacity(near.len());
    let mut tied = Vec::new();
    let mut before = NONE;
    for &i in &near {
        if before != NONE && spots[before] == spots[i] && (!bent || places[before] == places[i]) {
            if places[before] == places[i] {
                stand[i] = before;
                continue;
            }
            tied.push([i, before, heads[heads.len() - 1]]);
        } else {
            // On a bent disk two places at one address are two
            // corners, which the dots' own depths tell apart.
            heads.push(i);
        }
        before = i;
    }
    (stand, heads, tied)
}

type Chart = (f64, Vec<[f64; 2]>, Vec<f64>, f64);

fn rounded_chart<const D: usize>(
    places: &[[f64; D]],
    heads: &[usize],
    local: &[Spot],
    bent: Option<f64>,
    scale: f64,
) -> Option<Chart> {
    // Off zero an address is its dot's own only to its rounding.
    bent.filter(|&k| k != 0.0).map(|k| {
        let at = heads.iter().map(|&i| [places[i][0], places[i][1]]);
        let stretch = 0.25 * k.max(0.0) / scale / scale;
        let faint = FAINT * scale.max(1.0);
        let mut most = 0.0_f64;
        let floor = local.iter().map(|spot| {
            let [x, y] = spot.at;
            let share = BLUR * (1.0 + stretch * (x * x + y * y));
            let size = x.abs().max(y.abs());
            most = most.max(size);
            // What is left of the one is no more than it rounds by.
            if share > 0.25 {
                return f64::INFINITY;
            }
            SLACK * (share * size).max(faint)
        });
        let floor = floor.collect::<Vec<_>>();
        let tame = SLACK * (TAME * BLUR * most).max(faint);
        (k, at.collect::<Vec<_>>(), floor, tame)
    })
}
