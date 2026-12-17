use crate::cover;
use crate::experimental::bend::{Bend, Chart, Form, Prepared};
use crate::experimental::fill::{Cells, Corner, cells, radii};
use core::f64::consts::{FRAC_1_SQRT_2, FRAC_2_SQRT_PI, PI, TAU};
use std::vec::Vec;

type Point = [f64; 3];

/// The whole disk lifted `cap` of the way to the sphere.
fn capped(cap: f64) -> Prepared {
    Form::of(Chart::Disk)
        .bent(Bend::Cap, cap)
        .prepare()
        .unwrap()
}

/// The disk, a cap a third of the way up, the bowl and the sphere.
const CAPS: [f64; 4] = [0.0, 1.0 / 3.0, FRAC_1_SQRT_2, 1.0];

/// Golden, plastic and two-clock covers of a frame that lays two shares.
/// The plastic cover's first dot has both shares zero: on a disk, its
/// centre.
pub(super) fn covers(count: u64) -> [Vec<[f64; 2]>; 3] {
    [
        (0..count).map(|i| cover::golden(i, count)).collect(),
        (0..count)
            .map(|i| {
                let [first, second, _] = cover::plastic(i, count);
                [first, second]
            })
            .collect(),
        cover::crystal(count)
            .map(|[turn, height, _]| [turn, height])
            .collect(),
    ]
}

fn sub(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|k| a[k] - b[k])
}

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(x: Point) -> f64 {
    dot(x, x).sqrt()
}

/// The edges of an outline: each corner, the next, and who lies across.
fn edges(cell: &[Corner]) -> impl Iterator<Item = (Point, Point, Option<usize>)> + '_ {
    (0..cell.len()).map(|k| (cell[k].at, cell[(k + 1) % cell.len()].at, cell[k].across))
}

/// Twice the area of a flat outline, along the normal its corners turn
/// anticlockwise about.
fn turned(cell: &[Corner]) -> Point {
    let mut sum = [0.0; 3];
    for (a, b, _) in edges(cell) {
        let part = cross(sub(a, cell[0].at), sub(b, cell[0].at));
        sum = [0, 1, 2].map(|k| sum[k] + part[k]);
    }
    sum
}

fn total(found: &Cells) -> f64 {
    found.iter().map(|cell| length(turned(cell)) / 2.0).sum()
}

/// The area of the regular polygon of `sides` sides inscribed in the disk
/// of area 4.
fn inscribed(sides: f64) -> f64 {
    sides / 2.0 * (4.0 / PI) * (TAU / sides).sin()
}

#[test]
fn on_the_flat_disk_a_cell_reaches_as_far_as_the_radius_reading_says() {
    let disk = capped(0.0);
    for (count, short) in [(256, 2e-4), (4096, 4e-5)] {
        for (cover, shares) in covers(count).iter().enumerate() {
            let places: Vec<Point> = (shares.iter())
                .map(|share| disk.lay(share).unwrap().0)
                .collect();
            let flat: Vec<[f64; 2]> = (places.iter())
                .map(|p| [p[0] / FRAC_2_SQRT_PI, p[2] / FRAC_2_SQRT_PI])
                .collect();
            let read = radii(&flat).unwrap();
            let found = cells(&disk, shares).unwrap();
            assert_eq!(found.iter().len(), shares.len());
            let mut rim = 0;
            for (i, cell) in found.iter().enumerate() {
                assert_eq!(found.get(i), Some(cell));
                let reach = (cell.iter())
                    .map(|corner| length(sub(corner.at, places[i])))
                    .fold(0.0, f64::max)
                    / FRAC_2_SQRT_PI;
                if cell.iter().all(|corner| corner.across.is_some()) {
                    assert!((reach - read[i]).abs() <= 1e-12, "{count} {cover} {i}");
                } else {
                    // The border's chords lie inside the rim, so a rim cell
                    // stops short of it, by a share of the disk's radius.
                    rim += 1;
                    let less = read[i] - reach;
                    assert!((-1e-12..=short).contains(&less), "{count} {cover} {i}");
                }
            }
            assert!(rim > 0 && rim < shares.len() / 4, "{count} {cover} {rim}");
            assert_eq!(found.get(shares.len()), None);
        }
    }
}

#[test]
fn leaning_rim_outlines_match_every_chord_and_every_site() {
    use crate::experimental::fill::{cells::tangent, clip_half_plane};

    let shares = &covers(32)[0];
    for cap in [1.0 / 3.0, 0.69] {
        let frame = capped(cap);
        let curve = frame.cell_surface().unwrap().0;
        let up = |p: Point| [-curve * p[0], 1.0 - curve * p[1], -curve * p[2]];
        let sites: Vec<_> = shares.iter().map(|s| frame.lay(s).unwrap().0).collect();
        let rim: Vec<_> = (0..=256)
            .map(|k| frame.lay(&[f64::from(k) / 256.0, 1.0]).unwrap().0)
            .collect();
        let found = cells(&frame, shares).unwrap();
        let (mut cell, mut spare) = (Vec::new(), Vec::new());
        for (&p, outline) in sites.iter().zip(found.iter()) {
            let [e, f] = tangent(up(p)).unwrap();
            cell.clear();
            cell.extend([[-16., -16.], [16., -16.], [16., 16.], [-16., 16.]]);
            let mut clip = |n: Point, c: f64| {
                let (a, b) = (dot(n, e), dot(n, f));
                clip_half_plane(&mut cell, &mut spare, None, |[u, v]| a * u + b * v + c);
            };
            for &q in &sites {
                let d = sub(q, p);
                clip(d, -dot(d, d) / 2.0);
            }
            for edge in rim.windows(2) {
                let n = cross(sub(edge[1], edge[0]), up(edge[0]));
                clip(n, dot(n, sub(p, edge[0])));
            }
            let world = |&[u, v]: &[f64; 2]| [0, 1, 2].map(|i| p[i] + u * e[i] + v * f[i]);
            let close = |a, b| length(sub(a, b)) <= 1e-12;
            assert!(
                cell.iter()
                    .map(world)
                    .all(|a| outline.iter().any(|b| close(a, b.at)))
            );
            assert!(
                outline
                    .iter()
                    .all(|a| cell.iter().map(world).any(|b| close(a.at, b)))
            );
        }
    }
}

#[test]
fn neighbours_share_each_edge_end_to_end() {
    for cap in CAPS {
        let frame = capped(cap);
        for count in [256, 4096] {
            for (cover, shares) in covers(count).iter().enumerate() {
                let found = cells(&frame, shares).unwrap();
                let (mut shared, mut border) = (0, 0);
                for (i, cell) in found.iter().enumerate() {
                    assert!(cell.len() >= 3, "{cap} {count} {cover} {i}");
                    for (a, b, across) in edges(cell) {
                        let Some(j) = across else {
                            border += 1;
                            continue;
                        };
                        shared += 1;
                        let apart = edges(found.get(j).unwrap())
                            .filter(|&(_, _, back)| back == Some(i))
                            .map(|(c, d, _)| length(sub(a, d)).max(length(sub(b, c))))
                            .fold(f64::INFINITY, f64::min);
                        assert!(apart <= 1e-12, "{cap} {count} {cover} {i} {j} {apart:e}");
                    }
                }
                if cap == 1.0 {
                    // Closed, with three cells at every corner: Euler's count.
                    assert_eq!((shared, border), (6 * shares.len() - 12, 0));
                } else {
                    assert!(
                        border > 0 && shared > 5 * shares.len(),
                        "{cap} {count} {cover}"
                    );
                }
            }
        }
    }
}

/// The solid angle an outline subtends at `eye`, as triangles from its
/// first corner (Van Oosterom and Strackee).
fn seen(cell: &[Corner], eye: Point) -> f64 {
    let a = sub(cell[0].at, eye);
    let whole: f64 = edges(cell)
        .map(|(b, c, _)| {
            let (b, c) = (sub(b, eye), sub(c, eye));
            let (la, lb, lc) = (length(a), length(b), length(c));
            let level = la * lb * lc + dot(a, b) * lc + dot(a, c) * lb + dot(b, c) * la;
            2.0 * dot(a, cross(b, c)).atan2(level)
        })
        .sum();
    whole.abs()
}

/// The dots each cell names across its edges, in order.
fn neighbours(frame: &Prepared, shares: &[[f64; 2]]) -> Vec<Vec<usize>> {
    let found = cells(frame, shares).unwrap();
    (found.iter())
        .map(|cell| {
            let mut named: Vec<_> = cell.iter().filter_map(|corner| corner.across).collect();
            named.sort_unstable();
            named.dedup();
            named
        })
        .collect()
}

/// Closed forms. Flat, the cells tile the border's own polygon, so their
/// areas sum to its area. On the sphere they are the faces of the solid
/// the tangent planes enclose, so from its centre they fill the view once:
/// their solid angles sum to `4 pi`.
#[test]
fn the_cells_cover_the_frame_once() {
    for count in [256_u64, 4096] {
        for (cover, shares) in covers(count).iter().enumerate() {
            // 256 chords, or eight times the square root of the count where
            // that is more.
            let sides = 256.0_f64.max(8.0 * (count as f64).sqrt());
            let flat = total(&cells(&capped(0.0), shares).unwrap());
            assert!(
                (flat - inscribed(sides)).abs() <= 1e-12,
                "{count} {cover} {flat}"
            );
        }
    }
    // Dots gathered on one radius, as at a warp's end, cut the disk into
    // strips that reach the rim on both sides, at its first chord too.
    for turn in [0.0, 0.25, 0.5] {
        let gathered: Vec<_> = (0..64)
            .map(|i| [turn, (f64::from(i) + 0.5) / 64.0])
            .collect();
        let flat = total(&cells(&capped(0.0), &gathered).unwrap());
        assert!((flat - inscribed(256.0)).abs() <= 1e-12, "{turn} {flat}");
    }
    let sphere = capped(1.0);
    // The disk's centre and its rim lie at the ends of a diameter.
    let [near, far] = [0.0, 1.0].map(|area| sphere.lay(&[0.0, area]).unwrap().0);
    let eye = [0, 1, 2].map(|k| (near[k] + far[k]) / 2.0);
    // Few wide faces, then many small ones.
    for count in [8, 256] {
        for (cover, shares) in covers(count).iter().enumerate() {
            let found = cells(&sphere, shares).unwrap();
            let view: f64 = found.iter().map(|cell| seen(cell, eye)).sum();
            assert!((view - 2.0 * TAU).abs() <= 1e-12, "{count} {cover} {view}");
        }
    }
}

/// Measured: the faces of a cap sum to more than the frame's area 4, more
/// the further it closes, and on the sphere by a share that falls as the
/// dots crowd, 1.2% to 1.7% at 256 dots and 0.07% to 0.11% at 4,096.
#[test]
#[ignore = "measured figures: cargo test --release --features experimental --lib the_faces_of_a_cap_sum_to -- --ignored"]
fn the_faces_of_a_cap_sum_to_more_than_the_frame_by_these_shares() {
    for count in [256_u64, 4096] {
        for (cover, shares) in covers(count).iter().enumerate() {
            let over = |cap| total(&cells(&capped(cap), shares).unwrap()) / 4.0 - 1.0;
            let [shallow, bowl, closed] = [CAPS[1], CAPS[2], CAPS[3]].map(over);
            assert!(0.0 < shallow && shallow < bowl && bowl < closed);
            let sphere = if count == 256 {
                0.012..0.017
            } else {
                0.0007..0.0011
            };
            assert!(sphere.contains(&closed), "{count} {cover} {closed}");
        }
    }
}

/// Proved: a dot that arrives among dots that stay takes from the cells it
/// comes to border and from no other, so the cells whose neighbours change
/// are its own neighbours and no more. The plastic cover places a dot
/// without regard to the count; the arrivals here land inside and on the
/// rim, and the last where the border passes 256 chords.
#[test]
fn a_dot_arriving_among_dots_that_stay_changes_its_neighbours_alone() {
    let disk = capped(0.0);
    for count in (1..=64).chain([1024]) {
        let [_, after, _] = covers(count as u64 + 1);
        assert_eq!(covers(count as u64)[1], after[..count]);
        let (old, new) = (
            neighbours(&disk, &after[..count]),
            neighbours(&disk, &after),
        );
        let changed: Vec<usize> = (0..count).filter(|&i| old[i] != new[i]).collect();
        assert_eq!(changed, new[count], "{count}");
    }
}

/// Measured: how many of the first 4,096 dots change neighbours when dots
/// are added, and how far the dots move, on each cover.
#[test]
#[ignore = "measured figures: cargo test --release --features experimental --lib more_dots_change_the_neighbours -- --ignored"]
fn more_dots_change_the_neighbours_of_these_many_cells() {
    let disk = capped(0.0);
    let neighbours = |shares: &[[f64; 2]]| neighbours(&disk, shares);
    let before = covers(4096);
    let old = before.each_ref().map(|shares| neighbours(shares));
    // The dots of the first 4,096 whose neighbours differ among `more` dots.
    let changed = |more: u64| {
        let after = covers(more);
        [0, 1, 2].map(|cover| {
            let new = neighbours(&after[cover]);
            (0..4096)
                .filter(|&i| old[cover][i] != new[i])
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(changed(4097).map(|dots| dots.len()), [5, 5, 5]);
    // A quarter of a doubling more. The golden dots draw in toward the
    // centre and only the last to arrive, at the rim, meet new ones; new
    // plastic dots land among the old; the two-clock cover deals afresh.
    let quarter = changed(4871);
    assert_eq!(quarter.each_ref().map(Vec::len), [233, 3580, 4096]);
    assert!(quarter[0][0] >= 3584, "{}", quarter[0][0]);
    let after = covers(4871);
    let moved = [0, 1, 2].map(|cover| {
        (before[cover].iter().zip(&after[cover]))
            .map(|(from, to)| length(sub(disk.lay(from).unwrap().0, disk.lay(to).unwrap().0)))
            .fold(0.0, f64::max)
    });
    assert_eq!(moved[1], 0.0);
    assert!(moved[0] < 0.1 * FRAC_2_SQRT_PI, "{moved:?}");
    assert!(moved[2] > 1.99 * FRAC_2_SQRT_PI, "{moved:?}");
}

#[test]
fn corners_turn_the_way_the_first_share_turns_to_the_second() {
    for cap in CAPS {
        let frame = capped(cap);
        let shares = &covers(256)[0];
        let found = cells(&frame, shares).unwrap();
        for (share, cell) in shares.iter().zip(found.iter()) {
            let step = |k: usize| {
                let (mut low, mut high) = (*share, *share);
                (low[k], high[k]) = ((share[k] - 1e-6).max(0.0), (share[k] + 1e-6).min(1.0));
                sub(frame.lay(&high).unwrap().0, frame.lay(&low).unwrap().0)
            };
            assert!(
                dot(turned(cell), cross(step(0), step(1))) > 0.0,
                "{cap} {share:?}"
            );
        }
    }
}

#[test]
fn past_the_bowl_the_rim_is_cut_by_its_own_plane() {
    let frame = capped(0.9);
    let rim = frame.lay(&[0.0, 1.0]).unwrap().0[1];
    for shares in &covers(4096) {
        let found = cells(&frame, shares).unwrap();
        let mut cut = 0;
        for cell in found.iter() {
            let border: Vec<_> = edges(cell).filter(|edge| edge.2.is_none()).collect();
            assert!(border.len() <= 1);
            for (a, b, _) in border {
                cut += 1;
                assert!((a[1] - rim).abs().max((b[1] - rim).abs()) <= 1e-12);
            }
        }
        assert!(cut > 8, "{cut}");
    }
}

#[test]
fn a_few_dots_on_flat_frames_have_the_cells_drawn_by_hand() {
    let square = Form::of(Chart::Square).prepare().unwrap();
    let near = |a: Point, b: Point| length(sub(a, b)) <= 1e-12;
    // One dot has the whole square, wherever it lies.
    for share in [[0.5, 0.5], [0.2, 0.9], [0.0, 0.0], [1.0, 0.25]] {
        let found = cells(&square, &[share]).unwrap();
        let cell = found.get(0).unwrap();
        assert_eq!(cell.len(), 4, "{share:?}");
        for corner in cell {
            assert_eq!(corner.across, None);
            assert!(near(corner.at.map(f64::abs), [1.0, 0.0, 1.0]), "{corner:?}");
        }
        assert!((total(&found) - 4.0).abs() <= 1e-12);
    }
    // Two dots part it along the line midway.
    let found = cells(&square, &[[0.25, 0.5], [0.75, 0.5]]).unwrap();
    for (i, cell) in found.iter().enumerate() {
        assert_eq!(cell.len(), 4);
        let shared: Vec<_> = edges(cell).filter(|edge| edge.2.is_some()).collect();
        let &[(a, b, across)] = &shared[..] else {
            panic!("{shared:?}");
        };
        assert_eq!(across, Some(1 - i));
        assert!(near([a[0], 0.0, a[2].abs()], [0.0, 0.0, 1.0]) && near(a, [0.0, 0.0, -b[2]]));
    }
    for height in [0.5, 1e-10, 1e-16, 1e-165, 1e-180] {
        let sheet = Form::of(Chart::Line)
            .bent(Bend::Sheet, height)
            .prepare()
            .unwrap();
        let found = cells(&sheet, &[[0.5, 0.5]]).unwrap();
        let outline = found.get(0).unwrap();
        assert_eq!(outline.len(), 4);
        for share in [[0., 0.], [1., 0.], [1., 1.], [0., 1.]] {
            let place = sheet.lay(&share).unwrap().0;
            assert!(outline.iter().any(|c| c.at == place && c.across.is_none()));
        }
        let signed_area = -turned(outline)[1] / 2.0;
        assert!((signed_area / (4.0 * height) - 1.0).abs() <= 1e-12);
    }
    // One dot has the whole disk: the border's 256 chords.
    let disk = capped(0.0);
    for share in [[0.3, 0.2], [0.0, 0.0], [0.7, 1.0]] {
        let found = cells(&disk, &[share]).unwrap();
        let cell = found.get(0).unwrap();
        assert_eq!(cell.len(), 256, "{share:?}");
        for corner in cell {
            assert_eq!(corner.across, None);
            assert!((length(corner.at) - FRAC_2_SQRT_PI).abs() <= 1e-12);
        }
        let (first, rest) = cell.split_first().unwrap();
        // In the disk's x-z plane the corners wind about negative y.
        let twice_area = |p, a, b| -cross(sub(a, p), sub(b, p))[1];
        let mut area = 0.0;
        for pair in rest.windows(2) {
            let twice = twice_area(first.at, pair[0].at, pair[1].at);
            assert!(twice > 0.0, "{share:?}: reversed fan triangle");
            area += twice / 2.0;
        }
        assert!((area - inscribed(256.0)).abs() <= 1e-12);
        if share == [0.7, 1.0] {
            let site = disk.lay(&share).unwrap().0;
            assert!(edges(cell).any(|(a, b, _)| twice_area(site, a, b) < 0.0));
        }
    }
    // Dots at one place share an outline, and a neighbour names the first.
    let found = cells(&disk, &[[0.1, 0.5], [0.6, 0.5], [0.1, 0.5]]).unwrap();
    assert_eq!(found.get(0), found.get(2));
    let named: Vec<_> = (found.get(1).unwrap().iter())
        .filter_map(|corner| corner.across)
        .collect();
    assert_eq!(named, [0]);
    assert!((total(&found) - 1.5 * inscribed(256.0)).abs() <= 1e-12);
}

#[test]
fn frames_and_dots_outside_the_reading_are_refused() {
    let dots = &covers(64)[0];
    for cap in [0.0, 0.5] {
        let none = cells(&capped(cap), &[]).unwrap();
        assert_eq!((none.iter().len(), none.get(0)), (0, None));
    }
    // A share off the frame.
    for bad in [f64::NAN, f64::INFINITY, -0.1, 1.5] {
        for k in 0..2 {
            let mut shares = dots.clone();
            shares[7][k] = bad;
            assert_eq!(cells(&capped(0.5), &shares), None, "{bad} {k}");
        }
    }
    // A frame that is neither the flat sheet nor the whole disk under a cap.
    let refused = [
        Form::of(Chart::Line),
        Form::of(Chart::Circle),
        Form::of(Chart::Cylinder),
        Form::of(Chart::Torus),
        Form::of(Chart::Cube),
        Form::of(Chart::Ball),
        Form::of(Chart::Square).bent(Bend::Tube, 0.25),
        Form::of(Chart::Square).bent(Bend::Fan, 0.5),
        Form::of(Chart::Square)
            .bent(Bend::Fan, 0.5)
            .bent(Bend::Cap, 0.5),
        Form::of(Chart::Square).bent(Bend::Cap, 0.5),
        Form::of(Chart::Disk).bent(Bend::Sheet, 0.5),
    ];
    for form in refused {
        assert_eq!(cells(&form.prepare().unwrap(), dots), None, "{form:?}");
    }
    for form in [
        Form::of(Chart::Square),
        Form::of(Chart::Disk),
        Form::of(Chart::Bowl),
        Form::of(Chart::Sphere),
    ] {
        assert!(cells(&form.prepare().unwrap(), dots).is_some(), "{form:?}");
    }
    // On the sphere a few dots leave cells open, and no part of the square
    // the cutting starts from passes for a cell.
    let sphere = capped(1.0);
    for few in 0..4 {
        let shares: Vec<_> = (0..few).map(|i| cover::golden(i, few)).collect();
        assert_eq!(cells(&sphere, &shares), None, "{few}");
    }
    // So do dots that all lie on one side of it.
    let side: Vec<_> = dots
        .iter()
        .map(|&[turn, area]| [turn, area / 4.0])
        .collect();
    assert_eq!(cells(&sphere, &side), None);
    // And dots gathered on one half of a great circle.
    let gathered: Vec<_> = (0..64)
        .map(|i| [0.5, (f64::from(i) + 0.5) / 64.0])
        .collect();
    assert_eq!(cells(&sphere, &gathered), None);
    // Four dots evenly round it close four three-cornered cells.
    let (high, low) = (0.5 - 0.5 / 3.0_f64.sqrt(), 0.5 + 0.5 / 3.0_f64.sqrt());
    let round = [[0.0, high], [0.5, high], [0.25, low], [0.75, low]];
    let found = cells(&sphere, &round).unwrap();
    assert!(found.iter().all(|cell| cell.len() == 3));
}

/// The figures [`cells`] reports for 32,768 golden dots: their corners, and
/// on one thread the outlines' time beside [`radii`] on the disk, the
/// quickest of five tries each.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib golden_outlines_take -- --ignored --nocapture"]
fn golden_outlines_take_these_corners_and_time() {
    let count = 32_768;
    let shares: Vec<_> = (0..count).map(|i| cover::golden(i, count)).collect();
    let quickest = |read: &dyn Fn()| {
        (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                read();
                start.elapsed().as_secs_f64()
            })
            .fold(f64::INFINITY, f64::min)
    };
    let disk = capped(0.0);
    let flat: Vec<_> = (shares.iter())
        .map(|s| {
            let p = disk.lay(s).unwrap().0;
            [p[0] / FRAC_2_SQRT_PI, p[2] / FRAC_2_SQRT_PI]
        })
        .collect();
    let base = quickest(&|| {
        core::hint::black_box(radii(&flat));
    });
    for (cap, corners) in [(0.0, Some(197_448)), (0.5, None), (1.0, Some(196_596))] {
        let frame = capped(cap);
        let found = cells(&frame, &shares).unwrap();
        if let Some(corners) = corners {
            assert_eq!(found.iter().map(<[Corner]>::len).sum::<usize>(), corners);
        }
        let took = quickest(&|| {
            core::hint::black_box(cells(&frame, &shares));
        });
        std::println!(
            "cap {cap}: {:.1} ms, {:.2} of radii",
            took * 1e3,
            took / base
        );
    }
}
