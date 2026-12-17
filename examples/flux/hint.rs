//! Buy a pulse, not a worker. All arms share the same band-zero dispatch.
use crate::{Did, Pool, Size, band};

#[derive(Clone, Copy, Debug)]
enum Feed {
    Masked,
    Missing,
    Late,
    Timely,
    Blind,
}

impl Feed {
    /// (delivery tick, permitted start tick) for a read issued at `issue`.
    fn pulse(self, issue: usize) -> Option<(usize, usize)> {
        match self {
            Self::Masked | Self::Missing => None,
            Self::Late => Some((issue + 2, issue + 1)),
            Self::Timely => Some((issue + 1, issue + 1)),
            Self::Blind => Some((issue, issue)),
        }
    }
}

const FEEDS: [Feed; 5] = [
    Feed::Masked,
    Feed::Missing,
    Feed::Late,
    Feed::Timely,
    Feed::Blind,
];

#[derive(Default)]
struct Arm {
    pool: Pool,
    work: Did,
    reads: u128,
    starts: usize,
}

impl Arm {
    fn counts(&self) -> [u128; 4] {
        [
            self.work.paid,
            self.work.waited,
            self.work.moved(),
            self.reads,
        ]
    }

    /// Quarter units: a worker-minute or waiting job-minute costs four, a move one.
    fn bill(&self, fee: u128) -> u128 {
        let [rent, wait, moves, reads] = self.counts();
        4 * (rent + wait) + moves + fee * reads
    }
}

fn replay(issues: &[usize]) -> [Arm; FEEDS.len()] {
    let mut arms = FEEDS.map(|_| Arm::default());
    println!("four jobs at tick 2; read issues {issues:?}; bills in quarter units");
    for now in 0.. {
        let jobs = if now == 2 { 4 } else { 0 };
        for (arm, feed) in arms.iter_mut().zip(FEEDS) {
            let mut pulse = None;
            for &issue in issues.iter().take_while(|&&t| t <= now) {
                if issue == now && !matches!(feed, Feed::Masked) {
                    arm.reads += 1; // Pay on issue, not on successful delivery.
                }
                if let Some((arrival, due)) = feed.pulse(issue)
                    && arrival == now
                {
                    println!("  {feed:?}: issue {issue}, delivered {now}, start due {due}");
                    pulse = Some(due);
                }
            }
            let prepare =
                pulse == Some(now) && jobs == 0 && arm.pool.waiting == 0 && arm.pool.held == 0;
            let size = if prepare { Size::Fixed(1) } else { band(0) };
            arm.starts += usize::from(prepare);
            arm.pool.minute(size, 1, now as u64, jobs, &mut arm.work);
        }
        // A missing or expired pulse changes no dispatch, even before the final bill.
        for i in [1, 2] {
            assert_eq!(arms[i].work, arms[0].work);
            assert_eq!(arms[i].pool.waiting, arms[0].pool.waiting);
            assert_eq!(arms[i].pool.held, arms[0].pool.held);
        }
        if now >= issues.last().unwrap() + 2
            && arms.iter().all(|a| a.pool.held == 0 && a.pool.waiting == 0)
        {
            break;
        }
    }
    println!("  arm: preparations; [rent, wait, moves, reads]; bills at read fees 0, 1, 12");
    for (arm, feed) in arms.iter().zip(FEEDS) {
        println!(
            "  {feed:?}: {}; {:?}; {:?}",
            arm.starts,
            arm.counts(),
            [0, 1, 12].map(|fee| arm.bill(fee))
        );
    }
    assert_eq!(arms[3].starts, issues.len());
    assert_eq!(arms[4].starts, arms[3].starts);
    arms
}

pub(crate) fn print() {
    let [cold, missing, late, hit, blind] = replay(&[0]);
    assert_eq!(cold.counts(), [6, 7, 4, 0]);
    assert_eq!(hit.counts(), [6, 4, 4, 1]);
    assert_eq!(hit.bill(12), cold.bill(12));
    assert_eq!(blind.counts(), [7, 7, 6, 1]);
    for arm in [missing, late] {
        assert_eq!(arm.bill(12), cold.bill(12) + 12);
    }

    let [cold, _, _, mixed, blind] = replay(&[0, 8, 16]);
    assert_eq!(cold.counts(), [6, 7, 4, 0]);
    assert_eq!(mixed.counts(), [8, 4, 8, 3]);
    assert_eq!(blind.counts(), [9, 7, 10, 3]);
    assert_eq!(mixed.bill(0), cold.bill(0));
    assert_eq!(mixed.bill(1), cold.bill(1) + 3);
}
