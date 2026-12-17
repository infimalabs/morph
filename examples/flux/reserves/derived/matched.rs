//! Retrospective control: change interior positions without changing reach.
use super::*;

/// Round evenly spaced interior positions on the already distinct integer span.
/// The span has at least n-1 units, so this rounding cannot collapse two rungs.
pub(super) fn evenly_space(rungs: &mut [u64]) {
    if rungs.len() < 3 {
        return;
    }
    let last = rungs.len() - 1;
    let lo = rungs[0];
    let span = u128::from(rungs[last] - lo);
    for (i, x) in rungs.iter_mut().enumerate().take(last).skip(1) {
        *x = lo + ((span * i as u128 + last as u128 / 2) / last as u128) as u64;
    }
}

fn envelope(rule: &Derived) -> (usize, u64, u64, usize) {
    let index = &rule.ladder;
    (
        rule.now,
        rule.rungs[index[0]].reserve,
        rule.rungs[*index.last().unwrap()].reserve,
        index.len(),
    )
}

#[derive(Default)]
struct Pair {
    arms: [Arm; 2],
    schedule_online: usize,
    schedule_discovery: usize,
    differing: usize,
}

fn compare(jobs: &[u64], warm: u64, price: u64) -> Pair {
    let mut driver = Derived::new(Placement::Cubic, Moves::Edge, warm, price);
    let mut followers = [Placement::Cubic, Placement::MatchedUniform]
        .map(|shape| Derived::new(shape, Moves::Hold, warm, price));
    // Only uniform's physical commands need replay. Both selectors consume the
    // same prior observation before either acts; drain holds the last command.
    let mut uniform = Vec::with_capacity(jobs.len());
    let mut differing = 0;
    let cubic_service = replay(jobs, warm, |t, previous, _| {
        if t >= jobs.len() {
            return followers[0].spare;
        }
        let [c, u] = followers.each_mut().map(|f| f.choose(previous));
        uniform.push(u);
        differing += usize::from(c != u);
        let scheduled = driver.choose(previous);
        assert_eq!(
            scheduled, c,
            "cubic follower diverged from the schedule driver"
        );
        if t >= DAY {
            let left = envelope(&followers[0]);
            assert_eq!(left.0, t);
            assert_eq!(left, envelope(&followers[1]));
            // The driver's new centre applies *after* the current decision.
            for f in &mut followers {
                if f.middle != driver.middle {
                    f.place(driver.middle);
                }
            }
        }
        c
    });
    let uniform_service = replay(jobs, warm, |t, _, _| uniform[t.min(jobs.len() - 1)]);
    let [cubic, uniform] = followers;
    Pair {
        arms: [(cubic_service, cubic), (uniform_service, uniform)].map(|(service, f)| Arm {
            score: Score::new(service, price, f.online),
            discovery: f.discovery,
        }),
        schedule_online: driver.online,
        schedule_discovery: driver.discovery,
        differing,
    }
}

impl Pair {
    fn report(&self, label: &str) {
        let shared = (self.schedule_online + self.schedule_discovery) as u128;
        println!(
            "{label} schedule | online={} discovery={} common charge={} | different actions={}",
            self.schedule_online,
            self.schedule_discovery,
            hundredths(shared),
            self.differing
        );
        for (name, arm) in ["cubic", "uniform"].into_iter().zip(self.arms) {
            println!(
                "{label} {name} | service={} waiting={} online={} discovery={} charged including schedule={}",
                arm.score.bill,
                arm.score.service.waited,
                arm.score.shadow_steps,
                arm.discovery,
                hundredths(shared + arm.charged())
            );
        }
    }
}

pub(crate) fn print() -> Result<(), String> {
    let jobs = recording::counts(recording::AUGUST[0])?;
    println!(
        "Retrospective NASA August 5–11: interior placement on one causal cubic schedule, 0.01 per shadow step. Not a promotion test."
    );
    let mut total = Pair::default();
    for warm in WARM {
        for price in MOVES {
            let pair = compare(&jobs, warm, price);
            pair.report(&format!("warm={warm} price={price}"));
            total.schedule_online += pair.schedule_online;
            total.schedule_discovery += pair.schedule_discovery;
            total.differing += pair.differing;
            for (sum, arm) in total.arms.iter_mut().zip(pair.arms) {
                sum.add(arm);
            }
        }
    }
    total.report("total");
    Ok(())
}

#[test]
fn rounded_ladders_keep_their_distinct_action_budget() {
    let mut one = vec![0];
    evenly_space(&mut one);
    assert_eq!(one, [0]);
    let mut three = vec![1, 2, 4];
    evenly_space(&mut three);
    assert_eq!(three, [1, 3, 4]);
    let mut full = vec![0, 1, 2, u64::MAX];
    evenly_space(&mut full);
    assert_eq!(full, [0, u64::MAX / 3, 2 * (u64::MAX / 3), u64::MAX]);
}
