//! The oracle for the sessions replay: the least any schedule could pay with every arrival known in advance.
//!
//! One-tick jobs: an exact search over (queued jobs, ticks since the last
//! dismissal, ready workers). Longer jobs also need each occupied worker's
//! release tick, too many states at replay scale; for them a priced lower
//! bound and the cheapest schedule found bracket the least.
//!
//! Every job is served, a worker keeps its job until it finishes, and the
//! bill covers day two plus the drain.
use super::Least;
use crate::trials::thread_host::{GRANT, Span};

/// Ticks from asking for a worker to the first tick it serves.
const WARM: usize = 3;
/// Queued jobs the exact search tracks; a deeper queue drops its oldest
/// units, which can only lower what the search finds.
const DEEP: usize = 64;
/// Ready counts the searches consider: none up to the grant.
const WIDE: usize = GRANT as usize + 1;
/// Ticks since the last dismissal, counted to `WARM`. The host dismisses
/// its newest idle workers first, so a dismissal also ends every start
/// still warming: a tick may add ready workers only after `WARM` ticks
/// without one.
const CALM: usize = WARM + 1;
/// Ticks between stored layers of the exact search.
const LAYER: usize = 64;
/// Fixed-point scale of the prices on ready workers.
const UNIT: i64 = 1 << 12;
/// Rounds of pricing for the lower bound.
const ROUNDS: usize = 400;
const NONE: i64 = i64::MAX / 4;

/// Arrivals per tick, the first billed tick, and each job's length.
#[derive(Clone, Copy)]
pub(in crate::trials) struct Tape<'a> {
    pub(in crate::trials) arrivals: &'a [u64],
    pub(in crate::trials) day: usize,
    pub(in crate::trials) span: Span,
}

impl Tape<'_> {
    /// Ticks searched: every arrival, then room to drain.
    fn ticks(&self) -> usize {
        self.arrivals.len() + 2 * WARM + 32
    }

    /// The price of holding one worker at `t`.
    fn held(&self, t: usize) -> i64 {
        i64::from(t >= self.day)
    }

    /// The billed warming ticks of a worker that becomes ready at `t`.
    fn warming(&self, t: usize) -> i64 {
        (t.saturating_sub(WARM)..t)
            .filter(|&u| u >= self.day)
            .count() as i64
    }
}

/// The least bill for `tape`, or bounds on it, and the sizes of the
/// cheapest schedule found.
pub(in crate::trials) fn least(tape: Tape) -> (Least, Vec<u64>) {
    if matches!(tape.span, Span::Fixed(1)) {
        let (bill, ready) = Line::jobs(tape, &[]).walk(true);
        let sizes = sizes(&ready);
        assert_eq!(replay(tape, &sizes).map(|run| run.0), Some(bill as u64));
        return (Least::Exact(bill as u64), sizes);
    }
    let (upper, sizes) = search(tape);
    (Least::certified(bound(tape, ROUNDS, upper), upper), sizes)
}

/// The bill of the host carrying out `sizes`, as `live` carries out a
/// decision on the work clock, and the workers occupied at each tick by
/// jobs begun before it; None if the queue outlasts the sizes.
pub(in crate::trials) fn replay(tape: Tape, sizes: &[u64]) -> Option<(u64, Vec<u64>)> {
    let mut carry = vec![0];
    let cost = walk(
        tape,
        sizes.len().max(tape.arrivals.len()) + 32,
        |t, _| sizes.get(t).copied().unwrap_or(0),
        |_, _, _, parts| carry.push(parts[3]),
    )?;
    Some((cost, carry))
}

/// Independently issue and settle each request. The observer sees the raw
/// request, applied workers, and the four charge components at tick end.
pub(in crate::trials) fn walk(
    tape: Tape,
    limit: usize,
    mut request: impl FnMut(usize, u64) -> u64,
    mut observe: impl FnMut(usize, u64, u64, [u64; 4]),
) -> Option<u64> {
    let mut seats: Vec<(usize, Option<usize>)> = Vec::new();
    let mut queue = std::collections::VecDeque::new();
    let (mut offered, mut served, mut busy, mut cost) = (0, 0, 0, 0);
    for t in 0..limit {
        let left = offered - served;
        if t >= tape.arrivals.len() && left == 0 {
            return Some(cost);
        }
        let arrived = tape.arrivals.get(t).copied().unwrap_or(0);
        queue.extend(offered..offered + arrived);
        offered += arrived;
        let held = seats.len() as u64;
        let requested = request(t, left + arrived);
        let next = requested.min(GRANT).max(busy);
        if next < held {
            let mut idle = next - busy;
            seats.retain(|seat| {
                let keep = seat.1.is_some() || idle != 0;
                if seat.1.is_none() && keep {
                    idle -= 1;
                }
                keep
            });
        }
        seats.extend((held..next).map(|_| (t + WARM, None)));
        busy = 0;
        let mut ready = 0;
        for seat in seats.iter_mut().filter(|seat| seat.0 <= t) {
            ready += 1;
            if seat.1.is_none() {
                seat.1 = queue.pop_front().map(|id| t + tape.span.ticks(id) - 1);
            }
            match seat.1 {
                Some(finish) if finish == t => {
                    served += 1;
                    seat.1 = None;
                }
                Some(_) => busy += 1,
                None => {}
            }
        }
        let queued = queue.len() as u64;
        observe(t, requested, next, [ready, next - ready, queued, busy]);
        if t >= tape.day {
            cost += next + queued + busy;
        }
    }
    None
}

/// The sizes that make `ready` workers ready at each tick: those ready
/// now and those warming for the next `WARM` ticks.
fn sizes(ready: &[u64]) -> Vec<u64> {
    let rise = |t: usize| match ready.get(t) {
        Some(&now) => now.saturating_sub(ready[t - 1]),
        None => 0,
    };
    (0..ready.len())
        .map(|t| ready[t] + (t + 1..=t + WARM).map(rise).sum::<u64>())
        .collect()
}

/// For each ready count, the cheapest count to come from: one above it
/// (a dismissal), or one below it at `rise` a worker (a start).
struct Moves {
    down: Vec<(usize, i64)>,
    up: Vec<(usize, i64)>,
}

impl Moves {
    fn new() -> Self {
        Self {
            down: vec![(0, NONE); WIDE],
            up: vec![(0, NONE); WIDE],
        }
    }

    fn fill(&mut self, row: &[i64], rise: Option<i64>) {
        let mut best = (0, NONE);
        for r in (0..WIDE).rev() {
            self.down[r] = best;
            if row[r] < best.1 {
                best = (r, row[r]);
            }
        }
        self.up.fill((0, NONE));
        let Some(rise) = rise else { return };
        let mut best = (0, NONE);
        for (r, &value) in row.iter().enumerate() {
            if best.1 < NONE {
                self.up[r] = (best.0, best.1 + rise * r as i64);
            }
            let base = value - rise * r as i64;
            if value < NONE && base < best.1 {
                best = (r, base);
            }
        }
    }

    /// Staying, dismissing to, and starting up to `r`.
    fn to(&self, r: usize, row: &[i64]) -> [(usize, i64); 3] {
        [(r, row[r]), self.down[r], self.up[r]]
    }
}

/// The calm count after a step from `from` to `to` ready workers.
fn calm(from: usize, to: usize, before: usize) -> usize {
    if to < from { 0 } else { (before + 1).min(WARM) }
}

/// The least sum of `price` times ready workers plus `rise` per billed
/// warming tick, over ready counts the host can carry out with at least
/// `floor` ready at each tick, and those counts.
fn workers(tape: Tape, price: &[i64], rise: i64, floor: &[u64]) -> (i64, Vec<u64>) {
    let ticks = price.len();
    let mut cost = vec![NONE; CALM * WIDE];
    cost[WARM * WIDE] = 0;
    let mut back = vec![0u16; ticks * CALM * WIDE];
    let mut moves = Moves::new();
    for t in 0..ticks {
        let mut next = vec![NONE; CALM * WIDE];
        let low = floor.get(t).map_or(0, |&f| f.min(GRANT) as usize);
        for before in 0..CALM {
            let row = &cost[before * WIDE..][..WIDE];
            moves.fill(
                row,
                (before == WARM && t >= WARM).then(|| rise * tape.warming(t)),
            );
            for r in low..WIDE {
                let paid = price[t] * r as i64;
                for (from, value) in moves.to(r, row) {
                    let at = calm(from, r, before) * WIDE + r;
                    if value < NONE && value + paid < next[at] {
                        next[at] = value + paid;
                        back[t * CALM * WIDE + at] = (before * WIDE + from) as u16;
                    }
                }
            }
        }
        cost = next;
    }
    let (mut at, best) = cost
        .iter()
        .copied()
        .enumerate()
        .min_by_key(|e| e.1)
        .unwrap();
    let mut ready = vec![0; ticks];
    for t in (0..ticks).rev() {
        ready[t] = (at % WIDE) as u64;
        at = back[t * CALM * WIDE + at] as usize;
    }
    (best, ready)
}

/// Jobs joining one first-come queue each tick, a ready worker taking one
/// a tick, workers already occupied at each tick, and one for every
/// billed tick a job or an occupied worker's job is unfinished.
struct Line<'a> {
    tape: Tape<'a>,
    carry: &'a [u64],
    /// Jobs arrived before each tick.
    before: Vec<usize>,
}

impl<'a> Line<'a> {
    fn jobs(tape: Tape<'a>, carry: &'a [u64]) -> Self {
        let ticks = tape.ticks().max(carry.len());
        let mut before = vec![0; ticks + 1];
        for t in 0..ticks {
            before[t + 1] = before[t] + tape.arrivals.get(t).map_or(0, |&n| n as usize);
        }
        Self {
            tape,
            carry,
            before,
        }
    }

    /// The least cost of serving the line, closing with nothing queued,
    /// and ready counts attaining it if `trace`. At most (DEEP + 1) × CALM
    /// × WIDE = 65 × 4 × 257 = 66,820 states a tick.
    fn walk(&self, trace: bool) -> (i64, Vec<u64>) {
        let ticks = self.before.len() - 1;
        let states = (DEEP + 1) * CALM * WIDE;
        let mut cost = vec![NONE; states];
        cost[WARM * WIDE] = 0;
        let mut layers = Vec::new();
        let mut moves = Moves::new();
        for t in 0..ticks {
            if trace && t % LAYER == 0 {
                layers.push(cost.clone());
            }
            cost = self.step(t, &cost, None, &mut moves);
        }
        let (mut at, best) = (0..CALM * WIDE)
            .map(|at| (at, cost[at]))
            .min_by_key(|e| e.1)
            .unwrap();
        let mut ready = vec![0; ticks];
        let mut back = vec![0u32; if trace { LAYER * states } else { 0 }];
        for (layer, start) in layers.iter().enumerate().rev() {
            let first = layer * LAYER;
            let last = (first + LAYER).min(ticks);
            let mut cost = start.clone();
            for t in first..last {
                let back = &mut back[(t - first) * states..][..states];
                cost = self.step(t, &cost, Some(back), &mut moves);
            }
            for t in (first..last).rev() {
                ready[t] = (at % WIDE) as u64;
                at = back[(t - first) * states + at] as usize;
            }
        }
        (best, ready)
    }

    /// One tick: start or dismiss workers, then serve the queue.
    fn step(
        &self,
        t: usize,
        cost: &[i64],
        mut back: Option<&mut [u32]>,
        moves: &mut Moves,
    ) -> Vec<i64> {
        let mut next = vec![NONE; cost.len()];
        let arrived = self.before[t + 1] - self.before[t];
        let busy = self.carry.get(t).map_or(0, |&b| b.min(GRANT) as usize);
        for queued in 0..=DEEP {
            let waited = if t > self.tape.day {
                (queued + busy) as i64
            } else {
                0
            };
            for before in 0..CALM {
                let base = (queued * CALM + before) * WIDE;
                let row = &cost[base..][..WIDE];
                if row.iter().all(|&c| c >= NONE) {
                    continue;
                }
                moves.fill(
                    row,
                    (before == WARM && t >= WARM).then(|| self.tape.warming(t)),
                );
                let have = queued + arrived;
                for r in busy..WIDE {
                    let left = (have - have.min(r - busy)).min(DEEP);
                    let paid = self.tape.held(t) * r as i64 + waited;
                    for (from, value) in moves.to(r, row) {
                        let at = (left * CALM + calm(from, r, before)) * WIDE + r;
                        if value < NONE && value + paid < next[at] {
                            next[at] = value + paid;
                            if let Some(back) = back.as_deref_mut() {
                                back[at] = (base + from) as u32;
                            }
                        }
                    }
                }
            }
        }
        next
    }
}

/// Jobs arriving together with one length: arrival, length, count.
fn groups(tape: Tape) -> Vec<(usize, usize, u64)> {
    let mut out = Vec::new();
    let mut id = 0;
    for (t, &n) in tape.arrivals.iter().enumerate() {
        let mut lengths: Vec<usize> = (id..id + n).map(|id| tape.span.ticks(id)).collect();
        lengths.sort_unstable();
        id += n;
        for same in lengths.chunk_by(|a, b| a == b) {
            out.push((t, same[0], same.len() as u64));
        }
    }
    out
}

/// A lower bound on the bill, in UNITs: occupied workers may not outnumber
/// ready ones, a constraint priced at `price` per worker-tick and dropped.
/// Each job then starts alone at its cheapest tick, and the ready counts
/// are chosen alone. Also returns the occupied and the ready workers.
fn priced(tape: Tape, groups: &[(usize, usize, u64)], price: &[i64]) -> (i64, Vec<i64>, Vec<u64>) {
    let ticks = price.len();
    let mut sums = vec![0; ticks + 1];
    for t in 0..ticks {
        sums[t + 1] = sums[t] + price[t];
    }
    let window = |k: usize, length: usize| sums[(k + length).min(ticks)] - sums[k.min(ticks)];
    let mut lengths: Vec<usize> = groups.iter().map(|g| g.1).collect();
    lengths.sort_unstable();
    lengths.dedup();
    let mut total = 0;
    let mut occupied = vec![0; ticks];
    for &length in &lengths {
        // Starting at `k` or later, a job is unfinished at every billed
        // tick until `k + length - 1`.
        let mut later = vec![(UNIT * ticks as i64, ticks); ticks + 1];
        for k in (0..ticks).rev() {
            let value = UNIT * k as i64 + window(k, length);
            later[k] = if value <= later[k + 1].0 {
                (value, k)
            } else {
                later[k + 1]
            };
        }
        // Starting by `free`, it finishes before the first billed tick.
        let free = (tape.day + 1).saturating_sub(length);
        let mut early = vec![(NONE, 0); free + 2];
        for k in (0..=free).rev() {
            let value = window(k, length);
            early[k] = if value <= early[k + 1].0 {
                (value, k)
            } else {
                early[k + 1]
            };
        }
        for &(arrival, _, count) in groups.iter().filter(|g| g.1 == length) {
            let (value, k) = later[arrival.max(free + 1).min(ticks)];
            let mut best = (
                value + UNIT * (length as i64 - 1 - arrival.max(tape.day) as i64),
                k,
            );
            if arrival <= free && early[arrival].0 < best.0 {
                best = early[arrival];
            }
            total += best.0 * count as i64;
            let end = (best.1 + length).min(ticks);
            occupied[best.1.min(end)..end]
                .iter_mut()
                .for_each(|n| *n += count as i64);
        }
    }
    let rates: Vec<i64> = (0..ticks).map(|t| UNIT * tape.held(t) - price[t]).collect();
    let (held, ready) = workers(tape, &rates, UNIT, &[]);
    (total + held, occupied, ready)
}

/// The cheapest schedule found, its bill and sizes. It starts by serving
/// every job on arrival, delayed only until a worker can be ready and
/// while the grant is full, with the fewest ready workers that cover
/// them; then it repeats the exact search with the workers each replay
/// left occupied, while the bill falls.
fn search(tape: Tape) -> (u64, Vec<u64>) {
    let mut occupied: Vec<u64> = Vec::new();
    let mut k = WARM;
    let mut id = 0;
    for (arrival, &n) in tape.arrivals.iter().enumerate() {
        for _ in 0..n {
            let length = tape.span.ticks(id);
            k = k.max(arrival);
            loop {
                if occupied.len() < k + length {
                    occupied.resize(k + length, 0);
                }
                if occupied[k..k + length].iter().all(|&n| n < GRANT) {
                    break;
                }
                k += 1;
            }
            occupied[k..k + length].iter_mut().for_each(|n| *n += 1);
            id += 1;
        }
    }
    let rates: Vec<i64> = (0..occupied.len() + WARM).map(|t| tape.held(t)).collect();
    let mut best = sizes(&workers(tape, &rates, 1, &occupied).1);
    let (mut upper, mut carry) = replay(tape, &best).expect("covered starts drain");
    loop {
        let found = sizes(&Line::jobs(tape, &carry).walk(true).1);
        match replay(tape, &found) {
            Some((bill, next)) if bill < upper => (upper, best, carry) = (bill, found, next),
            _ => return (upper, best),
        }
    }
}

/// A proved lower bound on the bill after `rounds` of pricing toward
/// `upper`. Every price is a whole number of UNITs, so the bound is exact
/// arithmetic, not a float.
fn bound(tape: Tape, rounds: usize, upper: u64) -> u64 {
    let ticks = tape.ticks();
    let groups = groups(tape);
    let mut price = vec![0; ticks];
    let mut lower = 0;
    let mut step = 8i128;
    let mut stale = 0;
    for _ in 0..rounds {
        let (value, occupied, ready) = priced(tape, &groups, &price);
        if value > lower {
            lower = value;
            stale = 0;
        } else {
            stale += 1;
            if stale == 16 {
                step = (step / 2).max(1);
                stale = 0;
            }
        }
        let gap = i128::from(upper as i64 * UNIT - value);
        let slope: Vec<i128> = (0..ticks)
            .map(|t| i128::from(occupied[t] - ready[t] as i64))
            .collect();
        let norm: i128 = slope.iter().map(|g| g * g).sum();
        if gap <= 0 || norm == 0 {
            break;
        }
        for t in 0..ticks {
            let moved = i128::from(price[t]) + step * gap * slope[t] / (8 * norm);
            price[t] = moved.max(0) as i64;
        }
    }
    (lower as u64).div_ceil(UNIT as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DAY;
    use crate::trials::plans::Rng;
    use crate::trials::thread_host::{Clock, Host, SESSION, live};

    /// The cheapest bill over every schedule of at most `most` workers at
    /// each of `ticks` ticks.
    fn brute(tape: Tape, most: u64, ticks: usize) -> u64 {
        let mut sizes = vec![0; ticks];
        let mut best = u64::MAX;
        loop {
            if let Some((bill, _)) = replay(tape, &sizes) {
                best = best.min(bill);
            }
            let Some(i) = sizes.iter().position(|&n| n < most) else {
                return best;
            };
            sizes[..i].fill(0);
            sizes[i] += 1;
        }
    }

    #[test]
    fn one_tick_search_is_the_least_over_every_schedule() {
        for arrivals in [&[1, 0, 2][..], &[0, 2, 0, 1], &[2, 0, 0, 1], &[1, 1, 1]] {
            let tape = Tape {
                arrivals,
                day: 2,
                span: Span::Fixed(1),
            };
            let (Least::Exact(least), sizes) = least(tape) else {
                panic!("one-tick jobs are searched exactly")
            };
            assert_eq!(least, brute(tape, 3, arrivals.len() + 5), "{arrivals:?}");
            assert_eq!(replay(tape, &sizes).map(|run| run.0), Some(least));
        }
    }

    #[test]
    fn longer_sessions_bound_no_schedule_beats() {
        for span in [Span::Fixed(2), Span::Fixed(4)] {
            for arrivals in [&[1, 0, 1][..], &[2, 0, 0], &[0, 1, 1]] {
                let tape = Tape {
                    arrivals,
                    day: 1,
                    span,
                };
                let (result, sizes) = least(tape);
                let (lower, upper) = result.bounds();
                let cheapest = brute(tape, 2, arrivals.len() + 8);
                assert!(
                    lower <= cheapest.min(upper),
                    "{arrivals:?}: {lower} {cheapest} {upper}"
                );
                assert_eq!(replay(tape, &sizes).map(|run| run.0), Some(upper));
            }
        }
    }

    #[test]
    fn replay_bills_as_the_live_host() {
        let mut arrivals = vec![0; DAY + 6];
        for (t, n) in [(DAY - 2, 3), (DAY, 2), (DAY + 1, 5), (DAY + 3, 1)] {
            arrivals[t] = n;
        }
        let mut rng = Rng(7);
        let mut sizes = vec![0; DAY - 6];
        sizes.extend((0..16).map(|_| rng.below(6) as u64));
        sizes.extend([6; 32]);
        let spans = [
            Span::Fixed(1),
            Span::Fixed(4),
            Span::Mixed { split: 3, end: 11 },
        ];
        for span in spans {
            let host = Host { span, ..SESSION };
            let run = live(&arrivals, 0, host, Clock::Work, |t, _, _, _| {
                sizes.get(t).copied().unwrap_or(0)
            });
            let tape = Tape {
                arrivals: &arrivals,
                day: DAY,
                span,
            };
            assert_eq!(replay(tape, &sizes).map(|run| run.0), Some(run.bill()));
        }
    }
}
