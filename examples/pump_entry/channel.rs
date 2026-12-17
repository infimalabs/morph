use super::tick;

// Consistent units: g in m/s², d in m²/s. Compute the physical readings
// before normalizing, independently of the dimensionless station polynomial.
const G: f64 = 4.0;
const D: f64 = 8.0;

fn readings(h: f64) -> Option<(f64, f64, f64)> {
    if h <= 0.0 {
        return None;
    }
    let v = D / h;
    Some((h + v * v / (2.0 * G), h * h / 2.0 + D * v / G, v))
}

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-12, "{x} versus {y}");
}

#[test]
fn channel_fold_selects_two_physical_depths() {
    let ell = (D * D / (2.0 * G)).cbrt();
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let tc = 2.0_f64.cbrt();
    let qc = 1.5 * tc;
    for (t, q) in [(1.0, 2.0), (tc, qc), (phi, 2.0), (3.0, 28.0 / 9.0)] {
        let (e, _, v) = readings(ell * t).unwrap();
        let fr2 = v * v / (G * ell * t);
        close(e / ell, q);
        close((-t).powi(3) + q * t * t, 1.0);
        close(D / v, ell * t);
        close(fr2, 2.0 / t.powi(3));
        close(q - qc, (t - tc).powi(2) * (t + tc / 2.0) / (t * t));
        if t == tc {
            close(fr2, 1.0);
            close(3.0 * t * t - 2.0 * q * t, 0.0);
        } else {
            assert_eq!(fr2 > 1.0, t < tc);
        }
        // q=1 is below the minimum; its cleared depth residual is positive.
        assert!(t.powi(3) - t * t + 1.0 > 0.0);
    }
    assert!(readings(-ell / phi).is_none());
}

#[test]
fn channel_energy_and_momentum_select_different_partners() {
    let hc = (D * D / G).cbrt();
    let ports = |y| {
        let (e, m, _) = readings(hc * y).unwrap();
        let energy = 2.0 * e / (3.0 * hc);
        let momentum = 2.0 * m / (3.0 * hc * hc);
        close(tick(y, 0.0).unwrap(), energy);
        close(tick(1.0 / y, 0.0).unwrap(), momentum);
        (energy, momentum)
    };
    let (e, m) = ports(0.5);
    close(e, 5.0 / 3.0);
    close(m, 17.0 / 12.0);
    let (ea, ma) = ports(1.0 + 2.0_f64.sqrt());
    close(ea, e);
    assert!(ma > m);
    let (ej, mj) = ports((65.0_f64.sqrt() - 1.0) / 4.0);
    close(mj, m);
    assert!(ej < e);
}
