//! Fit next-job alerts, not a transcript of another reader.
use super::{
    DAY, HIGH_TOTAL, READ_PRICE_DENOMINATOR, RECORDED_TRAIN, bit, medians, parse_recorded,
    price::Bill,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct State {
    channel: Option<usize>,
    next: [usize; 2],
    high: [bool; 2],
}

impl State {
    fn future_only(self) -> bool {
        self.next[0] != self.next[1] && self.high[0] == self.high[1]
    }

    fn edge(self, read: impl FnOnce(usize) -> bool) -> usize {
        bit(self.channel.is_some_and(read))
    }
}

type Graph = [State; 3];

// State zero is known. Each edge can introduce only the next unused name.
// If we run out of discovered states before filling the graph, discard it.
fn graphs(n: usize, at: usize, known: usize, mut g: Graph, visit: &mut impl FnMut(Graph)) {
    if at == n {
        visit(g);
    } else if at < known {
        for channel in (0..4).map(Some).chain([None]) {
            for low in 0..n.min(known + 1) {
                let seen = known.max(low + 1);
                // A skip has only one edge, represented twice.
                let replies = if channel.is_some() {
                    0..n.min(seen + 1)
                } else {
                    low..low + 1
                };
                for high in replies {
                    g[at] = State {
                        channel,
                        next: [low, high],
                        high: [false; 2],
                    };
                    graphs(n, at + 1, seen.max(high + 1), g, visit);
                }
            }
        }
    }
}

struct Minute {
    counts: [u64; 4],
    high: bool,
}

// Both minutes in a prediction must belong to this interval. Never carry
// the last training or selection state into the next interval.
fn walk(g: &Graph, tape: &[Minute], cuts: [u64; 4], mut record: impl FnMut(usize, usize, bool)) {
    let mut at = 0;
    for pair in tape.windows(2) {
        let edge = g[at].edge(|j| pair[0].counts[j] >= cuts[j]);
        record(at, edge, pair[1].high);
        at = g[at].next[edge];
    }
}

fn fit(mut g: Graph, tape: &[Minute], cuts: [u64; 4]) -> Graph {
    let mut margins = [[0i32; 2]; 3];
    walk(&g, tape, cuts, |s, e, high| {
        margins[s][e] += if high { 1 } else { -1 }
    });
    for (state, margin) in g.iter_mut().zip(margins) {
        state.high = margin.map(|m| m > 0);
    }
    g
}

fn score(g: &Graph, tape: &[Minute], cuts: [u64; 4]) -> (Bill, u64) {
    let mut bill = Bill { loss: 0, reads: 0 };
    let mut later = 0;
    walk(g, tape, cuts, |s, e, high| {
        bill.loss += u64::from(g[s].high[e] != high);
        bill.reads += u64::from(g[s].channel.is_some());
        later += u64::from(g[s].future_only());
    });
    (bill, later)
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings); run with --release -- --ignored"]
fn buying_a_read_for_the_next_state() {
    let counts = parse_recorded();
    let cuts = medians(&counts[..RECORDED_TRAIN]).map(|x| x.max(1));
    let minutes: Vec<_> = counts
        .into_iter()
        .map(|counts| Minute {
            high: counts.iter().sum::<u64>() > HIGH_TOTAL,
            counts,
        })
        .collect();
    let train = &minutes[1..RECORDED_TRAIN];
    let trial = &minutes[RECORDED_TRAIN..3 * DAY];
    let mut unrestricted = (u64::MAX, Graph::default());
    let mut restricted = unrestricted;
    let mut selected = [Graph::default(); 3];
    for (i, expected) in [5, 234, 16731].into_iter().enumerate() {
        let mut count = 0;
        graphs(i + 1, 0, 1, Graph::default(), &mut |g| {
            count += 1;
            let fitted = fit(g, train, cuts);
            let (bill, _) = score(&fitted, trial, cuts);
            let price = READ_PRICE_DENOMINATOR * bill.loss + bill.reads;
            if price < unrestricted.0 {
                unrestricted = (price, fitted);
            }
            if price < restricted.0 && !fitted.iter().any(|s| s.future_only()) {
                restricted = (price, fitted);
            }
        });
        assert_eq!(count, expected);
        selected[i] = unrestricted.1;
    }

    let test = &minutes[3 * DAY..];
    let policies = [selected[0], selected[1], selected[2], restricted.1];
    let bills = policies.map(|g| {
        let (b, later) = score(&g, test, cuts);
        println!(
            "{g:?}: {} errors, {} reads, {later} for later",
            b.loss, b.reads
        );
        (b.loss, b.reads)
    });
    assert_eq!(
        bills,
        [(2285, 5759), (1986, 5759), (1946, 4013), (2062, 3192)]
    );

    let [a, b, c] = selected[2];
    assert_eq!(cuts[2], 3);
    assert_eq!(
        a,
        State {
            channel: Some(2),
            next: [1, 0],
            high: [false, true]
        }
    );
    assert_eq!(
        b,
        State {
            channel: None,
            next: [2, 2],
            high: [false; 2]
        }
    );
    assert_eq!(
        c,
        State {
            channel: Some(2),
            next: [1, 0],
            high: [false; 2]
        }
    );
    assert_eq!(restricted.1, [a, b, State::default()]);
    // Vary only C's reading. Both paths now say low. Give both the same
    // next count and one reads and predicts high while the other skips.
    let answers = [2, 3].map(|count| {
        let e = c.edge(|j| count >= cuts[j]);
        let next = selected[2][c.next[e]];
        [c.high[e], next.high[next.edge(|j| 3 >= cuts[j])]]
    });
    assert_eq!(answers, [[false, false], [false, true]]);

    // Different offer: one total per minute, including the fifteen setup labels.
    let setup = &minutes[3 * DAY - 15..];
    let errors = setup
        .windows(17)
        .filter(|w| {
            let majority = w[..16].iter().filter(|m| m.high).count() > 8;
            majority != w[16].high
        })
        .count();
    let reads = setup.len() - 1;
    println!("aggregate majority: {errors} errors, {reads} reads");
    assert_eq!((errors, reads), (1905, 5774));
}
