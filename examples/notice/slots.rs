//! Same eight slots, five ways to observe demand. The desk never receives the
//! offers used to evaluate it, except in the explicitly full-history reference.
use super::{
    Jobs, K,
    probe::{Probe, Receipt},
    week,
};

const WINDOW: usize = 60;
const PERIOD: usize = 4;
const CAP: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    None,
    Fixed,
    #[cfg(test)]
    FixedExceptSecond,
    Cyclic,
    Directed,
    Full,
}

// Inclusive bounds on offers, capped at eight: no ninth slot can be granted.
// An unobserved overflow is an interval, not a zero or an imputed average.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Range {
    low: u8,
    high: u8,
}
type Row = [Range; K];

fn observe(minute: usize, slots: Jobs, completed: Jobs, delivery: Option<(usize, Receipt)>) -> Row {
    std::array::from_fn(|class| {
        let n = completed[class] as u8;
        let exact = Range { low: n, high: n };
        if completed[class] < slots[class] {
            return exact;
        }
        match (Probe {
            minute,
            class,
            slots: slots[class],
        })
        .read(delivery)
        {
            Some(false) => exact,
            Some(true) => Range {
                low: (n + 1).min(CAP),
                high: CAP,
            },
            None => Range { low: n, high: CAP },
        }
    })
}

struct Desk {
    slots: Jobs,
    past: [Row; WINDOW],
    minute: usize,
}

impl Desk {
    fn new() -> Self {
        Self {
            slots: [2; K],
            past: [[Range::default(); K]; WINDOW],
            minute: 0,
        }
    }

    fn keep(&mut self, row: Row) {
        self.past[self.minute % WINDOW] = row;
        self.minute += 1;
    }

    fn history(&self) -> &[Row] {
        &self.past[..self.minute.min(WINDOW)]
    }

    // Move only for strictly positive guaranteed historical net completions:
    // smallest possible recipient gain less largest possible donor loss.
    // Equal positive scores keep the first (donor, recipient) in class order.
    fn allocate(&mut self) -> bool {
        let mut gained = [0i32; K];
        let mut lost = [0i32; K];
        for row in self.history() {
            for (i, r) in row.iter().enumerate() {
                gained[i] += i32::from(u64::from(r.low) > self.slots[i]);
                lost[i] += i32::from(u64::from(r.high) >= self.slots[i]);
            }
        }
        let mut best = 0;
        let mut transfer = None;
        for (i, loss) in lost.into_iter().enumerate() {
            if self.slots[i] <= 1 {
                continue;
            }
            for (j, &gain) in gained.iter().enumerate() {
                if i != j && gain - loss > best {
                    best = gain - loss;
                    transfer = Some((i, j));
                }
            }
        }
        if let Some((i, j)) = transfer {
            self.slots[i] -= 1;
            self.slots[j] += 1;
        }
        transfer.is_some()
    }

    fn arm(&self, arm: Arm) -> Option<Probe> {
        if !self.minute.is_multiple_of(PERIOD) {
            return None;
        }
        let turn = self.minute / PERIOD % K;
        let class = match arm {
            Arm::None | Arm::Full => return None,
            Arm::Fixed => 0,
            #[cfg(test)]
            Arm::FixedExceptSecond => {
                if self.minute == PERIOD {
                    2
                } else {
                    0
                }
            }
            Arm::Cyclic => turn,
            Arm::Directed => {
                // Aim where the past left the most next-slot labels unresolved
                // at today's grant. Rotate ties (even when all are known).
                let mut chosen = turn;
                let mut most = 0;
                for offset in 0..K {
                    let i = (turn + offset) % K;
                    let s = self.slots[i];
                    let unknown = self
                        .history()
                        .iter()
                        .filter(|row| u64::from(row[i].low) <= s && s < u64::from(row[i].high))
                        .count();
                    if unknown > most {
                        chosen = i;
                        most = unknown;
                    }
                }
                chosen
            }
        };
        Some(Probe {
            minute: self.minute,
            class,
            slots: self.slots[class],
        })
    }
}

#[derive(Default)]
struct Bill {
    opening_grant: Jobs,
    offered: Jobs,
    served: Jobs,
    granted: Jobs,
    opportunities: usize,
    attempts: usize,
    replies: usize,
    moves: usize,
}

fn replay(
    rows: &[Jobs],
    arm: Arm,
    start: usize,
    mut decision: impl FnMut(Jobs, Option<Probe>),
) -> Bill {
    let mut desk = Desk::new();
    let mut bill = Bill::default();
    for (t, &offers) in rows.iter().enumerate() {
        if t == start {
            bill.opening_grant = desk.slots; // before the continuing desk's first scored move
        }
        let moved = desk.allocate();
        let slots = desk.slots;
        let probe = desk.arm(arm);
        decision(slots, probe);
        // Only intake and evaluator use offers for the current minute. Every
        // issued probe pays for capture, even the late/lost ones on this clock.
        let delivery = probe.and_then(|p| {
            let bit = p.sample(offers[p.class]);
            match (t / PERIOD) % 16 {
                14 => Some((t + 1, bit)),
                15 => None,
                _ => Some((t, bit)),
            }
        });
        let completed = std::array::from_fn(|i| offers[i].min(slots[i]));
        desk.keep(if arm == Arm::Full {
            offers.map(|n| {
                let n = n.min(u64::from(CAP)) as u8;
                Range { low: n, high: n }
            })
        } else {
            observe(t, slots, completed, delivery)
        });
        if t >= start {
            for i in 0..K {
                bill.offered[i] += offers[i];
                bill.served[i] += completed[i];
                bill.granted[i] += slots[i];
            }
            bill.opportunities += usize::from(t.is_multiple_of(PERIOD));
            bill.attempts += usize::from(probe.is_some());
            bill.replies += usize::from(delivery.is_some_and(|(received, _)| received == t));
            bill.moves += usize::from(moved);
        }
    }
    bill
}

// Expiring one-slot jobs: a desk that never moves or probes needs only its grant.
fn service_at_fixed_grant(rows: &[Jobs], grant: Jobs) -> Jobs {
    rows.iter().fold([0; K], |served, row| {
        std::array::from_fn(|i| served[i] + row[i].min(grant[i]))
    })
}

pub(super) fn print() {
    let rows: Vec<_> = week::minutes().collect();
    let swapped: [Jobs; WINDOW] = std::array::from_fn(|t| {
        let mut row = rows[t];
        if t >= WINDOW / 2 {
            row.swap(1, 3);
        }
        row
    });
    println!(
        "Eight expiring slots, minimum one per class. Start [2;4]; at most one move on a strictly positive lower bound over the last 60 completed minutes (shorter at startup). Class order breaks move ties."
    );
    println!(
        "Arm one intake bit every fourth minute: fixed A, rotating A–D, or the class with most unresolved past next-slot labels at its current grant (rotating ties). Of every 16 attempts, #15 is late and #16 lost. Each attempt costs one capture plus one request; replies are payload bits, not wire bytes or CPU time. Full reads four counts every minute; no one sees the next row."
    );
    for (label, input, start) in [
        ("Google week", rows.as_slice(), 0),
        (
            "last six days (day-one history carried)",
            rows.as_slice(),
            week::DAY,
        ),
        ("swap hour (derived diagnostic)", swapped.as_slice(), 0),
    ] {
        println!(
            "\n{label}: total and [A,B,C,D] offered / served / granted; opportunities / attempts / timely bits / moves"
        );
        for arm in [Arm::None, Arm::Fixed, Arm::Cyclic, Arm::Directed, Arm::Full] {
            let b = replay(input, arm, start, |_, _| {});
            let sum = |a: Jobs| a.into_iter().sum::<u64>();
            println!(
                "{arm:?}: {} {:?} / {} {:?} / {} {:?}; {} / {} / {} / {}",
                sum(b.offered),
                b.offered,
                sum(b.served),
                b.served,
                sum(b.granted),
                b.granted,
                b.opportunities,
                b.attempts,
                b.replies,
                b.moves
            );
            if start == week::DAY && matches!(arm, Arm::Fixed | Arm::Cyclic | Arm::Directed) {
                let frozen = service_at_fixed_grant(&input[start..], b.opening_grant);
                println!(
                    "  Freeze {arm:?} after day one: grant {:?}; served {} {frozen:?}; {} attempts avoided",
                    b.opening_grant,
                    sum(frozen),
                    b.attempts
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freeze_keeps_the_grant_before_the_first_new_move() {
        // Minute zero's overflow justifies moving a slot on minute one.
        let rows = [[3, 0, 2, 2], [3, 2, 2, 2]];
        let continuing = replay(&rows, Arm::Fixed, 1, |_, _| {});
        assert_eq!(continuing.served, [3, 1, 2, 2]);
        assert_eq!(
            service_at_fixed_grant(&rows[1..], continuing.opening_grant),
            [2, 2, 2, 2]
        );
    }

    #[test]
    #[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
    fn restarting_each_day_reverses_the_value_of_the_second_probe() {
        fn totals(fixed: Bill, changed: Bill) -> [u64; 2] {
            assert_eq!(fixed.attempts, changed.attempts);
            assert_eq!(fixed.replies, changed.replies);
            [fixed, changed].map(|bill| bill.served.into_iter().sum())
        }

        let rows: Vec<_> = week::minutes().collect();
        let fixed = replay(&rows, Arm::Fixed, 0, |_, _| {});
        let mut minute = 0;
        let changed = replay(&rows, Arm::FixedExceptSecond, 0, |slots, _| {
            if minute == 4 {
                assert_eq!(slots, [3, 2, 1, 2]);
            } else if minute >= 5 {
                assert_eq!(slots, [3, 2, 2, 1]);
            }
            minute += 1;
        });
        assert_eq!(changed.served[2] - fixed.served[2], 7_223);
        assert_eq!(fixed.served[0] - changed.served[0], 7_118);
        assert_eq!(totals(fixed, changed), [59_961, 60_066]);

        let mut daily = [0; 2];
        for day in rows.chunks(week::DAY) {
            let fixed = replay(day, Arm::Fixed, 0, |_, _| {});
            let changed = replay(day, Arm::FixedExceptSecond, 0, |_, _| {});
            let served = totals(fixed, changed);
            daily[0] += served[0];
            daily[1] += served[1];
        }
        assert_eq!(daily, [60_074, 60_037]);
    }

    #[test]
    #[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
    fn only_a_timely_probe_separates_the_grants_at_the_end_of_the_window() {
        let mut rows: Vec<_> = week::minutes().collect();
        let suffix = replay(&rows, Arm::Fixed, week::DAY, |_, _| {});
        assert_eq!((suffix.attempts, suffix.replies), (2_160, 1_890));

        // Timely, lost, late. Work backwards to keep each recorded prefix intact.
        for (fork, timely) in [(1472, true), (1468, false), (1464, false)] {
            let input = &mut rows[..=fork + WINDOW];
            input[fork..].fill([4, 1, 1, 1]);
            for offered in [4, 5] {
                input[fork][0] = offered;
                let mut minute = 0;
                replay(input, Arm::Fixed, fork, |slots, probe| {
                    if minute == fork {
                        assert_eq!(probe.unwrap().class, 0);
                    }
                    if minute >= fork {
                        let moved = minute == fork + WINDOW && timely && offered == 5;
                        let expected = if moved { [5, 1, 1, 1] } else { [4, 2, 1, 1] };
                        assert_eq!(slots, expected, "fork {fork}, A={offered}, minute {minute}");
                    }
                    minute += 1;
                });
            }
        }
    }

    #[test]
    #[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
    fn even_perfect_probes_cannot_justify_a_third_move_on_the_recorded_week() {
        let rows: Vec<_> = week::minutes().collect();
        for (last, grant, minima, arms) in [
            (9, [4, 2, 1, 1], [18, 27], &[Arm::Fixed][..]),
            (5, [3, 3, 1, 1], [29, 21], &[Arm::Cyclic, Arm::Directed]),
        ] {
            let frozen = service_at_fixed_grant(&rows[week::DAY..], grant);
            for &arm in arms {
                let mut t = 0;
                let bill = replay(&rows, arm, week::DAY, |slots, _| {
                    let expected = match t {
                        0 => [2; K],
                        _ if t < last => [3, 2, 1, 2],
                        _ => grant,
                    };
                    assert_eq!(slots, expected, "{arm:?} at minute {t}");
                    // Even under earlier grants, completions alone prove no gain.
                    if t < last {
                        assert!((0..K).all(|i| rows[t][i].min(slots[i]) <= grant[i]));
                    }
                    t += 1;
                });
                assert_eq!(bill.served, frozen);
            }

            // Only A and B can donate. Count offers against the settled grant,
            // not the grant at intake. Minute t sees only rows before t.
            for (i, minimum) in minima.into_iter().enumerate() {
                let filled = |t: usize| usize::from(rows[t][i] >= grant[i]);
                let mut losses = 0;
                let mut fewest = WINDOW;
                for t in 1..=rows.len() {
                    losses += filled(t - 1);
                    if t > WINDOW {
                        losses -= filled(t - WINDOW - 1);
                    }
                    if t >= WINDOW {
                        fewest = fewest.min(losses);
                    } else if t > last {
                        assert!(losses >= t.div_ceil(PERIOD), "donor {i} at minute {t}");
                    }
                }
                assert_eq!(fewest, minimum);
                assert!(fewest >= WINDOW.div_ceil(PERIOD));
            }
        }
    }

    #[test]
    #[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
    fn identical_metered_logs_can_reverse_the_value_of_a_slot_transfer() {
        let mut rows: Vec<_> = week::minutes().collect();
        let served = |rows: &[Jobs], grant| {
            service_at_fixed_grant(&rows[week::DAY..], grant)
                .into_iter()
                .sum::<u64>()
        };
        let keep = [4, 2, 1, 1];
        let transfer = [3, 2, 2, 1];
        assert_eq!(served(&rows, keep), 51_410);
        assert_eq!(served(&rows, transfer), 51_526);
        assert_eq!(served(&rows, [4, 1, 2, 1]), 51_233);

        // Trade one C for one B between unprobed minutes. Keep each minute's
        // total and each class's two-minute total, but lose one second C job.
        let mut swaps = 0;
        for block in rows[week::DAY..].chunks_exact_mut(PERIOD) {
            for (i, j) in [(2, 3), (3, 2)] {
                let [_, b, c, _] = block[i];
                let [_, other_b, other_c, _] = block[j];
                if c == 2 && b >= 3 && other_c >= 2 && other_b >= 4 {
                    block[i][1] += 1;
                    block[i][2] -= 1;
                    block[j][1] -= 1;
                    block[j][2] += 1;
                    swaps += 1;
                    break;
                }
            }
        }
        assert_eq!(swaps, 135);
        assert_eq!(served(&rows, keep), 51_410);
        assert_eq!(served(&rows, transfer), 51_391);

        // Equal histories choose the same grant and probe. On every changed
        // row the only feedback is completions, so the histories stay equal.
        for arm in [Arm::Fixed, Arm::Cyclic, Arm::Directed] {
            let mut pairs = week::minutes().zip(&rows);
            replay(&rows, arm, week::DAY, |slots, probe| {
                let (recorded, &edited) = pairs.next().unwrap();
                if recorded != edited {
                    assert!(probe.is_none());
                    for i in 0..K {
                        assert_eq!(recorded[i].min(slots[i]), edited[i].min(slots[i]));
                    }
                }
            });
        }
    }

    #[test]
    fn future_and_unqueried_excess_cannot_direct_the_desk() {
        let run = |rows: &[Jobs]| {
            let mut actions = Vec::new();
            replay(rows, Arm::Directed, 0, |s, p| actions.push((s, p)));
            actions
        };
        let first = run(&[[3, 0, 2, 2], [0; K], [7; K]]);
        // The first probe is A; neither C's hidden excess nor tomorrow's
        // arrivals can affect the allocation/query already issued for tomorrow.
        let other = run(&[[3, 0, 99, 2], [50; K], [0; K]]);
        assert_eq!(first[..2], other[..2]);
        assert_eq!(first[1].0, [3, 1, 2, 2]);
    }

    #[test]
    fn failure_preserves_uncertainty_not_an_observed_zero() {
        let slots = [2; K];
        let completed = [2, 0, 2, 1];
        let p = Probe {
            minute: 4,
            class: 0,
            slots: 2,
        };
        let missing = observe(4, slots, completed, None);
        assert_eq!(missing[0], Range { low: 2, high: 8 });
        assert_eq!(
            observe(4, slots, completed, Some((5, p.sample(3)))),
            missing
        );
        let reply = observe(4, slots, completed, Some((4, p.sample(2))));
        assert_eq!(reply[0], Range { low: 2, high: 2 });
        assert_eq!(reply[2], missing[2]);
    }
}
