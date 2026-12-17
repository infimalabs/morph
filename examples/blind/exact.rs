//! Blind picks on constructed problems small enough to count exactly.
use super::{GOLDEN, LADDERS, PLASTIC, Pick};

/// What acting costs, in ticks of waiting.
pub(super) const PRICE: u64 = 720;
/// The largest size reached for.
const SIZES: u64 = 4096;
/// The most points spread.
const POINTS: u64 = 1000;

fn names(controls: &[&str]) -> Vec<String> {
    let ladders = LADDERS.iter().map(|ladder| ladder.name);
    ladders
        .chain(controls.iter().copied())
        .map(String::from)
        .collect()
}

/// What waiting then acting costs when the need lasts `need` ticks and one
/// acts once the waiting has cost `limit`.
pub(super) fn waited(need: u64, limit: u64) -> u64 {
    match need < limit {
        true => need,
        false => limit + PRICE,
    }
}

/// When to stop waiting and act. Waiting costs one a tick for as long as the
/// need lasts, which nobody knows; acting costs the price once.
pub(super) fn wait() -> Pick {
    let limit = |(top, bottom): (u64, u64)| {
        (u128::from(PRICE) * u128::from(top) / u128::from(bottom)) as u64
    };
    let under = |at: usize| {
        let (top, bottom) = LADDERS[at].ratio();
        limit((bottom, top))
    };
    let ladders = LADDERS.iter().map(|ladder| limit(ladder.ratio()));
    let limits: Vec<u64> = ladders
        .chain([PRICE, under(GOLDEN), under(PLASTIC)])
        .collect();
    let needs = 1..=4 * PRICE;
    Pick {
        title: "6. When to stop waiting and act",
        counts: "constructed; waiting costs 1 a tick while the need lasts, acting costs 720 once; a default acts when waiting has cost that ratio times the price; every need from 1 to 2880 ticks is a case".into(),
        names: names(&["the price itself", "price / golden", "price / plastic"]),
        cases: needs.clone().map(|need| format!("need {need}")).collect(),
        cost: needs
            .clone()
            .map(|need| limits.iter().map(|&limit| u128::from(waited(need, limit))).collect())
            .collect(),
        ideal: Some((
            "waiting it out when the need is shorter than the price, acting at once when it is longer",
            needs.map(|need| u128::from(need.min(PRICE))).collect(),
        )),
        unit: 1,
        work: None,
        list: false,
    }
}

/// Everything taken while climbing `rungs` to the first size that holds `size`.
pub(super) fn climbed(rungs: &[u64], size: u64) -> u64 {
    let reached = rungs.partition_point(|&rung| rung < size);
    rungs[..=reached].iter().sum()
}

/// How to grow toward a size not yet known: take each size of the ladder in
/// turn until one holds, and pay for every size taken.
pub(super) fn reach() -> Pick {
    let ladders = LADDERS.iter().map(|ladder| ladder.rungs(3 * SIZES));
    let rungs: Vec<Vec<u64>> = ladders.chain([(1..=SIZES).collect()]).collect();
    let taken = |rungs: &Vec<u64>| rungs.partition_point(|&rung| rung < SIZES) + 1;
    Pick {
        title: "7. How to grow to a size not yet known",
        counts: "constructed; take each size of the ladder in turn until one holds what is needed, paying for every size taken; every need from 1 to 4096 is a case".into(),
        names: names(&["one more each time"]),
        cases: (1..=SIZES).map(|size| format!("size {size}")).collect(),
        cost: (1..=SIZES)
            .map(|size| rungs.iter().map(|rungs| u128::from(climbed(rungs, size))).collect())
            .collect(),
        ideal: Some(("taking the needed size at once", (1..=SIZES).map(u128::from).collect())),
        unit: 1,
        work: Some(("sizes taken to reach 4096", rungs.iter().map(taken).collect())),
        list: false,
    }
}

/// The widest hole, in thousandths of an even share of the circle, after each
/// of the first POINTS points when every point is `turn` further round.
pub(super) fn holes((top, bottom): (u64, u64)) -> Vec<u128> {
    let (top, bottom) = (u128::from(top), u128::from(bottom));
    let mut placed: Vec<u128> = Vec::new();
    let mut holes = Vec::new();
    for point in 0..u128::from(POINTS) {
        let at = point * top % bottom;
        placed.insert(placed.partition_point(|&other| other < at), at);
        let around = bottom - placed[placed.len() - 1] + placed[0];
        let widest = placed
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .fold(around, u128::max);
        holes.push(widest * (point + 1) * 1000 / bottom);
    }
    holes
}

/// Where to put the next point when the count is not known: each point one
/// turn of the default's reciprocal further round a circle.
pub(super) fn spread() -> Pick {
    // The reciprocal of each ratio as a fraction of a turn.
    let ladders = LADDERS.iter().map(|ladder| {
        let (top, bottom) = ladder.ratio();
        (bottom, top)
    });
    // Rational approximation to the fractional part of pi, as a control turn.
    let pi = (1_415_926_535_897_932_385, 10_000_000_000_000_000_000);
    let turns: Vec<Vec<u128>> = ladders.chain([pi]).map(holes).collect();
    Pick {
        title: "8. Where to put the next of an unknown count",
        counts: "constructed; each point goes one turn divided by the ratio further round a circle; cost = the widest hole in thousandths of an even share, after each of 1 to 1000 points".into(),
        names: names(&["pi"]),
        cases: (1..=POINTS).map(|points| format!("{points} points")).collect(),
        cost: (0..POINTS as usize)
            .map(|at| turns.iter().map(|holes| holes[at]).collect())
            .collect(),
        ideal: Some(("every hole one even share", vec![1000; POINTS as usize])),
        unit: 1,
        work: None,
        list: false,
    }
}
