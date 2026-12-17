use super::*;

#[test]
fn station_towers_settle_inside_narrow_enclosures() {
    for (name, value) in [
        ("plastic", 1.5434426710),
        ("1/plastic", 0.7988146487),
        ("1/supergolden", 0.7505820539),
        ("1/golden", 0.7104392872),
    ] {
        let settled = settle(&[get(name)]).expect(name);
        let y = settled.phases[0];
        assert!(y.width() < 1e-12, "{name}: width {}", y.width());
        assert!((y.mid() - value).abs() < 1e-10, "{name}: {}", y.mid());
    }
}

#[test]
fn escape_heights_are_certified() {
    assert!(settle(&[get("supergolden")]).is_none());
    assert_eq!(escape(&[get("supergolden")], 200), Some(21));
    assert_eq!(escape(&[get("golden")], 200), Some(7));
    assert!(settle(&[get("plastic"), get("golden")]).is_none());
    assert!(escape(&[get("plastic"), get("golden")], 1000).is_some());
}

#[test]
fn alternating_cycles_settle_with_log_product_inside_one() {
    for names in [
        ["plastic", "supergolden"],
        ["golden", "1/golden"],
        ["supergolden", "1/supergolden"],
        ["1/plastic", "golden"],
    ] {
        let settled = settle(&names.map(get)).expect(names[0]);
        let p = settled.log_product;
        assert!(-1.0 < p.lo && p.hi < 1.0, "{names:?}: {p:?}");
    }
}

/// The multiplier law against an independent finite difference of one lap.
#[test]
fn log_product_is_the_lap_derivative() {
    for names in [["plastic", "supergolden"], ["golden", "1/golden"]] {
        let bases = names.map(get);
        let settled = settle(&bases).unwrap();
        let y = settled.phases.last().unwrap().mid();
        let g = |y: f64| bases.iter().fold(y, |y, b| b.value.mid().powf(y));
        let h = 1e-6;
        let slope = (g(y + h) - g(y - h)) / (2.0 * h);
        assert!(
            (slope - settled.log_product.mid()).abs() < 1e-8,
            "{names:?}"
        );
    }
}

#[test]
fn plastic_partner_threshold_separates_supergolden_from_golden() {
    let (b, y, z) = partner_threshold(get("plastic"));
    assert!(1.6051 < b.lo && b.hi < 1.6052, "{b:?}");
    assert!(get("supergolden").value.hi < b.lo);
    assert!(b.hi < get("golden").value.lo);
    // The fold itself: the 2-cycle exists and ln y · ln z = 1.
    let fold = y.ln().mul(z.ln());
    assert!((fold.mid() - 1.0).abs() < 1e-9, "{fold:?}");
}

#[test]
fn linger_height_reads_the_square_root_of_the_distance_past_the_fold() {
    let b = fold() + 1e-8;
    let eps = b - fold();
    let product = linger(b) as f64 * eps.sqrt();
    assert!((product - linger_constant()).abs() < 0.002, "{product}");
}

#[test]
fn salem_rung_towers_climb_to_plastics() {
    let plastic = settle(&[get("plastic")]).unwrap().phases[0];
    let ladder = salem_ladder();
    // E10 is Lehmer's polynomial.
    assert!(1.176280 < ladder[0].1.lo && ladder[0].1.hi < 1.176282);
    for pair in ladder.windows(2) {
        assert!(pair[0].2.hi < pair[1].2.lo, "E{}", pair[1].0);
    }
    assert!(ladder[20].2.hi < plastic.lo);
    let gap = |tower: Iv| plastic.add(tower.mul(Iv::point(-1.0)));
    let ratio = gap(ladder[20].2).mul(gap(ladder[19].2).recip());
    let target = get("plastic").value.recip();
    assert!(
        ratio.hi < target.lo + 0.01 && ratio.lo > target.hi - 0.01,
        "{ratio:?}"
    );
}

#[test]
fn tree_towers_stop_settling_between_narayana_rungs_eight_and_nine() {
    let edge = fold_iv();
    let theta3 = bracket(|x| eval(&THETA3, x), 1.4, 1.45);
    assert!(theta3.hi < edge.lo && edge.hi < get("supergolden").value.lo);
    let [r8, r9] = [8, 9].map(|r| star_stretch(&NARAYANA_ARMS, r));
    assert!(r8.hi < edge.lo && edge.hi < r9.lo);
    assert!(settle(&[rung(r8)]).is_some());
    assert!(escape(&[rung(r9)], 1000).is_some());
}

#[test]
fn every_short_station_cycle_is_classified() {
    let counts: Vec<(usize, usize, usize)> = (2..=5)
        .map(|n| {
            let s = sweep(n);
            assert_eq!(s.unclassified, 0, "length {n}");
            assert_eq!(s.reciprocal_escapes, 0, "length {n}");
            (s.cycles, s.settled, s.escaped.len())
        })
        .collect();
    assert_eq!(
        counts,
        [(15, 13, 2), (70, 65, 5), (315, 304, 11), (1554, 1525, 29)]
    );
}

#[test]
fn one_plastic_carries_six_supergoldens_and_goldens_cost_more() {
    let [supergolden, golden] = ["supergolden", "golden"].map(get);
    assert!(settle(&budget_word(1, supergolden, 6)).is_some());
    assert!(escape(&budget_word(1, supergolden, 7), 1000).is_some());
    for (k, m, last_height) in [(1, 2, 45), (2, 3, 31), (3, 5, 71), (4, 10, 65)] {
        let (crossings, _) = least_plastics(golden, k);
        assert_eq!(crossings.len(), m, "φ^{k}");
        assert_eq!(crossings[0], 7, "no plastic: the pure golden tower");
        assert_eq!(crossings[m - 1], last_height);
    }
    let plastic = get("plastic");
    let interleaved = [plastic, plastic, golden].repeat(4);
    assert!(settle(&interleaved).is_some());
    assert!(escape(&budget_word(8, golden, 4), 1000).is_some());
}
