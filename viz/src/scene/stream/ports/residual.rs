//! Freeze the target's model before collecting errors to train a second fit.
use super::{
    Forecast, Loss, REACH, Rule, level_fits, office_rows, receipts, rennes_rows, score,
    validation::extended,
};

mod blend;
mod support;

struct Frozen {
    base: Forecast,
    corrections: [Forecast; 3],
    recommend: bool,
    weight: f64,
}

fn freeze<const N: usize>(prefix: &[[f64; N]], target: usize) -> Frozen {
    let (train, rest) = prefix.split_at(prefix.len() / 2);
    let (fit, check) = rest.split_at(rest.len() / 2);
    let models = extended(train, target);
    let base = models.iter().find(|(_, f)| f.source == target).unwrap().1;
    let fit_rows: Vec<_> = fit.iter().copied().map(Some).collect();
    let mut bias = 0.;
    let issues: Vec<_> = receipts(&fit_rows, target, base)
        .skip(REACH)
        .enumerate()
        .map(|(i, (p, y))| {
            let p = p.unwrap();
            bias += (y.unwrap() - p - bias) / (i + 1) as f64;
            p
        })
        .collect();
    let fits = level_fits(fit, target, Some(&issues));
    let pick = |own: bool| {
        let mut eligible = fits.iter().filter(|(_, f)| (f.source == target) == own);
        let &(best, model) = eligible.next().unwrap();
        let ties = 1 + eligible.take_while(|(loss, _)| *loss == best).count();
        println!("target {target}, own={own}, {model:?}, tied {ties}");
        model
    };
    let mean = Forecast {
        source: target,
        delay: 1,
        rule: Rule::Change {
            slope: 0.,
            offset: bias,
        },
    };
    let corrections = [mean, pick(true), pick(false)];
    let evaluate = |rows: &[Option<[f64; N]>], mut fit: Option<&mut blend::Fit>| {
        let mut losses = [0.; 4];
        for (i, (p, y)) in receipts(rows, target, base).enumerate().skip(REACH) {
            // Both earlier partitions are complete; restart at each cut.
            let (p, y) = (p.unwrap(), y.unwrap());
            let [bias, local, external] =
                corrections.map(|rule| rule.adjust(&rows[i - REACH..i], p).unwrap());
            for (sum, value) in losses.iter_mut().zip([p, bias, local, external]) {
                *sum += (y - value).abs();
            }
            if let Some(check) = fit.as_deref_mut() {
                check.record(p, external, y);
            }
        }
        losses
    };
    let check_rows: Vec<_> = check.iter().copied().map(Some).collect();
    let mut fractions = blend::Fit::default();
    let fit_loss = evaluate(&fit_rows, None);
    let check_loss = evaluate(&check_rows, Some(&mut fractions));
    let wins = |loss: [f64; 4]| loss[..3].iter().all(|&x| loss[3] < x);
    let recommend = wins(fit_loss) && wins(check_loss);
    println!(
        "target {target}, {base:?}, fit {fit_loss:?}, check {check_loss:?}, recommend {recommend}"
    );
    Frozen {
        base,
        corrections,
        recommend,
        weight: fractions.best().0,
    }
}

fn compare<const N: usize>(
    prefix: &[[f64; N]],
    later: &[Option<[f64; N]>],
    target: usize,
) -> (bool, support::Trial) {
    let frozen = freeze(prefix, target);
    let trial = support::replay(&frozen, later, target, |_, _, _| {});
    trial.report(target, frozen.recommend);
    (frozen.recommend, trial)
}

#[test]
fn residual_ports_need_both_the_repeat_and_the_innovation() {
    // Two interleaved levels. The second port announces an occasional
    // increment, not which level is due. Only their sum is the next word.
    let mut levels = [1000., -1000.];
    let mut rows: Vec<_> = (0..512)
        .map(|i| {
            let value = levels[i % 2];
            let step = if i % 13 == 0 { 1. } else { 0. };
            levels[(i + 1) % 2] += step;
            [value, step]
        })
        .collect();
    let test = |rows: &[[f64; 2]]| {
        let mut later: Vec<_> = rows[384..].iter().copied().map(Some).collect();
        later[42] = None;
        let (admit, trial) = compare(&rows[..384], &later, 0);
        (admit, trial.models)
    };
    let (admit, [frozen, _, own, added]) = test(&rows);
    assert!(admit && frozen.absolute > 0. && own.absolute > 0.);
    assert_eq!(
        (added.absolute, added.scored, added.withheld, added.missing),
        (0., 111, 16, 1)
    );
    let replacement = extended(&rows[..192], 0)
        .into_iter()
        .find(|(_, f)| f.source == 1)
        .unwrap()
        .1;
    let mut later: Vec<_> = rows[384..].iter().copied().map(Some).collect();
    later[42] = None;
    assert!(score(&later, 0, replacement).absolute > frozen.absolute);
    for row in &mut rows[288..384] {
        row[1] = 0.;
    }
    let (veto, [_, _, _, unused]) = test(&rows);
    assert!(!veto && unused.absolute == 0.);
    for row in &mut rows {
        row[1] = row[0];
    }
    let (duplicate, [_, _, own, copy]) = test(&rows);
    assert!(!duplicate && own.absolute == copy.absolute);
    for (i, row) in rows.iter_mut().enumerate() {
        row[1] = (morph::turn::golden((i * i) as u64) >> 40) as f64;
    }
    let (unrelated, [_, _, _, control]) = test(&rows);
    assert!(!unrelated && control.absolute > 0.);
}

// FNV-1a over the sensor values in replay order, independent of CSV spelling.
fn check_input<const N: usize>(name: &str, rows: &[[f64; N]], expected: u64) {
    let hash = rows
        .iter()
        .flatten()
        .flat_map(|x| x.to_le_bytes())
        .fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
    assert_eq!(hash, expected, "{name} input changed");
}

fn measured<const N: usize>(
    prefix: &[[f64; N]],
    test: &[[f64; N]],
    scale: f64,
    published: [[f64; 6]; N],
    outer_windows: [[f64; 2]; N],
    delayed_winner: usize,
) {
    let later: Vec<_> = test.iter().copied().map(Some).collect();
    let rounded = |cost: f64| (cost * scale).round() / scale;
    for (target, expected) in published.into_iter().enumerate() {
        let (_, trial) = compare(prefix, &later, target);
        assert_eq!(trial.models[0].scored, later.len() - REACH);
        // viz/docs/corrections.md: Half, Frozen, Hindsight, Amount, Rolling, Ladder.
        let costs = [
            trial.fixed[0].absolute,
            trial.fixed[1].absolute,
            trial.hindsight.1,
            trial.graded[2].absolute,
            trial.graded[3].absolute,
            trial.graded[4].absolute,
        ];
        assert_eq!(costs.map(rounded), expected, "target {target}");
        let [short, _, long] = trial.windows.fixed;
        assert_eq!([short, long].map(rounded), outer_windows[target]);
        // The two recordings each have a single uninterrupted test run.
        assert_eq!(trial.windows.segments, trial.windows.best_fixed());
        assert!(trial.windows.excess > 0.);
        if target == delayed_winner {
            for (delay, loss) in [1, 60].into_iter().zip(&trial.timing.delayed) {
                let saving = rounded(trial.hindsight.1 - loss.absolute);
                assert!(
                    saving > 0.,
                    "target {target}, delay {delay}: saved {saving}"
                );
            }
        }
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn residual_rennes() {
    let rows = rennes_rows();
    check_input("Rennes", &rows, 0x7501_ede3_a2b6_2cab);
    measured(
        &rows[..2500],
        &rows[2500..],
        1.,
        [
            [
                1_536_877., 1_538_844., 1_536_620., 1_544_745., 1_535_167., 1_533_362.,
            ],
            [
                1_560_675., 1_560_364., 1_560_135., 1_563_074., 1_563_435., 1_566_533.,
            ],
            [
                1_753_459., 1_761_597., 1_752_379., 1_759_737., 1_763_094., 1_757_664.,
            ],
        ],
        [
            [1_550_117., 1_532_795.],
            [1_566_121., 1_563_861.],
            [1_772_958., 1_755_999.],
        ],
        0,
    );
}

#[test]
#[ignore = "pipe verified datatraining.txt then datatest2.txt on stdin"]
fn residual_office() {
    let (prefix, test) = office_rows();
    check_input("office training", &prefix, 0xf1f2_2dd0_4ce7_1a1d);
    check_input("office test", &test, 0x47e5_fba0_f53f_bad6);
    measured(
        &prefix,
        &test,
        100.,
        [
            [184.41, 175.84, 175.84, 178.76, 175.84, 175.84],
            [758.19, 741.94, 741.94, 750.00, 743.19, 742.47],
            [
                48_175.62, 36_655.97, 36_655.97, 37_490.92, 36_704.93, 36_698.05,
            ],
            [
                55_922.92, 55_920.72, 55_920.72, 55_921.65, 55_918.18, 55_918.70,
            ],
        ],
        [
            [175.96, 175.84],
            [743.88, 742.42],
            [36_866.61, 36_671.54],
            [55_921.40, 55_919.51],
        ],
        3,
    );
}
