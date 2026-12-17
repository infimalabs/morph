//! Compare the defining cuts, not the coordinates or order of the vertices.
use super::super::four_site_strips;
use super::{
    Equal, Greater, Less, Plane, Sum, centers, cover, crowded, framed, inspect, meet, reads,
};
use crate::experimental::fill::hull::rim::Boundary;
use crate::experimental::fill::{curved, curved_radii, disk, hull, radii, rim_radii};
use core::cmp::Ordering;
use std::{println, vec, vec::Vec};

type Dot = [f64; 2];

#[derive(Default)]
struct Cell {
    radius: f64,
    rim: bool,
    opposite: [bool; 4],
    // At a multiway tie several (cut, side) names stand for one point.
    ends: Vec<Vec<(usize, Ordering)>>,
    // One set per vertex, even if several pairs of cuts define it.
    vertices: Vec<Vec<usize>>,
}

// The opposite point is the negative root on the owner's diameter.
// At the centre every direction ties in distance, but not necessarily
// in membership. Check both ends of both axes for the frame's choice.
fn opposites(planes: &[Plane], own: &[Sum; 2]) -> [bool; 4] {
    let centre = own.iter().all(|x| x.sign() == Equal);
    let mut held = [false; 4];
    for axis in 0..=usize::from(centre) {
        let [x, y] = if centre {
            let mut dir = [Sum::default(), Sum::default()];
            dir[axis] = Sum::one();
            dir
        } else {
            own.clone()
        };
        let upright = [y.clone(), x.turned(), Sum::default(), Sum::default()];
        let toward = [x, y, Sum::default(), Sum::default()];
        for point in meet(planes.last().unwrap(), &upright) {
            let negative = point.side(&toward) == Less;
            if negative && !centre {
                return [planes.iter().all(|p| point.side(p) != Greater); 4];
            }
            held[2 * axis + usize::from(negative)] =
                planes.iter().all(|p| point.side(p) != Greater);
        }
    }
    held
}

impl Cell {
    fn agrees(&self, got: &Boundary, dots: &[Dot], frame: u8, flat: bool) -> bool {
        // Flat uses +x at the centre, bent uses -x. Undo the sign of
        // the first displayed axis and then the optional axis swap.
        let axis = usize::from((frame & 4) >> 1) + usize::from((frame & 1 != 0) == flat);
        let reflected = !frame.count_ones().is_multiple_of(2);
        let fits = |&(i, left): &(usize, bool), end: &[(usize, Ordering)]| {
            end.iter().any(|&(j, side)| {
                dots[i] == dots[j] && (side == Equal || (side == Greater) == (left ^ reflected))
            })
        };
        got.opposite == self.opposite[axis]
            && got
                .ends
                .iter()
                .all(|p| self.ends.iter().any(|e| fits(p, e)))
            && self
                .ends
                .iter()
                .all(|e| got.ends.iter().any(|p| fits(p, e)))
    }
}

fn judge(k: f64, dots: &[Dot]) -> Vec<Cell> {
    let spots: Vec<_> = dots.iter().map(|&p| cover::address(k, p)).collect();
    let mut order = Vec::new();
    (0..dots.len())
        .map(|at| {
            let mut cell = Cell::default();
            let (radius, _) = cover::select(k, &spots, at, &mut order, |near, labels| {
                // A wider trial replaces the tentative cell in full.
                cell = Cell::default();
                let cuts = labels.iter().copied().filter(|&i| spots[i] != spots[at]);
                inspect(k, near, 0, |point, planes, own| {
                    let (rim, others) = planes.split_last().unwrap();
                    let on_rim = point.side(rim) == Equal;
                    if on_rim && !cell.rim {
                        cell.rim = true;
                        cell.opposite = opposites(planes, own);
                    }
                    let mut end = Vec::new();
                    let mut active = Vec::new();
                    for (i, plane) in cuts.clone().zip(others) {
                        if point.side(plane) == Equal && !active.iter().any(|&j| dots[j] == dots[i])
                        {
                            active.push(i);
                            if on_rim {
                                // Sign of n_x Y - n_y X on the original
                                // cut. Zero is a single tangent point.
                                let across = [
                                    plane[1].turned(),
                                    plane[0].clone(),
                                    Sum::default(),
                                    Sum::default(),
                                ];
                                end.push((i, point.side(&across)));
                            }
                        }
                    }
                    if !end.is_empty() && !cell.ends.contains(&end) {
                        cell.ends.push(end);
                    }
                    if active.len() >= 2 && !cell.vertices.contains(&active) {
                        cell.vertices.push(active);
                    }
                })
            })
            .unwrap();
            cell.radius = radius;
            cell
        })
        .collect()
}

// The flat reader can skip every face when it owns the opposite point.
// Ask its sign on every lower face even in that case.
fn flat_faces(dots: &[Dot], boundaries: &mut Vec<Boundary>) -> Vec<Vec<[usize; 2]>> {
    let hull = hull::Neighbours::flat(dots);
    let mut faces = vec![Vec::new(); dots.len()];
    let mut reader = disk::Cell::default();
    for (at, cell) in faces.iter_mut().enumerate() {
        let (ring, lower) = hull.fan(at);
        boundaries.push(reader.rim_choices(dots, (ring, lower), at));
        for (i, &down) in lower.iter().enumerate() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if down && disk::admits(dots[at], dots[a], dots[b]) {
                cell.push([a, b]);
            }
        }
    }
    faces
}

#[derive(Debug, Default)]
struct Report {
    cells: usize,
    tied: usize,
    wrong_faces: usize,
    wrong_rims: usize,
    wrong_choices: usize,
    rim_points: usize,
    opposites: usize,
    wrong_radii: usize,
    refused: usize,
}

impl Report {
    fn compare(&mut self, k: f64, dots: &[Dot], flat: bool, budget: f64) {
        self.compare_with(k, dots, flat, budget, &judge(k, dots));
    }

    fn compare_both(&mut self, dots: &[Dot], bent_budget: f64) {
        let wanted = judge(0., dots);
        self.compare_with(0., dots, true, 8., &wanted);
        self.compare_with(0., dots, false, bent_budget, &wanted);
    }

    fn compare_with(&mut self, k: f64, dots: &[Dot], flat: bool, budget: f64, wanted: &[Cell]) {
        for frame in 0..8 {
            let sites: Vec<_> = dots.iter().map(|&p| framed(frame, p)).collect();
            let mut choices = Vec::with_capacity(sites.len());
            let (read, faces) = if flat {
                (radii(&sites), flat_faces(&sites, &mut choices))
            } else {
                curved::CORNERS.set(Some(vec![Vec::new(); sites.len()]));
                let read = curved_radii(k, &sites);
                (read, curved::CORNERS.take().unwrap())
            };
            let Some(read) = read else {
                self.refused += dots.len();
                continue;
            };
            let rim = if flat {
                None
            } else {
                curved::BOUNDARIES.set(Some(choices));
                let rim = rim_radii(k, &sites).unwrap();
                choices = curved::BOUNDARIES.take().unwrap();
                Some(rim)
            };
            assert_eq!(choices.len(), sites.len());
            for (at, cell) in wanted.iter().enumerate() {
                self.cells += 1;
                let fits = |pair: &[usize; 2], vertex: &[usize]| {
                    pair.iter()
                        .all(|&i| vertex.iter().any(|&j| dots[i] == dots[j]))
                };
                let actual = &faces[at];
                let wrong = actual
                    .iter()
                    .any(|p| !cell.vertices.iter().any(|v| fits(p, v)))
                    || cell
                        .vertices
                        .iter()
                        .any(|v| !actual.iter().any(|p| fits(p, v)));
                let missed = rim.as_ref().is_some_and(|r| r[at].is_some() != cell.rim);
                let moved = !reads(Some(read[at]), cell.radius, budget);
                let choice = &choices[at];
                self.rim_points += cell.ends.len();
                self.opposites += usize::from(choice.opposite);
                if !cell.agrees(choice, dots, frame, flat) {
                    if self.wrong_choices < 3 {
                        println!(
                            "k={k} frame {frame} site {at}: {choice:?} vs {:?}, opposite {:?}",
                            cell.ends, cell.opposite
                        );
                    }
                    self.wrong_choices += 1;
                }
                if (wrong || missed || moved) && self.errors() < 4 {
                    println!(
                        "k={k} frame {frame} site {at}/{}: {actual:?} vs {:?}, rim mismatch {missed}, {} vs {}",
                        dots.len(),
                        cell.vertices,
                        read[at],
                        cell.radius
                    );
                }
                self.wrong_faces += usize::from(wrong);
                self.wrong_rims += usize::from(missed);
                self.wrong_radii += usize::from(moved);
                self.tied += usize::from(!wrong && cell.vertices.iter().any(|v| v.len() > 2));
            }
        }
    }

    fn errors(&self) -> usize {
        self.wrong_faces + self.wrong_rims + self.wrong_choices + self.wrong_radii + self.refused
    }

    fn check(&self, name: &str) {
        println!("{name}: {self:?}");
        assert_eq!(self.errors(), 0);
    }
}

#[test]
fn equal_distances_do_not_hide_a_missing_end() {
    let sites = [[-0.5, 0.], [0.5, 0.]];
    let cells = judge(0., &sites);
    let hull = hull::Neighbours::flat(&sites);
    let mut read = disk::Cell::default().rim_choices(&sites, hull.fan(0), 0);
    assert!(cells[0].agrees(&read, &sites, 0, true));
    // Both (0, ±1) give sqrt(5)/2. Keeping just one gives the same maximum.
    assert_eq!(read.ends.len(), 2);
    read.ends.pop();
    assert!(!cells[0].agrees(&read, &sites, 0, true));
    let mut report = Report::default();
    for flat in [true, false] {
        report.compare_with(0., &sites, flat, 8., &cells);
    }
    report.compare(0., &[[0., 0.], [2., 0.]], true, 8.);
    report.check("equal ends and tangency");
}

fn compare_bent_strips(k: f64) {
    let mut report = Report::default();
    // The quarter turn is frame 5. compare already visits its entire
    // signed-axis orbit in order, including both orientations.
    for sites in four_site_strips() {
        report.compare(k, &sites, false, 10.);
    }
    report.check(&std::format!("strips at k={k}"));
}

#[test]
fn mirrors_preserve_crowded_corners_and_ties_below_flat() {
    compare_bent_strips(-1.);
}

#[test]
fn mirrors_preserve_crowded_corners_and_ties_above_flat() {
    compare_bent_strips(1.);
}

#[test]
fn mirrors_preserve_crowded_corners_and_ties_at_zero() {
    let mut report = Report::default();
    for sites in four_site_strips() {
        report.compare_both(&sites, 10.);
    }
    for sites in super::super::curved::strips() {
        report.compare_both(&sites, 8.);
    }
    // A common vertex and a repeated address: changing the triangulation
    // or the representative of a cut must not create or lose a vertex.
    let square = [[0.5, 0.], [0., 0.5], [-0.5, 0.], [0., -0.5], [0., -0.5]];
    report.compare_both(&square, 8.);
    report.check("strips and ties at zero");
    assert!(report.tied > 0);
}

#[test]
#[ignore = "measured: 2,500 seeded flat layouts in eight frames"]
fn mirrors_of_crowded_cells() {
    let mut report = Report::default();
    crowded(2500, |_, sites| report.compare(0., sites, true, 8.));
    report.check("crowded");
    assert_eq!(report.cells, 99_112);
}

#[test]
#[ignore = "measured: every dealt corner in eight frames"]
fn mirrors_of_dealt_cells() {
    std::thread::scope(|scope| {
        for (k, count) in cover::COVERS {
            scope.spawn(move || {
                let mut report = Report::default();
                report.compare(k, &centers(count), k == 0., 10.);
                report.check(&std::format!("k={k}"));
            });
        }
    });
}

#[test]
#[ignore = "measured: whole-number calls on the cell_work deal"]
fn whole_questions_at_opening_scale() {
    let sites = centers(100_000);
    for k in [
        None,
        Some(-64.),
        Some(-8.),
        Some(-1.),
        Some(-0.01),
        Some(0.),
        Some(0.01),
        Some(1.),
        Some(2.),
        Some(3.),
        Some(3.9),
        Some(4.),
    ] {
        hull::QUESTIONS.set(0);
        let read = k
            .map_or_else(|| radii(&sites), |k| curved_radii(k, &sites))
            .unwrap();
        assert!(read.iter().all(|r| r.is_finite() && *r > 0.));
        println!("{k:?}: {} whole questions", hull::QUESTIONS.get());
    }
}
