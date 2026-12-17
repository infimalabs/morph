use super::{BallRadii, Cell, Point, Search, ball_radii, ball_radius_from_chord};
use std::vec::Vec;

/// Every site cut by every other site, with no search for the near ones.
fn all_planes(points: &[Point]) -> Vec<f64> {
    let mut cell = Cell::default();
    points
        .iter()
        .map(|&p| cell.radius(p, points.iter().copied()))
        .collect()
}

#[test]
fn a_regular_prism_reaches_its_corner_in_either_orientation() {
    let n = 8;
    // The side bisectors have apothem 0.2; the lids have height 0.15.
    let reach = 0.15_f64.hypot(0.2 / (core::f64::consts::PI / f64::from(n)).cos());
    for scale in [1.0, 2.0_f64.powi(-600)] {
        for (cos, sin) in [(1., 0.), (0.8, 0.6)] {
            let place =
                |[x, y, z]: Point| [cos * x + sin * z, y, cos * z - sin * x].map(|v| v * scale);
            let mut points = Vec::from([[0.; 3], place([0., 0., -0.3]), place([0., 0., 0.3])]);
            points.extend((0..n).map(|i| {
                let (s, c) = (core::f64::consts::TAU * f64::from(i) / f64::from(n)).sin_cos();
                place([0.4 * c, 0.4 * s, 0.])
            }));
            let got = ball_radii(&points).unwrap()[0] / scale;
            assert!(
                (got - reach).abs() <= 8. * f64::EPSILON * reach,
                "{got} vs {reach}"
            );
        }
    }
}

/// The lower site leaves p only the north pole (y ≥ 1). The reflected
/// site ties p there. One float toward the origin wins the pole and
/// leaves p nothing, though both reflected sites have the same rounded
/// difference from p. The repeat puts the first trial reach below r,
/// so it cannot settle the cell before the wider search.
#[test]
fn a_distant_bisector_one_float_past_a_tie_takes_the_last_point() {
    let r = 2.0_f64.powi(40);
    let p = [r, 2., 0.];
    for (x, want) in [(-r, r.hypot(1.)), ((-r).next_up(), 0.)] {
        let sites = [p, [r, 0., 0.], [-r, 2., 0.], [x, 2., 0.], p];
        assert_eq!(ball_radii(&sites).unwrap()[0], want);
    }
}

/// Shares in `[0, 1)` from a fixed xorshift stream.
fn shares(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Unit directions from two shares.
fn direction(z: f64, turn: f64) -> Point {
    let (z, angle) = (2.0 * z - 1.0, core::f64::consts::TAU * turn);
    let r = (1.0 - z * z).sqrt();
    [r * angle.cos(), r * angle.sin(), z]
}

/// Sets of `count` sites by kind: spread through the ball, on a sheet
/// through the centre, on half of one, on a sphere about the centre less
/// than half the ball's, on a sphere off the centre, on a line through
/// the centre, on a chord, with outside sites near and far, and a few
/// places repeated.
fn kinds(count: usize, seed: u64) -> Vec<(&'static str, Vec<Point>)> {
    let mut share = shares(seed);
    let mut set = |site: &mut dyn FnMut(&mut dyn FnMut() -> f64) -> Point| {
        (0..count).map(|_| site(&mut share)).collect::<Vec<Point>>()
    };
    let spread = set(&mut |s| {
        let at = direction(s(), s());
        at.map(|v| v * s().cbrt())
    });
    let disc = |s: &mut dyn FnMut() -> f64| {
        let (r, angle) = (s().sqrt(), core::f64::consts::TAU * s());
        [r * angle.cos(), r * angle.sin()]
    };
    let sheet = set(&mut |s| {
        let [x, y] = disc(s);
        [x, y, 0.0]
    });
    let half = set(&mut |s| {
        let [y, z] = disc(s);
        [0.0, y, z.abs()]
    });
    let sphere = set(&mut |s| direction(s(), s()).map(|v| 0.4 * v));
    let aside = set(&mut |s| {
        let [x, y, z] = direction(s(), s()).map(|v| 0.5 * v);
        [x + 0.2, y, z]
    });
    let line = set(&mut |s| [0.0, 0.0, 2.0 * s() - 1.0]);
    let chord = set(&mut |s| {
        let t = 1.6 * s() - 0.8;
        [0.3 + 0.1 * t, t, -0.2]
    });
    let mut outside = spread.clone();
    for at in (0..count).step_by(3) {
        let far = if at % 2 == 0 { 1.05 } else { 4.0 };
        outside[at] = direction(share(), share()).map(|v| far * v);
    }
    let mut repeated = spread.clone();
    for at in 0..count {
        repeated[at] = spread[at % 5];
    }
    Vec::from([
        ("spread", spread),
        ("sheet", sheet),
        ("half sheet", half),
        ("sphere", sphere),
        ("sphere aside", aside),
        ("line", line),
        ("chord", chord),
        ("outside", outside),
        ("repeated", repeated),
    ])
}

/// Pruning, pausing with unopened siblings, and setting a far site aside
/// must preserve the all-cell maximum bit for bit. One and two sites
/// cover degenerate cells; seven include repeats and both sorts of outsider.
/// Four nearby coplanar sites distinguish reading the greatest bound
/// first from stopping at a smaller hole.
#[test]
fn the_largest_radius_is_the_largest_of_every_cell() {
    let sheet = [[-5., 0., 0.], [-1., 4., 0.], [8., 3., 0.], [-7., 5., 0.]];
    let mut sets = Vec::from([
        ("empty", Vec::new()),
        (
            "competing bounds",
            Vec::from(sheet.map(|p| p.map(|x| x / 1024.))),
        ),
    ]);
    for (count, seed) in [(1, 2), (2, 3), (7, 4)] {
        sets.extend(kinds(count, 0x9E37_79B9_7F4A_7C15 + seed));
    }
    for (kind, mut sites) in sets {
        let count = sites.len();
        for far in [false, true] {
            if far {
                sites.push([1e3, 0., 0.]);
            }
            let every = ball_radii(&sites).unwrap().into_iter().fold(0.0, f64::max);
            let largest = BallRadii::new(&sites).unwrap().largest(|| false);
            let same = |r: Option<f64>| r.map(f64::to_bits) == Some(every.to_bits());
            assert!(
                same(largest),
                "{kind} {count} {far}: {largest:?} for {every}"
            );
            let mut cells = BallRadii::new(&sites).unwrap();
            cells.search = Some(Search::pause_at_first_child(cells.near.boxes.sorted.len()));
            let paused = loop {
                if let Some(found) = cells.largest(|| true) {
                    break found;
                }
            };
            assert!(same(Some(paused)), "{kind} {count} {far}: paused {paused}");
        }
    }
    // At the six unit axis sites the center is a largest hole: each x
    // has max |xᵢ| ≥ |x|/√3, so its nearest axis is at most one unit away.
    let axes = [
        [1., 0., 0.],
        [-1., 0., 0.],
        [0., 1., 0.],
        [0., -1., 0.],
        [0., 0., 1.],
        [0., 0., -1.],
    ];
    let hole = BallRadii::new(&axes).unwrap().largest(|| false).unwrap();
    assert!((hole - 1.0).abs() < 1e-14);
}

/// At 16,384 sites the largest radius is read from no more than a
/// twentieth of the cells, whether the sites are spread, part outside
/// the ball, or on a sheet, half a sheet, a line, a chord, or a sphere
/// off the centre.
#[test]
fn the_largest_radius_reads_few_cells() {
    for (kind, sites) in kinds(1 << 14, 0xD1B5_4A32_D192_ED03) {
        // A sphere about the centre leaves the hole as large all round
        // the rim, and repeats share it: all are read.
        if kind == "sphere" || kind == "repeated" {
            continue;
        }
        let mut cells = BallRadii::new(&sites).unwrap();
        let largest = cells.largest(|| false).unwrap();
        let read = cells.search.as_ref().unwrap().read;
        assert!(read <= sites.len() / 20, "{kind}: {read} cells read");
        assert!(largest > 0.0);
    }
}

/// Read a cell at a time, each site comes at most once with the radius
/// all planes give it, the count left falls by one a step, and a site
/// never given owns none of the ball. The sets have every outside site
/// near the ball, some far, and all far.
#[test]
fn cells_read_one_at_a_time_give_the_radii_all_planes_give() {
    let mut share = shares(0xD1B5_4A32_D192_ED03);
    // Sets that gave every site, some of the outside sites, and none.
    let mut sets = [0; 3];
    for count in [1, 7, 40, 150] {
        for (nearest, span) in [(1.0, 0.1), (1.0, 3.0), (5.0, 1.0)] {
            let mut sites: Vec<Point> = (0..count)
                .map(|_| [0; 3].map(|_| 0.55 * (2.0 * share() - 1.0)))
                .collect();
            let outside = count / 3 + 1;
            for _ in 0..outside {
                let [x, y, z] = [0; 3].map(|_| 2.0 * share() - 1.0);
                let far = (nearest + span * share()) / x.hypot(y).hypot(z);
                sites.push([x, y, z].map(|v| v * far));
            }
            let all = all_planes(&sites);
            let mut cells = BallRadii::new(&sites).unwrap();
            let mut given = std::vec![false; sites.len()];
            let mut left = cells.len();
            while let Some((at, radius)) = cells.next() {
                left -= 1;
                assert_eq!(cells.len(), left);
                assert!(!core::mem::replace(&mut given[at], true), "{at} twice");
                assert!((radius - all[at]).abs() <= 1e-12, "{at}: {radius}");
            }
            assert_eq!(left, 0);
            let kept = given.iter().filter(|&&g| g).count();
            for (at, _) in given.iter().enumerate().filter(|g| !g.1) {
                assert_eq!(all[at], 0.0, "{at} was never given");
            }
            assert!(kept >= count);
            sets[usize::from(kept < sites.len()) + usize::from(kept == count)] += 1;
        }
    }
    assert_eq!(sets, [6, 2, 4]);
    assert!(BallRadii::new(&[[0.0, f64::NAN, 0.0]]).is_none());
}

/// The radii of distinct sites on a line through the centre, at
/// `places` along it in rising order. A cell is the slice of the ball
/// between the planes midway to the site's two neighbours. The points
/// of the sphere at one place along the line are equally far from a
/// site on it, and farther the farther they lie toward the other side
/// of the centre from it, so a slice reaches farthest where its end on
/// that side meets the sphere. A slice that touches the ball at one
/// point reaches that point; one that misses it has no radius.
fn on_a_line(places: &[f64]) -> Vec<f64> {
    let midway = |a: f64, b: f64| 0.5 * a + 0.5 * b;
    (0..places.len())
        .map(|i| {
            let at = places[i];
            let low = if i > 0 {
                midway(places[i - 1], at)
            } else {
                -1.0
            };
            let high = places.get(i + 1).map_or(1.0, |&next| midway(at, next));
            if low > 1.0 || high < -1.0 {
                return 0.0;
            }
            let end = if at > 0.0 {
                low.max(-1.0)
            } else {
                high.min(1.0)
            };
            (at - end).hypot(((1.0 - end) * (1.0 + end)).sqrt())
        })
        .collect()
}

/// Read sites at `places` along each of `lines`, given in rising and in
/// falling order, and hold every radius to [`on_a_line`]'s within one
/// part in 1e12.
fn read_on_lines(places: &[f64], lines: &[Point]) {
    let want = on_a_line(places);
    for &line in lines {
        for falling in [false, true] {
            let at = |i: usize| if falling { places.len() - 1 - i } else { i };
            let sites: Vec<Point> = (0..places.len())
                .map(|i| line.map(|v| v * places[at(i)]))
                .collect();
            let found = ball_radii(&sites).unwrap();
            assert_eq!(found.len(), places.len(), "one radius per input site");
            for (i, got) in found.into_iter().enumerate() {
                let want = want[at(i)];
                assert!(
                    (got - want).abs() <= 1e-12 * want.max(1.0),
                    "{places:?} along {line:?}, at {}: {got} vs {want}",
                    places[at(i)]
                );
            }
        }
    }
}

/// An axis, where sites and planes are exact, and a line no box of the
/// search is square to.
const LINES: [Point; 2] = [[1.0, 0.0, 0.0], [2.0 / 7.0, -3.0 / 7.0, 6.0 / 7.0]];

/// A site with no other owns the whole ball and reaches its far end,
/// wherever it stands: at the centre, on the sphere and a rounding to
/// either side of it, outside, at 1e300, and on the axis at the largest
/// number there is. Past the sphere no site is inside the ball for the
/// search to count on.
#[test]
fn a_lone_site_reaches_the_far_end_of_the_ball() {
    for at in [0.0, 1.0_f64.next_down(), 1.0, 1.0_f64.next_up(), 3.0, 1e300] {
        read_on_lines(&[at], &LINES);
    }
    read_on_lines(&[f64::MAX], &LINES[..1]);
}

/// Two sites on a line through the centre each reach the circle where
/// the plane between them cuts the sphere, or the ball's far end where
/// their side keeps it. The pairs stand where the reading or the search
/// changes course: both inside; an outside site that cuts the ball from
/// under two of the search's first reaches away, from over two, and
/// from past the cube the polytope serves; both outside, with the plane
/// through the ball and past it; an outside site with no cell; and both
/// at 1e300.
///
/// On the axis alone, where sites and planes are exact: an outside site
/// whose plane touches the ball reaches the point of touching, and a
/// rounding farther out it has no cell; a site a rounding past the
/// cube's face; and both sites at the largest number there is.
#[test]
fn two_sites_on_a_line_reach_the_circle_their_plane_cuts() {
    let pairs = [
        [0.3, 0.9],
        [-1.9, 0.3],
        [-2.0, 0.9],
        [-2.3, 0.9],
        [-1.5, 1.2],
        [1.5, 2.5],
        [0.0, 2.5],
        [-1e300, 1e300],
    ];
    for pair in pairs {
        read_on_lines(&pair, &LINES);
    }
    assert_eq!(on_a_line(&[0.0, 2.0]), [1.0, 1.0]);
    assert_eq!(on_a_line(&[0.0, 2.0_f64.next_up()]), [1.0, 0.0]);
    let exact = [
        [0.0, 2.0],
        [0.0, 2.0_f64.next_up()],
        [-2.5, 0.5],
        [(-2.5_f64).next_down(), 0.5],
        [(-2.0_f64).next_down(), 0.9],
        [-f64::MAX, f64::MAX],
    ];
    for pair in exact {
        read_on_lines(&pair, &LINES[..1]);
    }
}

/// A site too far out to own any of the ball has no radius and leaves
/// every other site its radius at its own place in the set, whether the
/// far site is given first or last, and whether the sites left are all
/// inside the ball or one of them outside still cuts it. The far site
/// stands at 1e3, at 1e300, and on the axis at the largest number there
/// is. The last set has nine sites inside, whose planes stand side by
/// side, an outside site near enough to be searched that has no cell,
/// and one too far to be.
#[test]
fn sites_that_own_none_of_the_ball_leave_the_rest_at_their_places() {
    for far in [1e3, 1e300] {
        read_on_lines(&[-0.5, 0.5, far], &LINES);
        read_on_lines(&[-2.3, 0.9, far], &LINES);
    }
    read_on_lines(&[-0.5, 0.5, f64::MAX], &LINES[..1]);
    let many = [-0.8, -0.6, -0.4, -0.2, 0.0, 0.2, 0.4, 0.6, 0.8, 1.9, 2.5];
    read_on_lines(&many, &LINES);
}

/// Sets that leave the centre far from every site, where the search
/// widens to all of them, still give the radii all planes give to within
/// 1e-12: evenly spread sites on one sphere inside, on and outside the
/// ball, the same in a shell, and scattered sites all outside the ball.
/// Sites at one distance from the centre each reach at least that far.
#[test]
fn sets_hollow_at_the_centre_give_the_radii_all_planes_give() {
    let mut share = shares(0xD1B5_4A32_D192_ED03);
    let turn = (5.0_f64.sqrt() - 1.0) / 2.0;
    let even = |count: usize| {
        (0..count).map(move |i| {
            let z = 1.0 - (2 * i + 1) as f64 / count as f64;
            let (sin, cos) = (core::f64::consts::TAU * (i as f64 * turn).fract()).sin_cos();
            let r = (1.0 - z * z).sqrt();
            [r * cos, r * sin, z]
        })
    };
    let agree = |sites: &[Point], least: f64| {
        let found = ball_radii(sites).unwrap();
        let all = all_planes(sites);
        for ((&p, got), want) in sites.iter().zip(&found).zip(&all) {
            assert!((got - want).abs() <= 1e-12, "{p:?}: {got} vs {want}");
            assert!(*got >= least - 1e-12, "{p:?}: {got} under {least}");
        }
        all
    };
    assert_eq!(ball_radius_from_chord(0.0, 2.0), Some(1.0));
    assert_eq!(ball_radius_from_chord(f64::MAX, 1.0), Some(f64::MAX));
    for (r, c) in [
        (-1.0, 1.0),
        (f64::INFINITY, 1.0),
        (1.0, f64::NAN),
        (1.0, 2.1),
    ] {
        assert_eq!(ball_radius_from_chord(r, c), None);
    }
    for count in [1, 2, 3, 8, 30, 120] {
        let directions: Vec<Point> = even(count).collect();
        let chords = crate::experimental::fill::sphere_radii(&directions).unwrap();
        for distance in [0.5, 1.0, 5.0] {
            let sites: Vec<Point> = directions.iter().map(|p| p.map(|v| v * distance)).collect();
            for (&c, want) in chords.iter().zip(agree(&sites, distance)) {
                let reach = ball_radius_from_chord(distance, c).unwrap();
                assert!(
                    (reach - want).abs() <= 1e-12,
                    "{count} at {distance}: {reach} vs {want}"
                );
            }
        }
        let shell: Vec<Point> = even(count)
            .map(|p| {
                let distance = 0.9 + 0.1 * share();
                p.map(|v| v * distance)
            })
            .collect();
        agree(&shell, 0.0);
        let mut outside = Vec::new();
        while outside.len() < count {
            let p = [0; 3].map(|_| 3.0 * (2.0 * share() - 1.0));
            if p[0].hypot(p[1]).hypot(p[2]) > 1.0 {
                outside.push(p);
            }
        }
        // The ball is someone's: not every cell misses it.
        assert!(agree(&outside, 0.0).iter().any(|&r| r > 0.0));
    }
}

/// Dots on a few rays from the centre, and on two flat sheets across the
/// ball, leave holes more than twice as wide as the spacing of as many
/// dots filling it. Their cells reach across those holes and still give
/// the radii all planes give to within 1e-12.
#[test]
fn dots_on_rays_and_sheets_give_the_radii_all_planes_give() {
    fn toward(share: &mut impl FnMut() -> f64) -> Point {
        loop {
            let v = [0; 3].map(|_| 2.0 * share() - 1.0);
            let length = v[0].hypot(v[1]).hypot(v[2]);
            if (0.1..=1.0).contains(&length) {
                break v.map(|x| x / length);
            }
        }
    }
    let mut share = shares(0x2545_F491_4F6C_DD1D);
    for count in [30, 120] {
        let rays: Vec<Point> = (0..5).map(|_| toward(&mut share)).collect();
        let on_rays: Vec<Point> = (0..count)
            .map(|i| {
                let distance = share();
                rays[i % rays.len()].map(|v| v * distance)
            })
            .collect();
        let normal = toward(&mut share);
        let mut on_sheets: Vec<Point> = Vec::new();
        while on_sheets.len() < count {
            let v = [0; 3].map(|_| 2.0 * share() - 1.0);
            let height = [0.15, -0.15][on_sheets.len() % 2];
            let off = v[0] * normal[0] + v[1] * normal[1] + v[2] * normal[2] - height;
            let p = [0, 1, 2].map(|k| v[k] - off * normal[k]);
            if p[0].hypot(p[1]).hypot(p[2]) <= 1.0 {
                on_sheets.push(p);
            }
        }
        for sites in [on_rays, on_sheets] {
            let found = ball_radii(&sites).unwrap();
            let all = all_planes(&sites);
            for ((&p, got), want) in sites.iter().zip(&found).zip(&all) {
                assert!((got - want).abs() <= 1e-12, "{p:?}: {got} vs {want}");
            }
            let widest = found.iter().copied().fold(0.0, f64::max);
            assert!(widest > 2.0 / (count as f64).cbrt(), "{count}: {widest}");
        }
    }
}

/// Two sites on one radius: the outer on the sphere, the inner at `a`, a
/// few representable steps inside it. Proved: their plane meets the
/// sphere where the outer site's squared distance is `1 − a`, which is
/// the exact difference of the two places, so the outer cell reaches
/// `√(1 − a)` and the inner the ball's far end at `1 + a`. Each step is
/// walked: a fault of rounding at one step need not show at the next.
#[test]
fn a_site_on_the_sphere_reads_a_neighbour_a_few_steps_inside_it() {
    for steps in 1..=4 {
        let a = (0..steps).fold(1.0_f64, |a, _| a.next_down());
        for axis in 0..3 {
            for end in [1.0, -1.0] {
                let along = |place: f64| {
                    let mut p = [0.0; 3];
                    p[axis] = end * place;
                    p
                };
                let got = ball_radii(&[along(a), along(1.0)]).unwrap();
                for (got, want) in got.iter().zip([1.0 + a, (1.0 - a).sqrt()]) {
                    assert!(
                        (got - want).abs() <= 4.0 * f64::EPSILON * want,
                        "{steps} steps, axis {axis}, end {end}: {got:e} vs {want:e}"
                    );
                }
            }
        }
    }
}

/// For a pair the inner site keeps the antipode; the outer site
/// reaches the opposite edge of the bisector's circular rim. Measure
/// that circle independently in integer coordinates P = S p, D = S(q-p).
/// With L = D·D, A = |P×D|² and G = S² − |P|², its squared radius
/// times 4 S² L is 4A + (4G − 4P·D − L)L. Thus even a thin cap
/// needs no rounded unit normal or subtraction of rounded squares.
#[test]
fn off_radial_neighbours_keep_the_full_width_of_a_thin_cap() {
    const S: i128 = 1 << 57;
    let dot = |a: [i128; 3], b: [i128; 3]| (0..3).map(|i| a[i] * b[i]).sum::<i128>();
    let scaled = |p: Point| {
        p.map(|x| {
            let n = (x * S as f64) as i128;
            assert_eq!(n as f64 / S as f64, x);
            n
        })
    };
    let read = |outer: Point, inner: Point| {
        let (p, q) = (scaled(outer), scaled(inner));
        let d = [0, 1, 2].map(|i| q[i] - p[i]);
        let length = dot(d, d);
        let cross = [0, 1, 2].map(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            p[j] * d[k] - p[k] * d[j]
        });
        let across = 4 * dot(cross, cross);
        let rim = across + (4 * (S * S - dot(p, p) - dot(p, d)) - length) * length;
        let distance = (length as f64).sqrt();
        let side = ((across as f64).sqrt() + (rim as f64).sqrt()) / distance;
        let wants = [
            distance.hypot(side) / (2 * S) as f64,
            1. + (dot(q, q) as f64).sqrt() / S as f64,
        ];
        for (got, want) in ball_radii(&[outer, inner]).unwrap().into_iter().zip(wants) {
            assert!(
                (got - want).abs() <= 1e-15 * want,
                "{outer:?} {inner:?}: {got:e} vs {want:e}"
            );
        }
    };
    // Original under-reading, followed by forty fixed directions on
    // the integer grid above, rounded independently after shrinking.
    read(
        [
            -0.9504836668246864,
            -0.05106186871540685,
            0.30655094953822787,
        ],
        [
            -0.950483666824581,
            -0.05106186871540118,
            0.30655094953819384,
        ],
    );
    let mut share = shares(0xd1b5_4a32_d192_ed03);
    for p in core::iter::from_fn(|| {
        let v = [(); 3].map(|_| 2. * share() - 1.);
        Some(v.map(|x| x / super::dot(v, v).sqrt()))
    })
    .filter(|p| p.iter().all(|x| x.abs() >= 0.125))
    .take(40)
    {
        for k in [1, 2, 3, 4, 1000] {
            read(p, p.map(|v| v * (1. - f64::from(k) * 2.0_f64.powi(-53))));
        }
    }
}

/// A site with six neighbours at one distance `e` along the axes.
/// Proved: its cell is the cube of half-width `e / 2`, whose corners are
/// `e √3 / 2` away; a neighbour's cell reaches the sphere along a
/// diagonal of the cube, at the root of `1 − 2e / √3 + e²`. The
/// distances run from a hundredth of the ball to the least positive
/// number: past the last digit of the ball's size, past where the
/// spacing can be squared, and to where it cannot be halved.
#[test]
fn a_boxed_site_reads_half_the_diagonal_of_its_box_at_any_size() {
    let boxed = |centre: Point, e: f64| -> Vec<f64> {
        let sites: Vec<Point> = core::iter::once(centre)
            .chain((0..6).map(|k| {
                let mut q = [0.0; 3];
                q[k / 2] = if k % 2 == 0 { e } else { -e };
                q
            }))
            .collect();
        ball_radii(&sites).unwrap()
    };
    let near = |got: f64, want: f64| {
        // Below the least normal number a reading is a whole step.
        (got - want).abs() <= (4.0 * f64::EPSILON * want).max(f64::from_bits(1))
    };
    let least = f64::from_bits(1);
    for e in [1e-2, 1e-10, 1e-14, 1e-20, 1e-154, 1e-162, least] {
        let got = boxed([0.0; 3], e);
        let want = e * 0.75_f64.sqrt();
        assert!(near(got[0], want), "{e:e}: {:e} vs {want:e}", got[0]);
        let want = (1.0 - 2.0 * e / 3.0_f64.sqrt() + e * e).sqrt();
        for got in &got[1..] {
            assert!(near(*got, want), "{e:e}: {got:e} vs {want:e}");
        }
    }
    // A site at a place far smaller than its cell has the same cell.
    for moved in [least, 1e-300] {
        let got = boxed([moved; 3], 0.25)[0];
        assert!(near(got, 0.25 * 0.75_f64.sqrt()), "{moved:e}: {got:e}");
    }
}

/// A site on the sphere at the end of an axis, and four neighbours one
/// step inside along that axis and `y = 7·2⁻²⁹` off it, a quarter turn
/// apart. Their squared lengths round to one, yet each lies inside the
/// sphere by `g = 15·2⁻⁵⁸ − 2⁻¹⁰⁶`. Proved: with `d = 2⁻⁵³` the step, a
/// point of the outer site's cell lies at least `g / 2d + (y / d) w`
/// along the axis, `w` its larger distance off it, so the cell is a
/// needle whose tip is on the axis at `g / 2d = 15/64 − 2⁻⁵⁴` and is its
/// farthest point, `49/64 + 2⁻⁵⁴` away. Each neighbour keeps the quarter
/// of the ball about its own side and reaches the axis's other end.
#[test]
fn sites_whose_squared_lengths_round_to_one_keep_their_own_cells() {
    let (x, y) = (1.0_f64.next_down(), 7.0 * 0.5_f64.powi(29));
    for end in [1.0, -1.0] {
        let sites = [
            [end, 0.0, 0.0],
            [end * x, y, 0.0],
            [end * x, -y, 0.0],
            [end * x, 0.0, y],
            [end * x, 0.0, -y],
        ];
        let got = ball_radii(&sites).unwrap();
        let want = 49.0 / 64.0;
        assert!(
            (got[0] - want).abs() <= 4.0 * f64::EPSILON * want,
            "{end}: {:e} vs {want:e}",
            got[0]
        );
        let want = (1.0 + x).hypot(y);
        for got in &got[1..] {
            assert!(
                (got - want).abs() <= 4.0 * f64::EPSILON * want,
                "{end}: {got:e} vs {want:e}"
            );
        }
    }
}
