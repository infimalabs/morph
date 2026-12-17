#[test]
fn cantor_radii_match_every_terminating_address_through_26_bits() {
    // Count in base four with digits 0 and 3. A carry over k
    // trailing threes adds 3·4^k and clears 4^k − 1.
    let mut numerator = 1_u64 << 52;
    for i in 0..1_u32 << 26 {
        if i != 0 {
            numerator += 2 * (1_u64 << (2 * i.trailing_zeros())) + 1;
        }
        let radius = cantor_radius(f64::from(i) / f64::from(1 << 26));
        assert_eq!((radius * (1_u64 << 52) as f64) as u64, numerator);
    }
}

#[test]
fn cantor_keeps_the_sphere_direction_and_rounds_at_the_gaps() {
    let step = 2.0_f64.powi(-27);
    for (share, expected) in [
        (0.0, 1.0),
        (step.next_down(), 1.0),
        (step, 1.0_f64.next_up()),
        (0.25, 1.1875),
        (0.5_f64.next_down(), 1.25),
        (0.5, 1.75),
        (1.0_f64.next_down(), 2.0),
        (1.0, 2.0),
    ] {
        for u in SHARES {
            for v in SHARES {
                let (point, radius) = cantor([u, v, share]).unwrap();
                assert_eq!(radius, expected);
                let [x, y, z] = layout(Chart::Sphere, [u, v, 0.0]).unwrap();
                let ray = [x, y - DISK / 2.0, z].map(|c| c * expected / (DISK / 2.0));
                assert!(distance(point, ray) < 1e-14);
            }
        }
    }
    for axis in 0..3 {
        for bad in [-f64::EPSILON, 1.0_f64.next_up(), f64::NAN, f64::INFINITY] {
            let mut shares = [0.5; 3];
            shares[axis] = bad;
            assert_eq!(cantor(shares), None);
        }
    }
}

fn at(bend: Bend, shares: [f64; 3], amount: f64) -> [f64; 3] {
    bend.place(&shares, amount).unwrap()
}

fn norm(u: [f64; 3]) -> f64 {
    distance(u, [0.0; 3])
}

/// The central-difference partial derivative in share `k`.
fn partial(bend: Bend, shares: [f64; 3], k: usize, amount: f64) -> [f64; 3] {
    let h = 1e-6;
    let (mut up, mut down) = (shares, shares);
    up[k] += h;
    down[k] -= h;
    let (p, q) = (at(bend, up, amount), at(bend, down, amount));
    [0, 1, 2].map(|axis| (p[axis] - q[axis]) / (2.0 * h))
}

fn cross(u: [f64; 3], v: [f64; 3]) -> [f64; 3] {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

/// The area the first two shares sweep per unit of each.
fn area(bend: Bend, shares: [f64; 3], amount: f64) -> f64 {
    let [u, v] = [0, 1].map(|k| partial(bend, shares, k, amount));
    norm(cross(u, v))
}

/// The volume the three shares sweep per unit of each.
fn volume(bend: Bend, shares: [f64; 3], amount: f64) -> f64 {
    let [u, v, w] = [0, 1, 2].map(|k| partial(bend, shares, k, amount));
    let swept: f64 = cross(u, v).iter().zip(w).map(|(a, b)| a * b).sum();
    swept.abs()
}

/// Each chart written out on its own; `None` for the torus, which the
/// test below checks by its axis circle.
fn layout(chart: Chart, [a, b, c]: [f64; 3]) -> Option<[f64; 3]> {
    let (x, y) = (2.0 * a - 1.0, 2.0 * b - 1.0);
    let r = 1.0 / PI;
    let (sin, cos) = (PI * x).sin_cos();
    let sphere = {
        let ring = DISK * (b - b * b).max(0.0).sqrt();
        [ring * sin, DISK * b, ring * cos]
    };
    Some(match chart {
        Chart::Line => [x, 0.0, 0.0],
        Chart::Circle => [r * sin, r * (1.0 - cos), 0.0],
        Chart::Square => [x, 0.0, y],
        Chart::Cylinder => [r * sin, r * (1.0 - cos), y],
        Chart::Torus => return None,
        Chart::Disk => [DISK * b.sqrt() * sin, 0.0, DISK * b.sqrt() * cos],
        Chart::Bowl => {
            // Half a sphere of radius DISK/√2: height is linear in area.
            let radius = DISK * FRAC_1_SQRT_2;
            let ring = radius * (2.0 * b - b * b).max(0.0).sqrt();
            [ring * sin, radius * b, ring * cos]
        }
        Chart::Sphere => sphere,
        Chart::Cube => [x, 1.0 - 2.0 * c, y],
        Chart::Shadow => return layout(Chart::Ball, [a, b, shadow(4.0, c)?]),
        Chart::Ball => {
            let (radius, center) = (c.cbrt(), DISK / 2.0);
            [
                radius * sphere[0],
                center + radius * (sphere[1] - center),
                radius * sphere[2],
            ]
        }
    })
}

#[test]
fn resting_charts_match_the_first_incident_bend_bit_for_bit() {
    for chart in Chart::ALL {
        let bend = Bend::ALL
            .into_iter()
            .find(|bend| bend.ends().contains(&chart))
            .unwrap();
        let end = if bend.ends()[0] == chart { 0.0 } else { 1.0 };
        let n = chart.reads();
        assert_eq!(chart.place(&[0.5; 3][..n - 1]), None);
        assert_eq!(chart.place(&[f64::NAN; 3]), None);
        for u in [0.0, 0.0_f64.next_up(), 0.31, 0.5, 1.0_f64.next_down(), 1.0] {
            for v in [0.0, 0.5, 1.0] {
                for w in [0.0, 0.4, 1.0] {
                    let mut shares = [u, v, w, f64::NAN];
                    let point = bend.place(&shares[..n], end).unwrap().map(f64::to_bits);
                    shares[n] = f64::NAN;
                    for input in [&shares[..n], &shares[..=n]] {
                        let got = chart.place(input).unwrap().map(f64::to_bits);
                        assert_eq!(got, point, "{chart:?} {input:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn each_bend_runs_between_its_charts_and_shared_charts_agree() {
    let r = 1.0 / PI;
    for a in SHARES {
        for b in SHARES {
            for c in [0.0, 0.4, 1.0] {
                for bend in Bend::ALL {
                    for (chart, amount) in bend.ends().into_iter().zip([0.0, 1.0]) {
                        // One layout per chart, whichever bend ends on it.
                        if let Some(expected) = layout(chart, [a, b, c]) {
                            let off = distance(at(bend, [a, b, c], amount), expected);
                            assert!(off < 1e-14, "{bend:?} {chart:?} {a} {b} {c} {off}");
                        }
                    }
                }
                // The torus ends a tube of radius 1/π about an axis
                // circle of radius 1/π.
                let (sin, cos) = (PI * (2.0 * b - 1.0)).sin_cos();
                let axis = [0.0, 2.0 * r - r * cos, r * sin];
                let torus = at(Bend::Torus, [a, b, c], 1.0);
                assert!((distance(torus, axis) - r).abs() < 1e-15, "{a} {b}");
            }
        }
    }
    // Each closed chart meets itself at its seam.
    for b in SHARES {
        for bend in [
            Bend::Roll,
            Bend::Tube,
            Bend::Fan,
            Bend::Cap,
            Bend::Cup,
            Bend::Close,
            Bend::Fill,
        ] {
            let seam = distance(at(bend, [0.0, b, 0.6], 1.0), at(bend, [1.0, b, 0.6], 1.0));
            assert!(seam < 1e-14, "{bend:?} {seam}");
        }
        let ends = [b, 0.0].map(|a| at(Bend::Torus, [a, 0.0, 0.0], 1.0));
        let starts = [b, 0.0].map(|a| at(Bend::Torus, [a, 1.0, 0.0], 1.0));
        assert!(distance(ends[0], starts[0]) < 1e-15 && distance(ends[1], starts[1]) < 1e-15);
    }
}

#[test]
fn bends_that_keep_dimension_hold_every_share_at_every_frame() {
    for amount in AMOUNTS {
        for a in [0.1, 0.35, 0.6, 0.9] {
            for b in [0.2, 0.5, 0.9] {
                let shares = [a, b, 0.4];
                let along = partial(Bend::Roll, shares, 0, amount);
                assert!((norm(along) - 2.0).abs() < 1e-6);
                assert_eq!(partial(Bend::Roll, shares, 1, amount), [0.0; 3]);
                for bend in [Bend::Tube, Bend::Fan, Bend::Cap, Bend::Cup, Bend::Close] {
                    let held = area(bend, shares, amount);
                    assert!(
                        (held - 4.0).abs() < 1e-5,
                        "{bend:?} {held} at {amount} {a} {b}"
                    );
                    assert_eq!(bend.stretch(&shares, amount), Some(1.0));
                }
            }
        }
    }
}

#[test]
fn the_fan_shrinks_its_inner_edge_and_trades_across_for_outward() {
    for amount in AMOUNTS {
        // The inner edge has length 2(1 − amount) about a midpoint on
        // the axis: at −1 on the square, at the center on the disk.
        let inner = partial(Bend::Fan, [0.3, 0.0, 0.0], 0, amount);
        assert!(
            (norm(inner) - 2.0 * (1.0 - amount)).abs() < 1e-6,
            "{amount}"
        );
        let middle = at(Bend::Fan, [0.5, 0.0, 0.0], amount);
        assert!(middle[0].abs() < 1e-15 && middle[1] == 0.0, "{middle:?}");
        if amount == 0.0 || amount == 1.0 {
            assert!(distance(middle, [0.0, 0.0, amount - 1.0]) < 1e-15);
        }
        // Across and outward stay at right angles, so area 4 is the
        // product of their lengths.
        for b in [0.2, 0.7] {
            let [across, out] = [0, 1].map(|k| partial(Bend::Fan, [0.3, b, 0.0], k, amount));
            let dot: f64 = across.iter().zip(out).map(|(p, q)| p * q).sum();
            assert!(dot.abs() < 1e-5, "{dot}");
            assert!((norm(across) * norm(out) - 4.0).abs() < 1e-5);
        }
    }
}

#[test]
fn the_fan_keeps_its_centroid_at_the_origin() {
    // A three-point Gauss rule on equal panels. The area share is the
    // square of the variable integrated, which smooths the square root
    // of the radius at the center.
    let node = 0.15f64.sqrt();
    let rule = [(0.5 - node, 5.0), (0.5, 8.0), (0.5 + node, 5.0)];
    let panels = 40.0;
    let points: [(f64, f64); 120] = core::array::from_fn(|n| {
        let (x, w) = rule[n % 3];
        ((x + (n / 3) as f64) / panels, w / 18.0 / panels)
    });
    for amount in [0.0, 0.05, 0.3, 0.5, 0.7, 0.95, 1.0] {
        let mut centroid = [0.0; 3];
        for &(a, weight) in &points {
            for &(root, density) in &points {
                let placed = at(Bend::Fan, [a, root * root, 0.0], amount);
                for (sum, x) in centroid.iter_mut().zip(placed) {
                    *sum += weight * density * 2.0 * root * x;
                }
            }
        }
        assert!(norm(centroid) < 1e-9, "{amount} {centroid:?}");
    }
}

#[test]
fn a_fan_vanishing_at_a_fixed_cap_ratio_does_not_return_to_the_square() {
    // Straight in the amounts from a square or cube toward a bowl or a
    // sphere, `cap / fan` stays at the target's cap, `q`. The frame then
    // tends to the flat one narrowed across by `k` and lengthened
    // outward from its inner edge by `1/k`, within the order of the fan.
    let t = 1e-9;
    for (base, slab) in [(Chart::Square, 0.0), (Chart::Cube, 1.0)] {
        for (q, furthest) in [(BOWL, 0.045_675_442), (1.0, 0.093_902_595)] {
            let k = (1.0 - q * q / (4.0 * PI)).sqrt();
            let leaving = |cap: f64| {
                Form::of(base)
                    .bent(Bend::Fan, t)
                    .bent(Bend::Cap, cap)
                    .bent(Bend::Slab, slab * (1.0 - t))
            };
            let (held, eased) = (leaving(q * t), leaving(q * t * t));
            let mut jump = 0.0f64;
            for shares in SHARES
                .iter()
                .flat_map(|&u| SHARES.iter().map(move |&v| (u, v)))
                .flat_map(|(u, v)| SHARES.iter().map(move |&w| [u, v, w]))
            {
                let flat = Form::of(base).place(&shares).unwrap();
                let placed = held.place(&shares).unwrap();
                let limit = [flat[0] * k, flat[1], (flat[2] + 1.0) / k - 1.0];
                assert!(distance(placed, limit) < 1e-7, "{base:?} {q} {shares:?}");
                jump = jump.max(distance(placed, flat));
                // With the ratio itself vanishing the frame does return.
                let placed = eased.place(&shares).unwrap();
                assert!(distance(placed, flat) < 1e-7, "{base:?} {q} {shares:?}");
            }
            // The far corners of the inner edge's opposite side move
            // furthest, by the hypotenuse of `1 − k` and `2/k − 2`.
            assert!((jump - furthest).abs() < 1e-7, "{base:?} {q} {jump}");
            assert!((furthest - (1.0 - k).hypot(2.0 / k - 2.0)).abs() < 1e-9);
        }
    }
}

#[test]
fn bends_that_raise_dimension_fill_their_stated_fraction_evenly() {
    let ball = PI / 6.0 * DISK.powi(3);
    // At this thickness 1 - amount rounds to 1, but the occupied
    // fraction rounds to three times the thickness, not zero.
    let thin = f64::EPSILON / 4.0;
    assert_eq!(Bend::Fill.stretch(&[0.5; 3], thin), Some(3.0 * thin));
    for amount in AMOUNTS {
        for a in [0.1, 0.35, 0.6, 0.9] {
            for b in [0.2, 0.5, 0.9] {
                for c in [0.15, 0.5, 0.85] {
                    let shares = [a, b, c];
                    for bend in [Bend::Sheet, Bend::Coil] {
                        let filled = area(bend, shares, amount) / 4.0;
                        assert!((filled - amount).abs() < 1e-6, "{bend:?} {filled}");
                        assert_eq!(bend.stretch(&shares, amount), Some(amount));
                    }
                    let slab = volume(Bend::Slab, shares, amount) / 8.0;
                    assert!((slab - amount).abs() < 1e-6, "{slab}");
                    assert_eq!(Bend::Slab.stretch(&shares, amount), Some(amount));
                    // The same volume per share at every point of a shell.
                    let fill = volume(Bend::Fill, shares, amount) / ball;
                    let stated = Bend::Fill.stretch(&shares, amount).unwrap();
                    assert!((fill - stated).abs() < 1e-5, "{fill} {stated} at {amount}");
                    assert!((stated - (1.0 - (1.0 - amount).powi(3))).abs() < 1e-15);
                }
            }
        }
    }
}

#[test]
fn the_closed_sphere_reads_as_the_ball_read_of_its_cylinder() {
    // On the sphere a point at area share d ≤ ½ lies on the coaxial
    // cylinder whose skin share, both caps, is 2d.
    let radius = DISK / 2.0;
    for d in [0.05, 0.2, 0.35, 0.5] {
        let [x, _, z] = at(Bend::Cap, [0.3, d, 0.0], 1.0);
        let disk = ((x * x + z * z) / (radius * radius)).min(1.0);
        let read = BallRead::from_disk(disk).unwrap();
        assert!((read.skin - 2.0 * d).abs() < 1e-12, "{} {d}", read.skin);
    }
}

#[test]
fn the_bowl_is_half_its_sphere_and_its_bends_are_the_cap_in_two_parts() {
    // The rim stands at the height of the center, a full radius out.
    let radius = DISK * FRAC_1_SQRT_2;
    for a in SHARES {
        let [x, y, z] = Chart::Bowl.place(&[a, 1.0]).unwrap();
        assert!((y - radius).abs() < 1e-15 && (x.hypot(z) - radius).abs() < 1e-15);
    }
    assert_eq!(Chart::Bowl.place(&[0.3, 0.0]), Some([0.0; 3]));
    // Every frame of the two parts is a frame of the cap.
    for step in 0..=20 {
        let amount = f64::from(step) / 20.0;
        for a in SHARES {
            for b in SHARES {
                let shares = [a, b];
                let cup = Bend::Cap.place(&shares, amount * BOWL);
                assert_eq!(Bend::Cup.place(&shares, amount), cup);
                let close = Bend::Cap.place(&shares, BOWL + amount * (1.0 - BOWL));
                assert_eq!(Bend::Close.place(&shares, amount), close);
            }
        }
    }
    assert_eq!(
        Form::of(Chart::Bowl),
        Form::of(Chart::Disk).bent(Bend::Cap, BOWL)
    );
}

/// The tube angle on `[−π, π]` with `φ + eccentricity · sin φ = mean`,
/// by bisection down to neighbouring floats: the left side rises for an
/// eccentricity up to 1. The ends solve it exactly; near them at
/// eccentricity 1 the root moves by the cube root of a rounding error.
fn kepler(eccentricity: f64, mean: f64) -> f64 {
    if mean.abs() == PI {
        return mean;
    }
    let (mut low, mut high) = (-PI, PI);
    loop {
        let mid = f64::midpoint(low, high);
        if mid <= low || mid >= high {
            return mid;
        }
        if eccentricity.mul_add(mid.sin(), mid) < mean {
            low = mid;
        } else {
            high = mid;
        }
    }
}

#[test]
fn the_torus_holds_area_by_laying_its_tube_by_keplers_equation() {
    for amount in AMOUNTS {
        for k in 0..400 {
            let a = (f64::from(k) + 0.5) / 400.0;
            assert_eq!(Bend::Torus.stretch(&[a, 0.4], amount), Some(1.0));
            if (0.05..0.95).contains(&a) && k % 40 == 0 {
                let held = area(Bend::Torus, [a, 0.4, 0.0], amount);
                assert!((held - 4.0).abs() < 1e-5, "{amount} {a} {held}");
            }
        }
    }
    // The horn is laid out by area, not by tube angle: the share 3/4
    // sits where φ + sin φ = π/2, short of the quarter turn.
    let [x, y, _] = Chart::Torus.place(&[0.75, 0.5]).unwrap();
    let phi = x.atan2(1.0 / PI - y);
    assert!(
        (phi + phi.sin() - PI / 2.0).abs() < 1e-14 && phi < 0.84,
        "{phi}"
    );
    // Every share is held even where the horn closes to a point.
    assert_eq!(Bend::Torus.stretch(&[0.0, 0.4], 1.0), Some(1.0));
    // The relabelling follows only the roll and the ring, so a route
    // leaving the torus does not jump as the slab starts to move; off
    // the sheet, the horn's inner circle stretches without bound.
    let thick = Chart::Torus.route(Chart::Cube);
    for shares in [[0.1, 0.3, 0.5], [0.75, 0.5, 0.2]] {
        let near = thick.together(1e-9).unwrap().place(&shares).unwrap();
        let gap = distance(near, Chart::Torus.place(&shares).unwrap());
        assert!(gap < 1e-8, "{shares:?} {gap}");
    }
    let slab = Form::of(Chart::Torus).bent(Bend::Slab, 0.5);
    assert!(slab.stretch(&[0.0, 0.5, 0.2]).unwrap() > 1e12);
}

#[test]
fn the_horn_resolves_small_shares_on_both_sides_of_its_seam() {
    for u in [
        0.0,
        2.0_f64.powi(-600),
        2.0_f64.powi(-56),
        1.0_f64.next_down(),
        1.0,
    ] {
        let [x, _, _] = Chart::Torus.place(&[u, 0.5]).unwrap();
        // Invert δ − sin δ = 2π min(u,1−u) as a series:
        // δ = d + d³/60 + O(d⁵), with d < 2e-5 at these shares.
        let d = (12.0 * PI * u.min(1.0 - u)).cbrt();
        let delta = d * (1.0 + d * d / 60.0);
        let expected = (delta.sin() / PI).copysign(u - 0.5);
        assert!(
            (x - expected).abs() <= 1e-12 * expected.abs(),
            "{u:e} {x:e} {expected:e}"
        );
    }
}

#[test]
fn a_bend_needs_enough_shares_for_both_ends_in_either_direction() {
    let shares = [0.3, 0.6, 0.8];
    for bend in Bend::ALL {
        let [a, b] = bend.ends();
        let n = a.reads().max(b.reads());
        let short = &shares[..n - 1];
        for (chart, other, amount) in [(a, b, 0.0), (b, a, 1.0)] {
            let point = chart.place(&shares[..chart.reads()]).unwrap();
            assert_eq!(bend.place(short, amount), None, "{bend:?} at {chart:?}");
            assert_eq!(bend.stretch(short, amount), None);
            let placed = bend.place(&shares[..n], amount).unwrap();
            assert!(distance(placed, point) < 1e-14, "{bend:?} at {chart:?}");
            for (route, t) in [(chart.route(other), 0.0), (other.route(chart), 1.0)] {
                assert_eq!(route.place(short, t), None);
                assert_eq!(route.place(&shares[..n], t), Some(placed));
            }
        }
    }
}

#[test]
fn missing_and_out_of_range_shares_and_amounts_are_refused() {
    for bend in Bend::ALL {
        let reads = bend.reads();
        let shares = [0.5; 3];
        // A bend cannot lay out a share its points do not have.
        assert_eq!(bend.place(&shares[..reads - 1], 0.5), None);
        assert_eq!(bend.stretch(&shares[..reads - 1], 0.5), None);
        assert!(bend.place(&shares[..reads], 0.5).is_some());
        for bad in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
            for k in 0..reads {
                let mut broken = shares;
                broken[k] = bad;
                assert_eq!(bend.place(&broken, 0.5), None);
            }
            assert_eq!(bend.place(&shares, bad), None);
            assert_eq!(bend.stretch(&shares, bad), None);
        }
    }
}

#[test]
fn every_pair_of_charts_has_a_shortest_route_that_joins_end_to_end() {
    // Shortest leg counts found on their own, by relaxing every bend.
    let mut steps = [[usize::MAX / 2; Chart::ALL.len()]; Chart::ALL.len()];
    for chart in Chart::ALL {
        steps[chart as usize][chart as usize] = 0;
    }
    for _ in Chart::ALL {
        for bend in Bend::ALL {
            let [a, b] = bend.ends().map(|chart| chart as usize);
            for row in &mut steps {
                row[a] = row[a].min(row[b] + 1);
                row[b] = row[b].min(row[a] + 1);
            }
        }
    }
    let shares = [0.3, 0.6, 0.8];
    for from in Chart::ALL {
        for to in Chart::ALL {
            let route = from.route(to);
            let legs = route.legs();
            assert_eq!(
                legs.len(),
                steps[from as usize][to as usize],
                "{from:?} {to:?}"
            );
            let mut chart = from;
            for (index, leg) in legs.iter().enumerate() {
                assert_eq!(leg.ends()[0], chart);
                // Each leg starts where the chart it leaves lays the point.
                let start = route.place(&shares, index as f64 / legs.len() as f64);
                let laid = chart.place(&shares).unwrap();
                assert!(
                    distance(start.unwrap(), laid) < 1e-14,
                    "{from:?} {to:?} {index}"
                );
                chart = leg.ends()[1];
            }
            assert_eq!((route.from(), chart), (from, to));
            assert!(
                distance(
                    route.place(&shares, 1.0).unwrap(),
                    to.place(&shares).unwrap()
                ) < 1e-14
            );
            // A route reads what its highest chart does and refuses less.
            let reads = legs.iter().map(|leg| leg.ends()[1].reads());
            assert_eq!(route.reads(), reads.fold(from.reads(), usize::max));
            assert_eq!(route.place(&shares[..route.reads() - 1], 0.0), None);
            assert_eq!(route.place(&shares, 1.5), None);
        }
    }
    // The disk reaches the ball through the sphere, the line the torus
    // through the circle and the cylinder.
    let runs = |from: Chart, to: Chart, bends: &[Bend]| {
        let route = from.route(to);
        route
            .legs()
            .iter()
            .map(|leg| leg.bend)
            .eq(bends.iter().copied())
    };
    assert!(runs(Chart::Disk, Chart::Ball, &[Bend::Cap, Bend::Fill]));
    assert!(runs(
        Chart::Line,
        Chart::Torus,
        &[Bend::Roll, Bend::Coil, Bend::Torus]
    ));
    assert!(runs(Chart::Sphere, Chart::Square, &[Bend::Cap, Bend::Fan]));
    // The bowl stands between the disk and the sphere, and the cap
    // still crosses in one leg.
    assert!(runs(Chart::Disk, Chart::Sphere, &[Bend::Cap]));
    assert!(runs(Chart::Square, Chart::Bowl, &[Bend::Fan, Bend::Cup]));
    assert!(runs(Chart::Bowl, Chart::Ball, &[Bend::Close, Bend::Fill]));
    assert!(runs(Chart::Sphere, Chart::Bowl, &[Bend::Close]));
    let back = Chart::Sphere.route(Chart::Square);
    assert!(back.legs().iter().all(|leg| leg.back));
    assert_eq!(back.at(0.25), Some((0, 0.5)));
}

/// The unit disk lifted through caps of area π, as the cap bend was
/// first written.
fn cap(across: f64, area: f64, amount: f64) -> [f64; 3] {
    let radius = (area - area * area * amount * amount).max(0.0).sqrt();
    let (sin, cos) = (PI * across).sin_cos();
    [radius * sin, area * amount, radius * cos]
}

/// Each bend written out on its own, with no form.
fn alone(bend: Bend, [first, second, third]: [f64; 3], amount: f64) -> [f64; 3] {
    let (across, up) = (2.0 * first - 1.0, 2.0 * second - 1.0);
    match bend {
        Bend::Roll => {
            let [x, y] = arc(across, PI * amount);
            [x, y, 0.0]
        }
        Bend::Sheet => [across, 0.0, amount * up],
        Bend::Coil => {
            let [x, y] = arc(across, PI);
            [x, y, amount * up]
        }
        Bend::Tube => {
            let [x, y] = arc(across, PI * amount);
            [x, y, up]
        }
        // The tube angle is laid by Kepler's equation.
        Bend::Torus => {
            let radius = 1.0 / PI;
            let [x, y] = arc(kepler(amount, PI * across) / PI, PI);
            let lift = y - radius;
            let [along, toward] = arc(up, PI * amount);
            let (sin, cos) = (PI * amount * up).sin_cos();
            [x, radius + lift * cos + toward, along - lift * sin]
        }
        Bend::Fan => {
            let k = PI * amount;
            let inner = 1.0 - amount;
            let radius = (4.0 * second * k + inner * inner).sqrt();
            let out = if radius + inner > 0.0 {
                4.0 * second / (radius + inner)
            } else {
                0.0
            };
            let half = k * across / 2.0;
            // The sector's centroid lies 2 sin k (R³ − r³)/(3k(R² − r²))
            // beyond its center, which lies r beyond the inner edge's
            // midpoint; the fan moves it to the origin.
            let centroid = if amount > 0.0 && amount < 1.0 {
                let r = inner / k;
                let big = (r * r + 4.0 / k).sqrt();
                2.0 * k.sin() * (big.powi(3) - r.powi(3)) / (3.0 * k * (big * big - r * r))
                    - r
                    - inner
            } else {
                0.0
            };
            [
                radius * across * sinc(k * across),
                0.0,
                out - inner - radius * across * half.sin() * sinc(half) - centroid,
            ]
        }
        Bend::Cap => cap(across, second, amount).map(|x| DISK * x),
        Bend::Cup => cap(across, second, amount * BOWL).map(|x| DISK * x),
        Bend::Close => cap(across, second, BOWL + amount * (1.0 - BOWL)).map(|x| DISK * x),
        Bend::Project => {
            let d = 1.0 + 3.0 * amount;
            let volume = if d == 1.0 {
                1.0
            } else {
                shadow(d, third).unwrap()
            };
            alone(Bend::Fill, [first, second, volume], 1.0)
        }
        Bend::Shadow => alone(
            Bend::Fill,
            [first, second, shadow(3.0 + amount, third).unwrap()],
            1.0,
        ),
        Bend::Slab => [across, amount * (1.0 - 2.0 * third), up],
        Bend::Fill => {
            let hole = (1.0 - amount).powi(3);
            let radius = (third * (1.0 - hole) + hole).cbrt();
            let [x, y, z] = cap(across, second, 1.0);
            [
                DISK * radius * x,
                DISK * (radius * (y - 0.5) + 0.5),
                DISK * radius * z,
            ]
        }
    }
}

#[test]
fn one_motion_from_a_chart_is_its_bend_alone() {
    for bend in Bend::ALL {
        for step in 0..=20 {
            let amount = f64::from(step) / 20.0;
            let form = Form::of(bend.ends()[0]).bent(bend, amount);
            for a in SHARES {
                for b in SHARES {
                    for c in SHARES {
                        let shares = [a, b, c];
                        let (placed, stretch) = form.lay(&shares).unwrap();
                        let gap = distance(placed, alone(bend, shares, amount));
                        assert!(gap < 1e-14, "{bend:?} {amount} {shares:?} {gap}");
                        assert_eq!(bend.place(&shares, amount), Some(placed));
                        if !matches!(bend, Bend::Shadow | Bend::Project) {
                            assert!((stretch - 1.0).abs() < 1e-14, "{bend:?} {stretch}");
                        }
                    }
                }
            }
        }
    }
}
