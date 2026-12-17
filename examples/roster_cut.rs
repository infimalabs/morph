//! Batch comparator for the four-role staffing study. Each input row is a
//! headcount and four nonnegative workloads; stdout is the resulting roster.
use morph::split::Weights;
use std::io::{self, BufRead, Write};

fn left(total: u64, a: f64, b: f64) -> io::Result<u64> {
    if total == 0 {
        return Ok(0);
    }
    Weights::of(&[a, b])
        .and_then(|weights| weights.ends(total).next())
        .ok_or_else(|| io::Error::other("positive pool needs positive workload"))
}

fn main() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut line = String::new();
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        let mut fields = line.split_whitespace();
        let mut next = || {
            fields
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or_else(|| io::Error::other("expected headcount and four whole workloads"))
        };
        let cap = next()?;
        let [a, b, c, d] = [
            next()? as f64,
            next()? as f64,
            next()? as f64,
            next()? as f64,
        ];
        if fields.next().is_some() {
            return Err(io::Error::other("extra field"));
        }
        let l = left(cap, a + b, c + d)?;
        let r = cap - l;
        let a = left(l, a, b)?;
        let c = left(r, c, d)?;
        writeln!(out, "{a} {} {c} {}", l - a, r - c)?;
    }
    out.flush()
}
