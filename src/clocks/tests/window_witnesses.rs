/// Deal the crystal and the walk at the heptagon's rests beside a twin
/// that reads each height by the language's own wide conversion, every
/// share bit for bit. Returns for each dealer how many heights pass 63
/// bits and how many pass 64.
fn heights_beside_the_whole_reading(count: u64) -> [[u64; 2]; 2] {
    let mut past = [[0; 2]; 2];
    let mut tally = |dealer: usize, across: i128| {
        past[dealer][0] += u64::from(across >> 63 != 0);
        past[dealer][1] += u64::from(across >> 64 != 0);
    };
    let same = |dot: [f64; 3], turn: f64, height: f64, rank: usize| {
        let beside = [turn, height, crate::turn::order(rank as u64, count)];
        assert_eq!(
            dot.map(f64::to_bits),
            beside.map(f64::to_bits),
            "{count} {rank}"
        );
    };
    let (mut twin, ..) = prepare(forms(), count, None).unwrap();
    for (rank, dot) in cover::crystal(count).enumerate() {
        let (pair, across) = twin.advance();
        let height = rounded_whole(across, twin.scale, twin.width);
        same(dot, turn_share(twin.turn, pair), height, rank);
        tally(0, across);
    }
    let mut twin = Rests::new(HEPTAGON, count).unwrap();
    for (rank, dot) in cover::rests(HEPTAGON, count).unwrap().enumerate() {
        let (whole, across) = twin.advance();
        let height = rounded_whole(across[1], twin.scale[1], twin.width);
        same(dot, twin.turn(whole), height, rank);
        tally(1, across[1]);
    }
    past
}

#[test]
fn every_share_is_the_whole_reading_s_at_small_counts() {
    for count in [1, 2, 7, 100, 4_096, 65_536] {
        heights_beside_the_whole_reading(count);
    }
}

#[test]
#[ignore = "measurement: cargo test --release --lib every_share_is_the_whole_reading_s_to_16_777_216 -- --ignored --nocapture"]
fn every_share_is_the_whole_reading_s_to_16_777_216() {
    for count in [500_000, 599_186, 599_187, 1 << 20, 1 << 22, 1 << 24] {
        let [crystal, walk] = heights_beside_the_whole_reading(count);
        println!(
            "{count} dots: crystal {} heights past 63 bits, {} past 64; \
             walk at rests {} past 63 bits, {} past 64",
            crystal[0], crystal[1], walk[0], walk[1]
        );
    }
}

#[test]
fn a_reading_just_below_zero_keeps_its_address_and_its_side_of_the_seam() {
    // Rounded roots of x² + 2^55 x − 1. Address [0, -1] reads −2^-55:
    // the last share below a full turn, not zero.
    let rests = [2_f64.powi(-55), -2_f64.powi(55)];
    let below = 1.0_f64.next_down();
    let counted: Vec<_> = cover::rests(rests, 2).unwrap().collect();
    assert_eq!(counted, [[0.0, 0.25], [below, 0.75]]);
    let window: Vec<_> = window_rests(rests, 2).unwrap().collect();
    assert_eq!(window, [([0, 0], [0.0, 0.0]), ([0, -1], [below, 0.5])]);
}

#[test]
fn the_zero_climb_slice_includes_predecessors_of_the_origin() {
    let phi = (1.0 + 5_f64.sqrt()) / 2.0;
    let rests = [1.0, phi, 1.0 - phi, -1.0];
    for count in [32, 256, 4096] {
        let width = (count as f64 * 2.0 * 5_f64.sqrt()).cbrt();
        let inside = -0.5..width - 0.5;
        // For (t²−1)(t²−t−1), eliminate the constant so the turn at
        // 1 is zero. Each integer address then has one triple (k,m,l):
        // climb 2k, reaches m+lφ and m+l(1−φ). Their interval contains
        // m, and their difference has magnitude |l|√5.
        let mut slice = Vec::new();
        let limit = (width / 5_f64.sqrt()).ceil() as i64;
        for m in 0..width.ceil() as i64 {
            for l in -limit..=limit {
                let reaches = [phi, 1.0 - phi].map(|t| m as f64 + l as f64 * t);
                if reaches.iter().all(|x| inside.contains(x)) {
                    slice.push((m, l, reaches));
                }
            }
        }
        slice.sort_by(|a, b| a.2[0].total_cmp(&b.2[0]));
        let expected = (0_i64..).flat_map(|k| {
            slice.iter().map(move |&(m, l, reaches)| {
                ([m - l - k, -m, l - m + 2 * k, m - k], reaches, 2 * k)
            })
        });
        let window: Vec<_> = expected
            .clone()
            .take_while(|x| (x.2 as f64) < width)
            .map(|x| x.0)
            .collect();
        assert!(window.contains(&[5, -3, -5, 3]));
        assert!(window_rests(rests, count).unwrap().map(|x| x.0).eq(window));
        let mut walk = cover::rests(rests, count).unwrap();
        for (rank, (_, reaches, _)) in expected.take(count as usize).enumerate() {
            let dot = walk.next().unwrap();
            assert_eq!(dot[0], 0.0);
            for (i, reach) in reaches.into_iter().enumerate() {
                assert!((dot[i + 1] - (reach + 0.5) / width).abs() < 1e-12);
            }
            assert_eq!(dot[3], (rank as f64 + 0.5) / count as f64);
        }
        assert!(walk.next().is_none());
    }
}

/// The walk deals the whole numbers a search and a sort find, in the
/// same order. Agreement checks the observed admissions and order,
/// not how far each candidate was from a window edge.
#[test]
fn the_walk_deals_what_search_and_sort_find() {
    fn agree<const D: usize>(rests: [f64; D], count: u64) {
        let mut walk = Rests::new(rests, count).unwrap();
        let walked: Vec<_> = (0..count).map(|_| walk.advance().0).collect();
        assert!(
            walked == searched(rests, count as usize),
            "{D} rests, {count}"
        );
    }
    let phi = (1.0 + 5_f64.sqrt()) / 2.0;
    for count in [1, 2, 3, 10, 100, 1_000, 4_096] {
        agree(four_rests(), count);
        agree(golden_four(), count);
        agree(HEPTAGON, count);
        agree([phi, -1.0 / phi], count);
    }
}

/// Compare both the address and every grid increment of every step on
/// the full overlap, not just the lengths or a sample of output dots.
#[test]
fn two_reaches_take_few_steps() {
    let sizes = || (6..=24).map(|k| 1_u64 << k);
    for rests in [four_rests(), golden_four()] {
        for count in sizes() {
            let reduced = Rests::new(rests, count).unwrap();
            let reference = Rests::prepare::<true>(rests, count).unwrap();
            assert_eq!(reduced.steps, reference.steps, "count {count}");
        }
    }
    let phi = (1.0 + 5_f64.sqrt()) / 2.0;
    for count in sizes() {
        assert_eq!(Rests::new([phi, -1.0 / phi], count).unwrap().steps.len(), 1);
        assert!(Rests::new(HEPTAGON, count).unwrap().steps.len() <= 3);
    }
}

/// The whole numbers of four rests that an opening window of this size
/// admits, constant left out, in order of climb: every whole number
/// near enough is read in binary64 and kept if it fits.
fn admitted(rests: [f64; 4], size: u64) -> Vec<[i64; 3]> {
    let mut room = 1.0;
    for (a, t) in rests.iter().enumerate() {
        for s in &rests[..a] {
            room *= (t - s).abs();
        }
    }
    let width = (room * size as f64).cbrt();
    let span = (2.0 * width) as i64 + 4;
    let mut found = Vec::new();
    for a in -span..=span {
        for b in -span..=span {
            for c in -span..=span {
                let at = |t: f64| ((c as f64 * t + b as f64) * t + a as f64) * t;
                let read = |r: usize| at(rests[r]) - at(rests[0]);
                if (1..3).all(|r| (-0.5..width - 0.5).contains(&read(r)))
                    && (0.0..width).contains(&read(3))
                {
                    found.push((read(3), [a, b, c]));
                }
            }
        }
    }
    found.sort_by(|x, y| x.0.total_cmp(&y.0));
    found.into_iter().map(|x| x.1).collect()
}

#[test]
fn reduced_window_lengths_through_the_largest_dyadic_count() {
    let quartic = [
        [8, 8, 8, 8, 7, 8, 7, 8],
        [8, 8, 8, 7, 7, 8, 8, 7],
        [8, 8, 7, 8, 8, 8, 7, 7],
        [7, 8, 8, 8, 7, 7, 7, 8],
        [9, 9, 7, 7, 8, 8, 8, 8],
        [8, 8, 9, 9, 10, 10, 10, 8],
        [7, 7, 9, 8, 8, 8, 9, 9],
        [10, 11, 9, 8, 8, 8, 11, 12],
    ];
    let golden = [
        [8, 7, 7, 8, 7, 7, 8, 7],
        [7, 7, 8, 8, 8, 9, 7, 9],
        [8, 7, 7, 7, 7, 7, 8, 9],
        [7, 7, 7, 7, 7, 8, 8, 9],
        [9, 9, 7, 8, 7, 7, 9, 7],
        [8, 9, 8, 10, 9, 11, 11, 11],
        [13, 13, 11, 9, 8, 7, 9, 11],
        [11, 11, 12, 12, 13, 14, 9, 9],
    ];
    for (law, table, visits) in [
        (four_rests(), quartic, [61, 55, 452]),
        (golden_four(), golden, [56, 65, 45]),
    ] {
        for (k, length) in table.into_iter().flatten().enumerate() {
            let walk = Rests::new(law, 1_u64 << k).unwrap();
            assert_eq!(walk.steps.len(), length, "2^{k}");
            assert!(
                walk.candidates <= 180 + 44 * k,
                "2^{k}: {}",
                walk.candidates
            );
            if let Some(i) = [6, 24, 63].iter().position(|&e| e == k) {
                assert_eq!(walk.candidates, visits[i]);
            }
        }
    }
}

/// Measured: how far the number admitted strays from the size.
#[test]
fn a_window_of_rests_opens_without_moving_an_address() {
    for (rests, many) in [(four_rests(), 32_771), (golden_four(), 32_757)] {
        let mut before: Vec<([i64; 4], [f64; 4])> = Vec::new();
        let mut off = 0_i64;
        for size in 0..=200_u64 {
            let now: Vec<_> = window_rests(rests, size).unwrap().collect();
            assert_eq!(now.is_empty(), size == 0);
            assert!(now.windows(2).all(|pair| pair[0].1[3] < pair[1].1[3]));
            assert!(
                now.iter()
                    .all(|(_, s)| s.iter().all(|x| (0.0..1.0).contains(x)))
            );
            // Every address admitted before is admitted still, at the
            // same turn.
            for (whole, shares) in &before {
                let kept = now.iter().find(|(other, _)| other == whole);
                assert_eq!(
                    kept.map(|(_, s)| s[0]),
                    Some(shares[0]),
                    "{size}: {whole:?}"
                );
            }
            off = off.max((now.len() as i64 - size as i64).abs());
            before = now;
        }
        assert_eq!(off, 5);
        assert_eq!(window_rests(rests, 32_768).unwrap().count(), many);
    }
    // An enumeration that shares nothing with the walk admits the same
    // addresses in the same order. It reads in binary64; agreement does
    // not measure how near any address lay to an edge.
    for rests in [four_rests(), golden_four()] {
        for size in [1_u64, 2, 3, 10, 100, 1_000] {
            let ours: Vec<_> = window_rests(rests, size)
                .unwrap()
                .map(|(whole, _)| [whole[1], whole[2], whole[3]])
                .collect();
            assert_eq!(ours, admitted(rests, size), "{size}");
        }
    }
    // Three rests open the strip's window.
    for size in [0_u64, 1, 2, 50, 4_181] {
        let ours: Vec<_> = window_rests(HEPTAGON, size).unwrap().collect();
        let strip: Vec<_> = window_three(size).collect();
        assert_eq!(ours.len(), strip.len(), "{size}");
        for ((whole, a), (pair, b)) in ours.into_iter().zip(strip) {
            assert_eq!([whole[1], whole[2]], pair);
            assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1e-9));
        }
    }
}

/// The unit 4-ball read by longitude, equal-area height, the polar
/// angle below which that share of the 3-sphere lies, and equal-volume
/// radius: [`super::four_ball`] about [`ball`]'s direction.
fn ball_four([turn, height, polar, order]: [f64; 4]) -> [f64; 4] {
    let [across, fourth] = super::four_ball(polar, order).unwrap();
    let [x, y, z] = ball([turn, height, 1.0]);
    [x * across, y * across, z * across, fourth]
}

/// Dots of the unit ball in cells `cell` wide, to find the dot nearest a
/// place.
struct Near<'a, const D: usize> {
    points: &'a [[f64; D]],
    cell: f64,
    side: usize,
    cells: Vec<Vec<u32>>,
}

impl<'a, const D: usize> Near<'a, D> {
    fn new(points: &'a [[f64; D]], cell: f64) -> Self {
        let side = (2.0 / cell) as usize + 1;
        let mut near = Self {
            points,
            cell,
            side,
            cells: vec![Vec::new(); side.pow(D as u32)],
        };
        for (n, p) in points.iter().enumerate() {
            let at = near.key(p).iter().fold(0, |at, k| at * side + k);
            near.cells[at].push(n as u32);
        }
        near
    }

    fn key(&self, p: &[f64; D]) -> [usize; D] {
        p.map(|x| (((x + 1.0) / self.cell).max(0.0) as usize).min(self.side - 1))
    }

    /// The distance from `p` to the nearest dot other than `skip`.
    fn nearest(&self, p: &[f64; D], skip: usize) -> f64 {
        self.nearest_where(p, skip, |_| true).0
    }

    fn nearest_where(
        &self,
        p: &[f64; D],
        skip: usize,
        keep: impl Fn(&[f64; D]) -> bool,
    ) -> (f64, usize) {
        let (home, mut least, mut index) = (self.key(p), f64::INFINITY, usize::MAX);
        for ring in 1..=self.side {
            // Every cell within `ring` of home, plain loops for speed
            // without optimisation.
            let mut code = [0_usize; D];
            'cells: loop {
                let (mut at, mut inside) = (0, true);
                for k in 0..D {
                    let across = home[k] + code[k];
                    inside = across >= ring && across - ring < self.side;
                    if !inside {
                        break;
                    }
                    at = at * self.side + across - ring;
                }
                if inside {
                    for &m in &self.cells[at] {
                        let q = &self.points[m as usize];
                        let mut squared = 0.0;
                        for t in 0..D {
                            squared += (p[t] - q[t]) * (p[t] - q[t]);
                        }
                        if m as usize != skip && squared < least && keep(q) {
                            least = squared;
                            index = m as usize;
                        }
                    }
                }
                let mut k = 0;
                loop {
                    if k == D {
                        break 'cells;
                    }
                    code[k] += 1;
                    if code[k] <= 2 * ring {
                        break;
                    }
                    code[k] = 0;
                    k += 1;
                }
            }
            // Every dot within `ring` cells' width has been met.
            if least.sqrt() <= ring as f64 * self.cell {
                break;
            }
        }
        (least.sqrt(), index)
    }
    /// Overall minimum, minimum with both ends retained, and the
    /// whole-cover fifth percentile, all in units of `spacing`.
    fn pair_distances(&self, spacing: f64, keep: impl Fn(&[f64; D]) -> bool) -> [f64; 3] {
        let mut all = Vec::with_capacity(self.points.len());
        let mut clear = f64::INFINITY;
        for (i, p) in self.points.iter().enumerate() {
            let gap = self.nearest(p, i);
            // Restricting the neighbours cannot make the gap smaller.
            if gap < clear && keep(p) {
                clear = clear.min(self.nearest_where(p, i, &keep).0);
            }
            all.push(gap);
        }
        all.sort_by(f64::total_cmp);
        [all[0], clear, all[all.len() / 20]].map(|x| x / spacing)
    }
}

/// In ideal spacings, `volume` the unit ball's: the closest pair; the
/// closest pair among the dots `clear` keeps; the nearest-neighbour
/// distance that one dot in twenty falls below; the largest hole found
/// in the closed ball, the farthest a place lies from every dot, then
/// how far inside the rim that place lies and how far from the axis of
/// longitude; and the largest hole found among the places `clear` keeps
/// that lie a spacing or more inside the rim. A hole is searched uphill
/// from the 64 places most alone among those a spacing and a half from
/// a dot along each axis, so it is a place found, not a bound over
/// every place.
fn fill<const D: usize>(
    points: &[[f64; D]],
    volume: f64,
    clear: impl Fn(&[f64; D], f64) -> bool,
) -> [f64; 7] {
    let spacing = (volume / points.len() as f64).powf(1.0 / D as f64);
    let near = Near::new(points, 1.25 * spacing);
    let [closest, apart, fifth] = near.pair_distances(spacing, |p| clear(p, spacing));
    let alone = |p: &[f64; D]| near.nearest(p, usize::MAX);
    let length = |p: &[f64; D]| p.iter().map(|x| x * x).sum::<f64>().sqrt();
    let mut places: Vec<(f64, [f64; D])> = Vec::new();
    for p in points {
        for k in 0..D {
            for sign in [-1.5, 1.5] {
                let mut place = *p;
                place[k] += sign * spacing;
                if length(&place) <= 1.0 {
                    places.push((alone(&place), place));
                }
            }
        }
    }
    places.sort_by(|a, b| b.0.total_cmp(&a.0));
    let hole = |keeps: &dyn Fn(&[f64; D]) -> bool| {
        let starts = places.iter().filter(|(_, place)| keeps(place)).take(64);
        let mut hole = (0.0_f64, [0.0; D]);
        for &(mut far, mut place) in starts {
            let mut step = spacing / 2.0;
            while step > 1e-4 * spacing {
                let mut moved = false;
                // Along each axis, and along each diagonal of two axes.
                for a in 0..D {
                    for b in a..D {
                        for (sa, sb) in [(1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)] {
                            let mut next = place;
                            let scale = if a == b { 0.5 } else { 0.5_f64.sqrt() };
                            next[a] += sa * scale * step;
                            next[b] += sb * scale * step;
                            if (a == b && sa != sb) || !keeps(&next) {
                                continue;
                            }
                            let reach = alone(&next);
                            if reach > far {
                                (far, place, moved) = (reach, next, true);
                            }
                        }
                    }
                }
                if !moved {
                    step /= 2.0;
                }
            }
            if far > hole.0 {
                hole = (far, place);
            }
        }
        (hole.0 / spacing, hole.1)
    };
    let within = |p: &[f64; D]| length(p) <= 1.0 - spacing && clear(p, spacing);
    let (widest, at) = hole(&|p| length(p) <= 1.0);
    [
        closest,
        apart,
        fifth,
        widest,
        (1.0 - length(&at)) / spacing,
        at[0].hypot(at[1]) / spacing,
        hole(&within).0,
    ]
}

#[test]
fn clear_pair_requires_two_retained_endpoints() {
    // The middle point is retained, but its nearest neighbour is not.
    let near = Near::new(&[[-0.125], [0.0], [0.5]], 0.25);
    assert_eq!(
        near.pair_distances(1.0, |p| p[0] >= 0.0),
        [0.125, 0.5, 0.125]
    );
}

/// [`super::four_ball`] at unit radius by bisection: `steps` halvings
/// of `[0, π]` on the cap as written, or, with `None`, halvings of the
/// near half on the series cap until the bracket is two neighbouring
/// floats, mirrored.
fn bisected_four_ball(polar: f64, steps: Option<u32>) -> [f64; 2] {
    let psi = if let Some(steps) = steps {
        let (mut low, mut high) = (0.0, PI);
        for _ in 0..steps {
            let mid = (low + high) / 2.0;
            if (mid - mid.sin() * mid.cos()) / PI < polar {
                low = mid;
            } else {
                high = mid;
            }
        }
        low
    } else {
        let (share, mut low, mut high) = (polar.min(1.0 - polar), 0.0, PI / 2.0);
        loop {
            let mid = (low + high) / 2.0;
            if mid <= low || mid >= high {
                break;
            }
            if super::cap(mid) < PI * share {
                low = mid;
            } else {
                high = mid;
            }
        }
        if polar > 0.5 { PI - low } else { low }
    };
    let (sin, cos) = psi.sin_cos();
    [sin, cos]
}

/// The largest gap of [`super::four_ball`] at unit radius from `bisect`.
fn four_ball_gap(polars: impl Iterator<Item = f64>, bisect: impl Fn(f64) -> [f64; 2]) -> f64 {
    polars
        .map(|polar| {
            let [across, fourth] = super::four_ball(polar, 1.0).unwrap();
            let [sin, cos] = bisect(polar);
            (across - sin).abs().max((fourth - cos).abs())
        })
        .fold(0.0, f64::max)
}

/// The bound [`super::four_ball`]'s docs state, measured against a
/// bisection run to the last bit on every share they name. The
/// sixty-step bisection of `[0, π]` on the cap as written, which it
/// replaced, is within `6·10⁻¹⁴` of it at every dot of the cover and at
/// the pole and the equator: that cap cancels near both poles, and at
/// `polar` 1 its share rounds to 1 while ψ is still `8·10⁻⁶` short of
/// π, where `four_ball` lands on the pole.
#[test]
fn four_ball_places_a_dot_within_its_stated_bound_of_bisection() {
    let cover = || {
        cover_four_rests(32_768)
            .unwrap()
            .map(|[_, _, polar, _]| polar)
    };
    let even = (0..=10_000).map(|i| f64::from(i) / 10_000.0);
    let tens = (1..=300).map(|e| 10_f64.powi(-e));
    let exact = four_ball_gap(cover().chain(even).chain(tens), |p| {
        bisected_four_ball(p, None)
    });
    assert!(exact <= 1e-15, "{exact:e} from the last-bit bisection");
    let sixty = four_ball_gap(cover().chain([0.0, 0.5]), |p| {
        bisected_four_ball(p, Some(60))
    });
    assert!(sixty <= 6e-14, "{sixty:e} from sixty bisection steps");
    let [short, _] = bisected_four_ball(1.0, Some(60));
    assert!((8e-6..9e-6).contains(&short), "{short:e}");
    assert_eq!(super::four_ball(0.0, 1.0), Some([0.0, 1.0]));
    assert_eq!(super::four_ball(1.0, 1.0), Some([0.0, -1.0]));
    assert_eq!(super::four_ball(-1e-300, 1.0), None);
    assert_eq!(super::four_ball(0.5, 1.0 + f64::EPSILON), None);
}

/// Measured, in ideal spacings, [`fill`]'s seven figures for four rests,
/// for the least law of four rests and for two clocks, the first two in
/// the 4-ball at `count` dots and two clocks in the 3-ball at `clocks`.
/// Clear means three spacings from where longitude stops measuring
/// distance: a plane in the 4-ball, the axis and the centre in the
/// 3-ball. Every largest hole found lies on the rim. Clear of the rim
/// and of that plane the four rests leave holes under one spacing, as
/// two clocks do in the 3-ball, and hold the proved floor to within a
/// hundredth.
fn four_ball_rows(count: u64, clocks: u64, want: [[f64; 7]; 3]) {
    let off_plane = |p: &[f64; 4], spacing: f64| p[0].hypot(p[1]) > 3.0 * spacing;
    let off_axis = |p: &[f64; 3], spacing: f64| {
        let from_centre = p.iter().map(|x| x * x).sum::<f64>().sqrt();
        p[0].hypot(p[1]).min(from_centre) > 3.0 * spacing
    };
    let four = |rests| {
        let dots = cover::rests(rests, count).unwrap();
        let dots: Vec<_> = dots.into_iter().map(ball_four).collect();
        fill(&dots, PI * PI / 2.0, off_plane)
    };
    let dots: Vec<_> = cover::crystal(clocks).map(ball).collect();
    let rows = [
        ("four rests", count, four(four_rests())),
        ("golden inside", count, four(golden_four())),
        ("two clocks", clocks, fill(&dots, 2.0 * TAU / 3.0, off_axis)),
    ];
    for ((name, count, measured), want) in rows.into_iter().zip(want) {
        std::println!("{name}, {count}: {measured:.3?}");
        for (k, (a, b)) in measured.into_iter().zip(want).enumerate() {
            // Where the hole lies is held less closely than how wide.
            let slack = if k == 4 || k == 5 { 0.02 } else { 0.001 };
            assert!((a - b).abs() <= slack, "{name}, {count}: {measured:?}");
        }
    }
    // The proved floor, held clear of the plane to within a hundredth.
    let floor = 2.0 / 1957_f64.powf(0.125);
    assert!(rows[0].2[1] >= floor - 0.01);
}

#[test]
fn in_the_four_ball_four_rests_fill_as_two_clocks_fill_the_ball() {
    four_ball_rows(
        4_096,
        4_181,
        [
            [0.647, 0.801, 0.787, 1.244, 0.0, 0.63, 0.928],
            [0.565, 0.888, 0.881, 1.323, 0.0, 0.48, 0.936],
            [0.466, 0.902, 0.906, 1.105, 0.0, 5.48, 0.853],
        ],
    );
}

/// The least law of four rests, with golden's law inside it, leaves at
/// 32,768 dots a hole of 1.8 spacings where the rim meets the plane.
#[test]
fn in_the_four_ball_at_32768_dots_a_law_inside_the_law_leaves_a_hole_on_the_plane() {
    four_ball_rows(
        32_768,
        32_768,
        [
            [0.542, 0.773, 0.787, 1.186, 0.0, 3.92, 0.941],
            [0.497, 0.874, 0.886, 1.808, 0.0, 0.00, 0.951],
            [0.441, 0.903, 0.908, 1.133, 0.0, 0.25, 0.858],
        ],
    );
}

/// The radii, on the first three axes, of the four rests' dots in the
/// 4-ball and of two clocks laid on the shadow of four dimensions, at
/// 32,768 dots each: their Kolmogorov distance is under 0.002.
#[cfg(feature = "experimental")]
#[test]
fn the_shadow_of_four_dimensions_is_the_four_ball_on_three_axes() {
    use crate::experimental::bend::{Chart, Form};
    let count = 32_768;
    let length = |p: &[f64]| p.iter().map(|x| x * x).sum::<f64>().sqrt();
    let mut four: Vec<_> = cover_four_rests(count)
        .unwrap()
        .map(|dot| length(&ball_four(dot)[..3]))
        .collect();
    let frame = Form::of(Chart::Shadow).prepare().unwrap();
    let radius = 1.0 / core::f64::consts::PI.sqrt();
    let mut laid: Vec<_> = cover::crystal(count)
        .map(|shares| {
            let ([x, y, z], _) = frame.lay(&shares).unwrap();
            length(&[x, y - radius, z]) / radius
        })
        .collect();
    four.sort_by(f64::total_cmp);
    laid.sort_by(f64::total_cmp);
    let (mut i, mut j, mut apart) = (0, 0, 0.0_f64);
    while i < four.len() && j < laid.len() {
        if four[i] <= laid[j] {
            i += 1;
        } else {
            j += 1;
        }
        apart = apart.max((i as f64 - j as f64).abs() / count as f64);
    }
    std::println!("Kolmogorov distance {apart:.5}");
    assert!(apart < 0.002, "{apart}");
}

/// Two clocks laid on the shadow of the ball of `dimension`, in local
/// spacings `∛((4π/3)(dv/ds)/n)`, the room a dot's share of the order
/// takes where it lies: the nearest-neighbour distance one dot in a
/// hundred falls below, over every dot and over the dots two local
/// spacings or more inside the rim.
#[cfg(feature = "experimental")]
fn shadow_spacing(dimension: f64, count: u64) -> [f64; 2] {
    use crate::experimental::bend::shadow;
    let volume = |order: f64| shadow(dimension, order).unwrap();
    let shares: Vec<_> = cover::crystal(count).collect();
    let points: Vec<_> = shares
        .iter()
        .map(|&[turn, height, order]| ball([turn, height, volume(order)]))
        .collect();
    let near = Near::new(&points, 0.04);
    let (mut all, mut inside) = (Vec::new(), Vec::new());
    for (k, (&[_, _, order], p)) in shares.iter().zip(&points).enumerate() {
        let (low, high) = ((order - 1e-7).max(0.0), (order + 1e-7).min(1.0));
        let slope = (volume(high) - volume(low)) / (high - low);
        let local = (2.0 * TAU / 3.0 * slope / count as f64).cbrt();
        let gap = near.nearest(p, k) / local;
        all.push(gap);
        if 1.0 - p.iter().map(|x| x * x).sum::<f64>().sqrt() >= 2.0 * local {
            inside.push(gap);
        }
    }
    [all, inside].map(|mut gaps| {
        gaps.sort_by(f64::total_cmp);
        gaps[gaps.len() / 100]
    })
}

/// Measured, each row [`shadow_spacing`] at d = 2.5, 3 and 3.5. Two
/// local spacings inside the rim the shadows keep the ball chart's
/// figure to within 0.005; over every dot they fall short of it, at
/// the rim, where the room a dot takes changes by a large factor
/// within one spacing.
#[cfg(feature = "experimental")]
fn shadow_rows(count: u64, rows: [[f64; 2]; 3]) {
    let measured = [2.5, 3.0, 3.5].map(|d| shadow_spacing(d, count));
    std::println!("{count} dots: {measured:.3?}");
    for (a, b) in measured.iter().flatten().zip(rows.iter().flatten()) {
        assert!((a - b).abs() <= 0.001, "{measured:?}");
    }
    assert!(
        measured
            .iter()
            .all(|row| (row[1] - measured[1][1]).abs() <= 0.05)
    );
}

#[cfg(feature = "experimental")]
#[test]
fn two_clocks_keep_their_spacing_in_a_ball_of_real_dimension_clear_of_the_rim() {
    shadow_rows(32_768, [[0.844, 0.900], [0.904, 0.904], [0.848, 0.899]]);
}

#[cfg(feature = "experimental")]
#[test]
#[ignore = "262,144 dots at three dimensions; run in release"]
fn at_more_dots_the_shadows_depart_from_a_thinner_rim() {
    shadow_rows(262_144, [[0.869, 0.903], [0.906, 0.906], [0.871, 0.904]]);
}
