//! A Salem rotation as a port address, not as a mass-conserving growth law.
//! cargo run --release --example salem_exchange -- 16
#[path = "salem_exchange/algebra.rs"]
mod algebra;
#[path = "salem_exchange/closure.rs"]
mod closure;
#[cfg(test)]
#[path = "salem_exchange/holes.rs"]
mod holes;
#[cfg(feature = "experimental")]
#[path = "salem_exchange/kept_warp.rs"]
mod kept_warp;
#[cfg(feature = "experimental")]
#[path = "salem_exchange/mediant.rs"]
mod mediant;
#[cfg(feature = "experimental")]
#[path = "salem_exchange/native_write.rs"]
mod native_write;
#[cfg(test)]
#[path = "salem_exchange/offsets.rs"]
mod offsets;
#[path = "salem_exchange/planar_return.rs"]
mod planar_return;
#[cfg(feature = "experimental")]
#[path = "salem_exchange/reply.rs"]
mod reply;
#[path = "salem_exchange/schottky.rs"]
mod schottky;
#[path = "salem_exchange/screw.rs"]
mod screw;
#[cfg(feature = "experimental")]
#[path = "salem_exchange/shares.rs"]
mod shares;
#[cfg(feature = "experimental")]
#[path = "salem_exchange/warp_folds.rs"]
mod warp_folds;
use algebra::{LEHMER, PLASTIC, census};
use morph::turn;
use std::f64::consts::TAU;

// Real stretch and positive rotation angle of x⁴−x³−x²−x+1.
fn shared_quartic() -> (f64, f64) {
    let a = (1.0 + 13.0_f64.sqrt()) / 2.0;
    ((a + (a * a - 4.0).sqrt()) / 2.0, ((1.0 - a) / 2.0).acos())
}

fn lehmer_modes() -> (f64, [f64; 4]) {
    // y=X+1/X removes the reciprocal symmetry: L(X)/X^5 = g(y).
    let g = |y: f64| ((((y + 1.0) * y - 5.0) * y - 5.0) * y + 4.0) * y + 3.0;
    let angles = [(-2.0, -1.5), (-1.5, -1.0), (-1.0, -0.5), (0.0, 1.0)]
        .map(|(a, b)| (bisect(a, b, g) / 2.0).acos());
    let y = bisect(2.0, 2.5, g);
    ((y + (y * y - 4.0).sqrt()) / 2.0, angles)
}

fn bisect(mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> f64 {
    let left = f(a).is_sign_negative();
    assert_ne!(left, f(b).is_sign_negative());
    for _ in 0..64 {
        let m = (a + b) / 2.0;
        if m == a || m == b {
            break;
        }
        if f(m).is_sign_negative() == left {
            a = m;
        } else {
            b = m;
        }
    }
    (a + b) / 2.0
}

fn exchange(name: &str, ports: usize, choose: impl Fn(u64) -> usize) {
    let initial: Vec<_> = (0..ports as u64).map(|i| [i, i + ports as u64]).collect();
    let mut state = initial.clone();
    let mut seen = vec![false; ports];
    let (mut distinct, mut first_cover, mut window) = (0, None, 0);
    let contacts = 16 * ports;
    for k in 0..contacts {
        let port = choose(k as u64);
        state[port].swap(0, 1); // identical actuator under either address rule
        if !seen[port] {
            distinct += 1;
            seen[port] = true;
            if distinct == ports {
                first_cover = Some(k + 1);
            }
        }
        if k + 1 == ports {
            window = distinct;
        }
    }
    let total = |v: &[[u64; 2]]| v.iter().flatten().sum::<u64>();
    assert_eq!(total(&state), total(&initial));
    for k in (0..contacts).rev() {
        state[choose(k as u64)].swap(0, 1);
    }
    assert_eq!(state, initial);
    println!(
        "{name}: {window}/{ports} ports in first {ports} swaps; first full cover {first_cover:?} within {contacts}; conserved bulk {}, reverse restored both neighbors",
        total(&state)
    );
}

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    let first = args.next();
    if run_experimental(first.as_deref(), &mut args)? {
        return Ok(());
    }
    if first.as_deref() == Some("--closure") {
        if args.next().is_some() {
            return Err("--closure takes no port count");
        }
        closure::print();
        return Ok(());
    }
    if first.as_deref() == Some("--planar-return") {
        if args.next().is_some() {
            return Err("--planar-return takes no port count");
        }
        planar_return::print();
        return Ok(());
    }
    if first.as_deref() == Some("--schottky") {
        if args.next().is_some() {
            return Err("--schottky takes no port count");
        }
        schottky::print();
        return Ok(());
    }
    if first.as_deref() == Some("--screw") {
        if args.next().is_some() {
            return Err("--screw takes no port count");
        }
        screw::print();
        return Ok(());
    }
    let ports: usize = first.as_deref().unwrap_or("16").parse().map_err(
        |_| "expected port count, --closure, --folds, --kept-warp, --mediant, --native-write, --planar-return, --reply, --schottky, --screw or --shares",
    )?;
    if !(1..=256).contains(&ports) || args.next().is_some() {
        return Err("expected one port count 1..=256");
    }
    compare_exchanges(ports);
    Ok(())
}

fn run_experimental(
    mode: Option<&str>,
    args: &mut impl Iterator<Item = String>,
) -> Result<bool, &'static str> {
    macro_rules! replay {
        ($run:path, $excess:literal, $unavailable:literal) => {{
            if args.next().is_some() {
                return Err($excess);
            }
            #[cfg(feature = "experimental")]
            {
                $run();
                Ok(true)
            }
            #[cfg(not(feature = "experimental"))]
            Err($unavailable)
        }};
    }
    match mode {
        Some("--shares") => replay!(
            shares::print,
            "--shares takes no port count",
            "--shares requires --features experimental"
        ),
        Some("--folds") => replay!(
            warp_folds::print,
            "--folds takes no port count",
            "--folds requires --features experimental"
        ),
        Some("--mediant") => replay!(
            mediant::print,
            "--mediant takes no port count",
            "--mediant requires --features experimental"
        ),
        Some("--kept-warp") => replay!(
            kept_warp::print,
            "--kept-warp takes no port count",
            "--kept-warp requires --features experimental"
        ),
        Some("--reply") => replay!(
            reply::print,
            "--reply takes no port count",
            "--reply needs --features experimental"
        ),
        Some("--native-write") => replay!(
            native_write::print,
            "--native-write takes no port count",
            "--native-write requires --features experimental"
        ),
        _ => Ok(false),
    }
}

fn compare_exchanges(ports: usize) {
    let poly = |x: f64| x * x * x - x - 1.0;
    let rho = bisect(1.0, 2.0, poly);
    let plastic_angle = (-rho.powf(1.5) / 2.0).acos();
    census("plastic", &PLASTIC, rho, |n| {
        2.0 * rho.powf(-0.5 * f64::from(n)) * (f64::from(n) * plastic_angle).cos()
    });
    let (lambda, angles) = lehmer_modes();
    census("Lehmer", &LEHMER, lambda, |n| {
        lambda.powi(-n) + 2.0 * angles.iter().map(|t| (t * f64::from(n)).cos()).sum::<f64>()
    });
    println!(
        "at n=128 each plastic nonreal mode has modulus {:.7e}; each Lehmer nonreal mode has modulus 1",
        rho.powi(-64)
    );
    println!("Salem construction X^m P + P*, P=X^3-X-1:");
    for m in [2, 4, 8, 16, 32, 64] {
        let s = bisect(rho, 2.0, |x| {
            poly(x) + x.powi(-m) * (1.0 - x * x - x * x * x)
        });
        println!(
            "  m={m:2} root {s:.10}, excess above plastic {:.6e}",
            s - rho
        );
    }
    // Store the chosen conjugate's turn as a finite grid step once, so the
    // same counter + stored step always gives the same port in replay.
    let step = ((angles[0] / TAU) * (1u128 << 64) as f64).round() as u64;
    println!("stored phase step {step:#018x}; one item per port on each neighbor");
    exchange("phase-addressed swap", ports, |k| {
        turn::rank(k.wrapping_mul(step), ports as u64) as usize
    });
    exchange("cyclic swap", ports, |k| k as usize % ports);
}
