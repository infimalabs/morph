//! Generated evidence and publication boundaries; no live checks or stores.

mod cost;
mod coverage;
mod evidence;
mod host;
mod protocol;

use evidence::{Check, Edit, Input, Rules, Scope};

const CHECKS: [Option<Check>; 3] = [
    Some(Check {
        owner: 4,
        dependency: 10,
    }),
    Some(Check {
        owner: 7,
        dependency: 20,
    }),
    None,
];

fn proposal() -> Scope {
    Scope {
        revision: 1,
        checks: CHECKS,
        input: Input {
            path: "plan.txt",
            base: "a\ntail\n",
            ordered: [Edit("a\n", "b\n"), Edit("b\n", "c\n")],
            post: "c\ntail\n",
            needs: 1,
            review_epoch: 5,
            rules: Rules {
                version: 1,
                ceiling: 3,
                base_ceiling: 2,
                latched: false,
                debt: 0,
            },
        },
    }
}
