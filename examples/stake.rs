//! One-period additive reward versus expected log growth of a repeatedly reinvested stake.
#[path = "stations/grid.rs"]
mod grid;
use morph::split::{self, Weights};
#[path = "stake/replay.rs"]
mod replay;

fn allocation(b: f64, f: f64) -> f64 {
    let odds = split::from_weights(b, 1.0 - b).unwrap();
    split::shares(odds.fraction(f).unwrap())[0]
}

fn growth(p: f64, a: f64) -> f64 {
    p * (2.0 * a).ln() + (1.0 - p) * (2.0 * (1.0 - a)).ln()
}
fn gross(p: f64, a: f64) -> f64 {
    2.0 * (p * a + (1.0 - p) * (1.0 - a))
}
fn growth_gap(p: f64, a: f64) -> f64 {
    p * (p / a).ln() + (1.0 - p) * ((1.0 - p) / (1.0 - a)).ln()
}

fn main() {
    if grid::run("stake expected log growth (p=3/4)", |x, _| {
        format!("{:.6}", growth(0.75, x))
    }) {
        return;
    }
    println!(
        "true p  belief   fraction   stake A    E log growth   E gross per fresh unit   log-growth gap"
    );
    for p in [0.30, 0.60, 0.75] {
        for b in [p, 0.90] {
            for f in [0.0, 0.5, 1.0] {
                let a = allocation(b, f);
                let g = growth(p, a);
                let loss = growth_gap(p, a);
                assert!((growth(p, p) - g - loss).abs() < 1e-14);
                println!(
                    "{p:6.2} {b:7.2} {f:9.2} {a:9.4} {g:15.6} {:24.6} {loss:12.6}",
                    gross(p, a)
                );
            }
        }
        let a = f64::from(p >= 0.5);
        println!(
            "{p:6.2}  all-in on favourite {a:9.4} {:15} {:24.6} {:>12}",
            growth(p, a),
            gross(p, a),
            "inf"
        );
    }
    let p = 0.70;
    let (low, high) = (0.65, 0.95);
    let loss = |b, f| growth_gap(p, allocation(b, f));
    let mut l = split::from_weights(p, 1.0 - p).unwrap().ln()
        / split::from_weights(high, 1.0 - high).unwrap().ln();
    let mut h = 1.0;
    for _ in 0..54 {
        let m = (l + h) / 2.0;
        if loss(low, m) > loss(high, m) {
            l = m;
        } else {
            h = m;
        }
    }
    let f = (l + h) / 2.0;
    println!(
        "\np=.70, reported belief anywhere in [.65,.95]: minimax fraction {f:.8}, endpoint log losses {:.8}/{:.8}; worst loss at f=0 {:.8}, at f=1 {:.8}",
        loss(low, f),
        loss(high, f),
        loss(low, 0.0),
        loss(low, 1.0).max(loss(high, 1.0))
    );
    // Use the same probability simplex on three exclusive events. All prices pay 3x.
    let p = [0.50, 0.375, 0.125];
    let q = [2.0, 1.0, 1.0];
    let mut cuts = Weights::of(&q).unwrap().cuts();
    let mut old = 0.0;
    let a: [f64; 3] = std::array::from_fn(|_| {
        let e = cuts.next().unwrap();
        let width = e - old;
        old = e;
        width
    });
    let g = |w: [f64; 3]| {
        p.iter()
            .zip(w)
            .map(|(&p, a)| p * (3.0 * a).ln())
            .sum::<f64>()
    };
    let d = p.iter().zip(a).map(|(&p, a)| p * (p / a).ln()).sum::<f64>();
    assert!((g(p) - g(a) - d).abs() < 1e-14);
    println!(
        "three outcomes: true {p:?}, stakes {a:?}, model log loss {d:.8}; direct difference {:.8}",
        g(p) - g(a)
    );
    replay::run();
}
