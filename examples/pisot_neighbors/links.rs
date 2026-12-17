//! Four fixed lag offers. The policy receives a callback, never a list of unopened replies.
use super::*;
use morph::paid_read::price_read;

#[path = "paths.rs"]
mod paths;

const WIDTH: usize = 4;
const LOSS: u64 = 1000;
const SWITCH: u64 = 10;
const ENDS: [usize; 5] = [3, 15, 63, 255, 1023]; // three roots, four replies per offer
const ADAPT: usize = 5;
const GREEDY: usize = 6;
const VIEWS: [[Reader; 2]; 5] = [
    [Raw, Raw],
    [Ordinary, Ordinary],
    [Pisot, Pisot],
    [GoldenAngle, GoldenAngle],
    [Pisot, GoldenAngle],
];

fn direction(x: &[f64], t: usize) -> usize {
    match x[t].total_cmp(&x[t - 1]) {
        Ordering::Equal => 0,
        Ordering::Less => 1,
        Ordering::Greater => 2,
    }
}

struct Offers<'a> {
    x: &'a [f64],
    // A projection is a representation of the same recorded window, not a second acquisition.
    views: [&'a [[i64; 2]]; 2],
    cuts: [f64; 4],
}
impl Offers<'_> {
    fn distance(&self, t: usize, j: usize) -> f64 {
        let k = t + 1 - WIDTH;
        let lag = MIXED[j];
        let view = self.views[j % 2];
        if view.is_empty() {
            (0..WIDTH)
                .map(|i| (self.x[k + i] - self.x[k + i - lag]).powi(2))
                .sum::<f64>()
                / WIDTH as f64
        } else {
            let [u, v] = array::from_fn(|i| (view[k][i] - view[k - lag][i]) as f64);
            u * u + v * v
        }
    }
    fn calibrate(&mut self) {
        for j in 0..4 {
            let mut ds: Vec<_> = (WARM..SPLIT - 1).map(|t| self.distance(t, j)).collect();
            let median = (ds.len() - 1) / 2;
            self.cuts[j] = *ds.select_nth_unstable_by(median, f64::total_cmp).1;
        }
    }
    fn open(&self, t: usize, j: usize) -> usize {
        if self.distance(t, j) <= self.cuts[j] {
            direction(self.x, t - MIXED[j] + 1)
        } else {
            3
        }
    }
}

#[derive(Clone, Default)]
struct Node {
    counts: [u32; 3],
    guess: usize,
    buy: [bool; 5],
    greedy: [bool; 5],
}
fn child(i: usize, reply: usize) -> usize {
    3 + 4 * i + reply
}
fn record(tree: &mut [Node], root: usize, replies: [usize; 4], truth: usize) {
    let mut i = root;
    tree[i].counts[truth] += 1;
    for r in replies {
        i = child(i, r);
        tree[i].counts[truth] += 1;
    }
}
fn plan(tree: &mut [Node], fee: u64) {
    for i in 0..tree.len() {
        let c = tree[i].counts;
        tree[i].guess = if c == [0; 3] && i >= 3 {
            tree[(i - 3) / 4].guess
        } else {
            (0..3).min_by_key(|&s| std::cmp::Reverse(c[s])).unwrap()
        };
    }
    // Loss numerators are summed over training examples, not averaged across equally weighted replies.
    let mut risk = vec![[0; 5]; tree.len()];
    for i in (0..tree.len()).rev() {
        let depth = ENDS.partition_point(|&end| i >= end);
        let mass = u64::from(tree[i].counts.iter().sum::<u32>());
        let mistakes = mass - u64::from(tree[i].counts[tree[i].guess]);
        let loss = mistakes * LOSS;
        let rows = if depth < 4 && mass >= 32 {
            Some(array::from_fn::<_, 4, _>(|r| {
                let c = tree[child(i, r)].counts;
                let n = c.iter().sum::<u32>();
                c.map(|v| u64::from(n - v) * LOSS)
            }))
        } else {
            None
        };
        let one = rows.map(|r| price_read(&r, mass, fee).unwrap());
        if let Some(v) = one {
            assert_eq!(loss, v.stop);
        }
        risk[i] = array::from_fn(|prev| {
            let stop = loss + mass * SWITCH * u64::from(depth != prev);
            if let Some(v) = one {
                let read = mass * fee;
                let commit_one = v.informed + read + mass * SWITCH * u64::from(depth + 1 != prev);
                let continue_cost = read + (0..4).map(|r| risk[child(i, r)][prev]).sum::<u64>();
                tree[i].greedy[prev] = commit_one < stop;
                tree[i].buy[prev] = continue_cost < stop;
                stop.min(continue_cost)
            } else {
                stop
            }
        });
    }
}
fn act(
    tree: &[Node],
    rule: usize,
    prev: usize,
    root: usize,
    mut open: impl FnMut(usize) -> usize,
) -> (usize, usize) {
    let mut i = root;
    for depth in 0..4 {
        let buy = match rule {
            ADAPT => tree[i].buy[prev],
            GREEDY => tree[i].greedy[prev],
            count => depth < count,
        };
        if !buy {
            return (depth, tree[i].guess);
        }
        i = child(i, open(depth));
    }
    (4, tree[i].guess)
}
struct Scored {
    run: Run,
    counts: [[u32; 5]; 2],
    entry: usize,
}
fn score(offers: &Offers<'_>, tree: &[Node], rule: usize) -> Scored {
    let mut run = Run {
        w: WIDTH,
        training: 0,
        blocks: Default::default(),
    };
    let mut counts = [[0; 5]; 2];
    let mut entry = 0;
    let mut prev = 0;
    for t in WARM..offers.x.len() - 1 {
        let (k, y) = act(tree, rule, prev, direction(offers.x, t), |j| {
            offers.open(t, j)
        });
        let target = t + 1;
        if target == SPLIT {
            entry = prev;
        }
        let truth = direction(offers.x, target);
        let s = usize::from(truth != 0);
        let row = Ledger {
            n: 1,
            mistakes: u32::from(y != truth),
            looks: k as u32,
            switches: u32::from(prev != k),
        };
        if target < SPLIT {
            run.training += row.bill();
        } else {
            counts[s][k] += 1;
            run.blocks[(target - SPLIT) / BLOCK][s].add(row);
        }
        prev = k;
    }
    Scored { run, counts, entry }
}
fn held(s: &Scored) -> i64 {
    s.run.total(0).bill() + s.run.total(1).bill()
}
pub(super) fn trial(name: &str, x: &[f64]) {
    assert_eq!(x.len(), 7 * DAY);
    let projected = [Ordinary, Pisot, GoldenAngle].map(|r| features(x, WIDTH, r));
    let view = |r| -> &[[i64; 2]] {
        match r {
            Raw => &[],
            Ordinary => &projected[0],
            Pisot => &projected[1],
            GoldenAngle => &projected[2],
            _ => unreachable!(),
        }
    };
    let runs = VIEWS.map(|pair| {
        let mut offers = Offers {
            x,
            views: pair.map(view),
            cuts: [0.; 4],
        };
        offers.calibrate();
        let mut tree = vec![Node::default(); ENDS[4]];
        for t in WARM..SPLIT - 1 {
            record(
                &mut tree,
                direction(x, t),
                array::from_fn(|j| offers.open(t, j)),
                direction(x, t + 1),
            );
        }
        plan(&mut tree, 1);
        let arms = array::from_fn(|rule| score(&offers, &tree, rule));
        paths::report(name, pair, &offers, &tree, &arms);
        arms
    });
    let fixed = (0..5).flat_map(|v| (0..5).map(move |r| (v, r)));
    let train = fixed
        .clone()
        .min_by_key(|&(v, r)| runs[v][r].run.training)
        .unwrap();
    let hindsight = fixed.min_by_key(|&(v, r)| held(&runs[v][r])).unwrap();
    let ordinary = (0..2).min_by_key(|&v| runs[v][ADAPT].run.training).unwrap();
    println!(
        "{name}: training fixed={train:?}, hindsight fixed={hindsight:?}, training ordinary={} (0 raw, 1 ordinary spiral)",
        ordinary
    );
    for (v, arms) in runs.iter().enumerate() {
        for (rule, out) in arms.iter().enumerate() {
            for s in 0..2 {
                let row = out.run.total(s);
                let hist = out.counts[s];
                assert_eq!(hist.iter().sum::<u32>(), row.n);
                assert_eq!(
                    hist.iter()
                        .enumerate()
                        .map(|(k, n)| k as u32 * n)
                        .sum::<u32>(),
                    row.looks
                );
                println!(
                    "  {:?} rule={rule} {} n={} counts={hist:?} mistakes={} looks={} switches={} millibill={}",
                    VIEWS[v],
                    ["steady", "change"][s],
                    row.n,
                    row.mistakes,
                    row.looks,
                    row.switches,
                    row.bill()
                );
                if rule == ADAPT {
                    for (label, (a, b)) in [
                        ("fixed", train),
                        ("hindsight", hindsight),
                        ("ordinary", (ordinary, ADAPT)),
                    ] {
                        let (diff, half, ok) = compare(&out.run, &runs[a][b].run, s);
                        println!("    minus-{label} {diff:+.5} ± {half:.5} eligible={ok}");
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn panel(xor: bool, fee: u64) -> Vec<Node> {
        let mut tree = vec![Node::default(); ENDS[4]];
        for _ in 0..64 {
            for a in 0..2 {
                for b in 0..2 {
                    record(
                        &mut tree,
                        0,
                        [a, if xor { b } else { a }, b, b],
                        if xor { a ^ b } else { a },
                    );
                }
            }
        }
        plan(&mut tree, fee);
        tree
    }
    #[test]
    fn complementarity_pays_only_for_a_pair() {
        let tree = panel(true, 1);
        for a in 0..2 {
            for b in 0..2 {
                let replies = [a, b, 3, 3];
                assert_eq!(
                    act(&tree, GREEDY, 0, 0, |_| panic!("charged a singleton")),
                    (0, 0)
                );
                assert_eq!(act(&tree, 2, 0, 0, |j| replies[j]), (2, a ^ b));
                assert_eq!(act(&tree, ADAPT, 0, 0, |j| replies[j]), (2, a ^ b));
            }
        }
    }
    #[test]
    fn duplicate_or_expensive_neighbor_stays_unopened() {
        let tree = panel(false, 1);
        for a in 0..2 {
            assert_eq!(
                act(&tree, ADAPT, 0, 0, |j| {
                    assert_eq!(j, 0);
                    a
                }),
                (1, a)
            );
        }
        let costly = panel(true, 2000);
        assert_eq!(
            act(&costly, ADAPT, 0, 0, |_| panic!("read at prohibitive fee")),
            (0, 0)
        );
    }
    #[test]
    fn unseen_suffix_cannot_change_opened_neighbor() {
        let x: Vec<_> = (0..7 * DAY).map(|t| ((t * 7) % 13) as f64).collect();
        let mut other = x.clone();
        other[SPLIT + 1..].fill(9999.);
        let get = |series: &[f64]| {
            let f = features(series, WIDTH, Pisot);
            let mut o = Offers {
                x: series,
                views: [&f, &f],
                cuts: [0.; 4],
            };
            o.calibrate();
            (o.cuts, array::from_fn::<_, 4, _>(|j| o.open(SPLIT, j)))
        };
        assert_eq!(get(&x), get(&other));
    }
}
