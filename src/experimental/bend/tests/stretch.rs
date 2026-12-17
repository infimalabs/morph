/// The length, area or volume a form lays out per unit of the shares it
/// reads, by central differences; `None` where a stepped share has no
/// place.
fn per_share(form: Form, shares: [f64; 3]) -> Option<f64> {
    let h = 1e-6;
    let mut columns = [[0.0; 3]; 3];
    for (k, column) in columns.iter_mut().enumerate().take(form.reads()) {
        let (mut up, mut down) = (shares, shares);
        up[k] += h;
        down[k] -= h;
        let (p, q) = (form.place(&up)?, form.place(&down)?);
        *column = [0, 1, 2].map(|axis| (p[axis] - q[axis]) / (2.0 * h));
    }
    let [a, b, c] = columns;
    Some(match form.reads() {
        1 => norm(a),
        2 => norm(cross(a, b)),
        _ => {
            let swept: f64 = cross(a, b).iter().zip(c).map(|(a, b)| a * b).sum();
            swept.abs()
        }
    })
}

#[test]
fn ringed_line_keeps_its_tangent_as_the_cap_flattens() {
    let line = Form::of(Chart::Line)
        .bent(Bend::Fan, 1.0)
        .bent(Bend::Roll, 0.7)
        .bent(Bend::Torus, 0.8);
    let shares = [0.23, 0.5, 0.5];
    let flat = per_share(line, shares).unwrap();
    for cap in [0.0, 1e-200, 1e-162, 1e-140] {
        let form = line.bent(Bend::Cap, cap);
        let density = form.measure().unwrap() * form.stretch(&shares).unwrap();
        assert!(
            (density - per_share(form, shares).unwrap()).abs() < 1e-6,
            "{cap:e}"
        );
        assert!((density - flat).abs() < 1e-6, "{cap:e}");
    }
}

/// The module's measure identity off every route: the roll and the ring
/// each at four amounts, whatever else has moved, with a shadow or
/// without, on one, two and three shares.
#[test]
fn a_rolled_ringed_or_shadowed_form_lays_out_its_measure_times_its_stretch() {
    let inside = [0.23, 0.41, 0.77];
    let amounts = [0.0, 0.3, 0.7, 1.0];
    let solids = [
        (0.0, 0.0, 0.0),
        (0.3, 0.0, 0.0),
        (0.0, 0.3, 0.0),
        (0.0, 1.0, 1.0),
    ];
    // Points held, by shares read, and those among them whose stretch
    // is not 1; then the shadowed points.
    let mut held = [[0; 2]; 3];
    let mut shadowed = 0;
    for roll in amounts {
        for ring in amounts {
            for height in [0.0, 0.3, 1.0] {
                for (fan, cap) in [(0.0, 0.0), (0.7, 0.0), (0.7, 0.3), (1.0, 1.0)] {
                    for (slab, fill, shadow) in solids {
                        let form = Form {
                            roll,
                            ring,
                            height,
                            fan,
                            cap,
                            slab,
                            fill,
                            shadow,
                        };
                        let Some(whole) = form.measure() else {
                            continue;
                        };
                        for a in inside {
                            for b in inside {
                                for c in inside {
                                    let shares = [a, b, c];
                                    let (Some(stretch), Some(per)) =
                                        (form.stretch(&shares), per_share(form, shares))
                                    else {
                                        continue;
                                    };
                                    assert!(
                                        (per - whole * stretch.abs()).abs() < 1e-6 * (whole + 1.0),
                                        "{form:?} {shares:?} {per} {whole} {stretch}"
                                    );
                                    let [all, moved] = &mut held[form.reads() - 1];
                                    *all += 1;
                                    *moved += usize::from((stretch - 1.0).abs() > 0.1);
                                    shadowed += usize::from(shadow > 0.0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for [all, moved] in held {
        assert!(all > 1_000 && moved > 100, "{held:?}");
    }
    assert!(shadowed > 1_000, "{shadowed}");
}

#[test]
fn tiny_area_shares_keep_their_chord_from_the_pole() {
    let tie = 2.0_f64.powi(-55);
    for chart in [Chart::Disk, Chart::Bowl, Chart::Sphere] {
        for height in [1.0, 1.0_f64.next_down(), 0.25] {
            let form = Form::of(chart).bent(Bend::Sheet, height);
            let (low, high) = ((1.0 - height) / 2.0, (1.0 + height) / 2.0);
            for v in [0.0, tie / 2.0, tie, tie.next_up(), 1e-14, 1.0] {
                let p = form.place(&[0.125, v]).unwrap();
                // A spherical cap of chord r has area πr², just like the disk.
                let expected = 4.0 * ((1.0 - v) * low + v * high);
                let area = PI * norm(p).powi(2);
                assert!(
                    (area - expected).abs() <= 16.0 * f64::EPSILON * expected,
                    "{chart:?} {height} {v}: {area} vs {expected}"
                );
            }
        }
    }
}

/// The module's measure identity where the stretch is 1: charts at
/// their known sizes, then every form on a grid of heights, fans, caps,
/// slabs and fills against central differences. Of the grid's 2,500
/// forms 1,480 place a share; the rest have a cap wider than its sphere
/// or a shell past its center, and no measure.
#[test]
fn a_form_lays_out_its_measure_at_every_share_it_places() {
    let ball = 4.0 / (3.0 * PI.sqrt());
    for (chart, want) in [
        (Chart::Line, 2.0),
        (Chart::Circle, 2.0),
        (Chart::Square, 4.0),
        (Chart::Cylinder, 4.0),
        (Chart::Torus, 4.0),
        (Chart::Disk, 4.0),
        (Chart::Bowl, 4.0),
        (Chart::Sphere, 4.0),
        (Chart::Cube, 8.0),
        (Chart::Ball, ball),
        (Chart::Shadow, ball),
    ] {
        let got = Form::of(chart).measure().unwrap();
        assert!(
            (got - want).abs() <= 2.0 * f64::EPSILON * want,
            "{chart:?} {got}"
        );
    }
    let quarters = [0.0, 0.25, 0.5, 0.75, 1.0];
    let inside = [0.15, 0.4, 0.65, 0.9];
    let (mut laid, mut points) = (0, 0);
    for height in [0.0, 0.25, 0.5, 1.0] {
        for fan in quarters {
            for cap in quarters {
                for slab in quarters {
                    for fill in quarters {
                        let form = Form::of(Chart::Line)
                            .bent(Bend::Sheet, height)
                            .bent(Bend::Fan, fan)
                            .bent(Bend::Cap, cap)
                            .bent(Bend::Slab, slab)
                            .bent(Bend::Fill, fill);
                        // A form has a measure exactly where it
                        // places the share nearest its pole.
                        let nearest = form.place(&[0.5, 0.0, 0.5][..form.reads()]);
                        let Some(whole) = form.measure() else {
                            assert_eq!(nearest, None, "{form:?}");
                            continue;
                        };
                        assert!(nearest.is_some(), "{form:?}");
                        laid += 1;
                        for a in inside {
                            for b in inside {
                                for c in inside {
                                    let shares = [a, b, c];
                                    let Some(per) = per_share(form, shares) else {
                                        continue;
                                    };
                                    assert_eq!(form.stretch(&shares), Some(1.0), "{form:?}");
                                    assert!(
                                        (per - whole).abs() < 1e-7 * (whole + 1.0),
                                        "{form:?} {shares:?}: {per} {whole}"
                                    );
                                    points += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!((laid, points), (1480, 91_152));
}

#[test]
fn horn_slab_seam_keeps_the_signed_limit_of_each_layer() {
    let slab = Form::of(Chart::Torus).bent(Bend::Slab, 0.5);
    for u in [0.0, 1.0, 1e-24, 1.0_f64.next_down()] {
        assert_eq!(slab.stretch(&[u, 0.5, 0.5]), Some(1.0));
        for (v, depth) in [(0.2, 0.3), (0.8, -0.3)] {
            let actual = slab.stretch(&[u, 0.5, v]).unwrap();
            if u == 0.0 || u == 1.0 {
                assert_eq!(actual, f64::INFINITY.copysign(depth));
            } else {
                // On the neutral layer πx = sin φ. Rationalizing
                // 1 + cos φ keeps the reference slope near the horn.
                let [x, _, _] = slab.place(&[u, 0.5, 0.5]).unwrap();
                let s2 = (PI * x).powi(2);
                let c = -(1.0 - s2).sqrt();
                let slope = s2 / (1.0 - c);
                let along = 1.0 - PI * depth;
                let expected = along * (1.0 + along * c) / slope;
                assert!((actual / expected - 1.0).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn the_ring_holds_area_on_rolled_sheets_and_shares_it_evenly_once_folded() {
    for roll in [0.3, 0.7, 1.0] {
        for ring in [0.3, 0.7, 1.0] {
            let form = Form::of(Chart::Square)
                .bent(Bend::Roll, roll)
                .bent(Bend::Torus, ring);
            // The far edge lifts (sinc κ − cos κ)/κ off the ring's axis,
            // and a partly rolled sheet folds once that passes the
            // ring's radius; a closed one reaches it only at the horn.
            let (bend, wind) = (PI * roll, PI * ring);
            let folds = roll < 1.0 && wind * (bend.sin() / bend - bend.cos()) / bend > 1.0;
            assert_eq!(folds, roll == 0.7 && ring == 1.0, "{roll} {ring}");
            let total = form.stretch(&[0.5, 0.5]).unwrap();
            assert_eq!(folds, total != 1.0, "{roll} {ring} {total}");
            assert!(total >= 1.0, "{roll} {ring} {total}");
            let edge = form.stretch(&[1.0, 0.5]).unwrap();
            assert_eq!(edge, if folds { -total } else { 1.0 }, "{roll} {ring}");
            for a in [0.03, 0.1, 0.3, 0.5, 0.7, 0.9, 0.97] {
                let point = [a, 0.4, 0.0];
                assert_eq!(form.stretch(&point), Some(total), "{roll} {ring} {a}");
                let held = per_share(form, point).unwrap();
                let gap = (held - 4.0 * total).abs();
                assert!(gap < 1e-6, "{roll} {ring} {a} {held}");
            }
        }
    }
}

#[test]
fn legs_run_together_join_their_charts_and_state_their_stretch() {
    let inside = [0.23, 0.41, 0.62, 0.77];
    for from in Chart::ALL {
        for to in Chart::ALL {
            let route = from.route(to);
            assert_eq!(route.to(), to);
            assert_eq!(route.together(-0.1), None);
            // The ends are the two charts, each laid out as on its own.
            for (progress, chart) in [(0.0, from), (1.0, to)] {
                let form = route.together(progress).unwrap();
                assert_eq!(form, Form::of(chart));
                for a in SHARES {
                    for b in SHARES {
                        for c in SHARES {
                            let shares = [a, b, c];
                            let Some(laid) = layout(chart, shares) else {
                                continue;
                            };
                            let placed = form.place(&shares).unwrap();
                            assert!(distance(placed, laid) < 1e-14, "{chart:?} {shares:?}");
                        }
                    }
                }
            }
            for step in 1..20 {
                let form = route.together(f64::from(step) / 20.0).unwrap();
                // Every share has a place in every frame between.
                for a in SHARES {
                    for b in SHARES {
                        for c in SHARES {
                            let (placed, stretch) = form.lay(&[a, b, c]).unwrap();
                            let finite = placed.iter().all(|x| x.is_finite());
                            let rim = form.shadow > 0.0 && c == 1.0;
                            assert!(
                                finite && (stretch.is_finite() || (rim && stretch.is_infinite())),
                                "{from:?} {to:?}"
                            );
                        }
                    }
                }
                // What a frame lays out per share at a point is its
                // measure times its stated stretch there.
                let mut laid = [(0.0, 0.0); 64];
                let mut count = 0;
                for a in inside {
                    for b in inside {
                        for c in inside {
                            let shares = [a, b, c];
                            let stretch = form.stretch(&shares).unwrap().abs();
                            laid[count] = (per_share(form, shares).unwrap(), stretch);
                            count += 1;
                        }
                    }
                }
                let whole = form.measure().unwrap();
                for (per, stretch) in laid {
                    assert!(
                        (per - whole * stretch).abs() < 1e-6 * (whole + 1.0),
                        "{from:?} {to:?} {step} {per} {whole} {stretch}"
                    );
                }
                // Along one chain nothing rolls or rings off its sheet,
                // so every share is held, and the line fills the ball
                // evenly.
                let chain = [
                    Chart::Line,
                    Chart::Square,
                    Chart::Disk,
                    Chart::Bowl,
                    Chart::Sphere,
                    Chart::Ball,
                ];
                if chain.contains(&from) && chain.contains(&to) {
                    assert!(laid.iter().all(|&(_, stretch)| stretch == 1.0));
                }
            }
        }
    }
    // A dome rolled half way folds through the roll's center, and says
    // so.
    let folded = Form::of(Chart::Cylinder)
        .bent(Bend::Tube, 0.5)
        .bent(Bend::Fan, 0.5)
        .bent(Bend::Cap, 0.5);
    assert!(folded.stretch(&[0.5, 0.9]).unwrap() < 0.0);
    // A cap wider than its sphere and a shell past its center have no
    // layout.
    let square = Form::of(Chart::Square);
    assert_eq!(square.bent(Bend::Cap, 0.5).place(&[0.5, 0.5]), None);
    let deep = Form::of(Chart::Sphere).bent(Bend::Slab, 1.0);
    assert_eq!(deep.place(&[0.5, 0.5, 0.5]), None);
}

/// A ring's seed table only moves where Newton starts and the bracket
/// it keeps: on every ring a route runs through, folded ones included,
/// the seeded root still has a zero residual or one that changes sign
/// at its neighbouring float, and its slope is the unseeded one's.
/// Rounding leaves runs of floats with exactly zero residual, so the
/// two roots may differ by a few floats.
#[test]
fn a_seeded_relay_ends_on_a_root() {
    let mut rings = 0;
    for from in Chart::ALL {
        for to in Chart::ALL {
            for step in 0..=20 {
                let Some(form) = from.route(to).together(f64::from(step) / 20.0) else {
                    continue;
                };
                let (bend, wind) = (PI * form.roll, PI * form.ring);
                if !(bend > 0.0 && wind > 0.0) {
                    continue;
                }
                rings += 1;
                let [seeded, plain] = [true, false].map(|seeded| Ring::new(bend, wind, seeded));
                for i in 0..=200 {
                    let across = f64::from(i) / 100.0 - 1.0;
                    let ((p, held), (_, plain_held)) = (seeded.relay(across), plain.relay(across));
                    let miss = |p: f64| seeded.laid(p) - across.abs() * seeded.total;
                    let at = miss(p.abs());
                    let beside = miss(if at < 0.0 {
                        p.abs().next_up()
                    } else {
                        p.abs().next_down()
                    });
                    assert!(
                        at == 0.0 || (at < 0.0 && beside >= 0.0) || (at > 0.0 && beside <= 0.0),
                        "{from:?} {to:?} {step} {across}: {p} {at} {beside}"
                    );
                    assert!((held - plain_held).abs() <= 1e-12 * plain_held.abs().max(1.0));
                }
            }
        }
    }
    assert!(rings > 0);
}

/// A shear: two unit columns whose lines meet at the smaller angle θ
/// have singular values `√(1 ± cos θ)` and area `sin θ`. The pinch is
/// `√tan(θ/2)`; with a third unit column normal to both it is
/// `√(1 − cos θ) / ∛sin θ`. A supplementary angle gives the same pinch.
#[test]
fn the_pinch_sees_a_shear_that_keeps_every_column_length() {
    use core::f64::consts::FRAC_PI_2;
    for theta in [FRAC_PI_2, PI / 4.0, PI / 16.0, PI / 256.0, PI / 65536.0] {
        let (sin, cos) = theta.sin_cos();
        let (a, b) = ([1.0, 0.0, 0.0], [cos, sin, 0.0]);
        assert_eq!(norm(a), 1.0);
        assert!((norm(b) - 1.0).abs() < 1e-15);
        let sheet = pinch_of(&[a, b]);
        let want = (theta / 2.0).tan().sqrt();
        assert!(
            (sheet - want).abs() <= 1e-12 * want,
            "{theta}: {sheet} {want}"
        );
        let solid = pinch_of(&[a, b, [0.0, 0.0, 1.0]]);
        let want = (2.0 * (theta / 2.0).sin().powi(2)).sqrt() / sin.cbrt();
        assert!(
            (solid - want).abs() <= 1e-9 * want,
            "{theta}: {solid} {want}"
        );
        let obtuse = [-cos, sin, 0.0];
        assert!((pinch_of(&[a, obtuse]) - sheet).abs() <= 1e-12 * sheet);
        assert!((pinch_of(&[a, obtuse, [0.0, 0.0, 1.0]]) - solid).abs() <= 1e-9 * solid);
    }
    assert_eq!(pinch_of(&[[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]), 0.0);
    let t = 1e-12_f64;
    let narrow = pinch_of(&[[1.0, 0.0, 0.0], [0.0, t, 0.0], [0.0, 0.0, 2.0 * t]]);
    assert!((narrow / (t / 2.0).cbrt() - 1.0).abs() < 1e-12);
}

/// The sphere holds area and the ball volume, so their stretch is 1
/// everywhere, but the sphere's pinch falls toward its poles, as
/// `√π · sin θ` at colatitude θ, and the ball's toward its centre. The
/// flat square and cube scale every direction alike.
#[test]
fn measure_held_is_not_shape_held() {
    for chart in [Chart::Square, Chart::Cube] {
        let form = Form::of(chart).prepare().unwrap();
        for shares in [[0.0, 0.0, 0.0], [0.3, 0.7, 0.2], [1.0, 0.5, 1.0]] {
            let pinch = form.pinch(&shares).unwrap();
            assert!((pinch - 1.0).abs() < 1e-9, "{chart:?} {shares:?}: {pinch}");
        }
    }
    // On the sphere the turn share runs 2π·sin θ and the area share
    // 2/sin θ per unit radius, with sin² θ = 4v(1 − v) at area share v.
    let sphere = Form::of(Chart::Sphere).prepare().unwrap();
    for v in [0.5, 0.1, 0.0001, PINCH_STEP, PINCH_STEP / 2.0] {
        let shares = [0.3, v];
        let (_, stretch) = sphere.lay(&shares).unwrap();
        assert!((stretch - 1.0).abs() < 1e-12, "sphere {v}: {stretch}");
        let ratio = 4.0 * PI * v * (1.0 - v);
        let want = ratio.min(ratio.recip()).sqrt();
        let pinch = sphere.pinch(&shares).unwrap();
        let tolerance = 5.1e-6;
        assert!(
            (pinch - want).abs() < tolerance * want,
            "sphere {v}: {pinch} {want}"
        );
    }
    // On the ball's equator, at radius r, the shares run 2π·r, 2·r and
    // r/(3v) at volume share v.
    let ball = Form::of(Chart::Ball).prepare().unwrap();
    assert_eq!(ball.pinch(&[0.3, 0.5, 0.0]), Some(0.0));
    for v in [0.7, 0.01, 0.0001, PINCH_STEP, PINCH_STEP / 2.0] {
        let shares = [0.3, 0.5, v];
        let (_, stretch) = ball.lay(&shares).unwrap();
        assert!((stretch - 1.0).abs() < 1e-12, "ball {v}: {stretch}");
        let want = 2.0_f64.min((3.0 * v).recip()) / (4.0 * PI / (3.0 * v)).cbrt();
        let pinch = ball.pinch(&shares).unwrap();
        let tolerance = 5.1e-6;
        assert!(
            (pinch - want).abs() < tolerance * want,
            "ball {v}: {pinch} {want}"
        );
    }
    assert!(sphere.pinch(&[0.3, 0.0001]).unwrap() < 0.1);
    assert!(ball.pinch(&[0.3, 0.5, 0.0001]).unwrap() < 0.1);
    for v in [1e-20, 1e-24] {
        let pinch = ball.pinch(&[0.3, 0.5, v]).unwrap();
        assert!(pinch > 0.0 && pinch < 0.1, "ball {v}: {pinch}");
    }
}

/// [`Prepared::pinch`]'s docs: the difference steps [`PINCH_STEP`] either
/// side of a share, shrunk within `2⁻⁹` of an end to 1/256 of the
/// distance to it and no further than `2⁻²⁶`. An eighth or more from
/// every end, each chart's Jacobian is the difference over
/// [`PINCH_STEP`] to the bit.
#[test]
fn the_difference_shrinks_its_step_only_near_a_shares_end() {
    let (step, near) = (PINCH_STEP, 256.0 * PINCH_STEP);
    assert_eq!(stencil(0.5), (0.5 - step, 0.5 + step));
    assert_eq!(stencil(near), (near - step, near + step));
    assert_eq!(stencil(1.0 - near), (1.0 - near - step, 1.0 - near + step));
    assert_eq!(stencil(step), (step * 255.0 / 256.0, step * 257.0 / 256.0));
    assert_eq!(stencil(0.0), (0.0, PINCH_STEP_LEAST));
    assert_eq!(stencil(1.0), (1.0 - PINCH_STEP_LEAST, 1.0));
    for chart in Chart::ALL {
        let form = Form::of(chart).prepare().unwrap();
        let reads = form.reads();
        for shares in [[0.125, 0.5, 0.875], [0.3, 0.7, 0.2], [0.875, 0.125, 0.5]] {
            let columns = form.jacobian(&shares[..reads]).unwrap();
            for (k, column) in columns.iter().enumerate().take(reads) {
                let (low, high) = (shares[k] - step, shares[k] + step);
                let at = |share: f64| {
                    let mut moved = shares;
                    moved[k] = share;
                    form.lay(&moved[..reads]).unwrap().0
                };
                let (up, down) = (at(high), at(low));
                let plain = [0, 1, 2].map(|axis| (up[axis] - down[axis]) / (high - low));
                assert_eq!(*column, plain, "{chart:?} {shares:?} share {k}");
            }
        }
    }
}

/// The least and the greatest crossing of a form over an inner grid of
/// shares, a tenth clear of every end.
fn crossings(form: Form) -> [f64; 2] {
    let (form, reads) = (form.prepare().unwrap(), form.reads());
    let steps = [0.1, 0.3, 0.5, 0.7, 0.9];
    let mut span = [f64::INFINITY, 0.0_f64];
    for code in 0..steps.len().pow(reads as u32) {
        let shares = [0, 1, 2].map(|k| steps[code / steps.len().pow(k) % steps.len()]);
        let crossing = form.crossing(&shares).unwrap();
        span = [span[0].min(crossing), span[1].max(crossing)];
    }
    span
}

/// Every chart and every bend part way lays its shares along
/// perpendicular directions: it stretches along a share and never
/// shears one against another. Every motion of a route run at once
/// need not.
#[test]
fn every_chart_and_bend_crosses_its_shares_squarely() {
    let amounts = [0.25, 0.5, 0.75];
    let charts = Chart::ALL.into_iter().map(Form::of);
    let bends = Bend::ALL
        .into_iter()
        .flat_map(|bend| amounts.map(|amount| Form::of(bend.ends()[1]).bent(bend, amount)));
    for form in charts.chain(bends) {
        let [least, most] = crossings(form);
        assert!(
            least > 1.0 - 1e-6 && most < 1.0 + 1e-6,
            "{form:?}: {least} {most}"
        );
    }
    // Run at once, the motions of these routes shear: each rolls or
    // rings one way while it caps or fans the other.
    let mut leaning = Vec::new();
    for (n, from) in Chart::ALL.into_iter().enumerate() {
        for to in &Chart::ALL[..n] {
            let least = amounts
                .into_iter()
                .filter_map(|progress| straight(from, *to, progress))
                .map(|form| crossings(form)[0])
                .fold(1.0, f64::min);
            if least < 1.0 - 1e-6 {
                assert!(least < 0.83, "{from:?} to {to:?}: {least}");
                leaning.push((*to, from));
            }
        }
    }
    let (round, capped) = (
        [Chart::Circle, Chart::Cylinder, Chart::Torus],
        [Chart::Bowl, Chart::Sphere, Chart::Ball, Chart::Shadow],
    );
    let mut expected = Vec::from([(Chart::Torus, Chart::Disk)]);
    expected.extend(capped.iter().flat_map(|far| round.map(|near| (near, *far))));
    assert_eq!(leaning, expected);
}

/// Length along a direction is no part of the crossing; the angle
/// between two is all of it.
#[test]
fn crossing_reads_lean_and_not_length() {
    let (x, z) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    for k in [0.0_f64, 0.1, 0.5, 0.9] {
        // Two unit directions whose cosine is k have singular values
        // √(1 ± k); a third square to both adds a 1.
        let lean = [k, (1.0 - k * k).sqrt(), 0.0];
        let far = lean.map(|v| 1000.0 * v);
        for (directions, want) in [
            (&[x, lean][..], ((1.0 - k) / (1.0 + k)).powf(0.25)),
            (&[x, far][..], ((1.0 - k) / (1.0 + k)).powf(0.25)),
            (
                &[x, far, z][..],
                (1.0 - k).sqrt() / (1.0 - k * k).powf(1.0 / 6.0),
            ),
        ] {
            let crossing = crossing(directions);
            assert!((crossing - want).abs() < 1e-12, "{k}: {crossing} {want}");
        }
    }
    for size in [f64::MAX, f64::from_bits(1)] {
        assert!((crossing(&[[size, size, 0.], z]) - 1.).abs() < 1e-14);
    }
    assert_eq!(crossing(&[x]), 1.0);
    assert_eq!(crossing(&[x, [0.0; 3]]), 0.0);
    assert_eq!(crossing(&[x, x, z]), 0.0);
    assert_eq!(crossing(&[x; 4]), 0.0);
    assert_eq!(crossing(&[]), 0.0);
    // The sphere pinches toward its poles and still crosses squarely.
    let sphere = Form::of(Chart::Sphere);
    let near = [0.3, 0.0001];
    assert!(sphere.pinch(&near).unwrap() < 0.1);
    assert!((sphere.crossing(&near).unwrap() - 1.0).abs() < 1e-6);
}

#[test]
fn room_counts_resolved_directions_not_the_rank_of_a_mark() {
    let room = |form: Form, shares: &[f64], n: f64| {
        let d = form.reads();
        let axes = form.singular_values(shares).unwrap();
        let unit = (axes[..d].iter().product::<f64>() / n).powf(1.0 / d as f64);
        axes.map(|x| x / unit)
    };
    for (chart, middle, edge, expected) in [
        (Chart::Sphere, [0.3, 0.5, 0.0], [0.3, 0.0001, 0.0], 2),
        (Chart::Ball, [0.3, 0.5, 0.5], [0.3, 0.5, 0.0001], 3),
    ] {
        let form = Form::of(chart);
        let count = |s: &[f64]| {
            room(form, s, 64.0)
                .into_iter()
                .filter(|&x| x >= 1.0)
                .count()
        };
        assert_eq!(count(&middle), expected);
        assert_eq!(count(&edge), 1);
    }
    // Jacobians of F=x, (F,2+x), and (F,2+y), with input columns x,y.
    let rank = |cols: &[[f64; 3]]| {
        principal_stretches(cols)
            .into_iter()
            .filter(|&s| s > 0.0)
            .count()
    };
    let bare = [[1.0, 0.0, 0.0], [0.0; 3]];
    for (marked, ranks) in [
        ([[1.0, 1.0, 0.0], [0.0; 3]], [1, 1, 1]),
        ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], [1, 2, 1]),
    ] {
        assert_eq!([rank(&bare), rank(&marked), rank(&bare)], ranks);
    }
}

#[test]
fn two_clock_direction_counts_at_one_spacing() {
    let ball = Form::of(Chart::Ball).prepare().unwrap();
    let mut counts = [0, 0];
    for shares in crate::cover::crystal(32_768) {
        let [a, b, c] = ball.singular_values(&shares).unwrap();
        let unit = (a * b * c / 32_768.0).cbrt();
        counts[0] += usize::from(a >= 2.0 * unit);
        counts[1] += usize::from(c < unit);
    }
    assert_eq!(counts, [32_768, 3]);
}

#[test]
fn ball_longitude_room_counts_turns_shorter_than_a_spacing() {
    let ball = Form::of(Chart::Ball).prepare().unwrap();
    for (count, expected) in [(1024, 1), (4096, 2), (16384, 3), (32768, 3), (131072, 6)] {
        let s = (4.0 / (3.0 * PI.sqrt()) / count as f64).cbrt();
        let mut narrow = 0;
        for shares in crate::cover::crystal(count) {
            let [x, _, z] = ball.lay(&shares).unwrap().0;
            let room = 2.0 * PI * x.hypot(z) / s;
            if count == 1024 || count == 32768 {
                // The differenced longitude column measures a chord, not
                // the arc. Its share interval is clipped at the seam.
                let a = shares[0];
                let (low, high) = stencil(a);
                let angle = PI * (high - low);
                let column = ball.jacobian(&shares).unwrap()[0];
                let from_chord = norm(column) / s * angle / angle.sin();
                assert!(
                    (room - from_chord).abs() < 4e-9 * room,
                    "{count} {shares:?}: {room} {from_chord}"
                );
            }
            narrow += usize::from(room < 1.0);
        }
        assert_eq!(narrow, expected, "{count}");
    }
}
