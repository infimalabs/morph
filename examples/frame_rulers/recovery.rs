//! Bounded, injected packet losses. Request tokens identify a poll, not a sender epoch.
use morph::experimental::rim::Rim;
use std::ops::RangeInclusive;

const MAX: u32 = 12;
const BOTH: u8 = 3;
const EPOCH: u8 = 4;
const FULL: u32 = 3;
const WAIT: u32 = 4;
type Set = u16; // bit d: d ticks since the receiver's last trusted checkpoint
fn bit(d: u32) -> Set {
    1 << d
}
fn possible(s: Set) -> impl Iterator<Item = u32> {
    (0..=MAX).filter(move |&d| s & bit(d) != 0)
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Service {
    Phase,
    Log,
}
impl Service {
    fn action(self, seq: u32) -> u32 {
        match self {
            Self::Phase => seq % 6,
            Self::Log => seq,
        }
    }
}
fn unique(s: Set, base: u32, goal: Service) -> Option<u32> {
    let mut v = possible(s).map(|d| goal.action(base + d));
    let a = v.next()?;
    v.all(|b| b == a).then_some(a)
}
fn restrict(s: Set, base: u32, m: u32, v: u32) -> Set {
    possible(s)
        .filter(|&d| (base + d) % m == v)
        .fold(0, |a, d| a | bit(d))
}
#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum Ask {
    Accept(u32),
    Epoch,
    Mark(u32),
    Wait,
}
// Integer expectations multiplied by |s|. Wrong accepts are forbidden. On a tie use fewer
// reads, retaining the direct sequence if both the bill and read count match.
fn plan(s: Set, base: u32, ports: u8, goal: Service) -> (u32, u32, Ask) {
    if let Some(a) = unique(s, base, goal) {
        return (0, 0, Ask::Accept(a));
    }
    let n = s.count_ones();
    let mut best = if ports & EPOCH != 0 {
        (FULL * n, n, Ask::Epoch)
    } else {
        (WAIT * n, 0, Ask::Wait)
    };
    for m in [2, 3] {
        let flag = 1 << (m - 2);
        if ports & flag == 0 {
            continue;
        }
        let mut bill = n;
        let mut reads = n;
        for v in 0..m {
            let subset = restrict(s, base, m, v);
            if subset == s {
                break;
            }
            if subset != 0 {
                let (c, r, _) = plan(subset, base, ports ^ flag, goal);
                bill += c;
                reads += r;
            }
            if v + 1 == m && (bill, reads) < (best.0, best.1) {
                best = (bill, reads, Ask::Mark(m));
            }
        }
    }
    best
}
#[derive(Copy, Clone, Debug)]
enum Fault {
    None,
    MissingMark,
    OldToken,
    BadMark,
    OldSequence,
}
#[derive(Copy, Clone)]
struct Gap {
    set: Set,
    elapsed: u32,
    ports: u8,
    fault: Fault,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum ResultOfPoll {
    Ready(u32),
    Missing,
    Rejected,
    Wait,
}
#[derive(Default, Clone, Copy, PartialEq, Debug)]
struct Ledger {
    marks: u32,
    epochs: u32,
    ready: u32,
    duplicates: u32,
    delayed: u32,
    rejected: u32,
    wrong: u32,
}
#[derive(Clone, Copy, Debug)]
enum Policy {
    Rim,
    Counter,
    Always,
    Never,
}
// Same public levels as the two marked orbits of the bridge, not a free absolute sequence.
fn rim_marks() -> [[u32; 2]; 6] {
    let rim = Rim::from_ends([40, 48, 64]).unwrap();
    let mut marks = [16, 0];
    std::array::from_fn(|_| {
        let v = [((marks[0] - 16) / 24) as u32, (marks[1] / 24) as u32];
        marks = marks.map(|r| rim.step(r).unwrap());
        v
    })
}
fn poll(
    policy: Policy,
    goal: Service,
    base: u32,
    token: u32,
    g: Gap,
    rim: &[[u32; 2]; 6],
    l: &mut Ledger,
) -> ResultOfPoll {
    let seq = base + g.elapsed;
    let mut s = g.set;
    let mut ports = g.ports;
    loop {
        let ask = match policy {
            Policy::Rim | Policy::Counter => plan(s, base, ports, goal).2,
            Policy::Always if ports & EPOCH != 0 => Ask::Epoch,
            Policy::Always => Ask::Wait,
            Policy::Never => Ask::Accept(goal.action(base + 1)),
        };
        let (reply_token, data) = match ask {
            Ask::Accept(a) => return ResultOfPoll::Ready(a),
            Ask::Wait => return ResultOfPoll::Wait,
            Ask::Epoch => {
                l.epochs += 1;
                (
                    if matches!(g.fault, Fault::OldToken) {
                        token - 1
                    } else {
                        token
                    },
                    if matches!(g.fault, Fault::OldSequence) {
                        base - 1
                    } else {
                        seq
                    },
                )
            }
            Ask::Mark(m) => {
                l.marks += 1;
                if matches!(g.fault, Fault::MissingMark) {
                    return ResultOfPoll::Missing;
                }
                let mark = match policy {
                    Policy::Rim => rim[(seq % 6) as usize][(m - 2) as usize],
                    _ => seq % m,
                };
                (
                    if matches!(g.fault, Fault::OldToken) {
                        token - 1
                    } else {
                        token
                    },
                    if matches!(g.fault, Fault::BadMark) {
                        (0..m)
                            .find(|&v| restrict(g.set, base, m, v) == 0)
                            .expect("injected impossible level")
                    } else {
                        mark
                    },
                )
            }
        };
        if reply_token != token {
            return ResultOfPoll::Rejected;
        }
        match ask {
            Ask::Epoch => {
                if data
                    .checked_sub(base)
                    .is_some_and(|d| d <= MAX && s & bit(d) != 0)
                {
                    return ResultOfPoll::Ready(goal.action(data));
                }
                return ResultOfPoll::Rejected;
            }
            Ask::Mark(m) => {
                ports &= !(1 << (m - 2));
                s = restrict(s, base, m, data);
                if s == 0 {
                    return ResultOfPoll::Rejected;
                }
            }
            _ => unreachable!(),
        }
    }
}
// A contiguous append-only log is assumed available. Applying the range and storing the new
// watermark must be atomic in a real receiver. Reading payloads is not a clock observation.
fn catch_up(last: &mut u32, current: u32) -> Option<RangeInclusive<u32>> {
    if current <= *last {
        return None;
    }
    let start = *last + 1;
    *last = current;
    Some(start..=current)
}
// At a known unit home, a nonzero discrepancy identifies one orbit level. A compatible
// renewal has zero discrepancy at *every* beat; it cannot be decoded as home.
fn discrepancy(set: Set, base: u32, pair: (i64, i64)) -> Set {
    if pair == (0, 0) {
        return set;
    }
    super::UNITS
        .iter()
        .position(|&x| x == pair)
        .map_or(0, |v| restrict(set, base, 6, v as u32))
}
fn cases() -> impl Iterator<Item = Gap> {
    use Fault::*;
    let cases = [
        (bit(1), BOTH | EPOCH, None),
        (0b111110, BOTH | EPOCH, None),
        (bit(1) | bit(7), BOTH | EPOCH, None),
        (bit(12) - 1, BOTH | EPOCH, None),
        (bit(0) | bit(6), EPOCH, None),
        (discrepancy(bit(2) | bit(3), 6, (0, 0)), 0, None),
        (bit(1) | bit(2), BOTH | EPOCH, MissingMark),
        (bit(1) | bit(2), BOTH | EPOCH, OldToken),
        (bit(1) | bit(3), BOTH | EPOCH, BadMark),
        (bit(1) | bit(7), EPOCH, OldSequence),
    ];
    cases.into_iter().flat_map(|(set, ports, fault)| {
        possible(set).map(move |elapsed| Gap {
            set,
            elapsed,
            ports,
            fault,
        })
    })
}
fn trial(policy: Policy, goal: Service, rim: &[[u32; 2]; 6]) -> Ledger {
    let mut l = Ledger::default();
    for g in cases() {
        for base in 6..12 {
            let token = 9;
            let outcome = poll(policy, goal, base, token, g, rim, &mut l);
            match outcome {
                ResultOfPoll::Missing | ResultOfPoll::Wait => l.delayed += 1,
                ResultOfPoll::Rejected => l.rejected += 1,
                ResultOfPoll::Ready(a) => {
                    l.ready += 1;
                    if a != goal.action(base + g.elapsed) {
                        l.wrong += 1
                    } else if goal == Service::Log {
                        let mut last = base;
                        if catch_up(&mut last, a).is_none() {
                            l.duplicates += 1
                        }
                    }
                }
            }
        }
    }
    l
}
pub(super) fn run() {
    super::check_clock_marks();
    let rim = rim_marks();
    println!(
        "Injected checkpoint gaps, six starting phases. Mark=1, sequence=3, unresolved wait=4. Rejected/missing replies are counted; polls are independent, not population rates."
    );
    for goal in [Service::Phase, Service::Log] {
        let expected = trial(Policy::Counter, goal, &rim);
        for p in [Policy::Rim, Policy::Counter, Policy::Always, Policy::Never] {
            let l = trial(p, goal, &rim);
            if matches!(p, Policy::Rim) {
                assert_eq!(l, expected)
            }
            if !matches!(p, Policy::Never) {
                assert_eq!(l.wrong, 0, "wrong accepts invalidate a recovery policy");
            }
            println!(
                "{goal:?} {p:?}: marks={} epochs={} read_bill={} ready={} duplicates={} delayed={} rejected={} wrong_accepts={}",
                l.marks,
                l.epochs,
                l.marks + FULL * l.epochs,
                l.ready,
                l.duplicates,
                l.delayed,
                l.rejected,
                l.wrong
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compatible_long_join_never_reveals_a_beat() {
        let mut hist = [1, 2, 3, 3, 5];
        let set = bit(0) | bit(1) | bit(6);
        for (beat, &unit) in super::super::UNITS.iter().enumerate() {
            let [a, b, c, d, e] = hist;
            let pair = (d - b - a, e - c - b);
            assert_eq!(pair, (0, 0));
            assert_eq!(discrepancy(set, 6, pair), set);
            assert_eq!(discrepancy(set, 6, unit), restrict(set, 6, 6, beat as u32));
            hist = [b, c, d, e, e + a];
        }
    }
    #[test]
    fn surviving_times_agree_with_both_rim_orbits_on_every_bounded_interval() {
        let rim = rim_marks();
        for base in 6..12 {
            for lo in 0..=MAX {
                for hi in lo..=MAX {
                    let set = (lo..=hi).fold(0, |a, d| a | bit(d));
                    for a in 0..2 {
                        for b in 0..3 {
                            let filtered = restrict(restrict(set, base, 2, a), base, 3, b);
                            let actual = (lo..=hi)
                                .filter(|&d| rim[((base + d) % 6) as usize] == [a, b])
                                .fold(0, |m, d| m | bit(d));
                            assert_eq!(filtered, actual);
                            assert_eq!(filtered, restrict(set, base, 6, (3 * a + 4 * b) % 6));
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn same_phase_is_not_permission_to_reapply_a_record() {
        let s = bit(1) | bit(7);
        assert_eq!(plan(s, 6, 7, Service::Phase).2, Ask::Accept(1));
        assert_eq!(plan(s, 6, 7, Service::Log).2, Ask::Epoch);
        assert_eq!(plan(s, 6, BOTH, Service::Log).2, Ask::Wait);
        let mut last = 6;
        assert_eq!(catch_up(&mut last, 13), Some(7..=13));
        assert_eq!(catch_up(&mut last, 13), None);
        assert_eq!(catch_up(&mut last, 7), None);
        assert_eq!(last, 13);
    }
    #[test]
    fn unavailable_stale_and_contradictory_replies_do_not_advance_the_log() {
        let rim = rim_marks();
        for (set, d, fault, expected) in [
            (
                bit(1) | bit(2),
                1,
                Fault::MissingMark,
                ResultOfPoll::Missing,
            ),
            (bit(1) | bit(2), 2, Fault::OldToken, ResultOfPoll::Rejected),
            (bit(1) | bit(3), 1, Fault::BadMark, ResultOfPoll::Rejected),
            (
                bit(1) | bit(7),
                1,
                Fault::OldSequence,
                ResultOfPoll::Rejected,
            ),
        ] {
            assert_eq!(
                poll(
                    Policy::Rim,
                    Service::Log,
                    6,
                    9,
                    Gap {
                        set,
                        elapsed: d,
                        ports: 7,
                        fault
                    },
                    &rim,
                    &mut Ledger::default()
                ),
                expected
            );
        }
    }
}
