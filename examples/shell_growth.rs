//! Count new chambers by crossing one mirror, then compare five growth laws.
//! `cargo run --release --example shell_growth -- 30`
#[path = "stations/grid.rs"]
mod grid;

#[path = "shell_growth/chambers.rs"]
mod chambers;

use morph::split;

struct Series {
    name: &'static str,
    num: &'static [i64], // ascending powers, denominator constant is one
    den: &'static [i64],
}

const GOLDEN: Series = Series {
    name: "golden words",
    num: &[1],
    den: &[1, -1, -1],
};
const PLASTIC: Series = Series {
    name: "plastic words",
    num: &[1],
    den: &[1, 0, -1, -1],
};
const TRIANGLE: Series = Series {
    name: "triangle (2,3,7)",
    num: &[1, 4, 8, 11, 12, 12, 12, 11, 8, 4, 1], // [2]²[3][7]
    den: &[1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1],
};

fn eval(p: &[i64], x: f64) -> f64 {
    p.iter().rev().fold(0.0, |v, &a| v * x + a as f64)
}

fn coefficients<const N: usize>(num: &[i64], den: &[i64]) -> [i64; N] {
    let mut a = [0; N];
    for k in 0..N {
        let previous: i64 = (1..den.len().min(k + 1)).map(|j| den[j] * a[k - j]).sum();
        a[k] = num.get(k).copied().unwrap_or(0) - previous;
    }
    a
}

impl Series {
    fn counts(&self) -> [i64; chambers::MAX_RADIUS + 1] {
        coefficients(self.num, self.den)
    }

    // r is the first positive pole. The coefficient of (1-x/r)^-1
    // is -N(r)/(r D'(r)), not the count at radius zero.
    fn leading_term(&self) -> (f64, f64) {
        let (mut lo, mut hi) = (0.5, 1.0);
        for _ in 0..53 {
            let mid = (lo + hi) * 0.5;
            if eval(self.den, mid) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let r = (lo + hi) * 0.5;
        let derivative = (1..self.den.len())
            .rev()
            .fold(0.0, |v, k| v * r + (k as i64 * self.den[k]) as f64);
        (1.0 / r, -eval(self.num, r) / (r * derivative))
    }
}

fn row(name: &str, shell: i64, ball: i64, growth: f64) {
    let interior = ball - shell;
    let surface = match split::from_weights(interior as f64, shell as f64) {
        Some(odds) => split::shares(odds)[1],
        None => f64::from(interior == 0), // no finite odds at an empty end
    };
    println!(
        "{name:17} {shell:12} {ball:13}  {growth:9.6}  {surface:9.6}  {:9.6}",
        1.0 - 1.0 / growth
    );
}

fn main() -> Result<(), &'static str> {
    let measured = std::cell::OnceCell::new();
    if grid::run(
        "shell absolute surface error (percentage points, radius 30)",
        |x, _| {
            let fraction = *measured.get_or_init(|| {
                let a = chambers::shells(30);
                a[30] as f64 / a.iter().sum::<i64>() as f64
            });
            format!("{:.3}", 100.0 * (1.0 - x - fraction).abs())
        },
    ) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    let n = args
        .next()
        .as_deref()
        .unwrap_or("30")
        .parse::<usize>()
        .map_err(|_| "expected radius 1..=30")?;
    if !(1..=chambers::MAX_RADIUS).contains(&n) || args.next().is_some() {
        return Err("expected radius 1..=30");
    }
    let laws = [&GOLDEN, &PLASTIC, &TRIANGLE].map(|s| (s.name, s.counts(), s.leading_term()));
    assert_eq!(
        chambers::shells(n),
        laws[2].1[..=n],
        "series differs from BFS"
    );
    println!("Triangle: every layer 0..={n} agrees with the exact reflection walk.");
    println!("law                      shell          ball     growth    surface      limit");
    let r = n as i64;
    row("square grid", 4 * r, 1 + 2 * r * (r + 1), 1.0);
    row("binary tree", 1 << n, (2 << n) - 1, 2.0);
    for (name, a, (g, _)) in &laws {
        row(name, a[n], a[..=n].iter().sum(), *g);
    }
    let (_, _, (phi, _)) = &laws[0];
    println!(
        "golden limiting interior:surface odds = {:.8}:1",
        1.0 / (phi - 1.0)
    );
    println!("\nlayer minus leading power C*g^r (exact counts; approximate differences)");
    println!("                     r=8           r=16          r=24          r=30");
    for (name, a, (g, c)) in &laws {
        print!("{name:16}");
        for k in [8, 16, 24, 30] {
            print!(" {:+13.5e}", a[k] as f64 - c * g.powi(k as i32));
        }
        println!();
    }
    Ok(())
}
