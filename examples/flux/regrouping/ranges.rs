//! Exact late cuts of the prepared four-class tape. No live allocator or source reopen.
use super::capture::{self, Archive, MINUTES, PAIRS, accumulate, invalid, pooled};
use super::{Ladder, Measure};
use std::{fs, io, ops::Range, path::Path};

const WIDTH: usize = 60;
const EDGE_END: usize = MINUTES;
// (first minute, exclusive end, pair index), fixed before looking at the tape.
const QUERIES: [(usize, usize, usize); 6] = [
    (0, MINUTES, 0),
    (60, 180, 4),
    (63, 181, 1),
    (88, 90, 5),
    (240, 480, 3),
    (241, 255, 2),
];
type Row = [u64; 4];
type Gram = [u128; 10];
// Version 1 means ordered class IDs 0..3, synchronous job counts per minute,
// origin at recording start. Source ID 1 denotes the bundled filtered SUBMIT tape.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Mark {
    source: u64,
    schema: u64,
}
const MARK: Mark = Mark {
    source: 1,
    schema: 1,
};

fn direct(rows: &[Row], p: usize) -> io::Result<u128> {
    let (i, j) = PAIRS[p];
    rows.iter().try_fold(0u128, |sum, row| {
        let v = u128::from(row[i]) + u128::from(row[j]);
        v.checked_mul(v)
            .and_then(|q| sum.checked_add(q))
            .ok_or_else(|| invalid("raw square overflow"))
    })
}

struct Block {
    mark: Mark,
    span: Range<usize>,
    gram: Gram,
}
struct Raw<'a> {
    mark: Mark,
    start: usize,
    rows: &'a [Row],
}
impl Raw<'_> {
    fn read(&self, mark: Mark, span: Range<usize>) -> Option<&[Row]> {
        (self.mark == mark).then_some(())?;
        self.rows
            .get(span.start.checked_sub(self.start)?..span.end.checked_sub(self.start)?)
    }
}
#[derive(Default)]
struct Work {
    words: usize, // Gram fields read
    rows: usize,  // raw rows rescanned
}

// The slot index is the fixed capture grid, not an inferred sort order. Check
// each touched record (even an edge) against that grid before using it.
fn cut(
    blocks: &[Block],
    edges: &Raw<'_>,
    mark: Mark,
    q: Range<usize>,
    p: usize,
    w: &mut Work,
) -> io::Result<u128> {
    let (i, j) = PAIRS[p];
    let mut total = 0u128;
    if q.is_empty() {
        return Err(invalid("empty cut"));
    }
    for k in q.start / WIDTH..=(q.end - 1) / WIDTH {
        let block = blocks.get(k).ok_or_else(|| invalid("missing block"))?;
        if block.mark != mark || block.span != (k * WIDTH..(k + 1) * WIDTH) {
            return Err(invalid("block marks or coverage mismatch"));
        }
        let span = q.start.max(block.span.start)..q.end.min(block.span.end);
        let part = if span == block.span {
            w.words += 3;
            pooled(block.gram[i], block.gram[j], block.gram[4 + p])?
        } else {
            let rows = edges
                .read(mark, span)
                .ok_or_else(|| invalid("partial block not retained under these marks"))?;
            w.rows += rows.len();
            direct(rows, p)?
        };
        total = total
            .checked_add(part)
            .ok_or_else(|| invalid("range sum overflow"))?;
    }
    Ok(total)
}

fn compare(path: &Path) -> io::Result<()> {
    // The archive and the two alternative summaries capture the same immutable source.
    let tape = super::recording::trace(|row| row)?;
    capture::seal_week(path, &tape)?;
    let mut fixed = Archive::open(path)?;
    let retained = tape[..EDGE_END].to_vec();
    let raw = Raw {
        mark: MARK,
        start: 0,
        rows: &retained,
    };
    let mut blocks = Vec::new();
    let mut prefix = vec![[0; 10]];
    for (k, chunk) in tape.chunks_exact(WIDTH).enumerate() {
        let mut gram = [0; 10];
        for &row in chunk {
            accumulate(&mut gram, row)?;
            let mut next = *prefix.last().unwrap();
            accumulate(&mut next, row)?;
            prefix.push(next);
        }
        blocks.push(Block {
            mark: MARK,
            span: k * WIDTH..(k + 1) * WIDTH,
            gram,
        });
    }
    let mut work: [Work; 4] = std::array::from_fn(|_| Work::default());
    let mut answered = [0; 4];
    for (a, b, p) in QUERIES {
        let (i, j) = PAIRS[p];
        // Scoring oracle only; neither raw nor checkpoint readers get this slice.
        let truth = direct(&tape[a..b], p)?;
        let mut result = [None; 4];
        if a % MINUTES == 0 && b - a == MINUTES {
            let s = fixed.squares(a / MINUTES)?;
            result[0] = Some(pooled(s[i], s[j], fixed.cross(a / MINUTES, p)?.unwrap())?);
            work[0].words += 5;
        }
        let blocked = cut(&blocks, &raw, MARK, a..b, p, &mut work[1]);
        // This fixture declares the sole missing edge in advance; other errors fail the replay.
        if (a, b) == (241, 255) {
            assert_eq!(
                blocked.unwrap_err().to_string(),
                "partial block not retained under these marks"
            );
        } else {
            result[1] = Some(blocked?);
        }
        if let Some(rows) = raw.read(MARK, a..b) {
            result[2] = Some(direct(rows, p)?);
            work[2].rows += rows.len();
        }
        let diff = |f: usize| prefix[b][f] - prefix[a][f];
        result[3] = Some(pooled(diff(i), diff(j), diff(4 + p))?);
        work[3].words += 6;
        let menu = |sum| {
            Ladder::Proportions
                .multiples()
                .map(|r| Measure::checked_rms_workers(sum, (b - a) as u128, r))
        };
        for (ok, got) in answered.iter_mut().zip(result) {
            if let Some(sum) = got {
                assert_eq!(sum, truth);
                assert_eq!(menu(sum), menu(truth));
                *ok += 1;
            }
        }
        println!(
            "[{a},{b}) {i}+{j}: {truth} squared jobs / {} minutes; allowances {:?}; fixed/block/raw/prefix {:?}",
            b - a,
            menu(truth),
            result.map(|r| r.is_some())
        );
    }
    assert_eq!(answered, [2, 5, 4, 6]);
    let n = tape.len();
    // Logical encoding: u64 IDs, offsets and counts, u64 raw counts, u128 Gram fields.
    // Raw span = mark, start, count; block directory = count, width; prefix = mark, count.
    let raw_bytes = 32 + 32 * retained.len();
    let bytes = [
        fs::metadata(path)?.len() as usize,
        16 + 192 * blocks.len() + raw_bytes,
        raw_bytes,
        24 + 160 * prefix.len(),
    ];
    for (k, name) in ["fixed", "block+edge", "raw span", "prefix"]
        .into_iter()
        .enumerate()
    {
        println!(
            "{name}: {} retained bytes, {} build products, {} raw rows retained, query {} Gram fields + {} raw rows, {}/{} answered",
            bytes[k],
            if k == 2 { 0 } else { 10 * n },
            if k == 1 || k == 2 { retained.len() } else { 0 },
            work[k].words,
            work[k].rows,
            answered[k],
            QUERIES.len()
        );
    }
    println!(
        "Repeated [0,{MINUTES}) only: one raw square/minute vs block's 10 build products/minute and no query squares; raw uses fewer count products below {} queries, ties there. This tariff excludes additions, field reads and storage.",
        10 * n / MINUTES
    );
    Ok(())
}
pub(super) fn print() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("morph-regroup-ranges-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let result = compare(&dir.join("fixed"));
    result.and(fs::remove_dir_all(dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_marks_coverage_overflow_and_permutation() {
        let mut rows = [[0; 4]; WIDTH];
        rows[1][0] = 3;
        let gram = |r: &[Row]| {
            r.iter()
                .try_fold([0; 10], |mut g, &row| {
                    accumulate(&mut g, row)?;
                    Ok::<_, io::Error>(g)
                })
                .unwrap()
        };
        let g = gram(&rows);
        let before = direct(&rows[..1], 0).unwrap();
        rows.swap(0, 1);
        assert_eq!(gram(&rows), g);
        assert_eq!((before, direct(&rows[..1], 0).unwrap()), (0, 9));
        let mut blocks = [
            Block {
                mark: MARK,
                span: 0..WIDTH,
                gram: g,
            },
            Block {
                mark: MARK,
                span: WIDTH..2 * WIDTH,
                gram: g,
            },
        ];
        let mut raw = Raw {
            mark: MARK,
            start: 0,
            rows: &rows[..1],
        };
        let ask = |bs: &[Block], r: &Raw<'_>, q| cut(bs, r, MARK, q, 0, &mut Work::default());
        assert_eq!(ask(&blocks, &raw, 0..2 * WIDTH).unwrap(), 18);
        assert_eq!(ask(&blocks, &raw, 0..1).unwrap(), 9);
        raw.mark.source += 1;
        assert!(ask(&blocks, &raw, 0..1).is_err());
        assert!(ask(&blocks[..1], &raw, 0..2 * WIDTH).is_err());
        for start in [WIDTH - 1, WIDTH + 1] {
            blocks[1].span.start = start;
            assert!(ask(&blocks, &raw, 0..2 * WIDTH).is_err());
        }
        blocks[1].span.start = WIDTH;
        blocks[1].mark.schema += 1;
        assert!(ask(&blocks, &raw, 0..2 * WIDTH).is_err());
        blocks[1].mark = MARK;
        blocks[1].gram[0] = u128::MAX;
        assert!(ask(&blocks, &raw, 0..2 * WIDTH).is_err());
    }
}
