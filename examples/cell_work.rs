//! Read all cells once; count the compiled process, not Cargo.
use morph::{cover, experimental::fill};
use std::{f64::consts::TAU, hint::black_box};

const COUNT: u64 = 100_000;

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    let reader = args.next();
    let deal = || {
        (0..COUNT).map(|i| {
            let [turn, share] = cover::golden(i, COUNT);
            let (s, c) = (TAU * turn).sin_cos();
            (share, c, s)
        })
    };
    let disk = || {
        deal()
            .map(|(a, c, s)| [a.sqrt() * c, a.sqrt() * s])
            .collect::<Vec<_>>()
    };
    let usage = "usage: cell_work flat | golden | sphere | bent CURVATURE";
    match reader.as_deref() {
        Some("bent") => {
            let k = args.next().ok_or(usage)?.parse().map_err(|_| usage)?;
            if args.next().is_some() {
                return Err(usage);
            }
            black_box(fill::curved_radii(k, &disk()).ok_or("bent reading refused")?);
        }
        _ if args.next().is_some() => return Err(usage),
        Some("flat") => {
            black_box(fill::radii(&disk()).ok_or("flat reading refused")?);
        }
        Some("golden") => {
            let cells = fill::Radii::from_golden_sites(disk()).ok_or("golden reading refused")?;
            for cell in cells {
                black_box(cell);
            }
        }
        Some("sphere") => {
            let sites: Vec<_> = deal()
                .map(|(a, c, s)| {
                    let z = 1.0 - 2.0 * a;
                    let r = ((1.0 - z) * (1.0 + z)).sqrt();
                    [r * c, r * s, z]
                })
                .collect();
            black_box(fill::sphere_radii(&sites).ok_or("sphere reading refused")?);
        }
        _ => return Err(usage),
    }
    Ok(())
}
