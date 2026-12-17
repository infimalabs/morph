//! Answer changing questions about one frozen entry through a restricted port.

use super::{ONE, Part, Plastic, Six, Ungolden};
use std::array;

type Row = [Part; 3];
const OVERFLOW: &str = "weighted reading or score exceeds i128";
const INCOMPATIBLE: &str = "incompatible reading: no integer entry has these reports";

fn dot(x: Row, y: Row) -> Result<Part, &'static str> {
    x.into_iter()
        .zip(y)
        .try_fold(0_i128, |s, (a, b)| s.checked_add(a.checked_mul(b)?))
        .ok_or(OVERFLOW)
}

fn primitive(row: Row) -> (Part, Row) {
    let mut g = 0;
    for mut n in row.map(Part::abs) {
        while n != 0 {
            (g, n) = (n, g % n);
        }
    }
    // Give a direction and its negative the same wire representation.
    if row.into_iter().find(|&n| n != 0).unwrap() < 0 {
        g = -g;
    }
    (g, row.map(|x| x / g))
}

fn columns(d: Row) -> [Row; 3] {
    let times_p = |x| Six([x, [0; 3]]).step(Plastic).0[0];
    let pd = times_p(d);
    [d, pd, times_p(pd)]
}

/// Find a primitive row w and a nonzero k such that w D = k direction,
/// where D multiplies by d in the plastic basis. Nonzero d is invertible
/// over Q. With i32 probe and score entries, even cofactors times score
/// and the determinant fit i128. Only weighted readings need wider checks.
fn aim(d: Row, direction: Row) -> (Row, Part) {
    let [x, y, z] = columns(d);
    let cross = |[a, b, c]: Row, [x, y, z]: Row| [b * z - c * y, c * x - a * z, a * y - b * x];
    let [a, b, c] = [cross(y, z), cross(z, x), cross(x, y)];
    let det = dot(a, x).unwrap();
    let [i, j, k] = direction;
    let (g, weights) = primitive(array::from_fn(|n| i * a[n] + j * b[n] + k * c[n]));
    // g divides every coordinate of det * direction, hence det itself.
    (weights, det / g)
}

fn add_multiple(mut x: Row, n: Part, y: Row) -> Result<Row, &'static str> {
    for (a, b) in x.iter_mut().zip(y) {
        *a = a
            .checked_add(n.checked_mul(b).ok_or(OVERFLOW)?)
            .ok_or(OVERFLOW)?;
    }
    Ok(x)
}

// Every priority triple consistent with the reports so far is `at` plus
// an integer combination of `free`. The ordinary triple is always u - 2A.
struct Choices {
    at: Row,
    free: [Row; 3],
}

impl Choices {
    fn all() -> Self {
        Self {
            at: [0; 3],
            free: [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
        }
    }

    /// Intersect with a·A = value. Euclidean swaps and subtractions are
    /// reversible over the integers. Only the final pivot costs a direction.
    fn restrict(&mut self, a: Row, value: Part) -> Result<(), &'static str> {
        let gap = value.checked_sub(dot(a, self.at)?).ok_or(OVERFLOW)?;
        let mut pivot = [0; 3];
        let mut gcd = 0_i128;
        for axis in &mut self.free {
            let mut n = dot(a, *axis)?;
            while n != 0 {
                let q = gcd.checked_div(n).ok_or(OVERFLOW)?;
                (gcd, n) = (n, gcd % n);
                (pivot, *axis) = (
                    *axis,
                    add_multiple(pivot, q.checked_neg().ok_or(OVERFLOW)?, *axis)?,
                );
            }
        }
        if gcd == 0 {
            return if gap == 0 { Ok(()) } else { Err(INCOMPATIBLE) };
        }
        let steps = gap.checked_div(gcd).ok_or(OVERFLOW)?;
        if gap % gcd != 0 {
            return Err(INCOMPATIBLE);
        }
        self.at = add_multiple(self.at, steps, pivot)?;
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
enum Answer {
    Score(Part),
    Missing {
        weights: Option<Row>,
        at: Row,
        step: Row,
    },
}

fn rivals(u: Row, at: Row, step: Row) -> Result<[Six; 2], &'static str> {
    let make = |n| -> Result<Six, &'static str> {
        let a = add_multiple(at, n, step)?;
        Ok(Six([a, add_multiple(u, -2, a)?]))
    };
    Ok([make(1)?, make(-1)?])
}

type Reply = (Six, Row, Part);

fn observe(
    Six([a, b]): Six,
    u: Row,
    next: Six,
    replies: impl ExactSizeIterator<Item = Result<Reply, &'static str>>,
) -> Result<Answer, &'static str> {
    let base = dot(b, u)?;
    let contrast = array::from_fn(|i| a[i] - 2 * b[i]);
    let single = replies.len() == 1;
    let mut choices = Choices::all();
    for reply in replies {
        let (probe, w, r) = reply?;
        let reference = dot(w, Six([[0; 3], u]).mul(probe).plastic_trace())?;
        let gap = reference.checked_sub(r).ok_or(OVERFLOW)?;
        if gap % 5 != 0 {
            return Err(INCOMPATIBLE);
        }
        let d = probe.0[1];
        // A single requested answer needs no lattice representative, which
        // can be much larger than the score. Use wD = k e directly.
        if single && d != [0; 3] && contrast != [0; 3] {
            let (scale, direction) = primitive(contrast);
            let (weights, k) = aim(d, direction);
            if w == weights {
                if (gap / 5) % k != 0 {
                    return Err(INCOMPATIBLE);
                }
                let delta = (gap / 5 / k).checked_mul(scale).ok_or(OVERFLOW)?;
                return Ok(Answer::Score(base.checked_add(delta).ok_or(OVERFLOW)?));
            }
        }
        // Each report constrains a row of A, even across different probes.
        let [x, y, z] = columns(d);
        choices.restrict([dot(w, x)?, dot(w, y)?, dot(w, z)?], gap / 5)?;
    }
    for step in choices.free {
        if dot(contrast, step)? != 0 {
            let d = next.0[1];
            let weights = (d != [0; 3]).then(|| aim(d, primitive(contrast).1).0);
            return Ok(Answer::Missing {
                weights,
                at: choices.at,
                step,
            });
        }
    }
    let delta = dot(contrast, choices.at)?;
    Ok(Answer::Score(base.checked_add(delta).ok_or(OVERFLOW)?))
}

fn numbers<T: std::str::FromStr + Into<Part>, const N: usize>(
    text: &str,
) -> Result<[Part; N], &'static str> {
    let mut fields = text.split(',');
    let mut out = [0; N];
    for number in &mut out {
        *number = fields
            .next()
            .ok_or("too few coordinates")?
            .parse::<T>()
            .map_err(|_| "invalid integer or coordinate out of range")?
            .into();
    }
    if fields.next().is_some() {
        return Err("too many coordinates");
    }
    Ok(out)
}

pub(super) fn six(text: &str) -> Result<Six, &'static str> {
    let [a, b, c, d, e, f] = numbers::<i32, 6>(text)?;
    Ok(Six([[a, b, c], [d, e, f]]))
}

fn reply(text: &str) -> Result<Reply, &'static str> {
    let (h, rest) = text.split_once(':').ok_or("expected PROBE:WEIGHTS:VALUE")?;
    let (w, r) = rest.split_once(':').ok_or("missing reply value")?;
    let r = r.parse().map_err(|_| "invalid reply value")?;
    Ok((six(h)?, numbers::<Part, 3>(w)?, r))
}

// A split adds its branch exponent to the path. Apply z = 1/ρ on
// triples on the way up and its transpose to questions on the way down.
fn contribution(entry: Six, power: u16) -> Result<Row, &'static str> {
    let mut u = entry.plastic_trace();
    for _ in 0..power {
        let [x, y, z] = u;
        u = [y.checked_sub(x).ok_or(OVERFLOW)?, z, x];
    }
    Ok(u)
}

fn answer(entry: Six, power: u16, probe: Six, mut w: Row) -> Result<Part, &'static str> {
    for _ in 0..power {
        let [x, y, z] = w;
        w = [z.checked_sub(x).ok_or(OVERFLOW)?, x, y];
    }
    dot(w, entry.mul(probe).plastic_trace())
}

// The constant coefficient of A²+AB−B². Only this quadratic stage needs
// wrapping products; six linear steps from a u64 input fit in i128.
fn norm_read(x: Six) -> u64 {
    use std::num::Wrapping;
    let [[a, b, c], [d, e, f]] = x.0.map(|row| row.map(|v| Wrapping(v as u64)));
    (a * (a + d) - d * d + b * (c + c + f) + e * (c - f - f)).0
}

pub(super) const TURN: Six = Six([[0, 1, 0], [0, 0, 1]]); // V = ρ + φρ²

fn norm_tape<const N: usize>(x: Six, offset: u64, mask: u64) -> [u64; N] {
    let mut y = x.sub(ONE);
    array::from_fn(|i| {
        if i != 0 {
            y = y.mul(TURN);
        }
        norm_read(ONE.add(y)).wrapping_add(offset) & mask
    })
}

// Divide modulo 2^64 by subtracting a multiple of 2^64 ≡ 1 mod 5 first.
// Reduction to any narrower word commutes with this inverse.
fn fifth(n: Part) -> Part {
    (n - (n.rem_euclid(5) << 64)) / 5
}

fn norm_open(tape: [u64; 7], mask: u64) -> (Six, u64) {
    use crate::Unplastic;
    let d: [Part; 6] = array::from_fn(|i| Part::from(tape[i + 1]) - Part::from(tape[i]));
    // Recover the two central golden traces from the symmetric neighbours.
    let trace = |i: usize| {
        let sum = fifth(d[i - 2] + d[i + 2] - 2 * d[i]);
        let c = d[i - 1] + d[i + 1] - sum;
        Six([[d[i], sum - c, c], [0; 3]])
    };
    let p = trace(2);
    let t = trace(3)
        .sub(p.step(Plastic))
        .step(Unplastic)
        .step(Unplastic);
    // p=2A+B, t=A+3B for z=V²(V−1)(x−1).
    let a = p.add(p).add(p).sub(t).0[0].map(fifth);
    let z = Six([a, array::from_fn(|i| p.0[0][i] - 2 * a[i])]);
    let back = Six([[0, 1, 1], [0, 0, -1]]); // V inverse
    let undo = back.sub(ONE).mul(Six([[1, -1, -1], [0; 3]]));
    let scaled = z.mul(back).mul(back).mul(undo);
    let x = ONE.add(Six(scaled.0.map(|r| r.map(fifth))));
    let x = Six(x.0.map(|r| r.map(|v| Part::from(v as u64 & mask))));
    (x, tape[0].wrapping_sub(norm_read(x)) & mask)
}

fn readings<const N: usize>(input: &str, mask: u64) -> Result<[u64; N], &'static str> {
    let tape = numbers::<u64, N>(input)?.map(|n| n as u64);
    if tape.iter().any(|&v| v > mask) {
        return Err("reading exceeds word width");
    }
    Ok(tape)
}

// Hold the first reference until the final tick. Signs on the second
// half negate the first half, taking another difference without weights.
fn spiral_pair(input: &str, mask: u64) -> Result<[u64; 2], &'static str> {
    let mut first = 0;
    let mut sum = 0_u64;
    let mut n = 0_usize;
    for field in input.split(',') {
        let [word] = readings(field, mask)?;
        if n == 0 {
            first = word;
        }
        sum = if n.count_ones().is_multiple_of(2) {
            sum.wrapping_add(word)
        } else {
            sum.wrapping_sub(word)
        };
        n += 1;
    }
    if n < 2 || !n.is_power_of_two() {
        return Err("expected a power of two readings, at least two");
    }
    // Restore the last sign and the initial offset for the two-word reader.
    let last = if n.trailing_zeros().is_multiple_of(2) {
        first.wrapping_add(sum)
    } else {
        first.wrapping_sub(sum)
    };
    Ok([first, last & mask])
}

// AAABBBB with a common quadratic offset. The three residuals form
// a Hamming check at the lowest bit changed by a substituted word.
fn repair_spiral(tape: [u64; 7], mask: u64) -> Result<[u64; 2], &'static str> {
    use std::num::Wrapping;

    let reduce = |t: [Wrapping<u64>; 7]| {
        let [u, v, w, x, y] = array::from_fn(|i| t[i] - t[i + 1] - t[i + 1] + t[i + 2]);
        let check = [u - x, u - y, x + y - v - w];
        let pair = [t[0], t[0] + v - u];
        (check.map(|n| n.0 & mask), pair.map(|n| n.0 & mask))
    };
    let mut words = tape.map(Wrapping);
    let ([a, b, c], pair) = reduce(words);
    let bits = a | b | c;
    if bits == 0 {
        return Ok(pair);
    }
    let bit = bits & bits.wrapping_neg();
    // Every odd coefficient in these three rows is +1 or -1.
    let (slot, error) = match [a, b, c].map(|n| n & bit != 0) {
        [true, true, false] => (0, a),
        [false, false, true] => (1, c.wrapping_neg()),
        [true, true, true] => (2, a),
        [true, false, false] => (3, a.wrapping_neg()),
        [false, true, false] => (4, b.wrapping_neg()),
        [true, false, true] => (5, a.wrapping_neg()),
        [false, true, true] => (6, c),
        [false, false, false] => unreachable!(),
    };
    words[slot] -= Wrapping(error);
    let (check, pair) = reduce(words);
    if check != [0; 3] {
        return Err("no single correction fits the quadratic drift");
    }
    Ok(pair)
}

fn norm_command(mode: &str, mut args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    let bits = args
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|w| (1..=64).contains(w))
        .ok_or("expected word width 1..64")?;
    let mask = u64::MAX >> (64 - bits);
    let input = args.next().ok_or("expected comma-separated words")?;
    let offset = args
        .next()
        .map(|s| s.parse::<u64>().map_err(|_| "invalid offset"))
        .transpose()?;
    if args.next().is_some() || offset.is_some_and(|v| v > mask) {
        return Err("expected at most one offset fitting the word");
    }
    if mode == "--spiral-read" {
        let k = input
            .parse::<i64>()
            .map_err(|_| "expected signed exponent")?;
        let x = ONE.add(super::unit::spiral_mark(k, mask));
        let [a, b] = norm_tape(x, offset.unwrap_or(0), mask);
        println!("{a},{b}");
    } else if mode == "--norm-read" {
        let entry = numbers::<u64, 6>(&input)?;
        if entry.iter().any(|&v| v > Part::from(mask)) {
            return Err("slot exceeds word width");
        }
        let [a, b, c, d, e, f] = entry;
        let x = Six([[a, b, c], [d, e, f]]);
        let [a, b, c, d, e, f, g] = norm_tape(x, offset.unwrap_or(0), mask);
        println!("{a},{b},{c},{d},{e},{f},{g}");
    } else {
        let report = |answer: std::fmt::Arguments<'_>, found| {
            if offset.is_some_and(|v| v != found) {
                return Err("incompatible readings for that offset");
            }
            println!("{answer} offset={found}");
            Ok(())
        };
        if mode == "--norm-open" {
            let (x, bias) = norm_open(readings(&input, mask)?, mask);
            report(format_args!("{x}"), bias)?;
        } else {
            let pair = if mode == "--spiral-repair" {
                repair_spiral(readings(&input, mask)?, mask)?
            } else {
                spiral_pair(&input, mask)?
            };
            let (k, bias) =
                super::unit::open_spiral(pair, mask).ok_or("incompatible spiral pair")?;
            report(format_args!("phase={k} mod {}", (mask >> 1) + 1), bias)?;
        }
    }
    Ok(())
}

pub(super) fn run(mode: &str) -> Result<(), &'static str> {
    let mut args = std::env::args().skip(2);
    if matches!(
        mode,
        "--norm-read" | "--norm-open" | "--spiral-read" | "--spiral-open" | "--spiral-repair"
    ) {
        return norm_command(mode, args);
    }
    if matches!(mode, "--echo" | "--echo-open") {
        return echo_command(mode, args);
    }
    let input = args.next().ok_or("expected six coefficients")?;
    let second = args.next();
    if mode == "--multiply" {
        let y = second.ok_or("expected a second entry")?;
        if args.next().is_some() {
            return Err("expected exactly two entries");
        }
        println!("{}", super::product::multiply(six(&input)?, six(&y)?));
        return Ok(());
    }
    if mode == "--report" {
        return report_command(&input, second, args);
    }
    observe_command(&input, second, args)
}

fn echo_command(mode: &str, mut args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    let input = args.next().ok_or("expected comma-separated coordinates")?;
    if args.next().is_some() {
        return Err("expected one entry");
    }
    if mode == "--echo" {
        let [[a, b, c], [d, e, f], [g, h, i]] = super::unit::echo(six(&input)?);
        println!("{a},{b},{c},{d},{e},{f},{g},{h},{i}");
    } else {
        let [a, b, c, d, e, f, g, h, i] = numbers::<i128, 9>(&input)?;
        let x = super::unit::open_echo([[a, b, c], [d, e, f], [g, h, i]])
            .ok_or("no signed 32-bit mark gives these readings")?;
        let [[a, b, c], [d, e, f]] = x.0;
        println!("{a},{b},{c},{d},{e},{f}");
    }
    Ok(())
}

fn report_command(
    input: &str,
    second: Option<String>,
    mut args: impl Iterator<Item = String>,
) -> Result<(), &'static str> {
    let (entry, power) = match input.split_once('@') {
        Some((x, k)) => (six(x)?, k.parse().map_err(|_| "invalid scale exponent")?),
        None => (six(input)?, 0),
    };
    match (second, args.next()) {
        (None, None) => {
            let [x, y, z] = contribution(entry, power)?;
            println!("{x},{y},{z}");
        }
        (Some(request), None) => {
            let (h, w) = request.split_once(':').ok_or("expected PROBE:WEIGHTS")?;
            let r = answer(entry, power, six(h)?, numbers::<Part, 3>(w)?)?;
            println!("{request}:{r}");
        }
        _ => return Err("usage: --report ENTRY[@POWER] [PROBE:WEIGHTS]"),
    }
    Ok(())
}

fn observe_command(
    input: &str,
    second: Option<String>,
    args: impl ExactSizeIterator<Item = String>,
) -> Result<(), &'static str> {
    let first = six(input)?;
    let u = numbers::<i64, 3>(&second.ok_or("expected the three initial readings")?)?;
    // --observe SCORE READINGS [NEXT_PROBE] [PROBE:WEIGHTS:VALUE ...]
    let mut args = args.peekable();
    let probe = match args.next_if(|arg| !arg.contains(':')) {
        Some(text) => six(&text)?,
        None => ONE.step(Ungolden),
    };
    match observe(first, u, probe, args.map(|text| reply(&text)))? {
        Answer::Score(n) => println!("score={n}"),
        Answer::Missing { weights, at, step } => {
            // Fail before printing any request if either witness is too large.
            let [a, b] = first.0;
            let [x, y] = rivals(u, at, step)?;
            let score = |Six([p, q])| dot(a, p)?.checked_add(dot(b, q)?).ok_or(OVERFLOW);
            let scores = [(x, score(x)?), (y, score(y)?)];
            match weights {
                Some([x, y, z]) => {
                    let [[a, b, c], [d, e, f]] = probe.0;
                    println!("need {a},{b},{c},{d},{e},{f}:{x},{y},{z}");
                }
                None => println!("blind: choose a probe with a nonzero golden row"),
            }
            for (state, score) in scores {
                println!("possible {state} score={score}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GOLDEN, PLASTIC, small};

    #[test]
    fn spiral_repairs_one_replaced_word_but_six_ticks_can_tie() {
        use crate::unit::{open_spiral, spiral_mark};
        for bits in 2..=64 {
            let mask = u64::MAX >> (64 - bits);
            let top = 1_u64 << (bits - 1);
            let signal = |k| norm_tape::<2>(ONE.add(spiral_mark(k, mask)), 0, mask);
            let [a, b] = signal(1);
            let clean: [u64; 7] = array::from_fn(|t| {
                let word = if t < 3 { a } else { b };
                let t = t as i64;
                let drift = 250 - 9 * t + 5 * t * (t - 1) / 2;
                word.wrapping_add_signed(drift) & mask
            });
            let pair = [a, b].map(|n| n.wrapping_add(250) & mask);
            assert_eq!(open_spiral(pair, mask), Some((1, 250 & mask)));
            for t in 0..7 {
                let check = |delta| {
                    let mut received = clean;
                    received[t] = clean[t].wrapping_add(delta) & mask;
                    assert_eq!(repair_spiral(received, mask), Ok(pair));
                };
                for j in 0..bits {
                    check(mask << j);
                }
                if bits == 8 {
                    (0..=255).for_each(check);
                }
            }

            // A half-period shift and another legitimate quadratic
            // disagree only at the ends of the first six readings.
            let [c, d] = signal(1 ^ (top >> 1) as i64);
            let mut rival = [c, c, c, d, d, d];
            for (t, word) in rival.iter_mut().enumerate() {
                let t = t as i64;
                let q = (1 + t + t * (t - 1) / 2) as u64;
                let drift = a.wrapping_sub(c).wrapping_add(top.wrapping_mul(q));
                *word = word.wrapping_add(drift) & mask;
            }
            assert_eq!(rival, [a ^ top, a, a, b, b, b ^ top]);
        }
        assert!(repair_spiral([1, 2, 0, 0, 0, 0, 0], 255).is_err());
    }

    #[test]
    fn spiral_prefix_opens_every_width_and_rejects_an_impossible_difference() {
        use crate::unit::{open_spiral, spiral_mark};

        for width in 1..=64 {
            let mask = u64::MAX >> (64 - width);
            for k in [i64::MIN, -1, 1, 0x5555_5555_5555_5555] {
                let x = ONE.add(spiral_mark(k, mask));
                let [a, b] = norm_tape(x, mask, mask);
                let phase = k as u64 & (mask >> 1);
                assert_eq!(open_spiral([a, b], mask), Some((phase, mask)));
                assert_eq!(open_spiral([a, b ^ 1], mask), None);
            }
        }
    }

    #[test]
    fn spiral_switch_reads_through_wrapped_polynomial_drift() {
        use crate::unit::{open_spiral, spiral_mark};
        use std::fmt::Write;

        for bits in 1..=64 {
            let mask = u64::MAX >> (64 - bits);
            for phase in [0, -1, 0x5555_5555_5555_5555] {
                let x = ONE.add(spiral_mark(phase, mask));
                let [a, b] = norm_tape(x, 0, mask);
                for k in 1..=5 {
                    // Generate degree < k in the binomial basis by addition.
                    let mut drift = [mask, 7, u64::MAX - 2, 31, 5];
                    let mut tape = String::new();
                    let mut weighted = [0_u64; 6];
                    let mut prefix = weighted[..=k].iter_mut();
                    for t in 0..1 << k {
                        let sample = |last| {
                            let signal = if last { b } else { a };
                            signal.wrapping_add(drift[0]) & mask
                        };
                        if t != 0 {
                            tape.push(',');
                        }
                        write!(tape, "{}", sample(t + 1 == 1 << k)).unwrap();
                        if let Some(word) = prefix.next() {
                            *word = sample(t == k);
                        }
                        for j in 1..k {
                            drift[j - 1] = drift[j - 1].wrapping_add(drift[j]);
                        }
                    }
                    for end in (1..=k).rev() {
                        for i in 0..end {
                            weighted[i] = weighted[i + 1].wrapping_sub(weighted[i]);
                        }
                    }
                    let pair = spiral_pair(&tape, mask).unwrap();
                    assert_eq!(pair[1].wrapping_sub(pair[0]) & mask, weighted[0] & mask);
                    let expected = phase as u64 & (mask >> 1);
                    assert_eq!(open_spiral(pair, mask), Some((expected, mask)));
                }
            }
        }
        for bad in ["1", "1,2,3", "1,2,3,256"] {
            assert!(spiral_pair(bad, 255).is_err());
        }
    }

    fn cancels_quadratic(signs: impl Iterator<Item = i32>) -> bool {
        let mut moments = [0; 3];
        for (t, s) in signs.enumerate() {
            let t = t as i32;
            moments[0] += s;
            moments[1] += t * s;
            moments[2] += t * t * s;
        }
        moments == [0; 3]
    }

    #[test]
    fn spiral_sign_locked_meter_loses_a_bit_even_after_perfect_cancellation() {
        let cancels = |n, plus: u32| {
            cancels_quadratic((0..n).map(|t: i32| if plus >> t & 1 == 1 { 1 } else { -1 }))
        };
        for n in 1..8 {
            assert!(!(0..1 << n).any(|plus| cancels(n, plus)));
        }
        for (n, plus, distinct) in [(8, 0b0110_1001, 32), (12, 0b0101_1100_0101, 64)] {
            assert!(cancels(n, plus));
            let mut seen = [false; 256];
            for phase in 0..128 {
                let mark = crate::unit::spiral_mark(phase, 255);
                let [a, b] = norm_tape(ONE.add(mark), 0, 255);
                let mut sum = 0_u8;
                for t in 0..n {
                    let drift = (251 + 3 * t + 5 * t * (t - 1) / 2) as u8;
                    sum = if plus >> t & 1 == 1 {
                        sum.wrapping_add((b as u8).wrapping_add(drift))
                    } else {
                        sum.wrapping_sub((a as u8).wrapping_add(drift))
                    };
                }
                seen[sum as usize] = true;
            }
            assert_eq!(seen.into_iter().filter(|&v| v).count(), distinct);
        }
    }

    #[test]
    fn spiral_pauses_separate_two_phases_in_eight_ticks() {
        use crate::unit::{open_spiral, spiral_mark};

        // Padding with pauses includes every shorter schedule. All the
        // nonzero rows through seven ticks span only one direction.
        let rows = [
            [1, -1, -1, 0, 1, 1, -1, 0],
            [0, -1, 1, 1, 0, -1, -1, 1],
            [1, -1, -1, 1, -1, 1, 1, -1],
        ];
        for mut code in 0..3_i32.pow(7) {
            let mut row = [0; 8];
            for sign in &mut row[..7] {
                *sign = code % 3 - 1;
                code /= 3;
            }
            if cancels_quadratic(row.into_iter()) {
                assert_eq!(row, rows[0].map(|s| row[0] * s));
            }
        }
        for row in rows {
            assert!(cancels_quadratic(row.into_iter()));
        }

        // Sum two actual readings before the drift hits the common wire.
        let measure = |left: [u8; 2], right: [u8; 2]| {
            let mut sums = [0_u8; 3];
            for t in 0..8 {
                let i = t as i32;
                let drift = (250 - 9 * i + 5 * i * (i - 1) / 2) as u8;
                let word = left[usize::from(t == 0)]
                    .wrapping_add(right[usize::from(t == 7)])
                    .wrapping_add(drift);
                for (sum, row) in sums.iter_mut().zip(&rows) {
                    match row[t] {
                        1 => *sum = sum.wrapping_add(word),
                        -1 => *sum = sum.wrapping_sub(word),
                        _ => {}
                    }
                }
            }
            sums
        };
        let probes: [[u8; 2]; 128] = array::from_fn(|k| {
            let mark = spiral_mark(k as i64, 255);
            let [a, b] = norm_tape(ONE.add(mark), 0, 255);
            let delta = (b as u8).wrapping_sub(a as u8);
            assert_eq!(open_spiral([0, delta.into()], 255).unwrap().0, k as u64);
            [a as u8, b as u8]
        });
        for (i, left) in probes.iter().enumerate() {
            let x = left[1].wrapping_sub(left[0]);
            for (j, right) in probes.iter().enumerate() {
                let y = right[1].wrapping_sub(right[0]);
                let [first, last, dense] = measure(*left, *right);
                assert_eq!([first, last], [x, y]);
                assert_eq!(first.wrapping_sub(dense), y);
                assert_eq!(last.wrapping_add(dense), x);
                assert_eq!(measure(probes[i ^ 64], probes[j ^ 64])[2], dense);
            }
        }
    }

    #[test]
    fn translated_norm_recovers_the_mark_and_one_unknown_zero() {
        let mut seen = [false; 128];
        let mut lit = 0;
        let mut classes = [0; 8];
        for bits in 0_i128..64 {
            let x = Six(array::from_fn(|i| {
                array::from_fn(|j| (bits >> (3 * i + j)) & 1)
            }));
            let change = |[a, b, c]: Row| [a ^ c, a ^ b, a ^ b ^ c];
            let [a, b] = x.0.map(change);
            let occupied = (0..3).filter(|&i| a[i] | b[i] != 0).count();
            let tape = norm_tape::<7>(x, 0, 1);
            assert_eq!(tape[0], (occupied % 2) as u64);
            lit += tape[0];
            let b = norm_read(x.step(Plastic)) & 1;
            let c = norm_read(x.step(Plastic).step(Plastic)) & 1;
            classes[(tape[0] + 2 * b + 4 * (b ^ c)) as usize] += 1;
            // Independently take the ninth power in the residue field.
            let mut state = x;
            for value in tape {
                let n = (0..9).fold(ONE, |p, _| p.mul(state));
                assert_eq!(value, (n.part(0) & 1) as u64);
                let next = ONE.add(TURN.mul(state.sub(ONE)));
                state = Six(next.0.map(|row| row.map(|v| v & 1)));
            }
            for bias in 0..=1 {
                let report = tape.map(|v| v ^ bias);
                let index = report.iter().fold(0usize, |n, &v| 2 * n + v as usize);
                assert!(!seen[index]);
                seen[index] = true;
                assert_eq!(norm_open(report, 1), (x, bias));
            }
        }
        assert_eq!(lit, 36);
        assert_eq!(classes, [1, 9, 9, 9, 9, 9, 9, 9]);
        // Six ones, even with a known zero, need not mean the fixed point.
        let (other, bias) = norm_open([1, 1, 1, 1, 1, 1, 0], 1);
        assert_eq!(bias, 0);
        assert_ne!(other, ONE);
        assert!(seen.into_iter().all(|v| v));
        for width in 1..=64 {
            let mask = u64::MAX >> (64 - width);
            let edge = Part::from(mask);
            let x = Six([[edge, 0, edge / 2], [edge - 1, 1, edge]]);
            assert_eq!(norm_open(norm_tape(x, mask, mask), mask), (x, mask));
        }
    }

    #[test]
    fn one_scalar_resolves_only_the_requested_score() {
        let state = Six([[3, 1, 4], [1, 5, 9]]);
        let u = state.plastic_trace();
        for i in 0..729 {
            let probe = small(i);
            let question = small((i * 137 + 1) % 729);
            let score = |x: Six| (0..6).map(|j| question.part(j) * x.part(j)).sum::<Part>();
            match observe(question, u, probe, std::iter::empty()).unwrap() {
                Answer::Score(n) => assert_eq!(n, score(state)),
                Answer::Missing { weights, at, step } => {
                    let [x, y] = rivals(u, at, step).unwrap();
                    assert_ne!(score(x), score(y));
                    assert_eq!(x.plastic_trace(), u);
                    assert_eq!(y.plastic_trace(), u);
                    let moved = |x: Six| x.mul(probe).plastic_trace();
                    let Some(w) = weights else {
                        assert_eq!(moved(x), moved(y));
                        continue;
                    };
                    let r = dot(w, moved(state)).unwrap();
                    let ask = |r| observe(question, u, probe, std::iter::once(Ok((probe, w, r))));
                    assert_eq!(ask(r), Ok(Answer::Score(score(state))));
                    assert_eq!(ask(r + 1), Err(INCOMPATIBLE));
                }
            }
        }
        let bill = Six([[2, -2, 0], [1, -1, 0]]);
        assert_eq!(
            observe(bill, u, PLASTIC, std::iter::empty()),
            Ok(Answer::Score(0))
        );
    }

    #[test]
    fn retaining_both_reports_answers_a_different_queue_question() {
        let jobs = Six([[1, -1, 0]; 2]);
        let priority = Six([[1, -1, 0], [0; 3]]);
        let probe = ONE.step(Ungolden);
        let read = |x: Six| {
            let [a, b, _] = x.step(Ungolden).plastic_trace();
            (x.plastic_trace(), (probe, [1, -1, 0], a - b))
        };
        let (u, reply) = read(Six([[3, 1, 4], [1, 5, 9]]));
        let (other, same) = read(Six([[5, 1, 4], [2, 5, 9]]));
        assert_eq!(same, reply);
        let ask = |q, u, r| observe(q, u, probe, std::iter::once(Ok(r)));
        assert_eq!(ask(jobs, other, reply), Ok(Answer::Score(1)));
        assert_eq!(ask(jobs, u, reply), Ok(Answer::Score(-2)));
        assert_eq!(ask(priority, u, reply), Ok(Answer::Score(2)));
        let (v, changed) = read(Six([[4, 1, 4], [0, 5, 9]]));
        assert_eq!(ask(jobs, v, changed), Ok(Answer::Score(-2)));
        assert_eq!(ask(priority, v, changed), Ok(Answer::Score(3)));
        assert!(matches!(
            ask(Six::unit(2), u, reply),
            Ok(Answer::Missing { .. })
        ));
    }

    #[test]
    fn adjacent_comparisons_settle_the_endpoints_but_not_the_total() {
        let x = Six([[3, 1, 4], [1, 5, 9]]);
        let u = x.plastic_trace();
        let inverse = ONE.step(Ungolden);
        let first = (inverse, [1, -1, 0], -10);
        let second = (GOLDEN, [0, 1, -1], -15);
        let ends = Six([[1, 0, -1]; 2]);
        let ask = |q, reports: &[Reply]| observe(q, u, inverse, reports.iter().copied().map(Ok));
        for reports in [[first, second, first], [second, first, second]] {
            assert_eq!(ask(ends, &reports), Ok(Answer::Score(-9)));
            let total = Six([[1; 3]; 2]);
            let Answer::Missing {
                at,
                step,
                weights: Some(w),
            } = ask(total, &reports).unwrap()
            else {
                panic!("differences alone do not determine the total")
            };
            let sums = rivals(u, at, step).unwrap().map(|state| {
                assert_eq!(state.plastic_trace(), u);
                for (probe, weights, value) in reports {
                    assert_eq!(answer(state, 0, probe, weights), Ok(value));
                }
                state.0.iter().flatten().sum::<Part>()
            });
            assert_ne!(sums[0], sums[1]);
            let third = (inverse, w, answer(x, 0, inverse, w).unwrap());
            assert_eq!(ask(total, &[first, second, third]), Ok(Answer::Score(23)));
        }
        // Both pass separately, but A0-A1=2 and A0+A1=3 have different parity.
        let odd_sum = (inverse, [1, 1, 0], 13);
        assert!(matches!(ask(ends, &[odd_sum]), Ok(Answer::Missing { .. })));
        assert_eq!(ask(ends, &[first, odd_sum]), Err(INCOMPATIBLE));
        assert_eq!(ask(ends, &[odd_sum, first]), Err(INCOMPATIBLE));
        let stale = (inverse, [1, -1, 0], -5);
        assert_eq!(ask(ends, &[first, second, stale]), Err(INCOMPATIBLE));
    }

    #[test]
    fn every_undecided_score_has_two_integer_witnesses_and_one_sufficient_request() {
        let next = GOLDEN.add(PLASTIC.mul(GOLDEN));
        for i in 0..729 {
            let entry = small(i);
            let u = entry.plastic_trace();
            let question = small((i * 149 + 13) % 729);
            let score = |x: Six| (0..6).map(|j| question.part(j) * x.part(j)).sum::<Part>();
            let read = |x: Six, h, w| dot(w, x.mul(h).plastic_trace()).unwrap();
            let reports = [small((i * 7) % 729), small((i * 31 + 1) % 729)].map(|h| {
                let w = h.0[0];
                (h, w, read(entry, h, w))
            });
            let ask =
                |rs: &[Reply]| observe(question, u, next, rs.iter().copied().map(Ok)).unwrap();
            let expected = Answer::Score(score(entry));
            match ask(&reports) {
                Answer::Missing { at, step, weights } => {
                    let scores = rivals(u, at, step).unwrap().map(|x| {
                        assert_eq!(x.plastic_trace(), u);
                        for (h, w, r) in reports {
                            assert_eq!(read(x, h, w), r);
                        }
                        score(x)
                    });
                    assert_ne!(scores[0], scores[1]);
                    let w = weights.unwrap();
                    let third = (next, w, read(entry, next, w));
                    assert_eq!(ask(&[reports[0], reports[1], third]), expected);
                }
                known => assert_eq!(known, expected),
            }
        }
    }

    #[test]
    fn both_plastic_trees_answer_the_same_question_only_with_the_same_leaf_weights() {
        use crate::Unplastic;

        let probe = ONE.step(Ungolden);
        let w = [1, 0, 0];
        let leaf = |x, k| (contribution(x, k).unwrap(), answer(x, k, probe, w).unwrap());
        let join =
            |(u, r): (Row, Part), (v, s): (Row, Part)| (array::from_fn(|j| u[j] + v[j]), r + s);
        let score = |(u, r)| observe(ONE, u, probe, std::iter::once(Ok((probe, w, r))));
        // Full-state reference uses multiplication, not transposed requests.
        let z = ONE.step(Unplastic);
        let p = z.mul(z);
        let q = z.mul(p);
        let short = |x, y| p.mul(x).add(q.mul(y));
        let long = |x, y| z.mul(x).add(p.mul(q).mul(y));
        for [a, b, c] in [[ONE, GOLDEN, PLASTIC], [small(43), small(251), small(599)]] {
            let left = short(short(b, c), a);
            assert_eq!(left, long(short(a, b), c));
            for k in 0..=12 {
                let ab_c = join(join(leaf(a, k + 1 + 2), leaf(b, k + 1 + 3)), leaf(c, k + 5));
                let bc_a = join(join(leaf(b, k + 2 + 2), leaf(c, k + 2 + 3)), leaf(a, k + 3));
                assert_eq!(ab_c, bc_a);
                let direct = (0..k).fold(left, |x, _| x.step(Unplastic));
                assert_eq!(ab_c.0, direct.plastic_trace());
                assert_eq!(score(ab_c), Ok(Answer::Score(direct.part(0))));
            }
        }
        let stitched = join(join(leaf(ONE, 3), leaf(GOLDEN, 4)), leaf(PLASTIC, 5));
        let by_position = join(join(leaf(ONE, 4), leaf(GOLDEN, 5)), leaf(PLASTIC, 3));
        assert_eq!(score(stitched), Ok(Answer::Score(-1)));
        assert_eq!(score(by_position), Ok(Answer::Score(0)));
        assert_eq!(score((stitched.0, 1)), Err(INCOMPATIBLE));
    }

    #[test]
    fn balance_requires_more_than_recovery() {
        // Build the actual six columns, independently of the score decoder.
        let balanced = |h: Six, k: Six| {
            let column = |i| [h, k].map(|p| Six::unit(i).mul(p).plastic_trace());
            let cols: [_; 6] = array::from_fn(column);
            let gram = |i: usize, j: usize| {
                dot(cols[i][0], cols[j][0]).unwrap() + dot(cols[i][1], cols[j][1]).unwrap()
            };
            let gain = gram(0, 0);
            gain > 0 && (0..6).all(|i| (0..=i).all(|j| gram(i, j) == if i == j { gain } else { 0 }))
        };
        let inverse = ONE.step(Ungolden);
        for i in 0..729 {
            let probe = small(i);
            assert_eq!(
                balanced(ONE, probe),
                probe == inverse || probe == ONE.sub(GOLDEN)
            );
        }
        assert!(balanced(ONE.add(GOLDEN), Six([[-3, 0, 0], [2, 0, 0]])));
        assert!(!balanced(PLASTIC, inverse.mul(PLASTIC)));
    }
}
