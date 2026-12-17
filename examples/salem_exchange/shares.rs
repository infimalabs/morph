#[path = "discrepancy.rs"]
mod discrepancy;
#[path = "share_readout.rs"]
mod readout;

use morph::experimental::arc::warped_fraction;
use std::f64::consts::{PI, TAU};

// Baseline material arcs, in turns. Boundaries move together; the labels don't.
const ARCS: [(f64, f64); 3] = [(0.0, 0.5), (0.5, 1.0 / 3.0), (5.0 / 6.0, 1.0 / 6.0)];

fn shares(a: f64, phase: f64) -> [f64; 3] {
    ARCS.map(|(start, width)| warped_fraction(a, phase + start, width).unwrap())
}

fn advance(phase: f64, step: f64) -> f64 {
    (phase + step).rem_euclid(1.0)
}

fn limits(k: f64, width: f64) -> (f64, f64) {
    let t = (0.5 * PI * width).tan();
    ((t / k).atan() * 2.0 / PI, (t * k).atan() * 2.0 / PI)
}

pub(super) fn print() {
    let (scale, angle) = super::shared_quartic();
    let a = (scale - 1.0) / (scale + 1.0);
    let step = angle / TAU;
    let mut sum = [0.0; 3];
    let mut low = [1.0_f64; 3];
    let mut high = [0.0_f64; 3];
    println!("One divisible budget; baseline A:B:C = 1/2:1/3:1/6. No renormalization.");
    println!("tick        A        B        C");
    let ticks = 512;
    let mut phase = 0.0;
    for n in 0..ticks {
        let w = shares(a, phase);
        phase = advance(phase, step);
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-14);
        for i in 0..3 {
            sum[i] += w[i];
            low[i] = low[i].min(w[i]);
            high[i] = high[i].max(w[i]);
        }
        if n < 4 {
            println!("{n:4}   {:6.4}   {:6.4}   {:6.4}", w[0], w[1], w[2]);
        }
    }
    println!("label   exact-real range (rounded)   sampled mean, {ticks} ticks");
    for (i, ((_, width), label)) in ARCS.into_iter().zip(['A', 'B', 'C']).enumerate() {
        let (min, max) = limits(scale, width);
        let centered = |axis| warped_fraction(a, axis - width / 2.0, width).unwrap();
        assert!((centered(0.0) - min).abs() < 1e-14 && (centered(0.5) - max).abs() < 1e-14);
        assert!((min - 1e-14..min + 0.001).contains(&low[i]));
        assert!((max - 0.001..=max + 1e-14).contains(&high[i]));
        println!(
            "{label}       [{min:.4}, {max:.4}]               {:.4}",
            sum[i] / f64::from(ticks)
        );
    }
    let start = shares(a, 0.0);
    let moved = shares(a, step);
    assert!(moved[0] > start[0] && moved.iter().zip(start).any(|(new, old)| *new < old));
    assert_eq!(shares(0.0, step), ARCS.map(|(_, width)| width));
    let back = advance(advance(0.25, step), -step);
    assert!(
        shares(a, back)
            .iter()
            .zip(shares(a, 0.25))
            .all(|(x, y)| (x - y).abs() < 1e-14)
    );
    assert_eq!(shares(a, advance(step, 0.0)), moved);
    let quarter = advance(0.0, 0.25);
    assert_ne!(shares(a, quarter), start);
    assert_eq!(
        shares(a, (1..4).fold(quarter, |p, _| advance(p, 0.25))),
        start
    );
    println!("Hold freezes the phase; no warp fixes the shares; a quarter-turn returns in four.");
    super_clocks(a);
    discrepancy::print(scale, a, angle);
    readout::print();
}

fn super_clocks(a: f64) {
    use morph::cubic::{CubicStep, Orientation};
    println!(
        "Same budget warp, different clock:  gain   inverse    raw radius    turn/tick   block ceiling at warp 1/20"
    );
    for (name, p) in [("supergolden", 1), ("supersilver", 2)] {
        let scale = |orientation| {
            CubicStep::new(-f64::from(p), orientation)
                .unwrap()
                .scale()
                .factor()
                .unwrap()
        };
        let r = scale(Orientation::Reciprocal);
        let inverse = scale(Orientation::Forward);
        let radius = 1.0 / r.sqrt();
        let turn = (-0.5 * radius / r).acos() / TAU;
        assert!((r * inverse - 1.0).abs() < 1e-14);
        let phase = advance(0.0, turn);
        assert!(shares(a, phase)[0] > shares(a, 0.0)[0]);
        assert_eq!(shares(a, advance(phase, -turn)), shares(a, 0.0));
        // On integer histories no square root, angle extraction or tolerance is needed.
        let enter = [2_i64, -1, 3];
        let after = (0..24).fold(enter, |[x, y, z], _| [y, z, x + i64::from(p) * z]);
        let before = (0..24).fold(after, |[x, y, z], _| [z - i64::from(p) * y, x, y]);
        assert_ne!(after, enter);
        assert_eq!(before, enter);
        let ceiling = discrepancy::super_clock(r, turn);
        println!(
            "{name:>32}  {r:.4}   {inverse:.4}       {radius:.4}      ±{turn:.5}    {ceiling:.6}"
        );
    }
}
