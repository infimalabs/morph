//! Can an hour of arrivals pay for choosing the switch date?
use super::super::helios;
use super::{Cursor, DAY, MOVES, Pool, WARM, WIDE, four_hours, look, train};
use crate::{Minute, Price, google_minutes, step, trials::recording};

const HOUR: usize = 60;
const WEEK: usize = 7 * DAY;
const CHECK: i128 = 100 + HOUR as i128; // hundredths of a worker-minute
const SWITCH: i128 = 500;

fn volume(day: &[u64]) -> u64 {
    day[..HOUR].iter().sum()
}

// The seven appointments and, if eligible, the same signal held to midnight.
// These savings are for scoring only; no forecast sees a future price.
fn savings(
    mut live: Pool,
    mut cursor: Cursor,
    jobs: &[u64],
    warm: u64,
    price: u64,
    signal: Option<usize>,
) -> [Price; 8] {
    let keep = cursor.lookback_index();
    let four = four_hours();
    let mut gain = [Price::default(); 8];
    let mut active = Vec::with_capacity(8);
    let mut spare = [0; 2];
    for (t, &count) in jobs.iter().enumerate() {
        let day = t / DAY;
        if t % DAY == HOUR {
            active.push((day, t + DAY, live.clone()));
        } else if t % DAY == 0 && signal.is_some_and(|d| d + 1 == day) {
            active.push((7, t + DAY, live.clone()));
        }
        spare = [keep, four].map(|rule| WIDE[cursor.favoured_for_rule(rule)]);
        let base = step(&mut live, spare[0], warm, cursor.now, count);
        active.retain_mut(|(i, end, pool)| {
            let switched = t < *end;
            let r = spare[usize::from(switched)];
            gain[*i].add(base, step(pool, r, warm, cursor.now, count));
            // A tie on the last switched minute can still split in drain:
            // without another arrival, neither branch chooses a new reserve.
            switched || *pool != live
        });
        cursor.observe_stations(&WIDE, count, warm, price);
    }
    // Each unfinished branch drains under its own last reserve. A branch
    // that rejoined Keep after its return can accrue no further difference.
    for (i, end, mut pool) in active {
        let mut base = live.clone();
        let mut now = cursor.now;
        while base.waiting != 0 || pool.waiting != 0 {
            let drain = |p: &mut Pool, r| {
                if p.waiting == 0 {
                    Minute::default()
                } else {
                    step(p, r, warm, now, 0)
                }
            };
            gain[i].add(
                drain(&mut base, spare[0]),
                drain(&mut pool, spare[usize::from(end >= jobs.len())]),
            );
            now += 1;
        }
    }
    gain
}

#[derive(Default)]
struct Panel {
    watch: i128,
    calendar: i128,
    fees: i128,
    waiting_saved: i128,
    switches: usize,
    early: usize,
    full_days: usize,
    now: i128,
    midnight: i128,
    quiet: i128,
    false_alarms: usize,
}

fn training_range(history: &[u64]) -> std::ops::RangeInclusive<u64> {
    let hours = history.chunks_exact(DAY).map(volume);
    hours.clone().min().unwrap()..=hours.max().unwrap()
}

fn alarm(range: &std::ops::RangeInclusive<u64>, jobs: &[u64]) -> (Option<usize>, i128) {
    let day = jobs
        .chunks_exact(DAY)
        .position(|d| !range.contains(&volume(d)));
    let checks = day.map_or(7, |d| d + 1);
    let fee = (7 + checks as i128) * CHECK + if day.is_some() { SWITCH } else { 0 };
    (day, fee)
}

impl Panel {
    fn add(&mut self, history: &[u64], repeat: &[u64], incoming: &[u64], offset: usize) {
        let range = training_range(history);
        let mut jobs = Vec::with_capacity(WEEK);
        for warm in WARM {
            for price in MOVES {
                let (live, rule) = train(history, warm, price);
                if rule.shadow.lookback_index() == four_hours() {
                    // No eligible switch. Only the training observations cost anything.
                    let training = 7 * CHECK;
                    self.watch -= 7 * training;
                    self.fees += 7 * training;
                    self.quiet -= training;
                    continue;
                }
                let mut appointments = [0; 7];
                jobs.clear();
                jobs.extend_from_slice(incoming);
                let mut before = 0;
                for day in 0..=7 {
                    let cut = (day * DAY + offset).min(WEEK);
                    jobs[before..cut].copy_from_slice(&repeat[before..cut]);
                    before = cut;
                    let (signal, fee) = alarm(&range, &jobs);
                    if day == 7 && signal.is_none() {
                        self.quiet -= fee;
                        continue;
                    }
                    let gains = savings(
                        live.clone(),
                        rule.shadow.clone(),
                        &jobs,
                        warm,
                        price,
                        signal,
                    );
                    let gross = |i: usize| 100 * gains[i].at(price);
                    let net = signal.map_or(0, gross) - fee;
                    if day == 7 {
                        self.quiet += net;
                        self.false_alarms += 1;
                        continue;
                    }
                    for (i, sum) in appointments.iter_mut().enumerate() {
                        *sum += gross(i) - SWITCH;
                    }
                    self.watch += net;
                    self.fees += fee;
                    let Some(d) = signal else { continue };
                    self.switches += 1;
                    self.early += usize::from(d * DAY + HOUR <= cut);
                    self.waiting_saved += gains[d].waited;
                    if d < 6 {
                        self.full_days += 1;
                        self.now += net;
                        self.midnight += gross(7) - fee;
                    }
                }
                // One date per setting across all seven hidden cuts, or abstain.
                self.calendar += appointments.into_iter().max().unwrap().max(0);
            }
        }
    }
}

#[test]
fn matching_pools_can_drain_under_different_reserves() {
    // Keep ranks the last minute. The idle cut and rehire make one spare
    // cheaper over four hours, but the penultimate minute alone is a tie.
    let mut jobs = vec![0; WEEK];
    jobs[WEEK - 6..].copy_from_slice(&[2, 0, 0, 2, 1, 3]);
    let cursor = Cursor::with_stations(0, WIDE.len());
    let delayed = savings(Pool::default(), cursor, &jobs, 0, 4, Some(5))[7];
    // Two ready, two waiting at closing. Zero spare cuts to one, then
    // serves the last job a minute later; one spare clears both at once.
    assert_eq!((delayed.paid, delayed.waited, delayed.moved), (0, 1, 1));
}

#[test]
#[ignore = "requires the prepared Google and Helios recordings"]
fn waiting_for_midnight_spends_most_of_the_day_five_gain() {
    let google = google_minutes().unwrap();
    let mut jobs = helios().unwrap();
    let cut = 4 * DAY;
    jobs[..cut].copy_from_slice(&google[..cut]);
    let range = training_range(&google);
    assert_eq!(range, 640..=1021);
    assert_eq!(volume(&jobs[cut..]), 25);
    let (signal, fee) = alarm(&range, &jobs);
    assert_eq!((signal, fee), (Some(4), 2_420));
    let (live, rule) = train(&google, 10, 16);
    assert_eq!(look(rule.shadow.lookback_index()), DAY);
    let gain = savings(live, rule.shadow, &jobs, 10, 16, signal);
    let g = gain[4];
    assert_eq!((g.paid, g.waited, g.moved), (19_832, -486, -70));
    assert_eq!(100 * g.at(16) - fee, 1_820_180);
    assert_eq!(100 * gain[7].at(16) - fee, 43_980);
}

#[test]
#[ignore = "requires the prepared Google and Helios recordings"]
fn an_earlier_deadline_can_pay_for_watching() {
    let (google, earth) = (google_minutes().unwrap(), helios().unwrap());
    let mut exact = Panel::default();
    let mut shifted = Panel::default();
    let mut noon = Panel::default();
    for (from, to, watch, calendar, wait) in [
        (&google, &earth, 43_894_560, 11_451_100, -9_839),
        (&earth, &google, 10_988_740, 12_309_200, 57_716),
    ] {
        let prior = (exact.watch, exact.calendar, exact.waiting_saved);
        exact.add(from, from, to, 0);
        assert_eq!(exact.watch - prior.0, watch);
        assert_eq!(exact.calendar - prior.1, calendar);
        assert_eq!(exact.waiting_saved - prior.2, wait);
        let mut rotated = from.clone();
        rotated.rotate_left(HOUR);
        shifted.add(from, &rotated, to, 0);
        noon.add(from, from, to, DAY / 2);
    }
    assert_eq!((exact.switches, exact.early, exact.fees), (115, 0, 415_100));
    assert_eq!(
        (exact.full_days, exact.now, exact.midnight),
        (110, 47_928_920, 8_582_220)
    );
    assert_eq!((exact.false_alarms, exact.quiet), (0, -59_360));
    assert_eq!(
        (shifted.early, shifted.false_alarms, shifted.quiet),
        (85, 21, -835_160)
    );
    assert_eq!((shifted.watch, shifted.calendar), (35_241_360, 23_797_100));
    assert_eq!((noon.watch, noon.calendar), (23_944_160, 24_337_400));
}

#[test]
#[ignore = "requires the prepared Google and NASA recordings"]
fn ordinary_variation_can_spend_the_switch_before_the_change() {
    let google = google_minutes().unwrap();
    let mut nasa = Panel::default();
    let load = |path| recording::counts(path).unwrap();
    let [j, k] = recording::JULY.map(load);
    let [a, b, c] = recording::AUGUST.map(load);
    for (train, next) in [(&j, &k), (&a, &b), (&b, &c)] {
        nasa.add(train, next, &google, 0);
    }
    assert_eq!((nasa.watch, nasa.calendar), (4_452_400, 29_291_300));
    assert_eq!((nasa.early, nasa.waiting_saved), (140, -290_463));
}
