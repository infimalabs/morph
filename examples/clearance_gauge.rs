//! Transport calibrated marks and one depth, not the image.
use std::cmp::Ordering;
use std::fmt;
use std::io::Read;
use std::str::{FromStr, SplitWhitespace};

type Stamp = [u64; 2]; // exposure, calibration version
const DEMO: &str = "marks 7 3 1 2 2 4 4 4 1 2 3 4\ndepth 7 3 2\ngauge 1 0 1 3\n";

struct Packet {
    stamp: Stamp,
    depth_stamp: Stamp,
    rays: [[i16; 3]; 2],
    fractions: [[i16; 2]; 2],
    depth: i32,
    axis: [i16; 3],
    limit: i32,
}

fn tag(input: &mut SplitWhitespace<'_>, expected: &'static str) -> Result<(), String> {
    if input.next() == Some(expected) {
        Ok(())
    } else {
        Err(format!("expected {expected}"))
    }
}

fn fields<T: FromStr + Copy + Default, const N: usize>(
    input: &mut SplitWhitespace<'_>,
) -> Result<[T; N], &'static str> {
    let mut row = [T::default(); N];
    for value in &mut row {
        *value = input
            .next()
            .ok_or("missing numeric field")?
            .parse()
            .map_err(|_| "invalid numeric field")?;
    }
    Ok(row)
}

fn parse(text: &str) -> Result<Packet, String> {
    let mut input = text.split_whitespace();
    tag(&mut input, "marks")?;
    let stamp = fields(&mut input)?;
    let rays = [fields(&mut input)?, fields(&mut input)?];
    let fractions = [fields(&mut input)?, fields(&mut input)?];
    tag(&mut input, "depth")?;
    let depth_stamp = fields(&mut input)?;
    let [depth] = fields(&mut input)?;
    tag(&mut input, "gauge")?;
    let axis = fields(&mut input)?;
    let [limit] = fields(&mut input)?;
    if input.next().is_some() {
        return Err("unexpected additional field".into());
    }
    Ok(Packet {
        stamp,
        depth_stamp,
        rays,
        fractions,
        depth,
        axis,
        limit,
    })
}

#[derive(Clone, Copy)]
struct Fraction {
    num: i128,
    den: i128,
}

impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (mut a, mut b) = (self.num.abs(), self.den);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        if self.den == a {
            write!(f, "{}", self.num / a)
        } else {
            write!(f, "{}/{}", self.num / a, self.den / a)
        }
    }
}

#[derive(Clone, Copy)]
struct Bound {
    value: Fraction,
    closed: bool,
}

type Bounds = [Option<Bound>; 2]; // missing lower/upper is −∞/+∞ respectively

struct Gauge {
    start: i128,         // g·r_A numerator
    end: i128,           // g·r_B numerator
    divisors: [i128; 3], // r_A, r_B, g
    z: i128,
}

impl Gauge {
    // Compose the calibrated-edge depth z_B=z*q/(1-q) with signed
    // orthographic separation. The input field widths bound every product.
    fn at(&self, q: i128, den: i128) -> Fraction {
        let [a, b, g] = self.divisors;
        Fraction {
            num: self.z * (self.end * a * q - self.start * b * (den - q)),
            den: a * b * g * (den - q),
        }
    }

    fn bounds(&self, [[lo, ld], [hi, hd]]: [[i128; 2]; 2]) -> Bounds {
        let bound = |q, den, closed| {
            Some(Bound {
                value: self.at(q, den),
                closed,
            })
        };
        if self.end == 0 {
            return [bound(0, 1, true); 2];
        }
        let mut bounds = [
            if lo > 0 {
                bound(lo, ld, true)
            } else {
                bound(0, 1, false)
            },
            if hi < hd { bound(hi, hd, true) } else { None },
        ];
        if self.end < 0 {
            bounds.swap(0, 1);
        }
        bounds
    }
}

fn compare_zone([lo, hi]: Bounds, limit: i32) -> &'static str {
    let cmp = |b: Bound| b.value.num.cmp(&(i128::from(limit) * b.value.den));
    if hi.is_some_and(|b| cmp(b) != Ordering::Greater) {
        "pass"
    } else if lo
        .is_some_and(|b| cmp(b) == Ordering::Greater || (!b.closed && cmp(b) == Ordering::Equal))
    {
        "reject"
    } else {
        "unresolved: fraction band straddles limit"
    }
}

fn describe([lo, hi]: Bounds) -> String {
    let (left, a) = lo.map_or_else(
        || ('(', "-inf".into()),
        |b| (if b.closed { '[' } else { '(' }, b.value.to_string()),
    );
    let (right, b) = hi.map_or_else(
        || (')', "+inf".into()),
        |b| (if b.closed { ']' } else { ')' }, b.value.to_string()),
    );
    format!("{left}{a},{b}{right}")
}

fn clearance(packet: &Packet) -> Result<Bounds, &'static str> {
    if packet.stamp != packet.depth_stamp {
        return Err("inconsistent: mismatched exposure or calibration");
    }
    let [[au, av, aw], [bu, bv, bw]] = packet.rays.map(|ray| ray.map(i128::from));
    if packet.depth <= 0 || aw <= 0 || bw <= 0 {
        return Err("inconsistent: depth and ray divisors must be positive");
    }
    let [gx, gy, g] = packet.axis.map(i128::from);
    if g <= 0 || gx * gx + gy * gy != g * g {
        return Err("inconsistent: expected an oriented unit gauge axis");
    }
    if au * bw == bu * aw && av * bw == bv * aw {
        return Err("unresolved: end-on rays give no midpoint fraction");
    }
    let q @ [[lo, ld], [hi, hd]] = packet.fractions.map(|x| x.map(i128::from));
    if ld <= 0 || hd <= 0 || lo * hd > hi * ld || hi <= 0 || lo >= ld {
        return Err("inconsistent: fraction band misses physical depths or is invalid");
    }
    let gauge = Gauge {
        start: gx * au + gy * av,
        end: gx * bu + gy * bv,
        divisors: [aw, bw, g],
        z: i128::from(packet.depth),
    };
    Ok(gauge.bounds(q))
}

fn report(packet: &Packet) -> String {
    let [exposure, calibration] = packet.stamp;
    let limit = packet.limit;
    let header = format!("exposure={exposure} calibration={calibration} limit={limit} mm");
    match clearance(packet) {
        Ok(bounds) => format!(
            "{header} clearance={} mm {}",
            describe(bounds),
            compare_zone(bounds, limit)
        ),
        Err(reason) => format!("{header} {reason}"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let file = args.next();
    if args.next().is_some() {
        return Err("usage: clearance_gauge [FILE|-]".into());
    }
    let packet = if let Some(file) = file {
        let text = if file == "-" {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text)?;
            text
        } else {
            std::fs::read_to_string(file)?
        };
        parse(&text)?
    } else {
        parse(DEMO)?
    };
    println!("{}", report(&packet));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn midpoint_fraction(a: [i16; 3], b: [i16; 3]) -> [i16; 2] {
        let [au, _, az] = a.map(i128::from);
        let [bu, _, bz] = b.map(i128::from);
        // Project A, the actual 3D midpoint and B onto the U axis by
        // homogeneous division, then take the ratio of the two U spans.
        let (mu, mz) = (au + bu, az + bz);
        let num = (mu * az - au * mz) * bz;
        let den = (bu * az - au * bz) * mz;
        [
            i16::try_from(num * den.signum()).unwrap(),
            i16::try_from(den.abs()).unwrap(),
        ]
    }

    fn table(a: [i16; 3], b: [i16; 3], q: [[i16; 2]; 2], axis: [i16; 3], limit: i32) -> String {
        let [au, av, aw] = a;
        let [bu, bv, bw] = b;
        let [[lo, ld], [hi, hd]] = q;
        let [gx, gy, g] = axis;
        format!(
            "marks 7 3 {au} {av} {aw} {bu} {bv} {bw} {lo} {ld} {hi} {hd}\ndepth 7 3 {aw}\ngauge {gx} {gy} {g} {limit}\n"
        )
    }

    #[test]
    fn clearance_gauge_matches_direct_projection_and_scale() {
        let (a, b) = ([1, 2, 2], [4, 4, 4]);
        let q = midpoint_fraction(a, b);
        let p = parse(&table(a, b, [q; 2], [1, 0, 1], 3)).unwrap();
        let (a2, b2) = (a.map(|x| 2 * x), b.map(|x| 2 * x));
        let q2 = midpoint_fraction(a2, b2);
        let projected =
            |[x, y, z]: [i16; 3]| [f64::from(x) / f64::from(z), f64::from(y) / f64::from(z)];
        let sum = |a: [i16; 3], b: [i16; 3]| std::array::from_fn(|i| a[i] + b[i]);
        assert_eq!(
            [a, sum(a, b), b].map(projected),
            [a2, sum(a2, b2), b2].map(projected)
        );
        assert_eq!(
            i32::from(q[0]) * i32::from(q2[1]),
            i32::from(q2[0]) * i32::from(q[1])
        );
        let doubled =
            parse(&table(a, b, [q; 2], [1, 0, 1], 3).replace("depth 7 3 2", "depth 7 3 4"))
                .unwrap();
        for (packet, scale, decision) in [(p, 1, "pass"), (doubled, 2, "reject")] {
            let direct = scale * (b[0] - a[0]);
            assert!(
                report(&packet).ends_with(&format!("clearance=[{direct},{direct}] mm {decision}"))
            );
        }
        let edge_band = [
            midpoint_fraction(a, [2, 2, 2]),
            midpoint_fraction(a, [6, 6, 6]),
        ];
        assert_eq!(
            report(&parse(&table(a, b, edge_band, [1, 0, 1], 3)).unwrap()),
            "exposure=7 calibration=3 limit=3 mm clearance=[1,5] mm unresolved: fraction band straddles limit"
        );
        // Signed 3–4–5 gauge is not a re-scaled horizontal pixel span.
        assert!(
            report(&parse(&table(a, b, [q; 2], [3, 4, 5], 4)).unwrap())
                .ends_with("clearance=[17/5,17/5] mm pass")
        );
    }

    #[test]
    fn clearance_gauge_preserves_open_and_unbounded_ends() {
        let (a, b) = ([1, 2, 2], [4, 4, 4]);
        let check = |q, axis, limit| report(&parse(&table(a, b, q, axis, limit)).unwrap());
        assert!(check([[1, 2], [1, 1]], [1, 0, 1], 0).ends_with("clearance=[1,+inf) mm reject"));
        assert!(check([[1, 2], [1, 1]], [-1, 0, 1], -1).ends_with("clearance=(-inf,-1] mm pass"));
        assert!(check([[0, 1], [1, 2]], [1, 0, 1], -1).ends_with("clearance=(-1,1] mm reject"));
        assert!(check([[0, 1], [1, 2]], [-1, 0, 1], 1).ends_with("clearance=[-1,1) mm pass"));
        assert!(
            report(&parse(&table(a, [0, 1, 4], [[0, 1], [1, 1]], [1, 0, 1], -1)).unwrap())
                .ends_with("clearance=[-1,-1] mm pass")
        );
    }

    #[test]
    fn clearance_gauge_distinguishes_bad_evidence_from_uncertainty() {
        for (old, new, outcome) in [
            ("depth 7 3", "depth 8 3", "mismatched exposure"),
            ("depth 7 3", "depth 7 4", "mismatched exposure"),
            ("depth 7 3 2", "depth 7 3 0", "must be positive"),
            ("4 4 4", "2 4 4", "end-on"),
            ("gauge 1 0 1", "gauge 1 1 1", "unit gauge"),
            ("1 2 3 4\n", "1 1 2 1\n", "misses physical depths"),
            ("1 2 3 4\n", "-1 2 0 1\n", "misses physical depths"),
            ("1 2 3 4\n", "3 4 1 2\n", "misses physical depths"),
        ] {
            assert!(report(&parse(&DEMO.replace(old, new)).unwrap()).contains(outcome));
        }
        assert!(parse(&DEMO.replace("depth", "range")).is_err());
    }
}
