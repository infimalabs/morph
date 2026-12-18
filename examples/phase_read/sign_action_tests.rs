use super::*;
use std::f64::consts::TAU;

fn error_value(Error(num, den): Error) -> f64 {
    num as f64 / den as f64
}

fn angle(Ray(x, y): Ray) -> f64 {
    (y as f64).atan2(x as f64).rem_euclid(TAU)
}

// Literal referee: intersect the strict angular acceptance ranges cut out
// by actual scene/error endpoints. It does not maximize a lower envelope.
fn angular(scenes: &[Scene], menu: Menu, error: Error, polarity: i64) -> bool {
    let e = error_value(error);
    let good = |t: f64| {
        let (y, x) = t.sin_cos();
        scenes.iter().all(|&Scene(Ray(px, py), action)| {
            (action * polarity) as f64 * (x * px as f64 + y * py as f64) > e + 1e-10
        })
    };
    let (lo, hi) = match menu {
        Menu::Plane => (0.0, TAU),
        Menu::Wedge(a, b) => (angle(a), angle(a) + (angle(b) - angle(a)).rem_euclid(TAU)),
        Menu::Discrete(mounts) => return mounts.iter().copied().any(|axis| good(angle(axis))),
    };
    let mut edges = vec![lo, hi];
    for &Scene(Ray(x, y), a) in scenes {
        let radius = (x as f64).hypot(y as f64);
        if radius <= e {
            return false;
        }
        let middle = if a == polarity {
            angle(Ray(x, y))
        } else {
            angle(Ray(-x, -y))
        };
        let half = (e / radius).acos();
        for endpoint in [middle - half, middle + half] {
            let in_turn = lo + (endpoint - lo).rem_euclid(TAU);
            if in_turn < hi {
                edges.push(in_turn);
            }
        }
    }
    edges.sort_unstable_by(f64::total_cmp);
    good(lo) || good(hi) || edges.windows(2).any(|pair| good(pair[0].midpoint(pair[1])))
}

#[test]
fn sign_action_matches_literal_angular_ranges_and_forward_error_endpoints() {
    let cases = [
        Ray(0, 0),
        Ray(1, 0),
        Ray(0, 1),
        Ray(-1, 2),
        Ray(2, -1),
        Ray(-2, 1),
    ];
    let menus = [
        Menu::Plane,
        QUADRANT,
        Menu::Wedge(Ray(1, -1), Ray(2, 1)),
        AXES,
    ];
    for p in cases {
        for q in cases {
            for r in cases {
                let scenes = [Scene(p, POS), Scene(q, POS), Scene(r, NEG)];
                for menu in menus {
                    for error in [ZERO, QUARTER, Error(1, 1)] {
                        for polarity in [POS, NEG] {
                            let view = positive_margin(&scenes, menu, polarity)
                                .filter(|v| v.clears(error));
                            assert_eq!(
                                view.is_some(),
                                angular(&scenes, menu, error, polarity),
                                "{p:?} {q:?} {r:?}, polarity={polarity}"
                            );
                            if let Some(view) = view {
                                for &scene in &scenes {
                                    for error in [-error_value(error), error_value(error)] {
                                        assert_eq!(
                                            issue(scene, view, error, 2, true).action,
                                            Some(scene.1)
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn sign_action_triple_is_minimal_and_mixed() {
    assert!(steer(&TRIANGLE, Menu::Plane, ZERO, true).is_none());
    for omit in 0..3 {
        let pair: Vec<_> = TRIANGLE
            .into_iter()
            .enumerate()
            .filter_map(|(i, s)| (i != omit).then_some(s))
            .collect();
        assert!(angular(&pair, Menu::Plane, QUARTER, POS));
        assert!(steer(&pair, Menu::Plane, QUARTER, false).is_some());
    }
    let view = steer(&PERTURBED, Menu::Plane, QUARTER, false).unwrap();
    let (numerator, denominator) = view.margin_sq();
    assert_eq!(5 * numerator, 2 * denominator);
    assert!(steer(&PERTURBED, Menu::Plane, Error(3, 5), false).is_some());
    assert!(steer(&PERTURBED, Menu::Plane, Error(2, 3), false).is_none());
    // Equality in a rational one-dimensional margin is a refusal.
    assert!(
        steer(
            &[Scene(X, POS), Scene(Ray(-1, 0), NEG)],
            QUADRANT,
            Error(1, 1),
            true
        )
        .is_none()
    );
    assert_eq!(
        issue(
            Scene(X, POS),
            View {
                ray: X,
                polarity: POS,
                projection: 1
            },
            -1.0,
            2,
            false
        )
        .action,
        None
    );
}

#[test]
fn sign_action_rights_change_feasibility_without_changing_the_scenes() {
    assert!(steer(&INVERTED, QUADRANT, QUARTER, false).is_none());
    let inverted = steer(&INVERTED, QUADRANT, QUARTER, true).unwrap();
    assert_eq!(inverted.polarity, NEG);
    let fixed = steer(&INVERTED, Menu::Discrete(&[Ray(1, 1)]), QUARTER, true).unwrap();
    for scene in INVERTED {
        for error in [-0.25, 0.25] {
            assert_eq!(issue(scene, inverted, error, 1, true).action, None);
            assert_eq!(issue(scene, inverted, error, 2, true).action, Some(scene.1));
            assert_eq!(
                issue(scene, fixed, error, 2, false),
                Delivery {
                    charge: READ + ACT,
                    action: Some(scene.1)
                }
            );
        }
    }
    assert!(steer(&AXIS_CASE, QUADRANT, QUARTER, false).is_some());
    assert!(steer(&AXIS_CASE, AXES, QUARTER, true).is_none());
    let same_ray = [Scene(Ray(2, 0), POS), Scene(X, NEG)];
    assert!(steer(&same_ray, Menu::Plane, QUARTER, true).is_none());
    for Scene(Ray(x, _), action) in same_ray {
        for err in [-0.25, 0.25] {
            assert!((x as f64 + err - 1.5) * action as f64 > 0.0);
        }
    }
    let scenes = [Scene(Ray(0, 0), POS), AXIS_CASE[1]];
    assert!(steer(&scenes, Menu::Plane, ZERO, true).is_none());
    let homogeneous = [Scene(Ray(0, 0), POS), AXIS_CASE[0]];
    assert!(steer(&homogeneous, Menu::Plane, ZERO, true).is_none());
    assert_eq!(
        constant(&homogeneous),
        Some(Delivery {
            charge: ACT,
            action: Some(POS)
        })
    );
    assert_eq!(constant(&scenes), None);
}

#[test]
fn sign_action_pays_only_for_a_deliverable_action() {
    let steered = steer(&AXIS_CASE, QUADRANT, QUARTER, false).unwrap();
    let fixed = positive_margin(&AXIS_CASE, Menu::Wedge(Ray(1, 1), Ray(1, 1)), POS).unwrap();
    for scene in AXIS_CASE {
        for error in [-0.25, 0.25] {
            assert_eq!(
                issue(scene, steered, error, 1, true),
                Delivery {
                    charge: 2,
                    action: None
                }
            );
            assert_eq!(
                issue(scene, steered, error, 2, true),
                Delivery {
                    charge: 3,
                    action: Some(scene.1)
                }
            );
            assert_eq!(
                issue(scene, fixed, error, 2, false),
                Delivery {
                    charge: 2,
                    action: Some(scene.1)
                }
            );
        }
    }
}

#[test]
fn sign_action_zero_and_line_cones_keep_the_strict_boundary() {
    // The only unit points of span(X) are ±X. Inversion adds neither.
    let line = Menu::Discrete(&[X, Ray(-1, 0)]);
    let compatible = [Scene(Ray(-1, 2), POS), Scene(Ray(1, 3), NEG)];
    let incompatible = [compatible[0], Scene(Y, NEG)];
    for invert in [false, true] {
        assert!(steer(&compatible, Menu::Discrete(&[]), ZERO, invert).is_none());
        let view = steer(&compatible, line, QUARTER, invert).unwrap();
        assert_eq!(view.ray, Ray(-1, 0));
        assert!(steer(&compatible, line, Error(1, 1), invert).is_none());
        assert!(steer(&incompatible, line, ZERO, invert).is_none());
    }
    assert!(steer(&incompatible, Menu::Plane, QUARTER, true).is_some());
}

type Point<const D: usize> = [i64; D];

fn dot<const D: usize>(a: Point<D>, b: Point<D>) -> i64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

fn clears<const D: usize>(q: Point<D>, normal: Point<D>, noise_den: i64) -> bool {
    let projection = dot(normal, q);
    projection > 0 && (projection * noise_den).pow(2) > dot(normal, normal)
}

fn signed_simplex<const D: usize>() {
    let mut points = Vec::with_capacity(D + 1);
    for axis in 0..D {
        let mut basis = [0; D];
        basis[axis] = 1;
        points.push(basis);
    }
    points.push([-1; D]);
    // Sum of signed points is zero, ruling out every unit normal at e ≥ 0.
    for axis in 0..D {
        assert_eq!(points.iter().map(|p| p[axis]).sum::<i64>(), 0);
    }
    for omit in 0..points.len() {
        let mut normal = [1; D];
        if omit < D {
            normal[omit] = -(D as i64);
        }
        for (i, &point) in points.iter().enumerate() {
            if i != omit {
                assert!(clears(point, normal, D as i64 + 1));
            }
        }
    }
}

fn opposing_cube<const D: usize>() {
    // Both faces of the physical cone have inward normals
    // (±m,1,…,1). For each polarity, a sum of m effective scene
    // projections is the negative of one of those defining inequalities.
    let m = D as i64 - 1;
    let mut points = Vec::with_capacity(2 * (D - 1));
    for axis in 1..D {
        for side in [POS, NEG] {
            let mut point = [0; D];
            point[0] = 1;
            point[axis] = side;
            points.push((axis, side, point));
        }
    }
    let mut anchor = [0; D];
    anchor[0] = 1;
    assert!(points.iter().all(|&(_, _, q)| clears(q, anchor, m + 1)));
    for polarity in [POS, NEG] {
        let mut inward = [1; D];
        inward[0] = -polarity * m;
        for k in 0..D {
            let sum: i64 = points
                .iter()
                .filter(|&&(_, side, _)| side == -polarity)
                .map(|&(_, _, q)| polarity * q[k])
                .sum();
            assert_eq!(sum, -inward[k]);
        }
    }
    for (omit, &(axis, side, _)) in points.iter().enumerate() {
        let polarity = -side;
        let mut mount = [0; D];
        mount[0] = polarity;
        mount[axis] = m;
        // Boundary of K, not a direction introduced by convexifying ±K.
        assert_eq!(mount[1..].iter().sum::<i64>(), m * mount[0].abs());
        let normal = mount.map(|x| polarity * x);
        for (i, &(_, _, point)) in points.iter().enumerate() {
            if i != omit {
                assert!(clears(point, normal, m + 1));
            }
        }
        // The opposite-label row has physical scene −anchor and action −1.
        assert!(clears(anchor, normal, m + 1));
    }
}

#[test]
fn sign_action_sharp_families_have_exact_noisy_deletions() {
    signed_simplex::<2>();
    signed_simplex::<3>();
    signed_simplex::<4>();
    signed_simplex::<6>();
    opposing_cube::<2>();
    opposing_cube::<3>();
    opposing_cube::<4>();
    opposing_cube::<6>();
}

#[test]
fn sign_action_cube_extra_label_only_blocks_the_constant() {
    let menu = Menu::Wedge(Ray(1, 1), Ray(-1, 1));
    let rows = [Scene(Ray(1, 1), POS), Scene(Ray(1, -1), POS)];
    let opposite = Scene(Ray(-1, 0), NEG);
    let mixed = [rows[0], rows[1], opposite];
    let noise = Error(1, 2);
    assert!(steer(&mixed, menu, noise, true).is_none());
    assert_eq!(constant(&mixed), None);
    assert!(steer(&rows, menu, noise, true).is_none());
    assert_eq!(
        constant(&rows),
        Some(Delivery {
            charge: ACT,
            action: Some(POS)
        })
    );
    for (i, row) in rows.into_iter().enumerate() {
        let pair = [row, opposite];
        assert_eq!(constant(&pair), None);
        assert_eq!(
            steer(&pair, menu, noise, true).unwrap().polarity,
            if i == 0 { POS } else { NEG }
        );
    }
}
