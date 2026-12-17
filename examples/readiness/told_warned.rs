use super::*;

pub(super) fn hand() {
    let mut tape = vec![Tick::default(); 16];
    tape[3].offers = 1;
    tape[6].offers = 1;
    tape[11].offers = 2;
    let b = [(0, tape)];
    let rows = score_blocks(&b, true, 1);
    for (r, hold, bills) in [(0, 0, [320, 272, 256]), (1, 4, [330, 330, 330])] {
        for (w, bill) in bills.into_iter().enumerate() {
            let a = rebuild(&b, hold, w, true);
            assert_eq!(a.work, rows[arm(r, w)]);
            assert_eq!(cost(a.work, 1, 1), bill);
            if w == 2 {
                assert_eq!(
                    a.asks,
                    if r == 0 {
                        [3, 0, 0, 5, 0]
                    } else {
                        [1, 0, 0, 2, 0]
                    }
                );
            }
        }
    }
    assert_eq!(rows[0], rows[arm(0, 0)]);
    assert_eq!(cost(rows[1], 1, 1), 322);
}
fn follows(s: [usize; 5]) -> String {
    let n = s[0] + s[3];
    if n == 0 {
        "no such minute, no share".into()
    } else {
        format!("{:.2}% of the {n}", (100 * s[0]) as f64 / n as f64)
    }
}
pub(super) fn header(f: &Family, [a, b, c]: [usize; 3]) {
    let n = f.n * 6;
    println!(
        "  starting on demand rebuilt from the tapes has the counts of the replay in {a} of {n} rows of record and price as it is, {b} of {n} kept and {c} of {n} warned"
    );
    let s = f.demand.seen[2];
    let [ahead, kept, late, bare, _] = s;
    println!(
        "  warned, it starts {ahead} times ahead of an offer and {late} times with a job waiting and keeps {kept} times; {bare} minutes with no worker and no job have no offer in the next: an offer follows {}",
        follows(s)
    );
}
pub(super) fn cell(f: &Family, h: &Fixed, c: &mut Cell, p: u64, spared: i64) {
    for (r, label) in LABEL.iter().enumerate() {
        let [a, b, z] = c.excess[r];
        let [k, s] = c.delta[0][r];
        let t = c.whole[r];
        println!(
            "    {label}: as it is {:+.2}% ({}), kept {:+.2}% ({}), warned {:+.2}% ({}); the warning saves {:+.2} ({}): keep part {:+.2} ({}), start part {:+.2} ({})",
            a.v,
            a.shown(),
            b.v,
            b.shown(),
            z.v,
            z.shown(),
            t.v,
            t.shown(),
            k.v,
            k.shown(),
            s.v,
            s.shown()
        );
    }
    let [ahead, _, _, bare, _] = f.demand.seen[2];
    let wasted = 16 + 32 * p;
    if ahead > 0 && spared > 0 {
        let hit = (16 * spared) as f64 / ahead as f64;
        let must = wasted as f64 / (wasted as f64 + hit);
        let ratio = must / rate(ahead, ahead + bare).unwrap();
        c.must = Some((must, ratio));
        println!(
            "    isolated wait-value break-even (on demand): {:.2}% if an isolated false start costs {wasted} and a hit is worth {hit:.2} (plain minus warned waiting cost per warned start); {ratio:.1} times the offer share on the warned path",
            100. * must
        );
    } else {
        println!(
            "    isolated wait-value break-even: no positive waiting benefit per warned start to price"
        );
    }
    let [a, b, z] = h.agree;
    let s = h.seen[2];
    let [ahead, kept, late, bare, _] = s;
    c.follows = rate(ahead, ahead + bare);
    println!(
        "    the hold of {} rebuilt from the tapes has the counts of the replay in {a} of {} records as it is, {b} kept and {z} warned; warned, it starts {ahead} times ahead of an offer and {late} times with a job waiting, and the warning keeps it {kept} times; with no worker and no job an offer follows {}",
        2 * p + 2,
        f.n,
        follows(s)
    );
    for (i, worth) in [(1, 2), (2, 4)] {
        let a = c.delta[i][1][1];
        let b = c.delta[i][2][1];
        println!(
            "    with a waiting minute at {worth} worker minutes the start part is: hold {:+.2} ({}), stepper {:+.2} ({})",
            a.v,
            a.shown(),
            b.v,
            b.shown()
        );
    }
}
pub(super) fn summary(fs: &[Family]) {
    let live: Vec<_> = fs.iter().filter(|f| f.n > 0).collect();
    if live.is_empty() {
        println!("  no cell has a record, no summary");
        return;
    }
    let cells = || live.iter().flat_map(|f| f.cells.iter());
    let n = cells().count();
    let nf = live.len();
    let start = |c: &Cell| c.delta[0][2][1].v;
    let top = live
        .iter()
        .filter(|f| f.cells.iter().all(|c| start(c) <= start(&f.cells[0])))
        .count();
    let falls = live
        .iter()
        .flat_map(|f| f.cells.windows(2))
        .filter(|p| start(&p[1]) < start(&p[0]))
        .count();
    let at = |i: usize| spans(&live.iter().map(|f| start(&f.cells[i])).collect::<Vec<_>>());
    println!(
        "  stepper start part: highest at price 1 in {top} of {nf} families; falls from a price to the next in {falls} of {} steps; at price 1 {}, at price 32 {}; above zero in {} of {n} cells",
        5 * nf,
        at(0),
        at(5),
        cells().filter(|c| start(c) > 0.).count()
    );
    let keep: Vec<_> = cells().map(|c| c.delta[0][2][0].v).collect();
    println!(
        "  stepper keep part: {}; below 1 point in {} of {n} cells",
        spans(&keep),
        keep.iter().filter(|&&v| v < 1.).count()
    );
    for (w, label) in [(0, "as it is"), (2, "warned")] {
        let mut best = (f64::NEG_INFINITY, "", 0);
        for f in &live {
            for (p, c) in P.into_iter().zip(&f.cells) {
                let v = c.excess[2][w].v;
                if v > best.0 {
                    best = (v, &f.name, p)
                }
            }
        }
        println!(
            "  stepper {label}: below the yardstick in {} of {n} cells; highest cell {:+.2}% in {} at price {}",
            cells().filter(|c| c.excess[2][w].v < 0.).count(),
            best.0,
            best.1,
            best.2
        );
    }
    for (r, label) in LABEL.iter().enumerate() {
        let s: Vec<_> = cells().map(|c| c.delta[0][r][1].v).collect();
        let t: Vec<_> = cells().map(|c| c.whole[r].v).collect();
        println!(
            "  {label}: start part {}, above zero in {} and below in {} of {n} cells; the whole warning saves {}, above zero in {} of {n} cells",
            spans(&s),
            s.iter().filter(|&&v| v > 0.).count(),
            s.iter().filter(|&&v| v < 0.).count(),
            spans(&t),
            t.iter().filter(|&&v| v > 0.).count()
        );
    }
    timing_thresholds(&live);
    for (i, worth) in [(1, 2), (2, 4)] {
        for r in [1, 2] {
            let v: Vec<_> = cells().map(|c| c.delta[i][r][1].v).collect();
            println!(
                "  with a waiting minute at {worth} worker minutes the {} start part is {}; above 1 point in {} of {n} cells",
                LABEL[r],
                spans(&v),
                v.iter().filter(|&&x| x > 1.).count()
            );
        }
    }
}

fn timing_thresholds(live: &[&Family]) {
    let cells = || live.iter().flat_map(|f| f.cells.iter());
    let shares: Vec<_> = live
        .iter()
        .filter_map(|f| {
            let s = f.demand.seen[2];
            rate(s[0], s[0] + s[3]).map(|x| format!("{} {:.2}%", f.name, 100. * x))
        })
        .collect();
    println!(
        "  share of minutes with no worker and no job that an offer follows, starting on demand: {}",
        if shares.is_empty() {
            "no family has such a minute".into()
        } else {
            shares.join(", ")
        }
    );
    let v: Vec<_> = cells()
        .filter_map(|c| c.follows.map(|x| 100. * x))
        .collect();
    let (a, b) = range(&v);
    println!(
        "  the same share under the warned break-even hold: {}",
        if v.is_empty() {
            "no cell has such a minute".into()
        } else {
            format!("{a:.2}% to {b:.2}% in {} cells", v.len())
        }
    );
    for i in [0, 5] {
        let v: Vec<_> = live
            .iter()
            .filter_map(|f| f.cells[i].must.map(|m| 100. * m.0))
            .collect();
        let (a, b) = range(&v);
        println!(
            "  isolated wait-value break-even at price {}, not a full-bill precision threshold: {}",
            P[i],
            if v.is_empty() {
                "no cell has a share".into()
            } else {
                format!("{a:.2}% to {b:.2}%")
            }
        );
    }
    let v: Vec<_> = cells().filter_map(|c| c.must.map(|m| m.1)).collect();
    let (a, b) = range(&v);
    println!(
        "  that share over the share an offer follows: {}",
        if v.is_empty() {
            "no cell has a share".into()
        } else {
            format!("{a:.1} to {b:.1} times in {} cells", v.len())
        }
    );
}
