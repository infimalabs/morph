use super::{evidence::*, proposal};

fn feed<'a>(scope: &'a Scope, view: &mut View<'a>, subset: u8, reverse: bool) {
    let order = if reverse { [2, 1, 0] } else { [0, 1, 2] };
    for slot in order {
        if subset & (1 << slot) != 0 {
            let report = Delivery::check(scope, slot, true);
            view.receive(report);
            view.receive(report);
        }
    }
}

#[test]
fn unordered_coverage_requires_every_subset_but_ordered_coverage_is_a_cut() {
    let mut scope = proposal();
    scope.checks[2] = Some(Check {
        owner: 9,
        dependency: 30,
    });
    let all = scope.mask();
    for a in 0..=all {
        for b in 0..=all {
            if a & !b == 0 {
                continue;
            } // otherwise exchange the worlds
            let mut left = View::new(Some(&scope));
            let mut right = left;
            feed(&scope, &mut left, a, false);
            feed(&scope, &mut right, b, true);
            feed(&scope, &mut left, all & !a, true);
            feed(&scope, &mut right, all & !a, true);
            assert_eq!(left.decision(), Decision::Recommend);
            assert_eq!(
                right.decision(),
                Decision::Wait {
                    missing: a & !b,
                    conflicting: 0
                }
            );
        }
    }
    // Under the prefix promise the next missing slot is the cursor. A
    // trusted end marker could answer completion alone, not name the gap.
    for cut in 0..=SLOTS {
        let mut cursor = 0;
        let mut view = View::new(Some(&scope));
        for slot in (0..cut).flat_map(|slot| [slot; 2]) {
            if slot == cursor {
                cursor += 1;
            }
            view.receive(Delivery::check(&scope, slot, true));
        }
        let expected = if cursor == SLOTS {
            Decision::Recommend
        } else {
            Decision::Wait {
                missing: all & !((1 << cursor) - 1),
                conflicting: 0,
            }
        };
        assert_eq!(view.decision(), expected);
    }
}
