//! A noon copy can advise tomorrow's pool. It never supplies tomorrow's workers.
use super::super::helios;
use super::{DAY, MOVES, WARM, WIDE, four_hours, train};
use crate::{google_minutes, step, trials::recording};

const NOON: usize = DAY / 2;
const NAMES: [&str; 4] = ["direct", "test", "test+reserve", "calendar"];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Choice {
    #[default]
    Keep,
    Four,
    Reserve(u64),
}

#[derive(Default, Clone, Copy)]
struct Result {
    choice: Choice,
    saved: i64,
    waiting_saved: i64,
    fee: i64, // hundredths of a worker-minute
}

impl Result {
    fn net(self) -> i64 {
        100 * self.saved - self.fee
    }

    fn against(self, other: Self) -> Self {
        Self {
            saved: self.saved - other.saved,
            waiting_saved: self.waiting_saved - other.waiting_saved,
            fee: self.fee - other.fee,
            choice: self.choice,
        }
    }
}

fn compare(history: &[u64], jobs: &[u64], warm: u64, price: u64) -> ([Result; 4], usize, bool) {
    use Choice::*;
    let (live, rule) = train(history, warm, price);
    let mut cursor = rule.shadow;
    let keep = cursor.lookback_index();
    let four = four_hours();
    let different = keep != four;
    let copy_fee = if different { NOON as i64 } else { 0 };
    // The first pool keeps the incumbent. Each other pool follows its own
    // command for at most one day, then resumes Keep without a state reset.
    let mut pools = std::array::from_fn::<_, 5, _>(|_| live.clone());
    let mut costs = [0i64; 5];
    let mut waiting = [0i64; 5];
    let mut spares = [0; 5];
    let mut result = [Result::default(); 4];
    let mut tomorrow = [Keep; 4];
    let mut fired = false;
    let mut checks = 0;
    for (day, counts) in jobs.chunks_exact(DAY).enumerate() {
        let today = std::mem::take(&mut tomorrow);
        let watch = !fired && day < 6;
        let start = cursor.now;
        let opening = costs[0];
        let mut at_noon = 0;
        let mut nominee = 0;
        let mut probes = None;
        let mut trial = [0i64; 2];
        for (minute, &count) in counts.iter().enumerate() {
            if watch && minute == NOON {
                at_noon = costs[0];
                nominee = WIDE[cursor.cheapest_since(start).0];
                probes = Some((different.then(|| pools[0].clone()), pools[0].clone()));
            }
            let incumbent = WIDE[cursor.favoured_for_rule(keep)];
            let challenger = if different && (probes.is_some() || today.contains(&Four)) {
                WIDE[cursor.favoured_for_rule(four)]
            } else {
                incumbent
            };
            if let Some((window, fixed)) = &mut probes {
                if let Some(pool) = window {
                    trial[0] += step(pool, challenger, warm, cursor.now, count).cost(price) as i64;
                }
                trial[1] += step(fixed, nominee, warm, cursor.now, count).cost(price) as i64;
            }
            spares[0] = incumbent;
            for (dst, choice) in spares[1..].iter_mut().zip(today) {
                *dst = match choice {
                    Keep => incumbent,
                    Four => challenger,
                    Reserve(r) => r,
                };
            }
            for i in 0..5 {
                let m = step(&mut pools[i], spares[i], warm, cursor.now, count);
                costs[i] += m.cost(price) as i64;
                waiting[i] += m.waiting as i64;
            }
            cursor.observe_stations(&WIDE, count, warm, price);
        }
        if !watch {
            continue;
        }
        // Both afternoon probes are already paid for, even on a quiet day.
        checks += 1;
        let afternoon = costs[0] - at_noon;
        let test = if different && trial[0] < afternoon {
            Four
        } else {
            Keep
        };
        let best = if test == Four { trial[0] } else { afternoon };
        let both = if trial[1] < best {
            Reserve(nominee)
        } else {
            test
        };
        if day == 0 {
            result[3].fee = 500 + copy_fee;
            result[3].choice = test;
            tomorrow[3] = test;
        }
        result[0].fee += 100;
        result[1].fee += 100 + copy_fee;
        result[2].fee += 200 + copy_fee + NOON as i64;
        if costs[0] - opening > cursor.cheapest_since(start).1 as i64 + 77 {
            fired = true;
            let direct = if different { Four } else { Keep };
            for (i, choice) in [direct, test, both].into_iter().enumerate() {
                result[i].fee += 500;
                result[i].choice = choice;
                tomorrow[i] = choice;
            }
        }
    }
    for i in 0..5 {
        let mut now = cursor.now;
        while pools[i].waiting != 0 {
            let m = step(&mut pools[i], spares[i], warm, now, 0);
            costs[i] += m.cost(price) as i64;
            waiting[i] += m.waiting as i64;
            now += 1;
        }
    }
    for (i, arm) in result.iter_mut().enumerate() {
        arm.saved = costs[0] - costs[i + 1];
        arm.waiting_saved = waiting[0] - waiting[i + 1];
        if arm.choice == Keep {
            assert_eq!((arm.saved, arm.waiting_saved), (0, 0));
        }
    }
    (result, checks, fired)
}

#[derive(Default, Clone, Copy)]
struct Total {
    gain: Result,
    outcomes: [usize; 3],
}

impl Total {
    fn add(&mut self, case: Result) {
        self.gain.saved += case.saved;
        self.gain.waiting_saved += case.waiting_saved;
        self.gain.fee += case.fee;
        self.outcomes[(1 + case.net().signum()) as usize] += 1;
    }

    fn report(self, pair: &str, arm: &str) {
        let g = self.gain;
        println!(
            "{pair} {arm}: service saved {}, waiting saved {}, fee {:.2}, net {:.2}, loss/tie/win {:?}",
            g.saved,
            g.waiting_saved,
            g.fee as f64 / 100.0,
            g.net() as f64 / 100.0,
            self.outcomes
        );
    }
}

#[test]
#[ignore = "requires the prepared Google, Helios and NASA recordings"]
fn price_the_noon_copies_even_if_no_alarm_arrives() {
    let g = google_minutes().unwrap();
    let h = helios().unwrap();
    let july = recording::JULY.map(|path| recording::counts(path).unwrap());
    let [a, b, c] = recording::AUGUST.map(|path| recording::counts(path).unwrap());
    let mut all = [Total::default(); 4];
    let mut changed = [Total::default(); 2];
    let mut triggers = [Total::default(); 2];
    let (mut checks, mut purchases) = (0, 0);
    for (pair, history, jobs) in [
        ("HG", &h, &g),
        ("GH", &g, &h),
        ("GG", &g, &g),
        ("HH", &h, &h),
        ("July", &july[0], &july[1]),
        ("Aug1", &a, &b),
        ("Aug2", &b, &c),
    ] {
        let mut totals = [Total::default(); 4];
        for warm in WARM {
            for price in MOVES {
                let (runs, n, fired) = compare(history, jobs, warm, price);
                checks += n;
                purchases += usize::from(fired);
                for i in 0..4 {
                    totals[i].add(runs[i]);
                    all[i].add(runs[i]);
                }
                for i in 0..2 {
                    let (from, to) = (runs[i], runs[i + 1]);
                    if from.choice != to.choice {
                        changed[i].add(to.against(from));
                    }
                }
                // Calendar can switch only on day nine. The warning's nth
                // check can switch on day 8+n. Two stays have no switch date.
                let [_, test, _, calendar] = runs;
                let same =
                    test.choice == calendar.choice && (test.choice == Choice::Keep || n == 1);
                let delta = test.against(calendar);
                if same {
                    assert_eq!((delta.saved, delta.waiting_saved), (0, 0));
                }
                triggers[usize::from(!same)].add(delta);
            }
        }
        for (total, arm) in totals.into_iter().zip(NAMES) {
            total.report(pair, arm);
        }
    }
    for (total, arm) in all.into_iter().zip(NAMES) {
        total.report("all", arm);
    }
    changed[0].report("changed only", "test vs direct");
    changed[1].report("changed only", "test+reserve vs test");
    triggers[0].report("same intervention", "test vs calendar");
    triggers[1].report("different intervention", "test vs calendar");
    assert_eq!((checks, purchases), (283, 84));
    assert_eq!(
        all.map(|t| t.gain.net()),
        [1_584_700, 2_907_060, -5_358_700, 2_915_540]
    );
    assert_eq!(all[1].gain.waiting_saved, 12_683);
    assert_eq!(changed.map(|t| t.gain.saved), [15_002, -80_337]);
    assert_eq!(changed.map(|t| t.outcomes.iter().sum::<usize>()), [21, 36]);
    assert_eq!(changed[1].outcomes[2], 5);

    // Reprice only the copies. Direct buys the identical checks and
    // decisions as Test but no copies. Calendar always pays one decision.
    let [direct, test, _, calendar] = all.map(|t| t.gain);
    let cases: usize = all[3].outcomes.iter().sum();
    let extra_fixed = checks as i64 + 5 * (purchases as i64 - cases as i64);
    let extra_minutes = (test.fee - direct.fee) - (calendar.fee - 500 * cases as i64);
    let margin = triggers[1].gain.saved - extra_fixed;
    assert_eq!(
        (cases, extra_fixed, extra_minutes, margin),
        (112, 143, 118_080, 1_096)
    );
    assert_eq!(100 * margin - extra_minutes, test.net() - calendar.net());
    assert_eq!(triggers.map(|t| t.gain.net()).iter().sum::<i64>(), -8_480);
}
