//! A fixed fragment feeds an exact head; only its issued errors feed the tail.
use super::chart::{Math, Point, ZERO, add, point, sub};
use super::runner::{Issued, Mode, Outcome, Runner};

const ARMS: [&str; 6] = [
    "head only (zero correction)",
    "learned tail",
    "last residual",
    "unsplit fixed rank two",
    "unsplit adaptive rank",
    "persistence",
];
const SWITCH: u64 = 18;
const RETURN: u64 = 36;
const HOLE: u64 = 27;

#[derive(Clone, Copy)]
enum Fixture {
    Structured(i128),
    Shock,
    Quiet,
    Fork,
    ChangeReturn,
}

impl Fixture {
    fn word(self, t: u64) -> Point {
        let k = i128::from(t);
        let alternating = |scale: i128| if t.is_multiple_of(2) { scale } else { -scale };
        let x = if matches!(self, Self::ChangeReturn) && (SWITCH..RETURN).contains(&t) {
            2 * k + 17
        } else {
            k
        };
        let y = match self {
            Self::Structured(phase) => 7 + alternating(phase),
            Self::Shock if t == SWITCH => 13,
            Self::Fork if t >= SWITCH => alternating(5),
            Self::ChangeReturn => 7 + alternating(3),
            _ => 0,
        };
        point([x, y])
    }

    fn label(self) -> &'static str {
        match self {
            Self::Structured(3) => "oscillating residual, positive phase",
            Self::Structured(_) => "oscillating residual, new phase and amplitude",
            Self::Shock => "one shock",
            Self::Quiet => "common prefix: stays quiet",
            Self::Fork => "common prefix: starts oscillating",
            Self::ChangeReturn => "head changes, has a missing receipt, then returns",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Plan {
    target: Option<u64>,
    epoch: u64,
    reads: [Option<Point>; ARMS.len()],
    tail: Option<Point>,
    fallback: Option<Point>,
}

struct Issuance {
    plan: Plan,
    head: Issued,
    tail: Issued,
    joint: [Issued; 2],
}

struct Cascade {
    head: Runner,
    tail: Runner,
    joint: [Runner; 2],
    epoch: u64,
    last: Option<Point>,
    last_residual: Option<Point>,
    recomposed: usize,
    retired_receipts: usize,
    missing: usize,
}

impl Cascade {
    fn new() -> Self {
        Self {
            head: Runner::new(Mode::Line),
            tail: Runner::new(Mode::Line),
            joint: [Mode::Full, Mode::Unsplit].map(Runner::new),
            epoch: 0,
            last: None,
            last_residual: None,
            recomposed: 0,
            retired_receipts: 0,
            missing: 0,
        }
    }

    fn issue(&self) -> Math<Issuance> {
        let (head, tail) = (self.head.issue()?, self.tail.issue()?);
        let joint = [self.joint[0].issue()?, self.joint[1].issue()?];
        let read = head.primary.map(|f| f.read);
        let residual = tail
            .primary
            .filter(|_| tail.tick == head.tick)
            .map(|f| f.read);
        let corrected = |tail: Option<Point>| -> Math<Option<Point>> {
            match read.zip(tail) {
                Some((head, residual)) => add(head, residual).map(Some),
                None => Ok(read),
            }
        };
        let reads = [
            read,
            corrected(residual)?,
            corrected(self.last_residual)?,
            joint[0].primary.map(|f| f.read),
            joint[1].primary.map(|f| f.read),
            self.last,
        ];
        Ok(Issuance {
            plan: Plan {
                target: head.tick,
                epoch: self.epoch,
                reads,
                tail: residual,
                fallback: self.last,
            },
            head,
            tail,
            joint,
        })
    }

    fn accept(&mut self, issuance: Issuance, t: u64, p: Point) -> Math<()> {
        let observed = [p[0], ZERO[1]];
        let residual = if issuance.plan.target == Some(t) {
            issuance.plan.reads[0]
                .map(|read| sub(p, read))
                .transpose()?
        } else {
            None
        };
        if let (Some(r), Some(read)) = (residual, issuance.plan.reads[0]) {
            assert_eq!(
                add(read, r)?,
                p,
                "retrospective recomposition, never scored as a forecast"
            );
            self.recomposed += 1;
        }
        let head = self.head.receive(issuance.head, t, observed)?;
        for (runner, issued) in self.joint.iter_mut().zip(issuance.joint) {
            runner.receive(issued, t, p)?;
        }
        let missing = head.outcome == Outcome::Missing;
        self.missing += usize::from(missing);
        if missing || head.changed || (residual.is_some() && head.kept.is_none()) {
            self.epoch += 1;
            self.retired_receipts += self.tail.prefix().len();
            // A new head issues different residuals, even in the same native units.
            // Reset instead of applying an unproved transport across model epochs.
            let account = std::mem::take(&mut self.tail.account);
            self.tail = Runner::new(Mode::Line);
            self.tail.account = account;
            self.last_residual = None;
        } else if let Some(r) = residual {
            self.tail.receive(issuance.tail, t, r)?;
            self.last_residual = Some(r);
        }
        self.last = Some(p);
        Ok(())
    }
}

#[derive(Default)]
struct Loss {
    count: usize,
    issued: usize,
    exact: usize,
    issued_abs: f64,
    filled_abs: f64,
}

fn error(a: Point, b: Point) -> Math<f64> {
    Ok(sub(a, b)?
        .into_iter()
        .map(|d| {
            let (n, q) = d.parts();
            n.unsigned_abs() as f64 / q as f64
        })
        .sum())
}

impl Loss {
    fn settle(&mut self, read: Option<Point>, fallback: Point, p: Point) -> Math<()> {
        self.count += 1;
        if let Some(read) = read {
            self.issued += 1;
            self.exact += usize::from(read == p);
            let e = error(read, p)?;
            self.issued_abs += e;
            self.filled_abs += e;
        } else {
            self.filled_abs += error(fallback, p)?;
        }
        Ok(())
    }
}

fn run_case(label: &str, mut tape: impl Iterator<Item = (u64, Point)>) -> Math<()> {
    let mut c = Cascade::new();
    let mut loss: [Loss; ARMS.len()] = std::array::from_fn(|_| Loss::default());
    let mut corrections = 0;
    let mut paired = 0;
    let mut paired_loss = [0.; 2];
    loop {
        let issued = c.issue()?;
        let Some((t, p)) = tape.next() else { break };
        if let Some(fallback) = issued.plan.fallback {
            let timely = issued.plan.target == Some(t);
            let mut reads = issued.plan.reads;
            if !timely {
                reads.fill(None);
                reads[ARMS.len() - 1] = Some(fallback);
            }
            let corrected = timely && issued.plan.tail.is_some() && reads[0].is_some();
            corrections += usize::from(corrected);
            if corrected && let (Some(a), Some(b)) = (reads[1], reads[3])
            // The tail and head each have one active direction, while
            // arm 3 admits only a two-direction chart.
            {
                paired += 1;
                paired_loss[0] += error(a, p)?;
                paired_loss[1] += error(b, p)?;
            }
            for (l, read) in loss.iter_mut().zip(reads) {
                l.settle(read, fallback, p)?;
            }
        }
        c.accept(issued, t, p)?;
    }
    println!("=== {label} ===");
    for (label, l) in ARMS.into_iter().zip(loss) {
        println!(
            "{label}: scored={} issued={} refused={} exact={} issued_abs={:.3} filled_abs={:.3}",
            l.count,
            l.issued,
            l.count - l.issued,
            l.exact,
            l.issued_abs,
            l.filled_abs
        );
    }
    println!(
        "Causal modeled corrections={corrections}; rank-2 both-issued targets={paired}; tail/joint abs={paired_loss:.3?}"
    );
    println!(
        "Recompositions after arrival={}; epoch changes={}; retired residual receipts={}; gaps={}",
        c.recomposed, c.epoch, c.retired_receipts, c.missing
    );
    for (label, r) in [
        ("head (shared)", &c.head),
        ("additional tail", &c.tail),
        ("unsplit fixed rank two", &c.joint[0]),
        ("unsplit adaptive rank", &c.joint[1]),
    ] {
        let a = &r.account;
        println!(
            "  {label}: suffix fits={}, trials={}, settled transition mul-adds={}, peak retained vectors={}, peak model words={}",
            a.suffix_fits,
            a.trials,
            a.transition_multiply_adds,
            a.peak_receipts,
            a.peak_model_words
        );
    }
    Ok(())
}

fn golden() -> impl Iterator<Item = (u64, Point)> {
    // Use both lags of F(t+1)=F(t)+F(t-1), not a floating-point golden gain.
    (0..36).zip(std::iter::successors(Some([1_i128, 0]), |&[a, b]| Some([a + b, a])).map(point))
}

pub(super) fn run() -> Math<()> {
    println!(
        "One scalar head coordinate plus one possible tail direction, against fixed rank two and an unsplit adaptive rank. All read the same marked vector after they issue. The tail can retain a second 16-vector window; its fits and state are additional costs. On refusal, score the last measured vector; issuing the head with no correction remains a head forecast. Work counts fits, trials and settled transition operations, not CPU time. Absolute loss is in the original coordinates."
    );
    for fixture in [
        Fixture::Structured(3),
        Fixture::Structured(-5),
        Fixture::Shock,
        Fixture::Quiet,
        Fixture::Fork,
        Fixture::ChangeReturn,
    ] {
        let tape = (0..60)
            .filter(|&t| !matches!(fixture, Fixture::ChangeReturn) || t != HOLE)
            .map(|t| (t, fixture.word(t)));
        run_case(fixture.label(), tape)?;
    }
    run_case(
        "golden order-two closure; rank-one head outside its evidence",
        golden(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_lags_close_jointly_but_not_in_the_scalar_head() {
        let mut c = Cascade::new();
        for (t, p) in golden() {
            let forecast = c.issue().unwrap();
            if t >= 5 {
                assert!(forecast.plan.reads[0].is_none());
                assert_eq!(forecast.plan.reads[3], Some(p));
                assert_eq!(forecast.plan.reads[4], Some(p));
                assert!(c.tail.prefix().is_empty());
            }
            c.accept(forecast, t, p).unwrap();
        }
    }

    #[test]
    fn residual_prediction_is_from_a_prior_epoch_marked_issue() {
        let mut c = Cascade::new();
        for t in 0..20 {
            let issued = c.issue().unwrap();
            if t < 3 {
                assert!(issued.plan.reads[0].is_none());
                assert!(c.tail.prefix().is_empty());
            }
            c.accept(issued, t, Fixture::Structured(-5).word(t))
                .unwrap();
        }
        let next = c.issue().unwrap().plan;
        assert_eq!(next.target, Some(20));
        assert_eq!(next.reads[0], Some(point([20, 0])));
        assert_eq!(next.tail, Some(point([0, 2])));
        assert_eq!(next.reads[1], Some(point([20, 2])));
    }

    #[test]
    fn fork_does_not_rewrite_issued_reads_and_a_head_break_purges_the_tail() {
        let replay = |fixture: Fixture| {
            let mut c = Cascade::new();
            (0..24)
                .map(|t| {
                    let issue = c.issue().unwrap();
                    let plan = issue.plan;
                    c.accept(issue, t, fixture.word(t)).unwrap();
                    plan
                })
                .collect::<Vec<_>>()
        };
        let (a, b) = (replay(Fixture::Quiet), replay(Fixture::Fork));
        assert_eq!(a[..=SWITCH as usize], b[..=SWITCH as usize]);
        assert_ne!(a[SWITCH as usize + 1..], b[SWITCH as usize + 1..]);
        let mut c = Cascade::new();
        for t in 0..=SWITCH {
            let issued = c.issue().unwrap();
            if t == SWITCH {
                assert!(issued.plan.tail.is_some());
            }
            c.accept(issued, t, Fixture::ChangeReturn.word(t)).unwrap();
        }
        assert!(c.tail.prefix().is_empty());
        assert!(c.issue().unwrap().plan.tail.is_none());
        assert!(c.retired_receipts > 0);
    }

    #[test]
    fn a_missing_receipt_invalidates_both_models_without_fabricating_a_tail_sample() {
        let mut c = Cascade::new();
        for t in 0..16 {
            let issued = c.issue().unwrap();
            c.accept(issued, t, Fixture::Structured(3).word(t)).unwrap();
        }
        let old = c.issue().unwrap();
        assert_eq!(old.plan.target, Some(16));
        assert!(old.plan.tail.is_some());
        let n = c.recomposed;
        c.accept(old, 17, Fixture::Structured(3).word(17)).unwrap();
        assert_eq!(c.recomposed, n);
        assert_eq!(c.missing, 1);
        assert!(c.tail.prefix().is_empty());
        assert!(c.issue().unwrap().plan.reads[1].is_none());
    }
}
