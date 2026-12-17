use super::exact::Q;
use std::process;

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Rank(usize),
    Disagrees { lo: usize, hi: Option<usize> },
    NoneWithinCap,
}

#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    Invalid,
    Uncertifiable,
}

fn ratio(word: &str) -> Option<Q> {
    let (a, b) = word.split_once('/').unwrap_or((word, "1"));
    let (a, b) = (a.parse::<u64>().ok()?, b.parse::<u64>().ok()?);
    (a > 0 && b > 0).then(|| Q::new(i128::from(a), i128::from(b)))
}

fn parts(x: Q) -> (u128, u128) {
    let (a, b) = x.parts();
    (a as u128, b as u128)
}

// For x>1, each rung has at most one expanding multiplier. The monic
// E_n is negative exactly below that root, and (x-1) doesn't change its sign.
fn first_faster(x: Q, q: Q, cap: usize) -> Option<Option<usize>> {
    if cap < 5 {
        return Some(None);
    }
    let (a, b) = parts(x);
    let (c, d) = parts(q);
    // Clear the common denominator d*b³ from the cubic pair.
    let gap = (a.checked_pow(3)? - b.checked_pow(3)?).checked_mul(d)?;
    let mixed = c.checked_mul(a)?.checked_mul(b)?;
    let f_term = mixed.checked_mul(b)?;
    if f_term <= gap {
        return Some(None); // F_q>=0 and R_q>0; increasing rank cannot help.
    }
    let mut gain = (f_term - gap).checked_mul(a)?.checked_mul(a)?;
    let mut cost = gap
        .checked_add(mixed.checked_mul(a)?)?
        .checked_mul(b)?
        .checked_mul(b)?;
    // At rank n these will be -F_q*a^(n-2) and R_q*b^(n-2),
    // both with the common denominator cleared. Equality is not faster.
    for rank in 5..=cap {
        gain = gain.checked_mul(a)?;
        cost = cost.checked_mul(b)?;
        if gain > cost {
            return Some(Some(rank));
        }
    }
    Some(None)
}

fn decide([clock, lo, hi, charge, cap]: [&str; 5]) -> Result<Decision, Refusal> {
    use Refusal::{Invalid, Uncertifiable};

    if clock != "full-lap" {
        return Err(Invalid);
    }
    let (lo, hi, q) = (
        ratio(lo).ok_or(Invalid)?,
        ratio(hi).ok_or(Invalid)?,
        ratio(charge).ok_or(Invalid)?,
    );
    let cap = cap.parse::<usize>().map_err(|_| Invalid)?;
    let ((a, b), (e, f), (c, d)) = (parts(lo), parts(hi), parts(q));
    // Ratio components are at most u64::MAX, so cross-products fit u128.
    if a <= b || a * f > e * b || c > 2 * d {
        return Err(Invalid);
    }
    // As the requested factor goes up, the qualifying ranks can only be lost.
    // If both endpoints select one rung, every factor between them selects it.
    let Some(low_rank) = first_faster(lo, q, cap).ok_or(Uncertifiable)? else {
        return Ok(Decision::NoneWithinCap);
    };
    let high_rank = if lo == hi {
        Some(low_rank)
    } else {
        first_faster(hi, q, cap).ok_or(Uncertifiable)?
    };
    Ok(if high_rank == Some(low_rank) {
        Decision::Rank(low_rank)
    } else {
        Decision::Disagrees {
            lo: low_rank,
            hi: high_rank,
        }
    })
}

pub(super) fn run(mut args: impl Iterator<Item = String>) {
    let args = std::array::from_fn(|_| args.next());
    let result = match &args {
        [Some(clock), Some(lo), Some(hi), Some(q), Some(cap), None] => {
            decide([clock, lo, hi, q, cap])
        }
        _ => Err(Refusal::Invalid),
    };
    match result {
        Ok(Decision::Rank(rank)) => println!("least strictly faster rank: {rank}"),
        Ok(Decision::Disagrees { lo, hi: Some(hi) }) => {
            println!("bounds disagree: lower rank {lo}, upper rank {hi}");
        }
        Ok(Decision::Disagrees { lo, hi: None }) => {
            println!("bounds disagree: lower rank {lo}, upper has no qualifying rank within cap");
        }
        Ok(Decision::NoneWithinCap) => println!("no qualifying rank within cap"),
        Err(Refusal::Invalid) => {
            eprintln!(
                "invalid input: --rank-budget full-lap LO HI CHARGE CAP (positive u64 integers or fractions for LO, HI, CHARGE; 1 < LO <= HI, 0 < CHARGE <= 2)"
            );
            process::exit(2);
        }
        Err(Refusal::Uncertifiable) => {
            eprintln!("uncertifiable: exact arithmetic exceeds the word range");
            process::exit(1);
        }
    }
}

#[test]
fn measured_value_compares_strictly_on_the_full_lap_clock() {
    use Decision::{Disagrees, NoneWithinCap, Rank};
    let check = |lo, hi, q, cap| decide(["full-lap", lo, hi, q, cap]);
    for (x, rank) in [("11/10", 10), ("6/5", 11), ("13/10", 15)] {
        assert_eq!(check(x, x, "1", "64"), Ok(Rank(rank)));
    }
    assert_eq!(check("6/5", "121/100", "1", "64"), Ok(Rank(11)));
    assert_eq!(check("133/100", "133/100", "1", "64"), Ok(NoneWithinCap));
    assert_eq!(check("6/5", "6/5", "1", "4"), Ok(NoneWithinCap));
    for (cap, hi) in [("64", Some(11)), ("10", None)] {
        assert_eq!(
            check("117/100", "6/5", "1", cap),
            Ok(Disagrees { lo: 10, hi })
        );
    }
    // q_7(6/5) = (91/150)(1+(5/6)^5)/(1-(5/6)^4).
    let exact_tie = "90181/54900";
    assert_eq!(check("6/5", "6/5", exact_tie, "7"), Ok(NoneWithinCap));
    assert_eq!(check("6/5", "6/5", exact_tie, "8"), Ok(Rank(8)));
}

#[test]
fn rank_budget_declines_invalid_and_uncertifiable_inputs() {
    use Refusal::{Invalid, Uncertifiable};
    for input in [
        ["per-reflection", "6/5", "6/5", "1", "64"],
        ["full-lap", "1", "6/5", "1", "64"],
        ["full-lap", "6/5", "117/100", "1", "64"],
        ["full-lap", "6/5", "1.2", "1", "64"],
        ["full-lap", "6/5", "6/5", "1/0", "64"],
        ["full-lap", "6/5", "6/5", "3", "64"],
        ["full-lap", "6/5", "6/5", "1", "-1"],
    ] {
        assert_eq!(decide(input), Err(Invalid), "{input:?}");
    }
    assert_eq!(
        decide([
            "full-lap",
            "1000000001/1000000000",
            "1000000001/1000000000",
            "1",
            "64"
        ]),
        Err(Uncertifiable)
    );
}
