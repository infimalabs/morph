//! A delay search that grows when the active delays miss and contracts
//! when a cheaper delay predicts as well. The caller bounds its work and
//! memory; only past receipts decide which delays it reads.
use super::{Account, Bill, REACH, SPAN, SWITCH};
use std::collections::{BTreeSet, VecDeque};

/// Hard bounds from the caller: arms scored per tick, rows of history held.
/// The longest delay is the history held.
#[derive(Clone, Copy)]
struct Envelope {
    arms: usize,
    rows: usize,
}

/// Copy `port` from `lag` ticks back.
struct Arm {
    port: usize,
    lag: usize,
    account: Account,
}

impl Arm {
    fn new(port: usize, lag: usize) -> Self {
        Self {
            port,
            lag,
            account: Account::default(),
        }
    }

    /// A full scoring span: too little history is no evidence either way.
    fn mature(&self) -> bool {
        self.account.losses.len() == SPAN
    }

    /// Lower is better: recent loss, then the cheaper delay. Summed afresh
    /// so that equal losses tie exactly and exact arms score zero.
    fn rank(&self) -> (f64, usize) {
        (self.account.losses.iter().sum(), self.lag)
    }
}

#[derive(Clone, Copy)]
enum Policy {
    /// Every delay up to this one on every port, always.
    Fixed(usize),
    /// Grow on misses, give back what a cheaper delay matches.
    Adaptive,
}

#[derive(Debug, PartialEq, Clone, Copy)]
struct Receipt {
    arm: (usize, usize),
    value: Option<f64>,
}

struct Search<const N: usize> {
    target: usize,
    envelope: Envelope,
    policy: Policy,
    past: VecDeque<[i64; N]>,
    /// The target's own last value is always active and never retired.
    active: Vec<Arm>,
    /// Arms not scored now, in the order they are tried again: by (class,
    /// pass, lag, port). Class 0 has been chosen before. An arm retired in
    /// this pass waits for the next; each new run of misses starts afresh.
    resting: BTreeSet<(u8, usize, usize, usize)>,
    pass: usize,
    /// Whether the best full-span arm was exact at the last receipt.
    exact: bool,
    /// Every arm ever chosen: the evidence a revisit starts from.
    chosen: BTreeSet<(usize, usize)>,
    tested: BTreeSet<usize>,
    choice: Option<(usize, usize)>,
    work: usize,
    bill: Bill,
}

impl<const N: usize> Search<N> {
    fn new(target: usize, envelope: Envelope, policy: Policy) -> Self {
        let all = (1..=envelope.rows).flat_map(|lag| (0..N).map(move |i| ((target + i) % N, lag)));
        let (active, resting): (Vec<_>, Vec<_>) = match policy {
            Policy::Fixed(reach) => all.partition(|&(_, lag)| lag <= reach),
            Policy::Adaptive => all.partition(|&arm| arm == (target, 1)),
        };
        assert!(active.len() <= envelope.arms);
        Self {
            target,
            envelope,
            policy,
            past: VecDeque::with_capacity(envelope.rows),
            tested: active.iter().map(|&(_, lag)| lag).collect(),
            active: active
                .into_iter()
                .map(|(port, lag)| Arm::new(port, lag))
                .collect(),
            resting: resting
                .into_iter()
                .map(|(port, lag)| (1, 0, lag, port))
                .collect(),
            pass: 0,
            exact: false,
            chosen: BTreeSet::new(),
            choice: None,
            work: 0,
            bill: Bill::default(),
        }
    }

    fn offer(&self, arm: &Arm) -> Option<f64> {
        let p = &self.past;
        p.len().checked_sub(arm.lag).map(|j| p[j][arm.port] as f64)
    }

    /// A missing row clears the history so no delay spans the gap; the
    /// accounts, which judge delays and not clock positions, are kept.
    fn gap(&mut self) {
        self.past.clear();
    }

    fn observe(&mut self, row: [i64; N]) -> Receipt {
        let t = self.target;
        // Choose among arms with a full span, staying unless another is
        // cheaper by more than the switching fee.
        let current = (self.active.iter()).find(|a| Some((a.port, a.lag)) == self.choice);
        let mut price = current.map_or(f64::INFINITY, |a| a.account.recent);
        let mut chosen = current.unwrap_or(&self.active[0]);
        for arm in self.active.iter().filter(|a| a.mature()) {
            if arm.account.recent + SWITCH < price {
                price = arm.account.recent + SWITCH;
                chosen = arm;
            }
        }
        let choice = (chosen.port, chosen.lag);
        let value = self.offer(chosen);
        let p = &self.past;
        let changes = p.len().saturating_sub(1).min(SPAN);
        let movement: u64 = (1..=changes)
            .map(|d| p[p.len() - d][t].abs_diff(p[p.len() - d - 1][t]))
            .sum();
        let scale = (movement as f64 / changes.max(1) as f64).max(1.);
        let y = row[t];
        let error = |v: f64| ((v - y as f64).abs() / scale).min(2.);
        let refuse = self.offer(&self.active[0]).map_or(1., |v| error(v) + 1.);
        let losses: Vec<f64> = (self.active.iter())
            .map(|arm| self.offer(arm).map_or(refuse, error))
            .collect();
        for (arm, loss) in self.active.iter_mut().zip(losses) {
            arm.account.score(loss, 0.);
        }
        self.work += self.active.len();
        let bill = &mut self.bill;
        bill.observed += 1;
        bill.switches += usize::from(self.choice.is_some_and(|c| c != choice));
        match value {
            Some(v) => {
                bill.wrong += usize::from(v != y as f64);
                bill.error += error(v);
            }
            None => {
                bill.withheld += 1;
                bill.refusal += refuse;
            }
        }
        self.choice = Some(choice);
        if let Policy::Adaptive = self.policy {
            self.adapt();
        }
        if self.past.len() == self.envelope.rows {
            self.past.pop_front();
        }
        self.past.push_back(row);
        assert!(self.active.len() <= self.envelope.arms);
        Receipt { arm: choice, value }
    }

    /// Retire each full-span arm that another full-span arm beats, or ties
    /// at a shorter delay: a retired arm is resting, not judged useless.
    /// While the best full-span arm still misses, or none has a full span,
    /// fill the work bound with resting arms: former choices first, then
    /// shorter delays first, each once a pass.
    fn adapt(&mut self) {
        if let Some(choice) = self.choice {
            self.chosen.insert(choice);
        }
        let best = (self.active.iter().filter(|a| a.mature()))
            .map(Arm::rank)
            .min_by(|a, b| a.partial_cmp(b).unwrap());
        if let Some(best) = best {
            let next = self.pass + 1;
            let (resting, chosen) = (&mut self.resting, &self.chosen);
            let mut first = true;
            self.active.retain(|arm| {
                let anchor = std::mem::take(&mut first);
                let keep = anchor || !arm.mature() || arm.rank() <= best;
                if !keep {
                    let class = u8::from(!chosen.contains(&(arm.port, arm.lag)));
                    resting.insert((class, next, arm.lag, arm.port));
                }
                keep
            });
        }
        let exact = best.is_some_and(|(loss, _)| loss == 0.);
        if std::mem::replace(&mut self.exact, exact) && !exact {
            let resting = std::mem::take(&mut self.resting);
            self.resting = (resting.into_iter())
                .map(|(class, _, lag, port)| (class, 0, lag, port))
                .collect();
            self.pass = 0;
        }
        if exact {
            return;
        }
        while self.active.len() < self.envelope.arms {
            let Some((_, pass, lag, port)) = self.resting.pop_first() else {
                break;
            };
            self.pass = self.pass.max(pass);
            self.tested.insert(lag);
            self.active.push(Arm::new(port, lag));
        }
    }

    fn longest(&self) -> usize {
        self.active.iter().map(|a| a.lag).max().unwrap()
    }
}

/// Ticks from `start` until every later receipt in the segment is exact.
fn settle(trace: &[Receipt], rows: &[[i64; 3]], start: usize, end: usize) -> Option<usize> {
    let late = (start..end)
        .rposition(|i| trace[i].value != Some(rows[i][0] as f64))
        .map_or(0, |i| i + 1);
    (late < end - start).then_some(late)
}

const ENVELOPE: Envelope = Envelope {
    // The fixed control's work, and the scoring span's memory.
    arms: REACH * 3,
    rows: SPAN,
};

/// Every delay the memory allows, on every port, every tick.
const FULL: Envelope = Envelope {
    arms: SPAN * 3,
    rows: SPAN,
};

const POLICIES: [(&str, Envelope, Policy); 3] = [
    ("adaptive", ENVELOPE, Policy::Adaptive),
    ("fixed", ENVELOPE, Policy::Fixed(REACH)),
    ("full", FULL, Policy::Fixed(SPAN)),
];

fn play(rows: &[[i64; 3]], envelope: Envelope, policy: Policy) -> (Vec<Receipt>, Search<3>) {
    let mut search = Search::new(0, envelope, policy);
    let trace = rows.iter().map(|&row| search.observe(row)).collect();
    (trace, search)
}

fn word(i: u64) -> i64 {
    (morph::turn::golden(i * i) >> 44) as i64
}

fn show(name: &str, s: &Search<3>) {
    println!(
        "{name}: {:?} total {:.2}, work {}, delays tested {:?}",
        s.bill,
        s.bill.total(),
        s.work,
        s.tested
    );
}

/// A whole rest cycle of every arm the memory allows, through the free work
/// a span at a time, plus a span to settle.
const SEGMENT: usize = (3 * SPAN).div_ceil(REACH * 3 - 1) * SPAN + SPAN;

#[test]
fn a_delay_beyond_eight_is_found_then_given_back() {
    // The target copies port 1 two ticks back, then port 2 thirteen back,
    // then port 1 two back again.
    let middle = SEGMENT as u64..2 * SEGMENT as u64;
    let rows: Vec<[i64; 3]> = (0..3 * SEGMENT as u64)
        .map(|i| {
            let target = if middle.contains(&i) {
                word(i + 489)
            } else {
                word(i + 1)
            };
            [target, word(i + 3), word(i + 502)]
        })
        .collect();
    let [adaptive, fixed, full] = POLICIES.map(|(name, envelope, policy)| {
        let (trace, search) = play(&rows, envelope, policy);
        show(name, &search);
        (trace, search)
    });
    let (trace, search) = &adaptive;
    let mut settled = Vec::new();
    for (k, arm) in [(1, 2), (2, 13), (1, 2)].into_iter().enumerate() {
        let start = k * SEGMENT;
        let late = settle(trace, &rows, start, start + SEGMENT).unwrap();
        assert!(
            trace[start + late..start + SEGMENT]
                .iter()
                .all(|r| r.arm == arm)
        );
        settled.push(late);
    }
    println!("settled after {settled:?} ticks");
    // After the last switch back nothing longer than two is read.
    assert_eq!(search.longest(), 2);
    assert!(search.tested.contains(&13));
    assert!(search.bill.total() < fixed.1.bill.total());
    assert!(search.work < fixed.1.work && fixed.1.work < full.1.work);
    // Causal: later rows change no earlier receipt, mid-search included.
    let cut = SEGMENT + SPAN;
    let mut altered = rows.clone();
    altered[cut..].fill([0; 3]);
    assert_eq!(
        play(&altered, ENVELOPE, Policy::Adaptive).0[..cut],
        trace[..cut]
    );
}

#[test]
fn constant_stretches_gaps_duplicates_and_unrelated_ports_stay_in_bounds() {
    // Port 2 repeats port 1 five ticks late, so the target, port 1 thirteen
    // back, is also port 2 eight back: the shorter delay is kept.
    let row = |i: u64| [word(i), word(i + 13), word(i + 8)];
    let mut search = Search::new(0, ENVELOPE, Policy::Adaptive);
    let long = 5 * SPAN as u64;
    let exact = |search: &mut Search<3>, from: u64| {
        let receipts: Vec<Receipt> = (from..from + long)
            .map(|i| search.observe(row(i)))
            .collect();
        let late = (receipts.iter().enumerate())
            .rposition(|(k, r)| r.value != Some(row(from + k as u64)[0] as f64))
            .map_or(0, |k| k + 1);
        assert!(late < receipts.len());
        assert!(receipts[late..].iter().all(|r| r.arm == (2, 8)));
        late
    };
    let first = exact(&mut search, 0);
    // A long constant stretch: the target's own last value suffices and
    // everything else is given back.
    for _ in 0..long {
        search.observe([7, 1, 2]);
    }
    assert_eq!(search.active.len(), 1);
    // A gap clears the history; the relationship is found again after it.
    search.gap();
    let again = exact(&mut search, 1000);
    println!(
        "duplicate settled after {first}, again after the constant stretch and gap after {again}; delays tested {:?}",
        search.tested
    );
    // Unrelated ports: no delay predicts under any policy.
    let rows: Vec<[i64; 3]> = (0..720)
        .map(|i| [word(i + 2000), word(i + 4000), word(i + 6000)])
        .collect();
    for (name, envelope, policy) in POLICIES {
        let (_, s) = play(&rows, envelope, policy);
        show(&format!("unrelated {name}"), &s);
        assert_eq!(s.bill.wrong + s.bill.withheld, s.bill.observed);
    }
}
