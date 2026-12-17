//! Read one fixed binary mark through translated field norms. The receiver
//! chooses each reference from the preceding replies, never from the mark.

use super::observe::{TURN, six};
use super::{GOLDEN, ONE, PLASTIC, Six, Unplastic, ZERO};

fn parity(x: Six) -> Six {
    Six(x.0.map(|r| r.map(|v| v & 1)))
}

fn product(x: Six, y: Six) -> Six {
    parity(x.mul(y))
}

fn square(x: Six) -> Six {
    product(x, x)
}

fn norm(degree: u8, x: Six) -> Six {
    match degree {
        2 => product(x, square(square(square(x)))),
        3 => {
            let fourth = square(square(x));
            product(product(x, fourth), square(square(fourth)))
        }
        6 => Six::whole(i128::from(x != ZERO)),
        _ => unreachable!(),
    }
}

// Bit order 1, ρ, ρ², φ, φρ, φρ². Golden replies use just 1, φ.
fn mark(bits: u8) -> Six {
    let [a, b, c, d, e, f] = std::array::from_fn(|i| i128::from((bits >> i) & 1));
    Six([[a, b, c], [d, e, f]])
}

#[derive(Debug, PartialEq)]
enum Stop {
    Need(u8, Six),
    Incompatible,
}

use Stop::{Incompatible, Need};

type Reply = Result<Six, Stop>;

fn recover(mode: &str, mut ask: impl FnMut(u8, Six) -> Reply) -> Reply {
    match mode {
        "6" => {
            for i in 0..63 {
                if ask(6, mark(i))? == ZERO {
                    return Ok(mark(i));
                }
            }
            return Ok(mark(63));
        }
        "2" => return recover_golden(ask),
        "3" | "joint" => (),
        _ => return Err(Incompatible),
    }

    // Pick a representative r with the measured cubic norm g. V has
    // quadratic norm 1 and cubic norm φ². Division by g is multiplication by g².
    let g = ask(3, ZERO)?;
    let r = match g {
        ZERO => ZERO,
        ONE => ONE,
        GOLDEN => square(TURN),
        _ => TURN,
    };
    let inv = square(g);
    if mode == "joint" {
        return recover_joint(r, g, inv, ask);
    }
    if g == ZERO {
        return Ok(ZERO);
    }

    recover_cubic(r, inv, ask)
}

fn recover_golden(mut ask: impl FnMut(u8, Six) -> Reply) -> Reply {
    let n = ask(2, ZERO)?;
    if n == ZERO {
        return Ok(ZERO);
    }
    let base = n.add(ONE);
    let b = parity(ask(2, ONE)?.add(base));
    let a = parity(ask(2, GOLDEN)?.add(base));
    let x = Six([a.0[0], b.0[0]]);
    (norm(2, x) == n).then_some(x).ok_or(Incompatible)
}

fn recover_joint(r: Six, g: Six, inv: Six, mut ask: impl FnMut(u8, Six) -> Reply) -> Reply {
    let n = ask(2, ZERO)?;
    if (n == ZERO) != (g == ZERO) {
        return Err(Incompatible);
    }
    if g == ZERO {
        return Ok(ZERO);
    }
    let r = product(r, square(square(n)));
    let alpha = product(ask(3, product(r, PLASTIC))?, inv);
    (alpha != ZERO)
        .then(|| product(r, alpha))
        .ok_or(Incompatible)
}

fn recover_cubic(r: Six, inv: Six, mut ask: impl FnMut(u8, Six) -> Reply) -> Reply {
    // x/r = αs, α in F4*, s in F8*. Solve for α Tr(s), α² Tr(1/s).
    let a = product(ask(3, r)?, inv);
    let b = product(ask(3, product(r, GOLDEN))?, inv);
    let p = parity(b.add(product(GOLDEN, a)));
    let q = parity(p.add(a));
    let (alpha, t) = match (p, q) {
        (ZERO, ZERO) => return Err(Incompatible),
        (ZERO, _) => (square(q), PLASTIC),
        (_, ZERO) => (p, parity(ONE.step(Unplastic))),
        _ if square(p) == q => return Ok(product(r, p)),
        _ => return Err(Incompatible),
    };
    // Only the three conjugates t,t²,t⁴ remain. The last reply tells
    // them apart; reversing t exchanges the two nontrivial labels.
    let scale = product(r, alpha);
    let shift = product(scale, product(GOLDEN, t));
    let label = product(ask(3, shift)?, inv);
    let s = match label {
        ZERO => return Err(Incompatible),
        ONE => t,
        _ if (label == GOLDEN) == (t == PLASTIC) => square(t),
        _ => square(square(t)),
    };
    Ok(product(scale, s))
}

fn open(mode: &str, tape: &str) -> Reply {
    let mut digits = tape.bytes();
    let x = recover(mode, |degree, shift| {
        let digit = digits.next().ok_or(Need(degree, shift))?;
        match (degree, digit) {
            (2, b'0'..=b'7') | (6, b'0'..=b'1') => Ok(mark(digit - b'0')),
            (3, b'0'..=b'3') => Ok(mark((digit & 1) | ((digit & 2) << 2))),
            _ => Err(Incompatible),
        }
    })?;
    digits.next().is_none().then_some(x).ok_or(Incompatible)
}

fn read(mode: &str, x: Six) -> String {
    let mut tape = String::new();
    recover(mode, |degree, shift| {
        let n = norm(degree, parity(x.add(shift)));
        let [[a, b, c], [d, ..]] = n.0;
        tape.push(char::from(b'0' + (a + 2 * (b + d) + 4 * c) as u8));
        Ok(n)
    })
    .expect("a measured tape is compatible");
    tape
}

pub(super) fn run(encode: bool) -> Result<(), &'static str> {
    let mut args = std::env::args().skip(2);
    let mode = args.next();
    let Some(mode @ ("2" | "3" | "6" | "joint")) = mode.as_deref() else {
        return Err("expected 2, 3, 6 or joint");
    };
    let input = args.next();
    if args.next().is_some() {
        return Err("expected only one entry or tape");
    }
    if encode {
        let x = six(&input.ok_or("expected six bits")?)?;
        if parity(x) != x {
            return Err("expected six bits");
        }
        println!("{}", read(mode, x));
    } else {
        match open(mode, input.as_deref().unwrap_or_default()) {
            Ok(x) => println!("{x}"),
            Err(Need(degree, shift)) => println!("need degree {degree} after adding {shift}"),
            Err(Incompatible) => return Err("incompatible norm tape"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_probe_uses_only_the_prefix_and_opens_the_original_mark() {
        for (mode, worst) in [("2", 3), ("3", 4), ("6", 63), ("joint", 3)] {
            let mut longest = 0;
            for i in 0..64 {
                let x = mark(i);
                let tape = read(mode, x);
                longest = longest.max(tape.len());
                let mut prefix = 0;
                let recovered = recover(mode, |degree, shift| {
                    assert_eq!(open(mode, &tape[..prefix]), Err(Need(degree, shift)));
                    prefix += 1;
                    // Independently take conjugate products before reducing.
                    let y = parity(x.add(shift));
                    let yy = y.mul(y);
                    let (g, p) = crate::unit::norms(y, yy, yy.mul(y));
                    let n = match degree {
                        2 => p,
                        3 => g,
                        6 => g.mul(Six([g.plastic_trace(), [0; 3]]).sub(g)),
                        _ => unreachable!(),
                    };
                    Ok(parity(n))
                });
                assert_eq!(recovered, Ok(x));
                assert_eq!(open(mode, &tape), Ok(x));
                assert_eq!(open(mode, &format!("{tape}0")), Err(Incompatible));
            }
            assert_eq!(longest, worst);
        }
    }

    #[test]
    fn no_fixed_second_origin_separates_every_golden_pair() {
        for i in 1..64 {
            let u = mark(i);
            let x = product(u, GOLDEN);
            let y = parity(x.add(u));
            assert_ne!(x, y);
            for degree in [2, 3, 6] {
                assert_eq!(norm(degree, x), norm(degree, y));
            }
            assert_ne!(read("joint", x), read("joint", y));
        }
        for (mode, tape) in [("joint", "10"), ("joint", "110"), ("3", "100"), ("6", "2")] {
            assert_eq!(open(mode, tape), Err(Incompatible));
        }
    }
}
