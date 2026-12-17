use super::{Links, Stretch, gcd_counted, residual, stretches};
use std::{vec, vec::Vec};

/// Internal stretch boundaries, grouped across ports independently of factors.
/// This is a retrospective reading, not a detection time or a common cause.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edges {
    /// Add this to an event time to get the port's sample index. Direct
    /// two-port relations set relative delays, with the earliest port in
    /// each connected set at zero. Unlinked ports use zero. Conflicting
    /// delays or no common overlap give `None`: compare those samples on
    /// the original clock, without claiming alignment.
    pub delays: Vec<Option<usize>>,
    /// In increasing time order. Neither window endpoint is an event.
    pub events: Vec<Edge>,
    /// The same stretch reader applied to the event times, with the same
    /// order ceiling. Indices refer to `events`, not the sample clock.
    pub clock: Vec<Stretch>,
    /// Starting event indices where reading that clock ran out of words.
    pub refused: Vec<usize>,
}

/// One slice of the aligned ports, even if it never recurs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edge {
    /// May be negative for an early boundary of a late port.
    pub at: i64,
    /// One entry per input port, in input order.
    pub ports: Vec<Boundary>,
}

/// The two stretch indices, if present, index this port in
/// [`Reading::stretches`](super::Reading::stretches).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Boundary {
    /// Stretch ending just before this sample, even if no new one starts.
    pub ended: Option<usize>,
    /// Stretch starting on this sample, even if no previous one ended here.
    pub started: Option<usize>,
    /// What the sample says about the law entering this tick.
    pub change: Change,
}

/// Evidence on one port at an edge, not a verdict about hidden sources.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    /// Observed minus predicted, in the port's counts. Monic whole laws
    /// make this rational an integer, even beyond the sample word range.
    Jump(i128),
    /// This stretch continues through the sample.
    Held(usize),
    /// No stretch enters the sample, or it lies outside the port's window.
    Unknown,
    /// The stretch decision ran out of words, not evidence for a jump or hold.
    Refused,
}

impl Edge {
    /// Compare the reported jumps in the same port order and units. The
    /// same nonempty support and one common nonzero ratio (either sign)
    /// suffice. Starts and refusals alone do not establish a shape.
    pub fn same_shape(&self, other: &Self) -> bool {
        let mut ratio = None;
        if self.ports.len() != other.ports.len() {
            return false;
        }
        for (a, b) in self.ports.iter().zip(&other.ports) {
            match (a.change, b.change) {
                (Change::Jump(x), Change::Jump(y)) => {
                    // Reduce each pair rather than cross-multiply two i128s.
                    let (u, v) = (x.unsigned_abs(), y.unsigned_abs());
                    let g = gcd_counted(u, v, &mut 0);
                    let r = (x.signum() == y.signum(), u / g, v / g);
                    if *ratio.get_or_insert(r) != r {
                        return false;
                    }
                }
                (Change::Jump(_), _) | (_, Change::Jump(_)) => return false,
                _ => {}
            }
        }
        ratio.is_some()
    }
}

// Solve delay[b] - delay[a] = offset[b] - offset[a]. Never pick a tied
// phase by port order. Every simple path has fewer steps than ports, each
// shorter than a sample slice, so signed i128 suffices for the potentials.
fn align(links: &Links, len: usize) -> Vec<Option<usize>> {
    let mut graph = vec![Vec::new(); links.len()];
    for (port, list) in links.iter().enumerate() {
        for relation in list.iter().flatten() {
            let [a, b] = relation.terms[..] else { continue };
            if port != a.port && links[a.port].is_ok() {
                continue;
            }
            let step = b.offset as i128 - a.offset as i128;
            graph[a.port].push((b.port, step));
            graph[b.port].push((a.port, -step));
        }
    }
    let mut seen = vec![None; links.len()];
    let mut delays = vec![None; links.len()];
    let mut component = Vec::new();
    for root in 0..links.len() {
        if seen[root].is_some() {
            continue;
        }
        seen[root] = Some(0);
        component.clear();
        component.push(root);
        let (mut low, mut high, mut consistent) = (0, 0, true);
        let mut i = 0;
        while i < component.len() {
            let p = component[i];
            for &(q, step) in &graph[p] {
                let d = seen[p].unwrap() + step;
                if let Some(previous) = seen[q] {
                    consistent &= previous == d;
                } else {
                    seen[q] = Some(d);
                    component.push(q);
                    low = low.min(d);
                    high = high.max(d);
                }
            }
            i += 1;
        }
        if consistent && (high == low || high - low < len as i128) {
            for &p in &component {
                delays[p] = Some((seen[p].unwrap() - low) as usize);
            }
        }
    }
    delays
}

fn boundary(samples: &[i64], runs: &[Stretch], refused: &[usize], tick: i64) -> Boundary {
    let mut b = Boundary {
        ended: None,
        started: None,
        change: Change::Unknown,
    };
    let Ok(t) = usize::try_from(tick) else {
        return b;
    };
    if t >= samples.len() {
        return b;
    }
    let next = runs.partition_point(|s| s.start < t);
    if t != 0 && runs.get(next).is_some_and(|s| s.start == t) {
        b.started = Some(next);
    }
    let prior = next.checked_sub(1);
    b.ended = prior.filter(|&i| runs[i].end == t);
    if refused.binary_search(&t).is_ok() {
        b.change = Change::Refused;
    } else if let Some(i) = b.ended {
        let law = &runs[i].law;
        // The same nonzero residual ended this stretch in `holds`.
        b.change = Change::Jump(residual(law, &samples[t + 1 - law.len()..=t]).unwrap());
    } else if let Some(i) = prior.filter(|&i| t < runs[i].end) {
        b.change = Change::Held(i);
    }
    b
}

pub(super) fn collect(
    ports: &[&[i64]],
    runs: &[Vec<Stretch>],
    refused: &[Vec<usize>],
    links: &Links,
    order: usize,
) -> Edges {
    let len = ports[0].len();
    let delays = align(links, len);
    // Sample indices and delays are bounded by the length of an i64 slice.
    let mut times = Vec::new();
    for (port, stretches) in runs.iter().enumerate() {
        let delay = delays[port].unwrap_or(0) as i64;
        for s in stretches {
            if s.start != 0 {
                times.push(s.start as i64 - delay);
            }
            if s.end != len {
                times.push(s.end as i64 - delay);
            }
        }
    }
    times.sort_unstable();
    times.dedup();
    let (clock, refused_clock) = stretches(&times, order, false);
    let events = times
        .into_iter()
        .map(|at| Edge {
            at,
            ports: ports
                .iter()
                .enumerate()
                .map(|(p, samples)| {
                    let tick = at + delays[p].unwrap_or(0) as i64;
                    boundary(samples, &runs[p], &refused[p], tick)
                })
                .collect(),
        })
        .collect();
    Edges {
        delays,
        events,
        clock,
        refused: refused_clock,
    }
}
