use super::work::{BRANCHES, Book, Job, Router, Ticket};
use morph::{
    LogScale,
    cubic::{CubicStep, Orientation},
    cut::transport,
    partition::Partition,
    split::Weights,
};

pub const LIMIT: usize = 24;
const DRAIN: usize = 8;

fn cut(total: usize, left: f64) -> usize {
    Weights::of(&[left, 1.0 - left])
        .unwrap()
        .ends(total as u64)
        .next()
        .unwrap() as usize
}

struct Worker {
    parent: usize,
    ready: usize,
    quota: usize,
    ticket: Option<Ticket>,
}

pub struct Meter {
    pub ticks: usize,
    pub worker_ticks: usize,
    pub peak: usize,
    pub cap_breach: Option<(usize, usize, usize)>,
    pub accounted: bool,
    pub retained: bool,
    pub permits: bool,
    target: usize,
    prior_tickets: [usize; LIMIT],
    prior_count: usize,
}
impl Meter {
    fn new(target: usize) -> Self {
        Self {
            ticks: 0,
            worker_ticks: 0,
            peak: 0,
            cap_breach: None,
            accounted: true,
            retained: true,
            permits: true,
            target,
            prior_tickets: [0; LIMIT],
            prior_count: 0,
        }
    }
    fn observe(&mut self, pool: &[Worker], limit: usize, book: &Book) {
        let live = pool.len();
        self.peak = self.peak.max(live);
        if live > limit {
            self.cap_breach.get_or_insert((self.ticks, live, limit));
        }
        self.permits &= pool.iter().map(|w| w.quota).sum::<usize>() == self.target;
        self.retained &= self.prior_tickets[..self.prior_count]
            .iter()
            .all(|&id| book.reported(id));
        let mut pending = 0;
        for ticket in pool.iter().filter_map(|w| w.ticket.as_ref()) {
            self.prior_tickets[pending] = ticket.id;
            pending += 1;
        }
        self.prior_count = pending;
        let terminal = book.ok + book.failed;
        self.accounted &= book.unique && book.issued == terminal + pending;
        self.worker_ticks += live;
        self.ticks += 1;
    }
}

pub struct Night {
    pub book: Book,
    pub meter: Meter,
    pub target: usize,
    pub grown_at: usize,
    pub sent: [usize; BRANCHES],
    pub found: usize,
    pub fault_ok: bool,
    pub cost: usize,
    pub drained: usize,
    pub end_size: usize,
}

pub fn run(jobs: &[Job], planted: usize, learn: bool, lower_cap: bool) -> Night {
    // Lock a fraction of 24 identities from backlog versus a 256-line reserve weight.
    let demand = [jobs.len() as f64, 256.0];
    let target = if learn {
        (Weights::of(&demand)
            .unwrap()
            .ends(LIMIT as u64)
            .next()
            .unwrap() as usize)
            .max(2)
    } else {
        LIMIT
    };
    let initial = if learn { 1 } else { LIMIT };
    let mut pool = Vec::with_capacity(LIMIT);
    pool.resize_with(initial, || Worker {
        parent: 0,
        ready: 0,
        quota: target / initial,
        ticket: None,
    });
    let mut meter = Meter::new(target);
    let mut book = Book::new(jobs.len());
    let limit = |tick| if lower_cap && tick > 0 { 1 } else { LIMIT };
    grow(&mut pool, &mut meter, &book, &limit);
    let grown_at = meter.ticks;
    let mut router = Router::new();
    let even = router.ends();
    loop {
        for w in &mut pool {
            if let Some(ticket) = w.ticket.take() {
                let failed = book.finish(&ticket, jobs, planted);
                if learn {
                    router.feedback(ticket.branch, ticket.width, failed);
                }
            }
        }
        if book.issued == jobs.len() {
            break;
        }
        let ends = if learn { router.ends() } else { even };
        let partition = Partition::from_ends(&ends).unwrap();
        for w in &mut pool {
            if book.issued == jobs.len() {
                break;
            }
            let branch = router.pick(partition);
            let range = partition.range(branch).unwrap();
            w.ticket = Some(Ticket {
                id: book.issued,
                branch,
                width: range.end - range.start,
            });
            book.issued += 1;
        }
        meter.observe(&pool, limit(meter.ticks), &book);
    }

    let (lo, hi, cost) = audit(jobs, learn, &pool, &mut meter, &book, &limit);
    let fault_ok = lo == planted && book.mismatch(jobs, lo, hi);
    let drained = if fault_ok {
        drain(&mut pool, &mut meter, &book, &limit, learn)
    } else {
        0
    };
    Night {
        book,
        meter,
        target,
        grown_at,
        sent: router.sent,
        found: lo,
        fault_ok,
        cost,
        drained,
        end_size: pool.len(),
    }
}

// An actual scan of the receipt slice answers each question. No oracle access to `planted`.
fn audit(
    jobs: &[Job],
    learn: bool,
    pool: &[Worker],
    meter: &mut Meter,
    book: &Book,
    limit: &impl Fn(usize) -> usize,
) -> (usize, usize, usize) {
    let cheap = CubicStep::new(2.0, Orientation::Reciprocal)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    let (mut lo, mut hi) = (0, jobs.len());
    let search_at = meter.ticks;
    while hi - lo > 1 {
        let n = hi - lo;
        let kept = if learn {
            cut(n, cheap).clamp(1, n - 1)
        } else {
            n.div_ceil(2)
        };
        let mid = hi - kept;
        let hit = book.mismatch(jobs, lo, mid);
        if hit {
            hi = mid;
        } else {
            lo = mid;
        }
        for _ in 0..if hit { 2 } else { 1 } {
            meter.observe(pool, limit(meter.ticks), book);
        }
    }
    (lo, hi, meter.ticks - search_at)
}

fn grow(pool: &mut Vec<Worker>, meter: &mut Meter, book: &Book, limit: &impl Fn(usize) -> usize) {
    let x = CubicStep::new(-1.0, Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    loop {
        let t = meter.ticks;
        let cap = limit(t);
        for i in 0..pool.len() {
            if pool.len() >= cap {
                break;
            }
            let w = &mut pool[i];
            if w.quota > 1 && w.ready <= t {
                let child = cut(w.quota, x.powi(3)).clamp(1, w.quota - 1);
                w.quota -= child;
                w.ready = t + 1;
                pool.push(Worker {
                    parent: i,
                    ready: t + 3,
                    quota: child,
                    ticket: None,
                });
            }
        }
        if pool.iter().all(|w| w.ready <= t) {
            break;
        }
        meter.observe(pool, cap, book);
    }
}

// On a successful audit release idle workers, newest first; nobody retires with a ticket.
fn drain(
    pool: &mut Vec<Worker>,
    meter: &mut Meter,
    book: &Book,
    limit: &impl Fn(usize) -> usize,
    learn: bool,
) -> usize {
    let start = pool.len();
    let retirement = meter.ticks;
    let power = LogScale::from_factor(2.0).unwrap();
    for step in 1..=DRAIN {
        let next = if learn {
            start
                - cut(
                    start - 1,
                    transport(step as f64 / DRAIN as f64, power).unwrap(),
                )
        } else {
            1
        };
        while pool.len() > next {
            let retired = pool.pop().unwrap();
            assert!(retired.ticket.is_none());
            pool[retired.parent].quota += retired.quota;
        }
        meter.observe(pool, limit(meter.ticks), book);
        if next == 1 {
            break;
        }
    }
    meter.ticks - retirement
}
