//! Two independently delayed outlets. A split chosen now cannot reroute earlier flow.
use morph::{
    cubic::{CubicStep, Orientation},
    split,
};

const DWELL: usize = 8;
const ACTIVE: usize = 3 * DWELL;
const TICKS: usize = ACTIVE + 5; // longest path, including the final arrival

fn input(t: usize, surge: bool) -> f64 {
    if t >= ACTIVE {
        0.0
    } else if surge && (DWELL..2 * DWELL).contains(&t) {
        1.25
    } else {
        1.0
    }
}

fn check(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} != {b}");
}

fn trace(name: &str, normal: f64, high: f64, delay: [usize; 2], surge: bool) {
    let mut due = [0.0; TICKS];
    let mut injected = 0.0;
    let mut delivered = 0.0;
    for t in 0..TICKS {
        let amount = input(t, surge);
        let share = if amount > 1.0 { high } else { normal };
        if amount > 0.0 {
            let first = amount * share;
            due[t + delay[0]] += first;
            due[t + delay[1]] += amount - first;
        }
        injected += amount;
        delivered += due[t];
        // Independent ledger: sum past dispatches to each branch that have not arrived yet.
        let mut flight = 0.0;
        for (i, &d) in delay.iter().enumerate() {
            for departure in (t + 1).saturating_sub(d)..=t {
                let batch = input(departure, surge);
                let s = if batch > 1.0 { high } else { normal };
                flight += batch * if i == 0 { s } else { 1.0 - s };
            }
        }
        check(injected, delivered + flight);
        if delay[0] == delay[1] {
            check(
                due[t],
                t.checked_sub(delay[0]).map_or(0.0, |k| input(k, surge)),
            );
        }
    }
    check(injected, delivered);
    let up = &due[DWELL..2 * DWELL];
    let down = &due[2 * DWELL..ACTIVE];
    check(due[DWELL - 1], 1.0);
    check(up[DWELL - 1], input(2 * DWELL - 1, surge));
    check(down[DWELL - 1], 1.0);
    println!(
        "{name:27} {:2}/{:<2} {:8.6} {:8.6} {:4} {:4} {delivered:.2}",
        delay[0],
        delay[1],
        up.iter().copied().fold(0.0, f64::max),
        down.iter().copied().fold(f64::INFINITY, f64::min),
        up.iter().filter(|&&y| y > 1.25 + 1e-12).count(),
        down.iter().filter(|&&y| y < 1.0 - 1e-12).count()
    );
}

fn main() {
    let rho = CubicStep::new(1.0, Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    let cut = |a: i32, b: i32| {
        let [s, t] = split::shares(split::from_weights(rho.powi(-a), rho.powi(-b)).unwrap());
        check(s, rho.powi(-a));
        check(t, rho.powi(-b));
        s
    };
    let narrow = cut(2, 3);
    let wide = cut(1, 5);
    check(wide - narrow, rho.powi(-6));
    for (name, s) in [("(2,3)", narrow), ("(1,5)", wide)] {
        println!(
            "unit {name}: A={s:.6} B={:.6} A-B={:.6}; A-2B={:.6}",
            1.0 - s,
            2.0 * s - 1.0,
            3.0 * s - 2.0
        );
    }
    println!(
        "synthetic 8 ticks each: 1 -> 1.25 -> 1, then drain; one unit per tick in steady control"
    );
    println!("split choice                 lags  peak up  min back   >1.25 <1  received");
    trace("steady, near-balanced", narrow, narrow, [2, 3], false);
    for delay in [[2, 3], [1, 5]] {
        trace("fixed (2,3) split", narrow, narrow, delay, true);
        trace("fixed (1,5) split", wide, wide, delay, true);
        trace("change cut on high input", narrow, wide, delay, true);
        trace("ordinary 4/7 -> 3/4", 4.0 / 7.0, 0.75, delay, true);
    }
    trace("change cut, equal delays", narrow, wide, [2, 2], true);
}
