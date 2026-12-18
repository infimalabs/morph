//! Decide a tote limit from count bands, not a witness line treated as truth.
use morph::line::{Band, Support, through_bands};
use std::io::{self, BufRead, BufReader};
use std::ops::RangeInclusive;
use std::str::{FromStr, SplitWhitespace};

#[path = "scale_tote/belt.rs"]
mod belt;
#[path = "scale_tote/retare_fit.rs"]
mod fit;
#[path = "scale_tote/retare.rs"]
mod retare;
const MAX_GRID: i64 = 256;
const MAX_REFERENCES: usize = 16;
const DEMO: &str = "grid 0 4 2\nref 7 3 0 -1 1\nref 7 3 4 7 9\ntote 7 3 4 5\n";

type Stamp = [u64; 2]; // exposure, scale configuration

struct Input {
    grid: RangeInclusive<i32>,
    limit: i32,
    stamp: Stamp,
    references: Vec<Band>,
    counts: [i32; 2],
}

fn field<T: FromStr>(row: &mut SplitWhitespace<'_>) -> Result<T, &'static str> {
    row.next()
        .ok_or("missing field")?
        .parse()
        .map_err(|_| "invalid numeric field")
}

fn end(row: &mut SplitWhitespace<'_>) -> Result<(), &'static str> {
    if row.next().is_none() {
        Ok(())
    } else {
        Err("unexpected additional field")
    }
}

fn parse_grid(row: &mut SplitWhitespace<'_>) -> Result<(RangeInclusive<i32>, i32), &'static str> {
    let (lo, hi, limit) = (field(row)?, field(row)?, field(row)?);
    if lo < 0 || hi < lo || i64::from(hi) - i64::from(lo) >= MAX_GRID || limit < 0 {
        return Err("expected a nonnegative grid of at most 256 masses and a nonnegative limit");
    }
    end(row)?;
    Ok((lo..=hi, limit))
}

fn parse(reader: impl BufRead) -> Result<Input, String> {
    let mut grid = None;
    let mut references = Vec::<Band>::new();
    let mut stamp = None;
    let mut tote = None;
    for (i, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| format!("line {}: {e}", i + 1))?;
        let mut row = line.split_whitespace();
        let Some(kind) = row.next() else { continue };
        let mut update = || -> Result<(), &'static str> {
            if tote.is_some() {
                return Err("tote must be the last row");
            }
            if kind == "grid" && grid.is_none() {
                grid = Some(parse_grid(&mut row)?);
                return Ok(());
            }
            if grid.is_none() || (kind != "ref" && kind != "tote") {
                return Err("expected grid followed by ref rows and one tote row");
            }
            let tagged = [field(&mut row)?, field(&mut row)?];
            if *stamp.get_or_insert(tagged) != tagged {
                return Err("mixed exposure or configuration");
            }
            let reference_mass = if kind == "ref" {
                Some(field(&mut row)?)
            } else {
                None
            };
            let counts = [field(&mut row)?, field(&mut row)?];
            if counts[0] > counts[1] {
                return Err("reversed count interval");
            }
            if let Some(mass) = reference_mass {
                if references.len() == MAX_REFERENCES || mass < 0 {
                    return Err("expected at most 16 nonnegative reference masses");
                }
                if references
                    .last()
                    .is_some_and(|b| b.x >= mass || b.bounds().1 >= counts[0])
                {
                    return Err("reference masses and count bands must be ordered and separated");
                }
                references.push(Band::new(mass, counts[0], counts[1]).unwrap());
            } else {
                tote = Some(counts);
            }
            end(&mut row)
        };
        update().map_err(|e| format!("line {}: {e}", i + 1))?;
    }
    if let (Some((grid, limit)), Some(stamp), Some(counts)) = (grid, stamp, tote)
        && references.len() >= 2
    {
        return Ok(Input {
            grid,
            limit,
            stamp,
            references,
            counts,
        });
    }
    Err("need a grid, at least two reference rows, and one tote row".into())
}

fn feasible(rows: &[Band]) -> bool {
    matches!(through_bands(rows), Support::Through(..))
}

fn masses(grid: RangeInclusive<i32>, mut rows: Vec<Band>, counts: [i32; 2]) -> Option<(i32, i32)> {
    rows.push(Band::new(*grid.start(), counts[0], counts[1]).unwrap());
    let last = rows.len() - 1;
    let mut bounds = None;
    for mass in grid {
        rows[last].x = mass;
        if feasible(&rows) {
            bounds = Some((bounds.map_or(mass, |(lo, _)| lo), mass));
        }
    }
    bounds
}

fn report(input: Input) -> String {
    let [exposure, config] = input.stamp;
    let limit = input.limit;
    let prefix = format!("exposure={exposure} configuration={config} limit={limit}");
    if !feasible(&input.references) {
        return format!("{prefix} inconsistent: reference bands admit no affine response");
    }
    let Some((lo, hi)) = masses(input.grid, input.references, input.counts) else {
        return format!("{prefix} inconsistent: no feasible tote mass on the stated grid");
    };
    let decision = if hi <= limit {
        "pass"
    } else if lo > limit {
        "reject"
    } else {
        "hold"
    };
    format!("{prefix} masses={lo}..={hi} {decision}")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next();
    if let Some(mode) = path
        .as_deref()
        .filter(|arg| *arg == "--retare" || *arg == "--belt")
    {
        let source = args.next();
        if args.next().is_some() {
            return Err("usage: scale_tote [--retare | --belt] [FILE|-]".into());
        }
        return if mode == "--retare" {
            retare::main(source.as_deref())
        } else {
            belt::run(source.as_deref())
        };
    }
    if args.next().is_some() {
        return Err("usage: scale_tote [--retare | --belt] [FILE|-]".into());
    }
    let input = match path {
        None => parse(DEMO.as_bytes()),
        Some(path) if path == "-" => parse(io::stdin().lock()),
        Some(path) => parse(BufReader::new(std::fs::File::open(path)?)),
    }?;
    println!("{}", report(input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Independent exact half-plane referee: two distinct reference abscissas
    // make the feasible (gain, offset) region bounded. Test each possible
    // vertex from intersecting two nonparallel boundary lines.
    fn vertices(rows: &[Band]) -> bool {
        let edges = rows.iter().flat_map(|b| {
            let (lo, hi) = b.bounds();
            [
                (i128::from(b.x), i128::from(lo)),
                (i128::from(b.x), i128::from(hi)),
            ]
        });
        for (a, u) in edges.clone() {
            for (b, v) in edges.clone().filter(|&(b, _)| a < b) {
                let (den, gain) = (b - a, v - u);
                let offset = den * u - a * gain;
                if gain > 0
                    && rows.iter().all(|band| {
                        let (lo, hi) = band.bounds();
                        let count = gain * i128::from(band.x) + offset;
                        (den * i128::from(lo)..=den * i128::from(hi)).contains(&count)
                    })
                {
                    return true;
                }
            }
        }
        false
    }

    #[test]
    fn tote_mass_search_matches_half_plane_vertices() {
        let input = parse(DEMO.as_bytes()).unwrap();
        for middle in [-1, 1, 3, 5, 7] {
            let mut refs = input.references.clone();
            refs.push(Band::new(2, middle, middle + 1).unwrap());
            assert_eq!(feasible(&refs), vertices(&refs));
            for lo in -3..=10 {
                for hi in lo..=lo + 2 {
                    let expected = input
                        .grid
                        .clone()
                        .filter(|&mass| {
                            let mut with_tote = refs.clone();
                            with_tote.push(Band::new(mass, lo, hi).unwrap());
                            vertices(&with_tote)
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(
                        masses(input.grid.clone(), refs.clone(), [lo, hi]),
                        expected.first().copied().zip(expected.last().copied())
                    );
                }
            }
        }
    }

    #[test]
    fn tote_distinguishes_limit_ambiguity_and_inconsistency() {
        let resolve = |counts| {
            let mut input = parse(DEMO.as_bytes()).unwrap();
            input.counts = counts;
            report(input)
        };
        assert!(resolve([4, 4]).ends_with("masses=2..=2 pass"));
        assert!(resolve([4, 5]).ends_with("masses=2..=3 hold"));
        assert!(resolve([7, 7]).ends_with("masses=3..=4 reject"));
        assert!(
            resolve([-3, -2]).ends_with("inconsistent: no feasible tote mass on the stated grid")
        );
        let conflicting =
            "grid 0 4 2\nref 7 3 0 -1 1\nref 7 3 2 2 3\nref 7 3 4 10 11\ntote 7 3 4 5\n";
        assert!(
            report(parse(conflicting.as_bytes()).unwrap())
                .contains("reference bands admit no affine response")
        );

        // The single fit y=2m predicts only mass 2 on [4,5]. The equally
        // compatible y=2m−1 admits mass 3 at count 5 on the identical wire.
        let input = parse(DEMO.as_bytes()).unwrap();
        for offset in [0, -1] {
            assert!(input.references.iter().all(|b| {
                let (lo, hi) = b.bounds();
                (lo..=hi).contains(&(2 * b.x + offset))
            }));
            let picks = input
                .grid
                .clone()
                .filter(|&m| (4..=5).contains(&(2 * m + offset)))
                .collect::<Vec<_>>();
            assert_eq!(picks, [2 - offset]);
        }
    }

    #[test]
    fn tote_refuses_bad_stamp_gain_or_wire() {
        for (old, new, field) in [
            ("tote 7 3", "tote 8 3", "mixed exposure"),
            ("tote 7 3", "tote 7 4", "mixed exposure"),
            ("4 7 9", "0 7 9", "ordered and separated"),
            ("4 7 9", "4 1 9", "ordered and separated"),
            ("4 7 9", "4 -9 -7", "ordered and separated"),
            ("7 3 4 5", "7 3 5 4", "reversed"),
            ("4 7 9", "4 9 7", "reversed"),
            ("4 7 9", "4 7", "missing field"),
            ("4 7 9", "4 seven 9", "invalid numeric"),
            ("4 7 9", "4 7 9 10", "additional field"),
            ("grid 0 4 2", "grid 0 256 2", "at most 256"),
        ] {
            assert!(
                matches!(parse(DEMO.replace(old, new).as_bytes()), Err(e) if e.contains(field))
            );
        }
    }
}
