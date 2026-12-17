//! Event replay of the minute scorer for worker holds. The rule receives the same
//! completed gaps and block openings. Only the scorer sees the next arrival:
//! it can sum the intervening service and idle minutes without ticking a clock.
use super::{Even, Rule, Sparse, Work, panel_draw, prices, sparse_arms};
use morph::experimental::hold::{GapAccount, GoldenHold};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct Row {
    pub(super) work: Work,
    pub(super) released: u64,
    pub(super) summed: u64,
    pub(super) moved: u64,
    pub(super) timer_delta: i64,
}

impl Row {
    /// Gross observation, worker, waiting and move charges, then the signed release credit.
    pub(super) fn charges(self, price: u64, waiting: u64, free: bool) -> [i64; 5] {
        let p = prices(price);
        let w = self.work;
        let charge = |n: u64, unit: u64| i64::try_from(u128::from(n) * u128::from(unit)).unwrap();
        [
            charge(w.reads, p[0]) + charge(w.predicates, p[1]),
            charge(w.idle, p[2]) + charge(w.warm, p[3]) + charge(w.serving, p[4]),
            charge(w.waits, waiting),
            charge(w.moves, p[6]),
            if free {
                -charge(self.released, p[0] + p[1] + p[6])
            } else {
                0
            },
        ]
    }
}

// Keep the service transition common to all arms. Only these four observations
// (block opened, gap ended, clock expired, current hold) belong to the learner.
trait Guide {
    fn hold(&self) -> u64;
    fn begin(&mut self, _span: usize) -> (u64, u64) {
        (0, 0)
    }
    fn learn(&mut self, _gap: usize, _even: Even, _span: usize) -> (u64, u64) {
        (0, 0)
    }
    fn expired(&mut self) {}
    fn fields(&self) -> (u64, u64) {
        (0, 0)
    }
    fn clock(&self, span: usize) -> (u64, u64) {
        let h = self.hold();
        (u64::from(0 < h && h < span as u64), u64::from(0 < h))
    }
    fn checks_ready(&self) -> bool {
        false
    }
}

// Demand and keep-one never read age; keep-one tests readiness every opening.
enum Reference {
    Hold(u64),
    Demand,
    Keep,
}
impl Guide for Reference {
    fn hold(&self) -> u64 {
        match *self {
            Self::Demand => 0,
            Self::Keep => u64::from(u32::MAX),
            Self::Hold(h) => h,
        }
    }
    fn clock(&self, _: usize) -> (u64, u64) {
        let c = u64::from(matches!(self, Self::Hold(_)));
        (c, c)
    }
    fn checks_ready(&self) -> bool {
        matches!(self, Self::Keep)
    }
}
impl Guide for Sparse {
    fn hold(&self) -> u64 {
        self.tally.step.hold() as u64
    }
    fn begin(&mut self, _: usize) -> (u64, u64) {
        Sparse::begin(self)
    }
    fn learn(&mut self, gap: usize, even: Even, span: usize) -> (u64, u64) {
        Sparse::learn(self, gap, even, span)
    }
    fn expired(&mut self) {
        self.ran_out = !self.asleep();
    }
    fn fields(&self) -> (u64, u64) {
        (
            self.tally.kept.as_ref().unwrap().summed(),
            self.causes.iter().map(|pair| pair[1]).sum(),
        )
    }
}

// The controller determines when to train and which hold to use. The replay
// counts its modeled observations and moves without feeding them back.
struct GoldenGuide {
    controller: GoldenHold,
    moves: u64,
}
impl Guide for GoldenGuide {
    fn hold(&self) -> u64 {
        self.controller.hold() as u64
    }
    fn begin(&mut self, span: usize) -> (u64, u64) {
        let cost = 1 + u64::from(self.controller.awake());
        self.controller.begin_block(span.try_into().unwrap());
        (cost, cost)
    }
    fn learn(&mut self, gap: usize, _: Even, _: usize) -> (u64, u64) {
        let old = self.controller.hold();
        let before = self.controller.account().map_or(0, GapAccount::summings);
        let hold = self
            .controller
            .observe_gap(gap.try_into().unwrap())
            .unwrap();
        self.moves += u64::from(old != hold);
        if !self.controller.awake() {
            return (0, 0);
        }
        let (r, t) = super::bracket_work(self.controller.account().unwrap(), before, true);
        (1 + r, t)
    }
    fn fields(&self) -> (u64, u64) {
        (
            self.controller.account().map_or(0, GapAccount::summings),
            self.moves,
        )
    }
}

#[derive(Default)]
struct Record {
    row: Row,
    last: Option<u32>, // last occupied minute of the scored blocks, not of the archive prefix
    pending_gap: usize, // an offer in the final bin is observed only when another block opens
}

impl Record {
    fn learn(&mut self, guide: &mut impl Guide, gap: usize, even: Even, span: usize) {
        if gap != 0 {
            let (r, t) = guide.learn(gap, even, span);
            self.row.work.reads += r;
            self.row.work.predicates += t;
        }
    }
    fn clock(&mut self, guide: &impl Guide, openings: u64, span: usize) {
        let (read, test) = guide.clock(span);
        self.row.work.reads += openings * read;
        self.row.work.predicates += openings * test;
        self.row.timer_delta -= (openings * (read + test)) as i64;
    }
    fn block(
        &mut self,
        guide: &mut impl Guide,
        start: u32,
        span: usize,
        bins: &[(u32, u32)],
        even: Even,
    ) {
        let end = u64::from(start) + span as u64;
        let (r, t) = guide.begin(span);
        self.row.work.reads += r + span as u64;
        self.row.work.predicates += t + span as u64 * (1 + u64::from(guide.checks_ready()));
        let deferred = std::mem::take(&mut self.pending_gap);
        self.learn(guide, deferred, even, span);
        let (mut ready, mut queue) = (false, 0_u64);
        for (i, &(minute, offers)) in bins.iter().enumerate() {
            let gap = self.last.map_or(0, |last| (minute - last - 1) as usize);
            self.last = Some(minute);
            // The request at the occupied opening can expire even if mandatory
            // service keeps the worker. This forces learning on the next opening.
            if ready {
                self.clock(guide, 1, span);
                let h = guide.hold();
                if h > 0 && gap as u64 >= h {
                    guide.expired();
                }
                self.row.work.serving += 1;
            } else {
                self.row.work.warm += 1;
                self.row.work.moves += 1;
            }
            queue += u64::from(offers) - u64::from(ready);
            self.row.work.waits += queue;

            // Update from this offer on the following opening, not when it arrived.
            let next = u64::from(minute) + 1;
            if next == end {
                self.pending_gap = gap;
                ready = true;
                break;
            }
            self.learn(guide, gap, even, span);
            let quiet = bins.get(i + 1).map_or(end, |p| u64::from(p.0)) - next;
            let h = guide.hold();
            let busy = queue.min(quiet);
            let kept = h.max(busy).min(quiet);
            let dropped = kept < quiet;
            // Busy openings serve one apiece. Their waits are q-1, ..., q-busy.
            self.row.work.waits += busy * queue - busy * (busy + 1) / 2;
            queue -= busy;
            self.row.work.serving += busy;
            self.row.work.idle += kept - busy;
            self.row.work.moves += u64::from(dropped);
            self.clock(guide, kept + u64::from(dropped), span);
            if h > 0 && quiet > h {
                guide.expired();
            }
            // One timer is set iff there is an idle held opening. It is either
            // cancelled or fires (including at the boundary); each costs one look.
            self.row.timer_delta += 2 * i64::from(kept > busy);
            ready = !dropped;
        }
        if ready {
            self.row.released += 1;
            self.row.work.reads += queue + 1;
            self.row.work.predicates += queue + 1;
            self.row.work.serving += queue;
            self.row.work.waits += queue * queue.saturating_sub(1) / 2;
            self.row.work.moves += 1;
        }
    }
}

type Block<'a> = (u32, u32, &'a [(u32, u32)]);

fn run(
    mut guide: impl Guide,
    blocks: &[Block<'_>],
    even: Even,
    after: &mut impl FnMut(&Row),
) -> Row {
    let mut rec = Record::default();
    for &(start, _, bins) in blocks {
        rec.block(&mut guide, start, panel_draw::BLOCK as usize, bins, even);
        after(&rec.row);
    }
    (rec.row.summed, rec.row.moved) = guide.fields();
    rec.row
}

// Reuse the same policy constructors for every panel, including off-center
// seeds and amended ladders.
fn arm_spec(key: &str) -> (&'static str, String) {
    let (kind, growth) = key.split_once(':').unwrap_or((key, "ladder"));
    let mode = match kind {
        "golden2a" | "golden2b" => "--account=slack-twins",
        "golden2a+even" | "golden2aa" | "golden2aa-even" => "--account=slack-even",
        _ => "--account=slack-strides",
    };
    let reach = if kind.starts_with("plastic") {
        3
    } else if kind.starts_with("golden") {
        2
    } else {
        1
    };
    (mode, format!("doze-slack-{growth}-reach-{reach}-{kind}"))
}

/// The three references in tie-break order, then one row per requested account.
/// No rows for a record that has no complete, occupied service block.
#[cfg(test)]
pub(super) fn score(
    row: &[(u32, u32)],
    price: u64,
    waiting: u64,
    free: bool,
    kinds: &[&str],
) -> Vec<Row> {
    replay(row, price, waiting, free, kinds, |_, _| {})
}

/// Report each rule's running totals as each scored block closes.
pub(super) fn replay(
    row: &[(u32, u32)],
    price: u64,
    waiting: u64,
    free: bool,
    kinds: &[&str],
    mut after: impl FnMut(usize, &Row),
) -> Vec<Row> {
    let blocks: Vec<_> = panel_draw::scored(row).collect();
    if blocks.is_empty() {
        return Vec::new();
    }
    let mut p = prices(price);
    p[super::WAITS] = waiting;
    let even = Even::of(&p, !free);
    let mut rows = Vec::with_capacity(3 + kinds.len());
    for r in [
        Reference::Hold(even.hold as u64),
        Reference::Demand,
        Reference::Keep,
    ] {
        let place = rows.len();
        rows.push(run(r, &blocks, even, &mut |total| after(place, total)));
    }
    let mut banks = Vec::new();
    for &key in kinds {
        let place = rows.len();
        // Every second golden rung, with slack grown by the single-step law.
        // The distinct "golden2" control grows slack by the squared ratio.
        if key == "golden2:law" {
            rows.push(run(
                GoldenGuide {
                    controller: GoldenHold::new(even.tariff),
                    moves: 0,
                },
                &blocks,
                even,
                &mut |total| after(place, total),
            ));
            continue;
        }
        let (mode, name) = arm_spec(key);
        let index = banks
            .iter()
            .position(|(m, _)| *m == mode)
            .unwrap_or_else(|| {
                banks.push((mode, sparse_arms(even, mode)));
                banks.len() - 1
            });
        let arms = &mut banks[index].1;
        let at = arms
            .iter()
            .position(|arm| arm.name == name)
            .expect("unknown or duplicate panel arm");
        let Rule::Sparse(rule) = arms.swap_remove(at).rule else {
            unreachable!()
        };
        rows.push(run(*rule, &blocks, even, &mut |total| after(place, total)));
    }
    rows
}
