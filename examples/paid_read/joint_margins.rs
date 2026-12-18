//! A missing pairing is not a pair of independent delivery trials.
use super::*;

// Counts on the same cohort, at the first and planned second issue ticks.
// Uniform job placements independent of delivery. Keep signed gain over
// stopping: the first attempt is mandatory in this quotation.
#[derive(Clone, Copy)]
pub(super) struct Margins {
    pub(super) total: i64,
    pub(super) first: i64,
    pub(super) second: i64,
}

impl Margins {
    pub(super) fn bounds(self, fees: [i64; 2]) -> [i64; 2] {
        let Self {
            total,
            first,
            second,
        } = self;
        assert!(total > 0 && (0..=total).contains(&first) && (0..=total).contains(&second));
        [(first + second - total).max(0), first.min(second)]
            .map(|both| (both * (MISTAKE as i64 / 2) - first * fees[1]).max(0) - total * fees[0])
    }
}

pub(super) const CLOCK: Clock = Clock {
    epoch: 20,
    deadline: 22,
};

// Each mask bit names a placement: 2*old_slot + urgent_slot. A zero bit
// is a real attempt arriving too late, not an absent job.
pub(super) fn placements(age: u8, priority: u8) -> [Shadow; 4] {
    std::array::from_fn(|index| {
        let jobs = (0..2)
            .map(|slot| Job {
                submitted: if index / 2 == slot { 16 } else { CLOCK.epoch },
                urgent: index % 2 == slot,
            })
            .collect();
        let ports = [age, priority, 0b1111].map(|mask| {
            let delay = if mask & (1 << index) == 0 { 3 } else { 1 };
            Some((delay, CLOCK.epoch))
        });
        Shadow::new(&Snapshot { jobs, ports }, CLOCK.epoch, 1)
    })
}

pub(super) fn half_tables() -> impl Iterator<Item = [Shadow; 4]> {
    let halves = (0u8..16).filter(|bits| bits.count_ones() == 2);
    halves
        .clone()
        .flat_map(move |a| halves.clone().map(move |p| placements(a, p)))
}

// This desk knows the entire table. Its cost is a comparison, not a bid
// available to a controller that has seen just the two marginal counts.
fn informed_range() -> [u64; 2] {
    let desk = Desk {
        clock: CLOCK,
        fees: [Some(1), Some(1), None],
    };
    let mut range = [u64::MAX, 0];
    for rows in half_tables() {
        let worlds = rows.each_ref();
        let cost = desk
            .quote(&worlds, CLOCK.epoch, desk.fees, ATTEMPTS)
            .unwrap()
            .cost;
        range = [range[0].min(cost), range[1].max(cost)];
    }
    range
}

pub(super) fn demo(out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "unit fees, delivery independent of job labels; first at 20, second at 21, close 22"
    )?;
    let total = 8;
    for first in [2, 3, 4, 8] {
        let counts = Margins {
            total,
            first,
            second: first,
        };
        let [low, high] = counts.bounds([1, 1]);
        let decision = if low > 0 {
            "buy"
        } else if high <= 0 {
            "stop"
        } else {
            "undecided"
        };
        writeln!(
            out,
            "each timely {first}/{total}: first purchase saves [{low},{high}]/{total}; {decision}"
        )?;
    }
    let [best, worst] = informed_range();
    writeln!(
        out,
        "delivery may depend on placement: each timely 2/4; table known costs [{best},{worst}]/4; unknown minimax stop costs {}/4",
        2 * MISTAKE
    )
}
