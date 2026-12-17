//! Grant two parts now and decide later whether a third is needed.
use morph::partition::Partition;
use morph::split::{GOLDEN, IntegerWeights, PLASTIC};
use std::ops::Range;

use super::third::{moved, refine};

#[cfg(target_has_atomic = "64")]
#[path = "race.rs"]
mod race;

/// `PLASTIC` with its first two weights grouped: the interior end sits at `t`.
const GROUPED: [u64; 2] = [PLASTIC[0] + PLASTIC[1], PLASTIC[2]];

fn ends<const N: usize>(weights: &[u64; N], budget: u64) -> [u64; N] {
    let mut ends = IntegerWeights::of(weights).unwrap().ends(budget);
    std::array::from_fn(|_| ends.next().unwrap())
}

/// One late third. A and B (IDs 0 and 1) hold the two-part grant; C (ID 2) is new.
struct Arm {
    name: &'static str,
    before: [u64; 2],
    after: [u64; 3],
    owners: [usize; 3],
}

impl Arm {
    fn changed(&self) -> u64 {
        let before = Partition::from_ends(&self.before).unwrap();
        let after = Partition::from_ends(&self.after).unwrap();
        moved(before, after, self.owners)
    }

    fn grant(&self) -> Range<u64> {
        let cell = self.owners.iter().position(|&id| id == 2).unwrap();
        let after = Partition::from_ends(&self.after).unwrap();
        after.range(cell).unwrap()
    }
}

fn arms(budget: u64) -> [Arm; 5] {
    let grouped = ends(&GROUPED, budget);
    let plastic = ends(&PLASTIC, budget);
    let (local, local_owners) = refine(grouped, 0, [PLASTIC[0], PLASTIC[1]]).unwrap();
    let golden = ends(&GOLDEN, budget);
    let (golden_local, golden_owners) = refine(golden, 0, GOLDEN).unwrap();
    [
        Arm {
            name: "insert the installed end",
            before: grouped,
            after: plastic,
            owners: [0, 2, 1],
        },
        Arm {
            name: "re-round t^3:t^4 locally",
            before: grouped,
            after: local,
            owners: local_owners,
        },
        Arm {
            name: "append C and re-split",
            before: grouped,
            after: plastic,
            owners: [0, 1, 2],
        },
        Arm {
            name: "golden, then golden locally",
            before: golden,
            after: golden_local,
            owners: golden_owners,
        },
        Arm {
            name: "equal, then append C",
            before: ends(&[1, 1], budget),
            after: ends(&[1, 1, 1], budget),
            owners: [0, 1, 2],
        },
    ]
}

pub(super) fn run() {
    for budget in [1, 10, 100, 1000, u64::MAX] {
        let installed = ends(&PLASTIC, budget);
        println!("budget {budget}: installed PLASTIC ends {installed:?}");
        for arm in arms(budget) {
            println!(
                "  {:<28} ends {:?}: C gets {:?}, {} ranks change owner",
                arm.name,
                arm.after,
                arm.grant(),
                arm.changed()
            );
        }
        #[cfg(target_has_atomic = "64")]
        if budget == 10 {
            race::run(installed);
        }
    }
    let local_misses = (0..=4096)
        .filter(|&budget| arms(budget)[1].after != ends(&PLASTIC, budget))
        .count();
    println!(
        "Re-rounding t^3:t^4 locally misses the installed PLASTIC ends at {local_misses} of the budgets 0..=4096; inserting the installed end never does."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budgets() -> impl Iterator<Item = u64> {
        (0..=4096).chain(u64::MAX - 63..=u64::MAX)
    }

    #[test]
    fn grouped_plastic_ends_are_installed_ends() {
        for budget in budgets() {
            let [first, second, whole] = ends(&PLASTIC, budget);
            assert_eq!(ends(&GROUPED, budget), [second, whole]);
            let other = [PLASTIC[0], PLASTIC[1] + PLASTIC[2]];
            assert_eq!(ends(&other, budget), [first, whole]);
            let insert = &arms(budget)[0];
            let grant = insert.grant();
            assert_eq!(insert.changed(), grant.end - grant.start, "{budget}");
        }
    }

    #[test]
    fn local_rerounding_can_leave_the_installed_triple() {
        let local = |budget| arms(budget)[1].after;
        assert_eq!((local(1), ends(&PLASTIC, 1)), ([1, 1, 1], [0, 1, 1]));
        assert_eq!((local(10), ends(&PLASTIC, 10)), ([5, 8, 10], [4, 8, 10]));
        assert_eq!(local(u64::MAX)[0] + 1, ends(&PLASTIC, u64::MAX)[0]);
        for budget in budgets() {
            let arm = &arms(budget)[1];
            let grant = arm.grant();
            assert_eq!(arm.changed(), grant.end - grant.start, "{budget}");
        }
    }

    #[test]
    fn appending_the_third_moves_more_than_its_grant() {
        for budget in 1..=4096 {
            let append = &arms(budget)[2];
            let grant = append.grant();
            assert!(append.changed() > grant.end - grant.start, "{budget}");
        }
    }
}
