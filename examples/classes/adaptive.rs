//! Compare class movement tolerances on independently carried queues.
use super::pool::{Divide, Pick, Pool};
use super::{DAY, Rule, Size};

#[derive(Clone, Copy)]
struct Host {
    workers: u64,
    warm: u64,
    max_width: usize,
    move_price: u64,
}

struct Arm {
    pool: Pool,
    waited: Vec<u128>,
    finished: u128,
    stalled: bool,
}

impl Arm {
    fn new(classes: usize) -> Self {
        Self {
            pool: Pool::new(classes),
            waited: vec![0; classes],
            finished: 0,
            stalled: false,
        }
    }

    fn step(&mut self, host: Host, division: Divide, arrivals: &[u64]) {
        let division = if self.stalled {
            Divide::Strict(Rule::Cut)
        } else {
            division
        };
        let (stalled, finished) = self
            .pool
            .step(Size::Fixed(host.workers), host.warm, division, arrivals)
            .expect("fixture counts and warm-up fit");
        self.stalled = stalled;
        self.finished += finished;
        for (wait, &left) in self.waited.iter_mut().zip(&self.pool.waiting) {
            *wait += u128::from(left);
        }
    }

    fn bill(&self, host: Host) -> u128 {
        self.pool.out.waited + u128::from(host.move_price) * self.pool.out.moved
    }

    fn drain(&mut self, host: Host, division: Divide) {
        while !self.pool.empty() {
            self.step(host, division, &[]);
        }
    }
}

fn within(width: usize) -> Divide {
    Divide::Within(width as u64, Pick::Load)
}

struct Trial {
    fixed: Vec<Arm>,
    adaptive: Arm,
    frozen: Arm,
    width: usize,
    frozen_width: usize,
    switches: usize,
}

impl Trial {
    fn new(host: Host, classes: usize) -> Self {
        assert!(host.workers > 0 && host.max_width as u64 <= host.workers);
        Self {
            fixed: (0..=host.max_width).map(|_| Arm::new(classes)).collect(),
            adaptive: Arm::new(classes),
            frozen: Arm::new(classes),
            width: 0,
            frozen_width: 0,
            switches: 0,
        }
    }

    fn offer(&mut self, host: Host, row: &[u64], first_day: u64) {
        let now = self.adaptive.pool.out.ticks;
        if now >= first_day {
            // Only completed receipts. Keep the installed width on equal cost.
            let best = (0..self.fixed.len())
                .min_by_key(|&w| (self.fixed[w].bill(host), w != self.width))
                .unwrap();
            self.switches += usize::from(best != self.width);
            self.width = best;
            if now == first_day {
                self.frozen_width = best;
            }
        }
        self.adaptive.step(host, within(self.width), row);
        self.frozen.step(host, within(self.frozen_width), row);
        for (w, arm) in self.fixed.iter_mut().enumerate() {
            arm.step(host, within(w), row);
        }
    }

    fn drain(&mut self, host: Host) {
        self.adaptive.drain(host, within(self.width));
        self.frozen.drain(host, within(self.frozen_width));
        for (w, arm) in self.fixed.iter_mut().enumerate() {
            arm.drain(host, within(w));
        }
    }
}

pub(super) fn report(rows: &[Vec<u64>]) {
    let offered: u128 = rows.iter().flatten().map(|&n| u128::from(n)).sum();
    for move_price in [0, 2] {
        let host = Host {
            workers: 24,
            warm: 3,
            max_width: 8,
            move_price,
        };
        let mut trial = Trial::new(host, 4);
        let mut strict = Arm::new(4);
        for row in rows {
            trial.offer(host, row, DAY as u64);
            strict.step(host, Divide::Strict(Rule::Remainders), row);
        }
        trial.drain(host);
        strict.drain(host, Divide::Strict(Rule::Remainders));
        println!(
            "24 workers, warm-up 3 minutes, hard deviation 8; movement price {move_price} job-minutes per start or stop. No terminal release charge."
        );
        println!(
            "arm: class job-minutes waiting; workers started + stopped; worker-minutes warming; completed jobs; total bill"
        );
        let show = |name: &str, arm: &Arm| {
            let out = arm.pool.out;
            assert_eq!(arm.finished, offered);
            assert_eq!(arm.waited.iter().sum::<u128>(), out.waited);
            println!(
                "{name}: {:?}; {}; {}; {}; {}",
                arm.waited,
                out.moved,
                out.warming,
                arm.finished,
                arm.bill(host)
            );
        };
        show("strict largest remainder", &strict);
        for (w, arm) in trial.fixed.iter().enumerate() {
            show(&format!("fixed {w}"), arm);
        }
        show("freeze after day one", &trial.frozen);
        show("reselect before next minute", &trial.adaptive);
        let (width, fixed) = trial
            .fixed
            .iter()
            .enumerate()
            .min_by_key(|(_, a)| a.bill(host))
            .unwrap();
        let best = fixed.bill(host);
        let bill = trial.adaptive.bill(host);
        println!(
            "day-one width {}; reselected {} times; extra shadow updates: freeze {}, reselect {}. Last width held through drain.",
            trial.frozen_width,
            trial.switches,
            DAY.min(rows.len()) * trial.fixed.len(),
            rows.len() * trial.fixed.len()
        );
        if best <= bill {
            println!(
                "A fixed width ({width}, {best}) suffices on this recording at this price; reselect costs {bill}."
            );
        } else {
            println!(
                "Reselection saves {} against the cheapest fixed width ({width}, {best}) before chooser work.",
                best - bill
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const HOST: Host = Host {
        workers: 1,
        warm: 2,
        max_width: 1,
        move_price: 2,
    };

    #[test]
    fn steady_spike_and_return_pay_for_each_cold_worker() {
        let mut arm = Arm::new(2);
        for row in [
            [1, 0],
            [0, 0],
            [0, 0],
            [0, 1],
            [0, 0],
            [0, 0],
            [1, 0],
            [0, 0],
            [0, 0],
        ] {
            arm.step(HOST, within(0), &row);
        }
        assert_eq!(arm.finished, 3);
        assert_eq!(arm.waited, [4, 2]);
        assert_eq!(
            (arm.pool.out.moved, arm.pool.out.warming, arm.bill(HOST)),
            (5, 6, 16)
        );
    }

    #[test]
    fn scarce_frozen_crew_can_reach_the_only_eligible_queue() {
        let mut arm = Arm::new(2);
        let host = Host { warm: 0, ..HOST };
        arm.step(host, within(1), &[1, 0]);
        arm.step(host, within(1), &[0, 1]);
        assert!(arm.stalled);
        assert_eq!(arm.pool.waiting, [0, 1]);
        arm.drain(host, within(1));
        assert_eq!(
            (arm.finished, arm.pool.out.waited, arm.pool.out.moved),
            (2, 1, 3)
        );
    }

    #[test]
    fn same_prefix_picks_before_the_first_different_offer() {
        let mut a = Trial::new(HOST, 2);
        let mut b = Trial::new(HOST, 2);
        for row in [[2, 0], [0, 2], [1, 0], [0, 1]] {
            a.offer(HOST, &row, 3);
            b.offer(HOST, &row, 3);
        }
        let frozen = a.frozen_width;
        a.offer(HOST, &[40, 0], 3);
        b.offer(HOST, &[0, 40], 3);
        assert_eq!((a.width, a.frozen_width), (b.width, frozen));
        let exact = Host {
            max_width: 0,
            ..HOST
        };
        let mut locked = Trial::new(exact, 2);
        for row in [[2, 0], [0, 3], [0, 0], [1, 0]] {
            locked.offer(exact, &row, 1);
        }
        locked.drain(exact);
        assert_eq!(locked.adaptive.pool.out, locked.fixed[0].pool.out);
        assert_eq!(locked.adaptive.finished, 6);
    }
}
