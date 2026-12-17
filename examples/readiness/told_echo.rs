use super::*;
fn block(n: usize, at: &[usize]) -> Block {
    let mut tape = vec![Tick::default(); n];
    for &i in at {
        tape[i].offers += 1;
    }
    (0, tape)
}
pub(super) fn hand() {
    for (b, bills, asks) in [
        (
            block(16, &[1, 5, 9, 14]),
            [[354, 390, 404], [350, 354, 352]],
            [
                [[2, 1, 2, 1, 0], [1, 0, 1, 0, 0]],
                [[2, 1, 0, 0, 0], [1, 0, 0, 0, 0]],
            ],
        ),
        (
            block(24, &[2, 10, 18]),
            [[288, 274, 288], [462, 464, 462]],
            [[[1, 1, 1, 1, 0], [0; 5]], [[1, 1, 1, 1, 0], [0; 5]]],
        ),
    ] {
        let b = [b];
        let rows = score_blocks(&b, false, 1);
        assert_eq!(rows[0], rows[arm(0, 0)]);
        for r in 0..2 {
            for w in 0..3 {
                let a = rebuild(&b, 4 * r, w, false);
                assert_eq!(a.work, rows[arm(r, w)]);
                assert_eq!(cost(a.work, 1, 1), bills[r][w]);
                if w != 0 {
                    assert_eq!(a.asks, asks[r][w - 1]);
                }
            }
        }
    }
    let (mut pairs, mut requests, mut starts, mut count) = (0, 0, 0, 0);
    let mut verdict = [[[[0usize; 3]; 2]; 2]; 2];
    let mut limits = [[[[i64::MAX, i64::MIN]; 2]; 2]; 2];
    let mut check = |b: &[Block]| {
        let r = record(b, false);
        count += 1;
        for a in std::iter::once(&r.demand).chain(&r.holds) {
            for w in [1, 2] {
                requests += a[w].asks[0];
                starts += a[w].asks[2];
            }
        }
        for (i, rows) in r.rows.iter().enumerate() {
            assert_eq!(r.demand[0].work, rows[0]);
            pairs += 1;
            for (rule, rebuilt) in [(0, &r.demand), (1, &r.holds[i])] {
                for w in 0..3 {
                    assert_eq!(rebuilt[w].work, rows[arm(rule, w)]);
                    pairs += 1;
                    if w > 0 && matches!(i, 0 | 5) {
                        let d =
                            cost(rows[arm(rule, w)], P[i], 1) - cost(rows[arm(rule, 0)], P[i], 1);
                        verdict[i / 5][rule][w - 1][(d.signum() + 1) as usize] += 1;
                        let l = &mut limits[i / 5][rule][w - 1];
                        l[0] = l[0].min(d);
                        l[1] = l[1].max(d);
                    }
                }
            }
        }
    };
    for n in 0..256 {
        let (skip, t) = block(
            8,
            &(0..8).filter(|&i| (n >> i) & 1 == 1).collect::<Vec<_>>(),
        );
        let split = [(0, t[..4].to_vec()), (3, t[4..].to_vec())];
        check(&[(skip, t)]);
        check(&split);
    }
    for a in 0..22 {
        for b in a + 1..23 {
            for c in b + 1..24 {
                check(&[block(24, &[a, b, c])]);
            }
        }
    }
    println!(
        "small tapes: all 256 eight-minute tapes of zero or one offer a minute, whole and split in two blocks with 3 skipped minutes between, and the {} tapes of 24 minutes with three offers: the rebuild has the seven counts of the replay in {pairs} of {pairs} rows of tape, price and rule; in them the echoes ask {requests} times and start an absent worker {starts} times",
        count - 512
    );
    for (i, p) in [1, 32].into_iter().enumerate() {
        for (r, label) in ["on demand".into(), format!("the hold of {}", 2 * p + 2)]
            .into_iter()
            .enumerate()
        {
            for (k, echo) in ECHO.iter().enumerate() {
                let [low, same, high] = verdict[i][r][k];
                let [a, b] = limits[i][r][k];
                println!(
                    "  small tapes at price {p}: the {echo} lowers the bill of {label} in {low}, raises it in {high} and leaves it in {same} of {count}; it adds from {a} to {b}"
                );
            }
        }
    }
}
fn hits(s: [usize; 5], i: usize) -> String {
    if s[i] == 0 {
        "none of none, no share".into()
    } else {
        format!(
            "{} of {} ({:.2}%)",
            s[i + 1],
            s[i],
            (100 * s[i + 1]) as f64 / s[i] as f64
        )
    }
}
pub(super) fn header(f: &Family, [a, b, c]: [usize; 3]) {
    let n = 6 * f.n;
    println!(
        "  starting on demand rebuilt from the tapes has the counts of the replay in {a} of {} rows as it is, {b} of {n} rows with the echo, {c} of {n} rows with the twin",
        2 * n
    );
    for (k, label) in ECHO.iter().enumerate() {
        let s = f.demand.seen[k + 1];
        println!(
            "  the {label} asks {} times, {} of them for a minute past its block; the asked minute holds an offer in {}; starting on demand, {} asks start an absent worker with no job waiting, the asked minute holding an offer in {}",
            s[0],
            s[4],
            hits(s, 0),
            s[2],
            hits(s, 2)
        );
    }
}
fn estimate(a: Est) -> String {
    format!("{:+.2} ({})", a.v, a.shown())
}
pub(super) fn cell(f: &Family, h: &Fixed, c: &Cell, p: u64, total: i64) {
    let fee = |w: usize| (200 * f.demand.seen[w][0]) as f64 / total as f64;
    println!(
        "    the asks themselves, a read and a test each, are {:.2} points of the reference bill for the echo and {:.2} for the twin",
        fee(1),
        fee(2)
    );
    for (r, label) in LABEL.iter().enumerate() {
        let [a, b, z] = c.excess[r];
        let [e, t] = c.delta[0][r].map(estimate);
        let [l, m] = c.lower[r];
        println!(
            "    {label}: as it is {:+.2}% ({}), with the echo {:+.2}% ({}), with the twin {:+.2}% ({}); the echo adds {e} and lowers the bill in {l} of {} records, the twin adds {t} and lowers it in {m}",
            a.v,
            a.shown(),
            b.v,
            b.shown(),
            z.v,
            z.shown(),
            f.n
        );
    }
    let [a, b, z] = h.agree;
    let [e, t] = [h.seen[1], h.seen[2]];
    for w in [1, 2] {
        assert_eq!(h.seen[w][0], f.demand.seen[w][0]);
    }
    println!(
        "    the hold of {} rebuilt from the tapes has the counts of the replay in {a} of {} records as it is, {b} with the echo and {z} with the twin; under it {} echo asks start an absent worker, the asked minute holding an offer in {}, and {} twin asks, in {}",
        2 * p + 2,
        f.n,
        e[2],
        hits(e, 2),
        t[2],
        hits(t, 2)
    );
    for (i, worth) in [(1, 2), (2, 4)] {
        let parts = |k: usize| {
            LABEL
                .iter()
                .enumerate()
                .map(|(r, label)| format!("{label} {}", estimate(c.delta[i][r][k])))
                .collect::<Vec<_>>()
                .join(", ")
        };
        println!(
            "    with a waiting minute at {worth} worker minutes: the echo adds {}; the twin adds {}",
            parts(0),
            parts(1)
        );
    }
}
fn signs(v: &[f64]) -> String {
    format!(
        "{}; raises the bill in {} and lowers it in {} of {} cells",
        spans(v),
        v.iter().filter(|&&x| x > 0.).count(),
        v.iter().filter(|&&x| x < 0.).count(),
        v.len()
    )
}
pub(super) fn summary(fs: &[Family]) {
    let cells = || fs.iter().flat_map(|f| &f.cells);
    if cells().next().is_none() {
        println!("  no cell has a record, no summary");
        return;
    }
    for (r, label) in LABEL.iter().enumerate() {
        let vals = |i: usize, k: usize| cells().map(|c| c.delta[i][r][k].v).collect::<Vec<_>>();
        let twin = vals(0, 1);
        println!(
            "  {label}: the echo adds {}; the twin adds {}, less than half a point either way in {}",
            signs(&vals(0, 0)),
            signs(&twin),
            twin.iter().filter(|x| x.abs() < 0.5).count()
        );
        for (i, worth) in [(1, 2), (2, 4)] {
            println!(
                "    with a waiting minute at {worth} worker minutes the echo adds {}",
                signs(&vals(i, 0))
            );
        }
        let lower = |k: usize| cells().map(|c| c.lower[r][k]).sum::<usize>();
        println!(
            "    record by record the echo lowers the bill in {} and the twin in {} of {} pairs of record and price",
            lower(0),
            lower(1),
            fs.iter().map(|f| f.n * f.cells.len()).sum::<usize>()
        );
    }
    for f in fs.iter().filter(|f| f.n > 0) {
        println!(
            "  {}: the asked minute holds an offer in {} echo asks and {} twin asks",
            f.name,
            hits(f.demand.seen[1], 0),
            hits(f.demand.seen[2], 0)
        );
    }
}
pub(super) fn by_price(f: &Family) {
    let name = &f.name;
    if f.cells.is_empty() {
        println!("  {name}: no cell has a record");
        return;
    }
    for (r, label) in LABEL.iter().enumerate() {
        let list = |i: usize, k: usize| {
            P.iter()
                .zip(&f.cells)
                .map(|(p, c)| format!("{p}: {}", estimate(c.delta[i][r][k])))
                .collect::<Vec<_>>()
                .join(", ")
        };
        for (k, word) in ECHO.iter().enumerate() {
            println!(
                "  {name}, {label}, the {word} adds by price: {}",
                list(0, k)
            );
        }
        for (i, worth) in [(1, 2), (2, 4)] {
            println!(
                "  {name}, {label}, with a waiting minute at {worth} worker minutes the echo adds by price: {}",
                list(i, 0)
            );
        }
    }
}
