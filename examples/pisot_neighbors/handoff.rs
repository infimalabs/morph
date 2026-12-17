//! Exact side information for *one completed window*. This is not a rolling digit buffer.
use super::{WIDTH, census};
use std::{collections::BTreeMap, ops::Range};

fn bits(count: usize) -> u32 {
    usize::BITS - (count - 1).leading_zeros()
}
fn push16(out: &mut Vec<u8>, n: usize) {
    out.extend(u16::try_from(n).unwrap().to_le_bytes())
}
fn key<const N: usize>(row: &[u8]) -> [i16; N] {
    std::array::from_fn(|i| i16::from_le_bytes([row[2 * i], row[2 * i + 1]]))
}
fn search<const N: usize>(
    mut r: Range<usize>,
    wanted: [i16; N],
    at: impl Fn(usize) -> [i16; N],
) -> Option<usize> {
    while r.start < r.end {
        let mid = r.start + (r.end - r.start) / 2;
        match at(mid).cmp(&wanted) {
            std::cmp::Ordering::Less => r.start = mid + 1,
            std::cmp::Ordering::Greater => r.end = mid,
            std::cmp::Ordering::Equal => return Some(mid),
        }
    }
    None
}
// u16 source count; sorted (i16[S] key, u16 start) rows; u16 final end;
// sorted i16[T] target tuples per source. All little endian; no padding or pointers on wire.
struct Index<const S: usize, const T: usize>(Box<[u8]>);
impl<const S: usize, const T: usize> Index<S, T> {
    const ROW: usize = 2 * S + 2;
    fn build(mut pairs: Vec<([i16; S], [i16; T])>) -> Self {
        pairs.sort_unstable();
        pairs.dedup();
        let groups = || pairs.chunk_by(|a, b| a.0 == b.0);
        let n = groups().count();
        let mut bytes = Vec::with_capacity(4 + Self::ROW * n + 2 * T * pairs.len());
        push16(&mut bytes, n);
        let mut start = 0;
        for g in groups() {
            for x in g[0].0 {
                bytes.extend(x.to_le_bytes())
            }
            push16(&mut bytes, start);
            start += g.len();
        }
        push16(&mut bytes, start);
        for (_, target) in pairs {
            for x in target {
                bytes.extend(x.to_le_bytes())
            }
        }
        Self(bytes.into_boxed_slice())
    }
    fn u16(&self, i: usize) -> usize {
        usize::from(u16::from_le_bytes([self.0[i], self.0[i + 1]]))
    }
    fn sources(&self) -> usize {
        self.u16(0)
    }
    fn source(&self, i: usize) -> [i16; S] {
        key(&self.0[2 + i * Self::ROW..])
    }
    fn range(&self, i: usize) -> Range<usize> {
        let off = 2 + i * Self::ROW + 2 * S;
        let end = if i + 1 == self.sources() {
            off + 2
        } else {
            off + Self::ROW
        };
        self.u16(off)..self.u16(end)
    }
    fn target(&self, i: usize) -> [i16; T] {
        key(&self.0[4 + self.sources() * Self::ROW + i * 2 * T..])
    }
    fn fiber(&self, source: [i16; S]) -> Option<Range<usize>> {
        search(0..self.sources(), source, |i| self.source(i)).map(|i| self.range(i))
    }
    fn encode(&self, source: [i16; S], target: [i16; T]) -> Option<usize> {
        let r = self.fiber(source)?;
        let start = r.start;
        search(r, target, |i| self.target(i)).map(|i| i - start)
    }
    fn decode(&self, source: [i16; S], rank: usize) -> Option<[i16; T]> {
        let r = self.fiber(source)?;
        (rank < r.len()).then(|| self.target(r.start + rank))
    }
}
fn report<const S: usize, const T: usize>(
    w: usize,
    name: &str,
    table: &Index<S, T>,
    sb: u32,
    tb: u32,
    detail: bool,
) {
    let mut hist = BTreeMap::new();
    let mut largest = (0, 0);
    for i in 0..table.sources() {
        let count = table.range(i).len();
        let b = bits(count);
        *hist.entry(b).or_insert(0usize) += 1;
        if count > largest.1 {
            largest = (i, count)
        }
        if detail {
            println!(
                "  w={w} {name} source={:?} targets={count} side_bits={b}",
                table.source(i)
            )
        }
    }
    let (i, count) = largest;
    let k = bits(count);
    let raw = bits(3usize.pow(w as u32));
    println!(
        "w={w} {name} targets_max={count} side_bits={k} fibers_by_bits={hist:?} source_plus_side={} joint={} raw={raw} table_bytes={} (offsets={}) avoided_digit_reads={w}",
        sb + k,
        sb + tb,
        table.0.len(),
        2 * (1 + table.sources())
    );
    if k > 0 {
        let src = table.source(i);
        let rank = 1usize << (k - 1);
        let first = table.decode(src, 0).unwrap();
        let other = table.decode(src, rank).unwrap();
        assert_eq!(table.encode(src, other), Some(rank));
        println!("  one bit short: source={src:?}; ranks 0/{rank}, targets {first:?}/{other:?}");
    }
}
fn pg([a, b, c, u, v]: [i16; 5]) -> ([i16; 3], [i16; 2]) {
    ([a, b, c], [u, v])
}
pub(crate) fn run(detail: bool) {
    println!(
        "Shared startup per width: enumerate 3^w words; sort distinct residue pairs per direction. While both readings exist, encode by two binary searches. At handoff, search source, read two offsets and one target; ordinary sorted lookup does the same. Bits below exclude the shared table."
    );
    for w in 1..=WIDTH {
        let (p, g, j) = census(w);
        let pairs = || j.images.keys().copied().map(pg);
        report(
            w,
            "P->G",
            &Index::build(pairs().collect()),
            p.bits(),
            g.bits(),
            detail,
        );
        report(
            w,
            "G->P",
            &Index::build(pairs().map(|(p, g)| (g, p)).collect()),
            g.bits(),
            p.bits(),
            detail,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::collisions::{digits, divide};
    use std::collections::BTreeSet;
    fn check<const S: usize, const T: usize>(
        pairs: Vec<([i16; S], [i16; T])>,
        independent: Vec<([i16; S], [i16; T])>,
    ) {
        let index = Index::build(pairs);
        let mut sets = BTreeMap::<_, BTreeSet<_>>::new();
        for &(s, t) in &independent {
            sets.entry(s).or_default().insert(t);
        }
        let plain: BTreeMap<_, Vec<_>> = sets
            .into_iter()
            .map(|(s, ts)| (s, ts.into_iter().collect()))
            .collect();
        assert_eq!(index.sources(), plain.len());
        for (s, t) in independent {
            let rank = index.encode(s, t).unwrap();
            assert_eq!(plain[&s][rank], t);
            assert_eq!(index.decode(s, rank), Some(t));
        }
        for (&s, ts) in &plain {
            let n = ts.len();
            assert_eq!(index.fiber(s).unwrap().len(), n);
            assert_eq!(index.decode(s, n), None);
            if n > 1 {
                let too_few = 1 << (bits(n) - 1);
                assert!(too_few < n);
                assert_ne!(index.decode(s, 0), index.decode(s, too_few));
            }
        }
    }
    #[test]
    fn every_handoff_agrees_with_division_and_plain_sorted_lookup() {
        for w in 1..=WIDTH {
            let pairs =
                || (0..3usize.pow(w as u32)).map(|id| pg(super::super::residue(&digits(id))));
            let oracle = || {
                (0..3usize.pow(w as u32)).map(|id| {
                    let d = digits(id);
                    (divide(d, [-1, 0, 1]), divide(d, [-1, -1]))
                })
            };
            check(pairs().collect(), oracle().collect());
            check(
                pairs().map(|(p, g)| (g, p)).collect(),
                oracle().map(|(p, g)| (g, p)).collect(),
            );
        }
    }
}
