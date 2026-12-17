//! Recalculate the three hyperbolic tube landmarks quoted in the tour.
//! Radius is in curvature radii; x = cosh(distance to the axis).

fn tube_skin_odds(r: f64) -> f64 {
    let big = r.cosh();
    // The skin inside equals the central disk outside at this root.
    let d = big + 1.;
    let x = (d + (d * d + 2. * big * (big.powi(3) - big * big - big - 1.)).sqrt()) / (2. * big);
    (x - 1.) / (big - x)
}

fn half_disk_bulk(r: f64) -> f64 {
    let big = r.cosh();
    let x = (big + 1.) / 2.; // the tube contains half the central disk
    let w = ((big - x) * (big + x)).sqrt();
    1. + (x * x * (big / x).acosh() - big * w) / (big * r.sinh() - r)
}

fn main() {
    for r in [1., 4.] {
        println!("{r} | rim {:.6} |", tube_skin_odds(r));
    }
    let (mut lo, mut hi) = (0.5, 8.);
    assert!(half_disk_bulk(lo) > 0.5 && half_disk_bulk(hi) < 0.5);
    while (hi - lo) > 1e-12 {
        let mid = (hi + lo) / 2.;
        if half_disk_bulk(mid) > 0.5 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    println!("Tube, bulk: even odds at R = {:.6}", (lo + hi) / 2.);
}
