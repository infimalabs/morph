//! Training proposes one model per side; validation can veto but never refit it.
//! Does another delayed measurement beat two from the same port?
use super::{Forecast, Loss, REACH, Rule, candidates, office_rows, rennes_rows, score, sort_fits};

pub(super) fn extended<const N: usize>(train: &[[f64; N]], target: usize) -> Vec<(f64, Forecast)> {
    let mut fits = candidates(train, target);
    let n = (train.len() - REACH) as f64;
    for source in 0..N {
        // The older end of the step must still be inside the shared history.
        for delay in 1..REACH {
            let pairs = || {
                (REACH..train.len()).map(|i| {
                    let level = train[i - delay][source];
                    let step = level - train[i - delay - 1][source];
                    (step, level, train[i - 1][target], train[i][target])
                })
            };
            let mut add = |gain: f64, level: f64, offset: f64| {
                let cost = pairs()
                    .map(|(s, x, last, y)| (y - (last + (gain * s + level * x + offset))).abs())
                    .sum();
                fits.push((
                    cost,
                    Forecast {
                        source,
                        delay,
                        rule: Rule::Step {
                            gain,
                            level,
                            offset,
                        },
                    },
                ));
            };
            add(1., 0., 0.);
            // Center before solving: changes can be tiny next to the level.
            let (mut ms, mut mx, mut my) = (0., 0., 0.);
            for (i, (s, x, last, y)) in pairs().enumerate() {
                let k = (i + 1) as f64;
                ms += (s - ms) / k;
                mx += (x - mx) / k;
                my += (y - last - my) / k;
            }
            let (mut ss, mut xx, mut sx, mut sy, mut xy) = (0., 0., 0., 0., 0.);
            for (s, x, last, y) in pairs() {
                let (s, x, d) = (s - ms, x - mx, y - last - my);
                ss += s * s;
                xx += x * x;
                sx += s * x;
                sy += s * d;
                xy += x * d;
            }
            if ss > 0. {
                let gain = sy / ss;
                add(gain, 0., my - gain * ms);
            }
            // Drop indistinguishable columns rather than invert a determinant
            // within summation roundoff of zero. Single-column fits remain.
            let det = ss * xx - sx * sx;
            if det > n * f64::EPSILON * ss * xx {
                let gain = (sy * xx - xy * sx) / det;
                let level = (xy * ss - sy * sx) / det;
                add(gain, level, my - gain * ms - level * mx);
            }
        }
    }
    sort_fits(&mut fits, target);
    fits
}

struct Comparison {
    own: Loss,
    other: Loss,
    admit: bool,
}

fn compare<const N: usize>(
    prefix: &[[f64; N]],
    later: &[Option<[f64; N]>],
    target: usize,
) -> Comparison {
    let (train, validation) = prefix.split_at(prefix.len() / 2);
    let fits = extended(train, target);
    let validation: Vec<_> = validation.iter().copied().map(Some).collect();
    let pick = |own: bool| {
        let mut eligible = fits.iter().filter(|(_, f)| (f.source == target) == own);
        let &(cost, model) = eligible.next().unwrap();
        let tied = 1 + eligible.take_while(|(loss, _)| *loss == cost).count();
        let check = score(&validation, target, model);
        println!(
            "target {target} own={own} {model:?}, {tied} tied, train {cost}, validation {check:?}"
        );
        (cost, model, check.absolute)
    };
    let (a, alone, va) = pick(true);
    let (b, added, vb) = pick(false);
    let admit = b < a && vb < va;
    // Finish selection before opening the last partition. The additional
    // port can lose: report its best training rule even when vetoed.
    let own = score(later, target, alone);
    let other = score(later, target, added);
    let gated = if admit { &other } else { &own };
    let line = score(
        later,
        target,
        Forecast {
            source: target,
            delay: 1,
            rule: Rule::Step {
                gain: 1.,
                level: 0.,
                offset: 0.,
            },
        },
    );
    println!(
        "target {target}, train tie {}, validation tie {}, admit {admit}, later line {line:?}, own {own:?}, other {other:?}, gated {}",
        a == b,
        va == vb,
        gated.absolute
    );
    for loss in [&other, &line] {
        assert_eq!(
            (loss.scored, loss.withheld, loss.missing),
            (own.scored, own.withheld, own.missing)
        );
    }
    Comparison { own, other, admit }
}

#[test]
fn validated_ports_distinguish_a_useful_lead_from_a_redundant_one() {
    let replay = |rows: &[[f64; 2]]| {
        let mut later: Vec<_> = rows[192..].iter().copied().map(Some).collect();
        later[32] = None;
        let result = compare(&rows[..192], &later, 0);
        assert_eq!(
            (result.own.scored, result.own.withheld, result.own.missing),
            (79, 16, 1)
        );
        result
    };
    let word = |i: u64| (morph::turn::golden(i * i) >> 40) as f64;
    let mut rows: Vec<_> = (0..288).map(|i| [word(i), word(i + 3)]).collect();
    let useful = replay(&rows);
    assert!(useful.admit && useful.own.absolute > 0. && useful.other.absolute == 0.);
    // Same training and test. Destroy just the intervening lead: do not
    // reinstate it after seeing that it would have won on the final rows.
    for row in &mut rows[96..192] {
        row[1] = 1e9;
    }
    let veto = replay(&rows);
    assert!(!veto.admit && veto.other.absolute == 0.);
    for (i, row) in rows.iter_mut().enumerate() {
        *row = [i as f64, (i + 3) as f64];
    }
    let ramp = replay(&rows);
    assert!(!ramp.admit && ramp.own.absolute == 0. && ramp.other.absolute == 0.);
    for row in &mut rows {
        *row = [word(row[0] as u64); 2];
    }
    let duplicate = replay(&rows);
    assert!(!duplicate.admit && duplicate.own.absolute == duplicate.other.absolute);
}

fn measured<const N: usize>(prefix: &[[f64; N]], test: &[[f64; N]]) {
    let later: Vec<_> = test.iter().copied().map(Some).collect();
    for target in 0..N {
        let trial = compare(prefix, &later, target);
        assert_eq!(trial.own.scored, test.len() - REACH);
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn validated_rennes() {
    let rows = rennes_rows();
    measured(&rows[..2500], &rows[2500..]);
}

#[test]
#[ignore = "pipe verified datatraining.txt then datatest2.txt on stdin"]
fn validated_office() {
    let (prefix, test) = office_rows();
    measured(&prefix, &test);
}

#[test]
fn validated_ports_extrapolate_a_changing_step() {
    // No fixed repeat or straight line continues the squares. Successive
    // changes differ by two, so the older of the two readings matters.
    let rows: Vec<_> = (0..192).map(|i| [(i * i) as f64, 0.]).collect();
    let later: Vec<_> = rows[128..].iter().copied().map(Some).collect();
    let result = compare(&rows[..128], &later, 0);
    assert_eq!(result.own.absolute, 0.);
    assert!(result.other.absolute > 0. && !result.admit);
}
