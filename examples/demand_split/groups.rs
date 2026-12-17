//! Freeze which queues choose together, not which method wins tomorrow.
use super::{Contest, Desk, HORIZONS, METHODS, Rule, divide, served, transfers, week};
use morph::experimental::stream::lead;

const N: usize = 4;

#[derive(Default)]
struct Grouping {
    labels: [usize; N],
    blocks: [usize; N], // Mask of the block containing each queue.
    methods: [usize; N],
    units: Vec<u64>,
    training: u128,
    jobs: u128,
    moves: u128,
    other_methods: usize,
    other_units: usize,
}

fn partitions() -> Vec<Grouping> {
    // Name a block on first use. Each queue joins an earlier block or
    // starts the next one, so relabelling cannot duplicate a partition.
    fn extend(out: &mut Vec<Grouping>, mut labels: [usize; N], q: usize, next: usize) {
        if q == N {
            let mut masks = [0; N];
            for (i, label) in labels.into_iter().enumerate() {
                masks[label] |= 1 << i;
            }
            out.push(Grouping {
                labels,
                blocks: labels.map(|label| masks[label]),
                units: Vec::with_capacity(N),
                ..Grouping::default()
            });
            return;
        }
        for label in 0..=next {
            labels[q] = label;
            extend(out, labels, q + 1, next.max(label + 1));
        }
    }
    let mut out = Vec::new();
    extend(&mut out, [0; N], 0, 0);
    out
}

// Compute each possible block just once, adding one queue to a smaller
// block. Fallback is already in the losses; only offer order breaks ties.
fn winners(contest: &Contest) -> [usize; 1 << N] {
    let mut losses = [[0u128; METHODS]; 1 << N];
    let mut methods = [0; 1 << N];
    for mask in 1usize..1 << N {
        let q = mask.trailing_zeros() as usize;
        let rest = mask & (mask - 1);
        losses[mask] = std::array::from_fn(|m| losses[rest][m] + contest.losses[q][m]);
        methods[mask] = lead(losses[mask].iter().map(|&loss| Some((loss, 0))))
            .unwrap()
            .0;
    }
    methods
}

fn compare(rows: &[Vec<u64>], cut: usize, budget: u64) -> (Vec<Grouping>, usize) {
    let mut groups = partitions();
    let mut desk = Desk::new(Rule::Forecast, N, HORIZONS[0]);
    let mut contest = Contest::new(N, HORIZONS[0]);
    let mut units = Vec::with_capacity(N);
    let (train, test) = rows.split_at(cut);
    let mut run = |groupings: &mut [Grouping], requests: &[u64], frozen: Option<usize>| {
        let [count, _] = contest.issue(&desk.readers, budget);
        let best = winners(&contest);
        for g in groupings.iter_mut() {
            g.methods = g.blocks.map(|mask| best[mask]);
            let weights: [u64; N] =
                std::array::from_fn(|q| contest.candidates[g.methods[q]].weights[q]);
            divide(budget, &weights, &mut units);
            if frozen.is_some() {
                g.moves += transfers(&mut g.units, &mut units);
            } else {
                std::mem::swap(&mut g.units, &mut units);
            }
        }
        let shared = &groupings[0];
        let local = groupings.last().unwrap();
        assert_eq!(shared.methods, [count; N]);
        assert_eq!(shared.units, contest.candidates[count].units);
        for (q, &method) in local.methods.iter().enumerate() {
            assert_eq!(
                contest.candidates[method].weights[q],
                contest.local_weights[q]
            );
        }
        assert_eq!(local.units, contest.local_units);
        if let Some(index) = frozen {
            let (before, rest) = groupings.split_at_mut(index);
            let (chosen, after) = rest.split_first_mut().unwrap();
            chosen.jobs += u128::from(served(&chosen.units, requests));
            for g in before.iter_mut().chain(after) {
                g.jobs += u128::from(served(&g.units, requests));
                g.other_methods += usize::from(g.methods != chosen.methods);
                g.other_units += usize::from(g.units != chosen.units);
            }
        } else {
            for g in groupings {
                g.training += u128::from(served(&g.units, requests));
            }
        }
        contest.receive(requests);
        desk.receive(requests);
    };
    for row in train {
        run(&mut groups, row, None);
    }
    let (chosen, _) = lead(groups.iter().map(|g| Some((u128::MAX - g.training, 0)))).unwrap();
    for row in test {
        run(&mut groups, row, Some(chosen));
    }
    (groups, chosen)
}

fn pairs() -> Vec<Vec<u64>> {
    (0..480)
        .map(|t| {
            let a = [9, 0, 0];
            let b = [0, 2, 4, 6];
            let mut row = vec![a[t % 3], a[(t + 1) % 3], b[t % 4], b[(t + 1) % 4]];
            if t >= 240 {
                row.swap(1, 2);
            }
            row
        })
        .collect()
}

pub(super) fn study(week: &[Vec<u64>]) {
    fn show(name: &str, rows: &[Vec<u64>], cut: usize, budget: u64) {
        let (groups, chosen) = compare(rows, cut, budget);
        println!(
            "Queue groups: {name}, {budget} units, frozen at {cut}: {:?}",
            groups[chosen].labels
        );
        println!(
            "  labels: prefix jobs, later jobs/moves, ticks differing from frozen in methods/splits"
        );
        for g in groups {
            println!(
                "  {:?}: {} {}/{} {}/{}",
                g.labels, g.training, g.jobs, g.moves, g.other_methods, g.other_units
            );
        }
    }
    show("recorded week", week, week::DAY, 15);
    show("exchanged pairs", &pairs(), 240, 12);
}

#[test]
fn sharing_endpoints_match_through_silence_and_ties() {
    let rows = vec![vec![0; N]; 24];
    let (groups, chosen) = compare(&rows, 8, 15);
    assert_eq!(groups.len(), 15);
    assert!(groups.windows(2).all(|g| g[0].labels < g[1].labels));
    assert_eq!(groups[chosen].labels, [0; N]);
    for g in groups {
        assert_eq!(g.methods, [0; N]);
        assert_eq!(g.other_units, 0);
        assert_eq!(g.moves, 0);
    }
}

#[test]
fn an_exchange_cannot_change_the_frozen_grouping() {
    let mut rows = pairs();
    let (changed, i) = compare(&rows, 240, 12);
    for row in &mut rows[240..] {
        row.swap(1, 2);
    }
    let (unchanged, j) = compare(&rows, 240, 12);
    assert_eq!(changed[i].labels, unchanged[j].labels);
    assert_ne!(changed[i].jobs, unchanged[j].jobs);
}
