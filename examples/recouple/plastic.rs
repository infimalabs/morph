//! Score several filters on one frozen signal. Each site keeps two gaps;
//! a reader need not fetch both, or even choose the same cut at every site.
use morph::ring::Plastic;
use std::error::Error;

const ZERO: Plastic = Plastic([0; 3]);
type Pair = [Plastic; 2];

// t = 1/ρ. The parent width and the variance factors are all powers of t.
fn scale(x: Plastic, power: usize) -> Option<Plastic> {
    (0..power).try_fold(x, |v, _| v.checked_div_rho())
}

// Each packet is ρ⁵ times its local mean: three integer leaves A,B,C
// give Aρ²+Bρ+C. A singleton is a constant triple since ρ⁵=ρ²+ρ+1.
fn fold<T>(
    cells: &[i16],
    start: usize,
    tick: usize,
    packet: fn([i128; 3], usize) -> Option<T>,
    visit: &mut impl FnMut(usize, usize, [T; 3]) -> Option<T>,
) -> Option<T> {
    match cells {
        [x] => return packet([i128::from(*x); 3], tick),
        [a, b, c] => return packet([*c, *b, *a].map(i128::from), tick),
        _ => {}
    }
    let n = cells.len() / 3;
    let a = fold(&cells[..n], start, tick + 3, packet, visit)?;
    let b = fold(&cells[n..2 * n], start + n, tick + 4, packet, visit)?;
    let c = fold(&cells[2 * n..], start + 2 * n, tick + 5, packet, visit)?;
    visit(start, cells.len(), [a, b, c])
}

// Images of 1, ρ, ρ². Masking individual coefficients is integer-linear
// but does not commute with multiplying a packet by a plastic share.
#[derive(Clone, Copy, Default, PartialEq)]
struct Rule([Plastic; 3]);

impl Rule {
    fn leaf([c, b, a]: [i128; 3], tick: usize) -> Option<Self> {
        let level = |x, power| scale(Plastic([x, 0, 0]), tick + power);
        Some(Self([level(c, 5)?, level(b, 4)?, level(a, 3)?]))
    }

    fn apply(&self, value: Plastic) -> Option<Plastic> {
        let mut result = [0i128; 3];
        for (x, image) in value.0.into_iter().zip(&self.0) {
            for (y, &k) in result.iter_mut().zip(&image.0) {
                *y = y.checked_add(x.checked_mul(k)?)?;
            }
        }
        Some(Plastic(result))
    }

    // L(M+qD)+R(M−pD) = (L+R)(M) + L(D) − (L+R)(pD).
    // The output weights already include each leaf's absolute volume.
    fn join(left: &Self, right: &Self, power: usize) -> Option<(Self, Self)> {
        let mut parent = Self::default();
        for (i, col) in parent.0.iter_mut().enumerate() {
            *col = left.0[i].checked_add(right.0[i])?;
        }
        let mut gap = parent;
        for _ in 0..power {
            // Precompose with t=1/ρ: (1,ρ,ρ²) maps to (ρ²−1,1,ρ).
            let [a, b, c] = gap.0;
            gap.0 = [c.checked_sub(a)?, a, b];
        }
        for (col, &l) in gap.0.iter_mut().zip(&left.0) {
            *col = l.checked_sub(*col)?;
        }
        Some((parent, gap))
    }
}

// A|BC, B|C -> A|B, AB|C. Use raw gaps so both shears stay in Z[ρ].
fn turn([outer, inner]: Pair) -> Option<Pair> {
    let ab = outer.checked_sub(scale(inner, 3)?)?;
    Some([ab, inner.checked_add(scale(ab, 2)?)?])
}

#[derive(Clone, Copy, Default)]
struct Reader {
    turned: bool,
    held: [Option<Plastic>; 2],
}

impl Reader {
    // Choose a one-gap description if possible. Once one axis is held,
    // request at most its mate: together they answer every later filter.
    fn orient(&mut self, [a, b, c]: [Rule; 3]) -> Option<(Rule, [Rule; 2])> {
        let turned = || {
            let (ab, e) = Rule::join(&a, &b, 2)?;
            let (total, outer) = Rule::join(&ab, &c, 1)?;
            Some((total, [e, outer]))
        };
        if self.turned {
            return turned();
        }
        let (bc, inner) = Rule::join(&b, &c, 2)?;
        let (total, outer) = Rule::join(&a, &bc, 3)?;
        let pair = [outer, inner];
        if self.held == [None; 2] && !pair.contains(&Rule::default()) {
            let other = turned()?;
            if other.1.contains(&Rule::default()) {
                self.turned = true;
                return Some(other);
            }
        }
        Some((total, pair))
    }
}

struct Signal {
    len: usize,
    root: Plastic,
    gaps: Vec<Pair>,
}

impl Signal {
    fn capture(cells: &[i16]) -> Option<Self> {
        if 3_usize.pow(cells.len().checked_ilog(3)?) != cells.len() {
            return None;
        }
        let mut gaps = Vec::with_capacity(cells.len() / 6);
        let root = fold(
            cells,
            0,
            0,
            |v, _| Some(Plastic(v)),
            &mut |_, _, [a, b, c]: [Plastic; 3]| {
                let inner = b.checked_sub(c)?;
                let bc = c.checked_add(scale(inner, 2)?)?;
                let outer = a.checked_sub(bc)?;
                gaps.push([outer, inner]);
                bc.checked_add(scale(outer, 3)?)
            },
        )?;
        Some(Self {
            len: cells.len(),
            root,
            gaps,
        })
    }

    fn score(
        &self,
        readers: &mut [Reader],
        filter: &[i16],
        mut read: impl FnMut(usize, usize, &'static str),
    ) -> Option<Plastic> {
        if filter.len() != self.len || readers.len() != self.gaps.len() {
            return None;
        }
        let mut sites = readers.iter_mut().zip(&self.gaps);
        let mut detail = ZERO;
        let rule = fold(filter, 0, 0, Rule::leaf, &mut |start, len, children| {
            let (reader, source) = sites.next()?;
            let (parent, query) = reader.orient(children)?;
            let axes = if reader.turned {
                ["A|B", "AB|C"]
            } else {
                ["A|BC", "B|C"]
            };
            for (i, name) in axes.into_iter().enumerate() {
                if query[i] == Rule::default() {
                    continue;
                }
                let value = match reader.held[i] {
                    Some(value) => value,
                    None => {
                        let value = if reader.turned {
                            turn(*source)?[i]
                        } else {
                            source[i]
                        };
                        read(start, len, name);
                        reader.held[i] = Some(value);
                        value
                    }
                };
                detail = detail.checked_add(query[i].apply(value)?)?;
            }
            Some(parent)
        })?;
        rule.apply(self.root)?.checked_add(detail)
    }
}

fn cells(row: &str) -> Result<Vec<i16>, &'static str> {
    row.split(',')
        .map(|x| x.parse().map_err(|_| "expected comma-separated i16 levels"))
        .collect()
}

pub(super) fn run(mut args: impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let signal = Signal::capture(&cells(&args.next().ok_or("missing signal")?)?)
        .ok_or("expected a power of three cells within coefficient range")?;
    let mut readers = vec![Reader::default(); signal.gaps.len()];
    let mut args = args.peekable();
    if args.peek().is_none() {
        return Err("supply at least one filter after the signal".into());
    }
    let mean = scale(signal.root, 5).ok_or("mean coefficient overflow")?;
    println!("mean={:?} in (1,rho,rho^2)", mean.0);
    for (index, row) in args.enumerate() {
        let mut new = 0;
        let result = signal
            .score(&mut readers, &cells(&row)?, |start, len, name| {
                println!("  read [{}..{}) {name}", start, start + len);
                new += 1;
            })
            .ok_or("filter length mismatch or coefficient overflow")?;
        println!(
            "filter={} new={new} score={:?} approx={:.9}",
            index + 1,
            result.0,
            result.value()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // No merges: compute each leaf's mass from its base-three address.
    fn direct(x: &[i16], f: &[i16]) -> Plastic {
        let mut sum = ZERO;
        for (mut i, (&a, &b)) in x.iter().zip(f).enumerate() {
            let mut v = Plastic([i128::from(a) * i128::from(b), 0, 0]);
            for _ in 0..x.len().ilog(3) {
                for _ in 0..3 + i % 3 {
                    v = v.checked_div_rho().unwrap();
                }
                i /= 3;
            }
            sum = sum.checked_add(v).unwrap();
        }
        sum
    }

    #[test]
    fn switch_cuts_and_reuse_the_same_two_answers() {
        for depth in 2..=4 {
            let n = 3_usize.pow(depth);
            let x: Vec<_> = (0..n).map(|i| (i % 7) as i16 - 3).collect();
            let signal = Signal::capture(&x).unwrap();
            let left: Vec<_> = (0..n).map(|i| i16::from(i < n / 3)).collect();
            let right: Vec<_> = (0..n).map(|i| i16::from(i >= n * 2 / 3)).collect();
            for (a, b, name) in [(&left, &right, "A|BC"), (&right, &left, "AB|C")] {
                let mut readers = vec![Reader::default(); signal.gaps.len()];
                let mut reads = Vec::new();
                for (filter, count) in [(a, 1), (a, 1), (b, 2), (a, 2)] {
                    let score = signal.score(&mut readers, filter, |i, len, axis| {
                        reads.push((i, len, axis));
                    });
                    assert_eq!(score, Some(direct(&x, filter)));
                    assert_eq!(reads.len(), count);
                    assert_eq!(reads[0], (0, n, name));
                }
                let mut individual = vec![0; n];
                individual[n / 3] = 1;
                for f in [individual, x.clone(), x.iter().copied().rev().collect()] {
                    let score = signal.score(&mut readers, &f, |_, len, _| {
                        assert!(len < n && len > 3);
                    });
                    assert_eq!(score, Some(direct(&x, &f)));
                }
            }
        }
    }

    #[test]
    fn an_exact_packet_needs_no_differences() {
        for x in [vec![7], vec![i16::MIN, 3, i16::MAX]] {
            let signal = Signal::capture(&x).unwrap();
            for i in 0..x.len() {
                let mut f = vec![0; x.len()];
                f[i] = -1;
                let score = signal.score(&mut [], &f, |_, _, _| panic!("extra read"));
                assert_eq!(score, Some(direct(&x, &f)));
            }
        }
    }

    #[test]
    fn swapped_digits_hide_a_move_from_the_mean() {
        let ab = [0, 1, 0, 0, 0, 0, 0, 0, 0];
        let ba = [0, 0, 0, 1, 0, 0, 0, 0, 0];
        let [s, t] = [ab, ba].map(|x| Signal::capture(&x).unwrap());
        assert_eq!(s.root, t.root);
        let ask = |s: &Signal| s.score(&mut [Reader::default()], &ab, |_, _, _| {});
        assert_eq!(ask(&s), Some(direct(&ab, &ab)));
        assert_eq!(ask(&t), Some(ZERO));
        assert_ne!(ask(&s), ask(&t));
        assert!(Signal::capture(&[]).is_none());
        assert!(Signal::capture(&ab[..8]).is_none());
        let short = s.score(&mut [Reader::default()], &ab[..3], |_, _, _| {});
        assert!(short.is_none());
    }
}
