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
        Menu::Axes => return [X, Y].into_iter().any(|axis| good(angle(axis))),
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
        Menu::Axes,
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
    let inversion = [Scene(Ray(-1, 0), POS), Scene(Y, NEG)];
    assert!(steer(&inversion, QUADRANT, QUARTER, false).is_none());
    assert_eq!(
        steer(&inversion, QUADRANT, QUARTER, true).unwrap().polarity,
        NEG
    );
    assert!(steer(&AXIS_CASE, QUADRANT, QUARTER, false).is_some());
    assert!(steer(&AXIS_CASE, Menu::Axes, QUARTER, true).is_none());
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
