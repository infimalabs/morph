//! Which other ports help predict the next word? No roles reach the fit.
use std::io::BufRead;

mod attention;
mod growing;
mod history;
mod online;
mod residual;
mod validation;

const REACH: usize = 8;

#[derive(Clone, Copy, Debug)]
enum Rule {
    Copy,
    Change { slope: f64, offset: f64 },
    Step { gain: f64, level: f64, offset: f64 },
}

#[derive(Clone, Copy, Debug)]
struct Forecast {
    source: usize,
    delay: usize,
    rule: Rule,
}

impl Forecast {
    // Only earlier rows are passed here. A missing frame breaks the history.
    fn issue<const N: usize>(&self, past: &[Option<[f64; N]>], target: usize) -> Option<f64> {
        // All competitors get the same clock and warm-up, even delay one.
        let recent = &past[past.len().checked_sub(REACH)?..];
        if recent.iter().any(Option::is_none) {
            return None;
        }
        self.adjust(recent, recent[REACH - 1]?[target])
    }

    // The reference level can itself be a frozen forecast.
    fn adjust<const N: usize>(&self, recent: &[Option<[f64; N]>], last: f64) -> Option<f64> {
        let start = REACH - self.delay;
        let x = recent[start]?[self.source];
        Some(match self.rule {
            Rule::Copy => x,
            Rule::Change { slope, offset } => last + (slope * x + offset),
            Rule::Step {
                gain,
                level,
                offset,
            } => {
                let step = x - recent[start - 1]?[self.source];
                last + (gain * step + level * x + offset)
            }
        })
    }
}

#[derive(Default, Debug)]
struct Loss {
    missing: usize,
    withheld: usize,
    scored: usize,
    absolute: f64,
}

fn receipts<const N: usize>(
    rows: &[Option<[f64; N]>],
    target: usize,
    model: Forecast,
) -> impl Iterator<Item = (Option<f64>, Option<f64>)> {
    rows.iter().enumerate().map(move |(i, row)| {
        let forecast = model.issue(&rows[..i], target);
        (forecast, row.map(|r| r[target]))
    })
}

fn score<const N: usize>(rows: &[Option<[f64; N]>], target: usize, model: Forecast) -> Loss {
    assess(receipts(rows, target, model))
}

impl Loss {
    fn settle(&mut self, prediction: Option<f64>, observed: Option<f64>) {
        match (prediction, observed) {
            (_, None) => self.missing += 1,
            (None, _) => self.withheld += 1,
            (Some(p), Some(y)) => {
                self.scored += 1;
                self.absolute += (p - y).abs();
            }
        }
    }
}

fn assess(issued: impl Iterator<Item = (Option<f64>, Option<f64>)>) -> Loss {
    let mut loss = Loss::default();
    for (prediction, observed) in issued {
        loss.settle(prediction, observed);
    }
    loss
}

// Fit only on a complete prefix. For each port and delay compare copying
// its level with predicting the target's change from that level. Compare
// all candidates on the same ticks, including persistence (own delay 1).
fn candidates<const N: usize>(train: &[[f64; N]], target: usize) -> Vec<(f64, Forecast)> {
    level_fits(train, target, None)
}

// With frozen issues, fit only the error left on their complete receipts.
fn level_fits<const N: usize>(
    train: &[[f64; N]],
    target: usize,
    issues: Option<&[f64]>,
) -> Vec<(f64, Forecast)> {
    let mut fits = Vec::new();
    for source in 0..N {
        for delay in 1..=REACH {
            let pairs = || {
                (REACH..train.len()).map(|i| {
                    (
                        train[i - delay][source],
                        issues.map_or_else(|| train[i - 1][target], |p| p[i - REACH]),
                        train[i][target],
                    )
                })
            };
            let (mut x_mean, mut d_mean, mut xx, mut xd, mut copy) = (0., 0., 0., 0., 0.);
            for (k, (x, last, y)) in pairs().enumerate() {
                let dx = x - x_mean;
                let d = y - last;
                x_mean += dx / (k + 1) as f64;
                d_mean += (d - d_mean) / (k + 1) as f64;
                xx += dx * (x - x_mean);
                xd += dx * (d - d_mean);
                if issues.is_none() {
                    copy += (y - x).abs();
                }
            }
            let mut add = |cost, rule| {
                fits.push((
                    cost,
                    Forecast {
                        source,
                        delay,
                        rule,
                    },
                ));
            };
            if issues.is_none() {
                add(copy, Rule::Copy);
            }
            if xx > 0. || issues.is_some() {
                // A constant correction input only reproduces the mean error.
                let slope = if xx > 0. { xd / xx } else { 0. };
                let offset = d_mean - slope * x_mean;
                let cost = pairs()
                    .map(|(x, last, y)| (y - (last + (slope * x + offset))).abs())
                    .sum();
                add(cost, Rule::Change { slope, offset });
            }
        }
    }
    sort_fits(&mut fits, target);
    fits
}

fn sort_fits(fits: &mut [(f64, Forecast)], target: usize) {
    fits.sort_by(|(a, f), (b, g)| {
        a.total_cmp(b)
            .then_with(|| (f.source != target, f.delay).cmp(&(g.source != target, g.delay)))
    });
}

// Both directions are for alignment on past data only. A periodic port
// can have several matching offsets. Never choose one as a clock origin.
fn copies<const N: usize>(rows: &[[f64; N]], target: usize, source: usize) -> Vec<isize> {
    (-(REACH as isize)..=REACH as isize)
        .filter(|&lag| {
            (REACH..rows.len() - REACH)
                .all(|i| rows[i][target] == rows[i.checked_add_signed(-lag).unwrap()][source])
        })
        .collect()
}

fn replay<const N: usize>(train: &[[f64; N]], test: &[Option<[f64; N]>]) -> [Loss; N] {
    assert!(train.len() > 2 * REACH);
    std::array::from_fn(|target| {
        let fits = candidates(train, target);
        let report = |label: &str, allowed: &dyn Fn(usize) -> bool| {
            let mut eligible = fits.iter().filter(|(_, model)| allowed(model.source));
            let &(best, model) = eligible.next().unwrap();
            let ties = 1 + eligible.take_while(|(cost, _)| *cost == best).count();
            let loss = score(test, target, model);
            println!("{target} {label}: {model:?} ties={ties} {loss:?}");
            loss
        };
        report("alone", &|s| s == target);
        for other in 0..N {
            if other != target {
                let offsets = copies(train, target, other);
                println!("{target} vs {other}: exact offsets {offsets:?}");
                report(&format!("add {other}"), &|s| s == target || s == other);
                report(&format!("drop {other}"), &|s| s != other);
            }
        }
        report("all", &|_| true)
    })
}

#[test]
fn anonymous_ports() {
    // Two machines expose the same delayed signal, its duplicate, silence
    // and unrelated activity. Only one machine also has its precursor on
    // the new port. In the other that port runs on an independent clock.
    let word = |i: u64| (morph::turn::golden(i.wrapping_mul(i)) >> 40) as f64;
    let frame = |i: u64| {
        let y = word(i);
        [y, 0., word(i + 500), y, word(i + 3)]
    };
    let train: Vec<_> = (0..128).map(frame).collect();
    let mut test: Vec<_> = (128..224).map(frame).map(Some).collect();
    assert_eq!(copies(&train, 0, 3), [0]);
    assert_eq!(copies(&train, 0, 4), [3]);
    assert_eq!(copies(&train, 4, 0), [-3]);
    let periodic: Vec<_> = (0..64).map(|i| [(i % 6) as f64; 2]).collect();
    assert_eq!(copies(&periodic, 0, 1), [-6, 0, 6]);
    let clean = replay(&train, &test);
    assert_eq!((clean[0].absolute, clean[0].scored), (0., 88));
    assert!(clean[4].absolute > 0.);
    let fits = candidates(&train, 0);
    let model = fits[0].1;
    let without = fits.iter().find(|(_, f)| f.source != 4).unwrap().1;
    let alone = fits.iter().find(|(_, f)| f.source == 0).unwrap().1;
    assert!(score(&test, 0, without).absolute > 0.);
    assert!(score(&test, 0, alone).absolute > 0.);
    let mut other = test.clone();
    for (i, row) in other.iter_mut().flatten().enumerate() {
        row[4] = word(1000 + i as u64);
    }
    for (a, b) in test.iter().flatten().zip(other.iter().flatten()) {
        assert_eq!(a[..4], b[..4]);
    }
    let alternative = score(&other, 0, model);
    assert_eq!(alternative.scored, 88);
    assert!(alternative.absolute > 0.);
    test[24..31].fill(None);
    for row in test[64..].iter_mut().flatten() {
        row[4] = 0.;
    }
    let broken = replay(&train, &test);
    assert_eq!(
        (broken[0].missing, broken[0].withheld, broken[0].scored),
        (7, 16, 73)
    );
    assert!(broken[0].absolute > 0.);
    assert_eq!(score(&test[..64], 0, model).absolute, 0.);
    println!("alternative: {alternative:?}");
}

fn rennes_rows() -> Vec<[f64; 3]> {
    super::rennes::recording()
        .into_iter()
        .map(|row| row.map(|x| x as f64))
        .collect()
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn anonymous_rennes() {
    let rows = rennes_rows();
    let test: Vec<_> = rows[2500..].iter().copied().map(Some).collect();
    replay(&rows[..2500], &test);
}

// UCI Occupancy: two February 2015 files in sequence. Do not pass the
// derived humidity ratio, the outcome, the row number or time to the fit.
fn office(lines: &mut impl Iterator<Item = String>, count: usize) -> Vec<[f64; 4]> {
    assert_eq!(
        lines.next().expect("office input changed: missing header"),
        r#""date","Temperature","Humidity","Light","CO2","HumidityRatio","Occupancy""#,
        "office input changed: unexpected header"
    );
    let mut previous = None;
    (1..=count)
        .map(|i| {
            let line = lines.next().expect("office input changed: missing row");
            let mut fields = line.split(',');
            assert_eq!(
                fields.next().unwrap().trim_matches('"').parse::<usize>(),
                Ok(i),
                "office input changed: wrong row number"
            );
            let stamp = fields.next().unwrap().trim_matches('"');
            let time = stamp.strip_prefix("2015-02-").unwrap();
            let mut parts = time.split([' ', ':']).map(|s| s.parse::<i32>().unwrap());
            let [day, h, m, s] = std::array::from_fn(|_| parts.next().unwrap());
            let now = ((day * 24 + h) * 60 + m) * 60 + s;
            if let Some(last) = previous {
                assert!((59..=61).contains(&(now - last)));
            }
            previous = Some(now);
            std::array::from_fn(|_| fields.next().unwrap().parse().unwrap())
        })
        .collect()
}

#[derive(Debug, Default, PartialEq)]
struct Changes {
    first_difference: Option<usize>,
    // Level, change; absolute error of persistence, own fit, all ports.
    counts: [usize; 2],
    errors: [[f64; 3]; 2],
}

fn changes<const N: usize>(
    train: &[[f64; N]],
    test: &[Option<[f64; N]>],
    target: usize,
) -> Changes {
    let fits = candidates(train, target);
    let all = fits[0].1;
    let own = fits.iter().find(|(_, f)| f.source == target).unwrap().1;
    let mut result = Changes::default();
    for (i, (forecast, observed)) in receipts(test, target, all).enumerate().skip(REACH) {
        // These recordings have no gaps within either file. The previous
        // reading is shared by all three forecasts and by the actual change.
        let last = test[i - 1].unwrap()[target];
        let actual = observed.unwrap() - last;
        let by_self = own.issue(&test[..i], target).unwrap() - last;
        let by_all = forecast.unwrap() - last;
        if by_all != by_self {
            result.first_difference.get_or_insert(i + 1);
        }
        let group = usize::from(actual != 0.);
        result.counts[group] += 1;
        for (error, proposed) in result.errors[group].iter_mut().zip([0., by_self, by_all]) {
            *error += (actual - proposed).abs();
        }
    }
    assert_eq!(result.counts.iter().sum::<usize>() + REACH, test.len());
    println!("target {target}, withheld {REACH}, {all:?}: {result:?}");
    result
}

fn office_controls(train: &[[f64; 4]], test: &[Option<[f64; 4]>]) {
    println!("original");
    let observed: [_; 4] = std::array::from_fn(|i| changes(train, test, i));
    let order = [2, 0, 3, 1];
    let permute = |row: [f64; 4]| order.map(|i| row[i]);
    let training: Vec<_> = train.iter().copied().map(permute).collect();
    let mut trial: Vec<_> = test.iter().map(|r| r.map(permute)).collect();
    println!("permuted");
    for (i, original) in order.into_iter().enumerate() {
        assert_eq!(changes(&training, &trial, i), observed[original]);
    }

    // Add copies of a varying port. Trim the first three ticks separately
    // in each file: a delayed reading must never bridge the recording gap.
    let augment = |now: [f64; 4], earlier: [f64; 4]| {
        let [a, b, c, d] = now;
        [a, b, c, d, d, earlier[3]]
    };
    let extra: Vec<_> = train.windows(4).map(|w| augment(w[3], w[0])).collect();
    let later: Vec<_> = test
        .windows(4)
        .map(|w| Some(augment(w[3].unwrap(), w[0].unwrap())))
        .collect();
    assert_eq!(copies(&extra, 4, 3), [0]);
    assert_eq!(copies(&extra, 5, 3), [3]);
    println!("duplicate and shifted");
    assert_eq!(changes(&extra, &later, 3), changes(&extra, &later, 4));
    let shifted = changes(&extra, &later, 5);
    assert!(shifted.errors[1][1] > 0.);
    assert_eq!(shifted.errors[1][2], 0.);
    // A flat stretch matches every offset, not evidence for a copy.
    let flat = train
        .windows(3 * REACH)
        .find(|w| w.iter().all(|row| row[2] == w[0][2]))
        .unwrap();
    assert_eq!(copies(flat, 2, 2).len(), 2 * REACH + 1);
    assert_eq!(copies(train, 2, 2), [0]);

    // Keep simultaneous values together, scramble only the later file.
    // The fit and its choice have not seen this control.
    let mut state = 1_u32;
    for end in (1..trial.len()).rev() {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let index = (u64::from(state) * (end + 1) as u64) >> 32;
        trial.swap(end, index as usize);
    }
    println!("same permutation, shuffled time");
    for i in 0..order.len() {
        changes(&training, &trial, i);
    }
}

fn office_rows() -> (Vec<[f64; 4]>, Vec<[f64; 4]>) {
    let mut lines = std::io::stdin().lock().lines().map(Result::unwrap);
    let train = office(&mut lines, 8143);
    let test = office(&mut lines, 9752);
    assert!(lines.next().is_none(), "office input changed: extra rows");
    (train, test)
}

#[test]
#[ignore = "pipe verified datatraining.txt then datatest2.txt on stdin"]
fn anonymous_office() {
    let (train, test) = office_rows();
    let test: Vec<_> = test.into_iter().map(Some).collect();
    replay(&train, &test);
    office_controls(&train, &test);
}
