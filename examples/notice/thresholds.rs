//! Pay one actual receiver's bill. A leading shadow contributes a threshold, not its model.
use super::{Bits, FRACTION, Host, Jobs, PRICES, balance::Balance, trial, whole};

#[derive(Default)]
struct Receiver {
    held: usize, // model installed before this minute; model 0 is the even split
    debt: Balance,
    total: Bits,
}

struct Minute<'a> {
    now: usize,
    jobs: &'a Jobs,
    source: &'a Host,
    fee: Bits,
    // Equal installation times refer to the same held model. Capacity is reserved once.
    scores: &'a mut Vec<(usize, Bits)>,
}

impl Minute<'_> {
    fn settle(&mut self, receiver: &mut Receiver, threshold: Bits) {
        let sent = receiver.debt.due(threshold);
        if sent {
            receiver.held = self.now;
            receiver.debt.committed();
        }
        let fresh = self.source.bills[self.now];
        let cost = if receiver.held == self.now {
            fresh
        } else if let Some((_, bill)) = self.scores.iter().find(|(t, _)| *t == receiver.held) {
            *bill
        } else {
            let bill = self.source.models[receiver.held].bill(self.jobs);
            self.scores.push((receiver.held, bill));
            bill
        };
        receiver.total += trial::bill(cost, usize::from(sent), self.fee);
        receiver.debt.observe(cost as i128 - fresh as i128);
    }
}

struct Result {
    total: Bits,
    shadows: usize,
    changes: usize,
    extra_scores: usize,
}

fn replay(stream: &[Jobs], host: &Host, price: u64, single: Bits) -> Result {
    // Price, half, quarter, ... through one whole bit. At price one there is no choice.
    let count = price.ilog2() as usize + 1;
    if count == 1 {
        return Result {
            total: single,
            shadows: 0,
            changes: 0,
            extra_scores: 0,
        };
    }
    let fee = Bits::from(price) << FRACTION;
    let mut shadows: Vec<_> = (0..count).map(|_| Receiver::default()).collect();
    let mut scores = Vec::with_capacity(count + 1);
    let mut real = Receiver::default();
    let (mut previous, mut changes, mut extra_scores) = (0, 0, 0);
    for (now, jobs) in stream.iter().enumerate() {
        let leader = shadows
            .iter()
            .enumerate()
            .min_by_key(|(_, r)| r.total)
            .unwrap()
            .0;
        changes += usize::from(leader != previous);
        previous = leader;
        scores.clear();
        let mut minute = Minute {
            now,
            jobs,
            source: host,
            fee,
            scores: &mut scores,
        };
        minute.settle(&mut real, fee >> leader);
        let real_scores = minute.scores.len();
        for (rung, shadow) in shadows.iter_mut().enumerate() {
            minute.settle(shadow, fee >> rung);
        }
        extra_scores += minute.scores.len() - real_scores;
    }
    assert_eq!(
        shadows[0].total, single,
        "full-price shadow must reproduce the original loop"
    );
    Result {
        total: real.total,
        shadows: count,
        changes,
        extra_scores,
    }
}

pub(super) fn report(
    stream: &[Jobs],
    host: &Host,
    single: [Bits; 4],
    once: [Bits; 4],
    gaps: [(usize, Bits); 4],
    least: [Bits; 4],
) -> f64 {
    println!(
        "Thresholds: before each minute follow the cheapest shadow so far (higher threshold on ties); keep the actual receiver's model and debt. Halve from price through one bit. Every send pays full price."
    );
    println!(
        "price | ladder single once fixed(gap) bits | versus single | shadows changes extra held scores/min | gap to least other"
    );
    let mut worst = f64::NEG_INFINITY;
    for (i, price) in PRICES.into_iter().enumerate() {
        let r = replay(stream, host, price, single[i]);
        let verdict = match r.total.cmp(&single[i]) {
            std::cmp::Ordering::Less => "less",
            std::cmp::Ordering::Equal => "same",
            std::cmp::Ordering::Greater => "more",
        };
        let best = least[i].min(single[i]);
        let excess = 100.0 * (r.total as i128 - best as i128) as f64 / best as f64;
        worst = worst.max(excess);
        println!(
            "{price} | {} {} {} {}({}) | {verdict} | {} {} {}/{} | {excess:+.2}%",
            whole(r.total),
            whole(single[i]),
            whole(once[i]),
            whole(gaps[i].1),
            gaps[i].0,
            r.shadows,
            r.changes,
            r.extra_scores,
            stream.len()
        );
    }
    worst
}
