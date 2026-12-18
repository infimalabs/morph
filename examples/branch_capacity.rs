//! Reserve current commitments; ration only the extra units requested.
//! cargo run --release --example branch_capacity -- 30
#[path = "branch_capacity/family.rs"]
mod family;
#[path = "branch_capacity/fill.rs"]
mod fill;
#[cfg(feature = "experimental-grants")]
#[path = "branch_capacity/resize.rs"]
mod resize;
use fill::fill;
use morph::partition::Partition;
use std::array;

#[derive(Debug, PartialEq)]
enum Refused {
    BelowCommitment(usize),
    OverCapacity(u128),
}

// One independent capacity snapshot, not a temporal fairness account. Widen
// before summing; a Rust array of u64s cannot have 2^64 entries.
fn allocate<const N: usize>(cap: u64, held: [u64; N], want: [u64; N]) -> Result<[u64; N], Refused> {
    let mut floor = 0u128;
    let mut demand = 0u128;
    for (i, (&c, &t)) in held.iter().zip(&want).enumerate() {
        floor += u128::from(c);
        demand += u128::from(t.checked_sub(c).ok_or(Refused::BelowCommitment(i))?);
    }
    let room = u128::from(cap)
        .checked_sub(floor)
        .ok_or(Refused::OverCapacity(floor))?;
    if demand <= room {
        return Ok(want);
    }
    // Each cell moves the cumulative ideal endpoint forward by room*d/demand.
    // Split the product before adding the old remainder: even the largest
    // local request times the largest cap fits in u128.
    let mut carry = demand / 2;
    Ok(array::from_fn(|i| {
        let product = room * u128::from(want[i] - held[i]);
        let (q, r) = (product / demand, product % demand);
        let extra = carry >= demand - r;
        if extra {
            carry -= demand - r;
        } else {
            carry += r;
        }
        held[i] + (q + u128::from(extra)) as u64
    }))
}

// Independent slow oracle for the small fixtures: place one midpoint per
// grant in the discrete request space. An exact boundary belongs on the left.
fn midpoint_oracle<const N: usize>(cap: u64, held: [u64; N], want: [u64; N]) -> [u64; N] {
    let mut d = 0;
    let ends = array::from_fn::<_, N, _>(|i| {
        d += want[i] - held[i];
        d
    });
    let p = Partition::from_ends(&ends).unwrap();
    let k = d.min(cap - held.iter().sum::<u64>());
    let mut result = held;
    for tick in 0..k {
        let address = ((2 * tick + 1) * d).div_ceil(2 * k) - 1;
        result[p.locate(address).unwrap().0] += 1;
    }
    result
}

fn show(
    name: &str,
    cap: u64,
    before: [u64; 3],
    held: [u64; 3],
    want: [u64; 3],
) -> Option<[u64; 3]> {
    println!("{name}: cap {cap}, before {before:?}, held {held:?}, requested {want:?}");
    match allocate(cap, held, want) {
        Err(reason) => {
            println!("  refused {reason:?}; no new grants or releases");
            None
        }
        Ok(granted) => {
            assert_eq!(granted, midpoint_oracle(cap, held, want));
            assert!((0..3).all(|i| held[i] <= granted[i] && granted[i] <= want[i]));
            let used = granted.iter().sum::<u64>();
            let room = cap - held.iter().sum::<u64>();
            let full = fill(room, array::from_fn::<_, 3, _>(|i| want[i] - held[i]));
            let full: [_; 3] = array::from_fn(|i| held[i] + full[i]);
            println!(
                "  admitted {granted:?}, unused {}; common rate on prior sizes {:?}; fill headroom {full:?}",
                cap - used,
                fill(used, before)
            );
            Some(granted)
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let arg = args.next();
    if arg.as_deref() == Some("--resize") {
        let file = args.next();
        if args.next().is_some() {
            return Err("expected at most one resize trace file".into());
        }
        #[cfg(feature = "experimental-grants")]
        return resize::run(file.as_deref().map(std::path::Path::new)).map_err(Into::into);
        #[cfg(not(feature = "experimental-grants"))]
        let _ = file;
        #[cfg(not(feature = "experimental-grants"))]
        return Err("--resize requires --features experimental-grants".into());
    }
    if arg.as_deref() == Some("--families") && args.next().is_none() {
        family::run();
        return Ok(());
    }
    let cap: u64 = arg
        .as_deref()
        .unwrap_or("30")
        .parse()
        .map_err(|_| "expected integer capacity")?;
    if args.next().is_some() {
        return Err("expected at most one capacity for the second snapshot".into());
    }
    let prior = [8, 8, 4];
    let first = show(
        "independent rates x2, x1.5, x1",
        40,
        prior,
        [4, 4, 2],
        [16, 12, 4],
    )
    .unwrap();
    show(
        "rising and falling requests",
        cap,
        first,
        [6, 6, 2],
        [8, 24, 4],
    );
    show("nothing more requested", 40, first, [6, 6, 2], [6, 6, 2]);
    show(
        "commitments exceed capacity",
        11,
        prior,
        [4, 6, 2],
        [8, 8, 4],
    );
    show(
        "common-rate control also wins",
        40,
        prior,
        [0; 3],
        [16, 16, 8],
    );
    let flat = allocate(1, [0; 3], [1; 3]).unwrap();
    let [ab, c] = allocate(1, [0; 2], [2, 1]).unwrap();
    let [a, b] = allocate(ab, [0; 2], [1, 1]).unwrap();
    println!(
        "three equal requests for one unit: flat {flat:?}, grouped (A,B): {:?}",
        [a, b, c]
    );
    let start = [4, 0];
    let swap = |[a, b]: [u64; 2]| allocate(4, [0; 2], [b, a]).unwrap();
    let next = swap(start);
    println!(
        "request last tick's opposite allocation: {start:?} -> {next:?} -> {:?}; total fixed, shares oscillate",
        swap(next)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_empty_cells_and_half_ties_agree_with_individual_grants() {
        let held = [2, 0, 1];
        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    let want = [2 + a, b, 1 + c];
                    for cap in 3..=13 {
                        assert_eq!(
                            allocate(cap, held, want).unwrap(),
                            midpoint_oracle(cap, held, want)
                        );
                    }
                }
            }
        }
        assert_eq!(
            allocate(20, held, [2, 0, 0]),
            Err(Refused::BelowCommitment(2))
        );
    }

    #[test]
    fn full_width_demands_do_not_overflow_or_lose_the_odd_unit() {
        let n = u64::MAX;
        assert_eq!(allocate(n, [0; 2], [n; 2]), Ok([n / 2 + 1, n / 2]));
        assert_eq!(
            allocate(n, [n; 2], [n; 2]),
            Err(Refused::OverCapacity(2 * u128::from(n)))
        );
    }
}
