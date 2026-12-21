use super::{evidence::*, host::*, proposal};

#[derive(Clone, Copy, Debug)]
struct Tick<'a> {
    scope: &'a Scope,
    available: u8,
    restart_after: bool,
}

#[derive(Debug, Default)]
struct Bill {
    checks: usize,
    checked_bytes: usize,
    forwarded: usize,
    wire_bytes: usize,
    verified: usize,
    waited: usize,
    peak_saved: usize,
    revision_reads: usize,
    revision_bytes: usize,
    compared_rows: usize,
    recoveries: usize,
    image_checks: usize,
    image_bytes: usize,
    fences: usize,
}

impl Bill {
    fn inspect<'a>(&mut self, slot: usize, scope: &'a Scope) -> Delivery<'a> {
        let text = scope.input.post;
        // Three independent fixture checks, all over the entire proposed file.
        // Admission later composes the file and independently checks the limits.
        let clear = match slot {
            0 => text.bytes().filter(|&b| b == b'\n').count() == 2,
            1 => text.bytes().filter(|b| b.is_ascii_lowercase()).count() == 5,
            2 => !text.as_bytes().contains(&b'\0'),
            _ => unreachable!(),
        };
        self.checks += 1;
        self.checked_bytes += text.len();
        let report = Delivery::check(scope, slot, clear);
        self.forwarded += 1;
        self.wire_bytes += report.wire_bytes();
        report
    }
}

fn run(ticks: &[Tick<'_>], retain: bool) -> (Vec<Decision>, String, Bill) {
    let mut bill = Bill::default();
    let mut scope = ticks[0].scope;
    let mut host = Host::new(scope);
    let mut view = View::new(Some(scope));
    let mut trace = Vec::new();
    let mut permit = None;
    for &Tick {
        scope: next,
        available,
        restart_after,
    } in ticks
    {
        if next != scope {
            bill.revision_reads += 1;
            bill.revision_bytes += next.logical_bytes();
            host.revise(next);
            permit = None;
            if retain {
                bill.compared_rows += SLOTS;
                view = view.keep(host.binding(scope));
            }
            scope = next;
        }
        if !retain {
            view = View::new(Some(scope));
        }
        let demand = available & !view.observed();
        for slot in 0..SLOTS {
            if demand & (1 << slot) != 0 {
                let report = bill.inspect(slot, scope);
                bill.verified += 1;
                assert!(view.receive(report));
            }
        }
        let decision = view.decision();
        bill.waited += usize::from(decision != Decision::Recommend);
        trace.push(decision);
        if retain {
            bill.peak_saved = bill.peak_saved.max(view.logical_bytes());
        }
        if restart_after {
            host.stop();
            bill.recoveries += 1;
            bill.fences += 1;
            if retain {
                let image = host.checkpoint(view);
                bill.image_bytes += view.logical_bytes() + 1; // plus generation
                bill.image_checks += 1;
                let (restored, new) = host.resume(image).unwrap();
                view = restored;
                permit = Some(new);
            } else {
                permit = Some(host.fence());
            }
        }
    }
    let holder = permit.unwrap_or_else(|| {
        bill.fences += 1;
        host.fence()
    });
    assert_eq!(host.publish(holder, view), Ok(()));
    (trace, host.bytes, bill)
}

#[test]
fn retained_reports_skip_real_checks_only_where_their_scope_survives() {
    let original = proposal();
    let next = Scope {
        revision: original.revision + 1,
        checks: [
            original.checks[0],
            Some(Check {
                owner: 12,
                dependency: 21,
            }),
            Some(Check {
                owner: 9,
                dependency: 30,
            }),
        ],
        ..original
    };
    let stale = Scope {
        revision: original.revision + 1,
        input: Input {
            review_epoch: original.input.review_epoch + 1,
            ..original.input
        },
        ..original
    };
    let at = |scope, available, restart_after| Tick {
        scope,
        available,
        restart_after,
    };
    let repeated = [
        at(&original, 1, false),
        at(&original, 1, true),
        at(&original, 1, false),
        at(&original, 3, false),
    ];
    let quiet = [at(&original, 3, false)];
    let expired = [at(&original, 1, true), at(&stale, 3, false)];
    let selective = [at(&original, 3, false), at(&next, 7, false)];
    for (label, ticks, expected) in [
        ("repeated", repeated.as_slice(), (5, 2)),
        ("quiet", quiet.as_slice(), (2, 2)),
        ("expired", expired.as_slice(), (3, 3)),
        ("selective", selective.as_slice(), (5, 4)),
    ] {
        let (direct_trace, direct_bytes, direct) = run(ticks, false);
        let (carry_trace, carry_bytes, carry) = run(ticks, true);
        assert_eq!(carry_trace, direct_trace);
        assert_eq!(carry_bytes, direct_bytes);
        assert_eq!(carry_bytes, "c\ntail\n");
        assert_eq!((direct.checks, carry.checks), expected);
        println!(
            "{label}: direct {direct:?}\n{label}: retain {carry:?}; skipped {} checks",
            direct.checks - carry.checks
        );
    }
}
