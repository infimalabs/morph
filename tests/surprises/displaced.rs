//! Joint extremes beside the same receipts read a few minutes out of step.
//! Each port's receipts are issued once from its own words. A shift moves
//! settled receipts, never words before a refit, so every port keeps its
//! original errors. A retrospective control: not a null distribution, a
//! clock or a cause. On the recorded Google week the same-minute count of
//! four extreme classes sits inside the displaced counts and clears them on
//! no day; hourly coordinated impulses clear them on every day.
use super::{WINDOW, port, week};
use morph::experimental::stream::{Band, Surprise};

fn nasa() -> Vec<i64> {
    let mut minutes = Vec::with_capacity(14 * week::DAY);
    for name in ["01-07.tsv", "08-14.tsv"] {
        let path = format!("target/replay/nasa/nasa-july/{name}");
        let counts =
            std::fs::read_to_string(week::checkout_root().join(&path)).unwrap_or_else(|error| {
                panic!("{path}: {error}; see the cache setup in tests/surprises.rs")
            });
        let start = minutes.len();
        minutes.extend(counts.lines().enumerate().map(|(index, line)| {
            line.parse::<u64>()
                .ok()
                .and_then(|count| i64::try_from(count).ok())
                .unwrap_or_else(|| panic!("{path}: line {} must be a nonnegative i64", index + 1))
        }));
        assert_eq!(
            minutes.len() - start,
            7 * week::DAY,
            "{path}: expected seven complete days"
        );
    }
    minutes
}

/// NASA's minute 0 is Saturday 1 July 1995 at 00:00, UTC−4. Google's is
/// Sunday 1 May 2011 at 21:00 EDT, the same offset: start NASA there too.
const SUNDAY_NINE_PM: usize = week::DAY + 21 * 60;
/// The longest displacement, a rung of the ladder.
const LONGEST: usize = 49;

/// Same time, then earlier and later by each distinct Padovan rung
/// 1, 2, 3, 4, 5, 7, 9, …; each later rung sums the rungs two and three below.
fn offsets() -> Vec<isize> {
    let mut offsets = vec![0, -1, 1];
    let (mut a, mut b, mut c) = (2, 3, 4);
    while a <= LONGEST as isize {
        offsets.extend([-a, a]);
        (a, b, c) = (b, c, a + b);
    }
    offsets
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Receipt {
    Missing,
    /// No forecast was issued, or fewer than a full window ranks it.
    Unscored,
    Ranked(Surprise),
}

/// One port's receipts. A missing word restarts the port: no forecast
/// spans a gap and nothing is filled in.
fn receipts(words: impl Iterator<Item = Option<i64>>) -> Vec<Receipt> {
    let mut ranked = port();
    words
        .map(|word| match word {
            None => {
                ranked = port();
                Receipt::Missing
            }
            Some(word) => match ranked.push(word) {
                Some(s) if s.history == WINDOW => Receipt::Ranked(s),
                _ => Receipt::Unscored,
            },
        })
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Tally {
    /// Anchors compared.
    read: usize,
    /// Anchors where every port is extreme.
    joint: usize,
    /// Of those, the ones whose departures all share a sign.
    one_sign: usize,
    /// Of those, the ones where some rank interval includes ties.
    tied: usize,
    first: Option<usize>,
}

struct Comparison {
    /// Anchors lost at the two ends, to a missing word, or to an unscored
    /// receipt at any offset. Every offset reads all the others.
    ends: usize,
    missing: usize,
    unscored: usize,
    /// Same time, then earlier and later by each rung.
    offsets: Vec<isize>,
    /// Per offset, a tally for each day of anchors.
    days: Vec<Vec<Tally>>,
}

impl Comparison {
    fn total(&self, offset: usize) -> Tally {
        let mut total = Tally::default();
        for day in &self.days[offset] {
            total.read += day.read;
            total.joint += day.joint;
            total.one_sign += day.one_sign;
            total.tied += day.tied;
            total.first = total.first.or(day.first);
        }
        total
    }
}

/// Pair port `moved` at `t + d` with every other port at `t`. An anchor `t`
/// is read only if every port is scored at every `t + d`, so all controls,
/// whichever port moves, read the same anchors; nothing wraps.
fn compare(ports: &[Vec<Receipt>], moved: usize) -> Comparison {
    let len = ports[0].len();
    let offsets = offsets();
    let reach = offsets[offsets.len() - 1].unsigned_abs();
    let mut result = Comparison {
        ends: 2 * reach,
        missing: 0,
        unscored: 0,
        days: vec![vec![Tally::default(); len.div_ceil(week::DAY)]; offsets.len()],
        offsets,
    };
    let at = |q: usize, t: usize, d: isize| match q == moved {
        true => ports[q][t.checked_add_signed(d).unwrap()],
        false => ports[q][t],
    };
    for t in reach..len - reach {
        let involved = ports.iter().flat_map(|port| {
            result
                .offsets
                .iter()
                .map(move |&d| port[t.checked_add_signed(d).unwrap()])
        });
        let receipts: Vec<Receipt> = involved.collect();
        if receipts.contains(&Receipt::Missing) {
            result.missing += 1;
            continue;
        }
        if receipts.contains(&Receipt::Unscored) {
            result.unscored += 1;
            continue;
        }
        for (&d, days) in result.offsets.iter().zip(&mut result.days) {
            let row = (0..ports.len()).map(|q| match at(q, t, d) {
                Receipt::Ranked(s) => s,
                _ => unreachable!("checked above"),
            });
            let row: Vec<Surprise> = row.collect();
            let tally = &mut days[t / week::DAY];
            tally.read += 1;
            if row.iter().all(|s| s.band() == Band::Extreme) {
                let sign = row[0].difference.signum();
                tally.joint += 1;
                tally.one_sign += usize::from(row.iter().all(|s| s.difference.signum() == sign));
                tally.tied += usize::from(row.iter().any(|s| s.equal > 0));
                tally.first.get_or_insert(t);
            }
        }
    }
    let read = result.days[0].iter().map(|day| day.read).sum::<usize>();
    assert_eq!(read + result.ends + result.missing + result.unscored, len);
    for days in &result.days {
        assert!(
            days.iter()
                .zip(&result.days[0])
                .all(|(a, b)| a.read == b.read)
        );
    }
    result
}

/// Days whose same-time count exceeds every displaced count, whichever
/// port is moved. All comparisons must read the same anchors.
fn surviving(comparisons: &[Comparison]) -> Vec<bool> {
    let same = &comparisons[0].days[0];
    assert!(comparisons.iter().all(|c| c.days[0] == *same));
    (0..same.len())
        .map(|day| {
            let displaced = comparisons
                .iter()
                .flat_map(|c| c.days[1..].iter().map(move |days| days[day].joint));
            displaced.max().is_none_or(|most| same[day].joint > most)
        })
        .collect()
}

struct Summary {
    /// The first tick where every port is extreme, compared or not.
    first: Option<usize>,
    same: Tally,
    /// Least and most joint anchors at any displaced offset of any port.
    displaced: (usize, usize),
    days: Vec<bool>,
}

fn extreme(r: Receipt) -> bool {
    matches!(r, Receipt::Ranked(s) if s.band() == Band::Extreme)
}

fn report(name: &str, ports: &[Vec<Receipt>]) -> Summary {
    let comparisons: Vec<Comparison> = (0..ports.len()).map(|q| compare(ports, q)).collect();
    let c = &comparisons[0];
    let joints = comparisons
        .iter()
        .flat_map(|c| (1..c.offsets.len()).map(|i| c.total(i).joint));
    let summary = Summary {
        first: (0..ports[0].len()).find(|&t| ports.iter().all(|p| extreme(p[t]))),
        same: c.total(0),
        displaced: (joints.clone().min().unwrap(), joints.max().unwrap()),
        days: surviving(&comparisons),
    };
    let same = &summary.same;
    println!(
        "{name}: first joint at {:?}; {} anchors at every offset ({} at the ends, \
         {} missing, {} unscored); same time {} joint, {} one sign, {} tied, first at {:?}; \
         displaced {:?}; days surviving {:?}",
        summary.first,
        same.read,
        c.ends,
        c.missing,
        c.unscored,
        same.joint,
        same.one_sign,
        same.tied,
        same.first,
        summary.displaced,
        summary.days,
    );
    summary
}

/// Offsets at which the anchor is a joint extreme, moving each port.
fn joint_offsets(ports: &[Vec<Receipt>], anchor: usize) -> Vec<Vec<isize>> {
    (0..ports.len())
        .map(|moved| {
            let mut offsets = offsets();
            offsets.retain(|&d| {
                extreme(ports[moved][anchor.checked_add_signed(d).unwrap()])
                    && (0..ports.len()).all(|q| q == moved || extreme(ports[q][anchor]))
            });
            offsets
        })
        .collect()
}

fn google(minutes: &[[u64; 4]], impulse: impl Fn(usize) -> bool) -> Vec<Vec<Receipt>> {
    (0..4)
        .map(|class| {
            let words = minutes.iter().enumerate().map(|(t, jobs)| {
                Some(i64::try_from(jobs[class]).unwrap() + 1000 * i64::from(impulse(t)))
            });
            receipts(words)
        })
        .collect()
}

#[test]
#[ignore = "requires the trace and NASA caches; see setup in tests/surprises.rs"]
fn recorded_cluster_minutes_beside_displaced_classes() {
    let nasa = nasa();
    let minutes: Vec<_> = week::minutes().collect();
    let inside = |s: &Summary| (s.displaced.0..=s.displaced.1).contains(&s.same.joint);
    let recorded = report("Google classes", &google(&minutes, |_| false));
    assert_eq!((recorded.same.joint, recorded.first), (24, Some(692)));
    assert_eq!(recorded.same.first, recorded.first);
    assert!(inside(&recorded));
    assert_eq!(recorded.days, [false; 7]);

    // One coordinated impulse in all four classes on the fourth day. It
    // stays a same-time event while the aggregate cannot tell it apart.
    let single = google(&minutes, |t| t == 5000);
    let once = report("one impulse", &single);
    assert!(once.same.joint > recorded.same.joint && inside(&once));
    assert_eq!(once.days, [false; 7]);
    let paired = joint_offsets(&single, 5000);
    println!("  impulse joint at offsets {paired:?}, moving each class");
    assert!(paired.iter().all(|offsets| offsets[0] == 0));
    // The quietest class stays extreme for five minutes after the impulse.
    assert_eq!(paired[3], [0, 1, 2, 3, 4, 5]);

    // The same impulse every hour clears every displaced control each day.
    let hourly = report("hourly impulses", &google(&minutes, |t| t % 60 == 40));
    assert!(hourly.same.joint > hourly.displaced.1);
    assert_eq!(hourly.days, [true; 7]);

    let total: Vec<i64> = minutes
        .iter()
        .map(|m| m.iter().sum::<u64>() as i64)
        .collect();
    let nasa = &nasa[SUNDAY_NINE_PM..SUNDAY_NINE_PM + total.len()];
    let unrelated = [
        receipts(nasa.iter().copied().map(Some)),
        receipts(total.iter().copied().map(Some)),
    ];
    // Unrelated ports on the same clock: one day of seven clears all 52
    // displaced controls, so a single surviving day is not a finding.
    let unrelated = report("NASA and Google total", &unrelated);
    assert!(inside(&unrelated));
    assert_eq!(
        unrelated.days,
        [false, false, false, false, false, false, true]
    );
}

#[test]
fn gaps_and_ends_remove_the_same_anchors_from_every_offset() {
    // Two quiet ports with coordinated impulses: one inside each end band,
    // one in the interior and one just after port 1 restarts from a gap.
    let len = 400;
    let impulses = [10, 200, 300, len - 10];
    let words = |gap: usize| {
        (0..len).map(move |t| (t != gap).then(|| 5 + 1000 * i64::from(impulses.contains(&t))))
    };
    let ports = [receipts(words(120)), receipts(words(290))];
    // The restarted port issues nothing rankable for a window and a tick;
    // nothing is filled in, so the impulse at 300 is never compared.
    assert!(ports[1][291..324].iter().all(|r| *r == Receipt::Unscored));
    assert!(matches!(ports[1][324], Receipt::Ranked(_)));
    assert!(extreme(ports[0][300]));
    let first = |moved| {
        let c = compare(&ports, moved);
        // Each gap removes one anchor per offset, from every control.
        assert_eq!(c.missing, 2 * c.offsets.len());
        c.total(0).first
    };
    // Every control reaches 49 ticks back into port 0's restart, so the
    // impulse at 200 is not compared, only its echo. It stays the first event.
    assert_eq!([first(0), first(1)], [Some(203); 2]);
    assert_eq!(report("quiet ports", &ports).first, Some(200));
}
