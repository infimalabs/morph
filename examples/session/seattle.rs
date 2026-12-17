//! Score hourly bridge windows supplied as count files.
use super::*;

fn lag(history: &[Option<i64>], hours: usize) -> Option<i64> {
    history[history.len().checked_sub(hours)?]
}

// Each level pits its lag against the **issued** forecast from the finer levels.
// Save the choice before updating either bill with the current measurement.
#[derive(Default)]
struct Nested {
    advantage: [i64; 7],
    updates: usize,
}
impl Nested {
    fn step(&mut self, history: &[Option<i64>], actual: i64) -> Option<i64> {
        let mut fine = lag(history, 1);
        for (level, advantage) in self.advantage.iter_mut().enumerate() {
            let Some(coarse) = lag(history, 2 << level) else {
                continue;
            };
            let Some(previous) = fine else { break };
            if *advantage > 0 {
                fine = Some(coarse);
            }
            *advantage += cost(Some(previous), actual) as i64 - cost(Some(coarse), actual) as i64;
            self.updates += 1;
        }
        fine
    }
}

#[derive(Default)]
struct Matched {
    targets: usize,
    points: [usize; 6],
    loss: [u64; 6],
    changed: usize,
    better: usize,
    worse: usize,
}
impl Matched {
    fn score(&mut self, history: &[Option<i64>], model: Option<i64>, nested: Option<i64>, v: i64) {
        let (Some(one), Some(day), Some(week)) =
            (lag(history, 1), lag(history, 24), lag(history, 168))
        else {
            return;
        };
        let one = Some(one);
        self.targets += 1;
        for (i, p) in [model, one, None, Some(day), Some(week), nested]
            .into_iter()
            .enumerate()
        {
            self.points[i] += usize::from(p.is_some());
            self.loss[i] += cost(p, v);
        }
        if nested != one {
            self.changed += 1;
            self.better += usize::from(cost(nested, v) < cost(one, v));
            self.worse += usize::from(cost(nested, v) > cost(one, v));
        }
    }
}

fn receipt(label: &str, bill: &Score) {
    println!(
        "{label} coverage={}/{} loss(M/persist/adapt)={:?} withhold={} bits(M/raw/delta)={:?}",
        bill.present - bill.abstain[0],
        bill.present,
        bill.loss,
        bill.withhold(),
        bill.bits
    );
}

pub(crate) fn run(files: &[String]) -> Result<(), Box<dyn Error>> {
    let mut total = Score::default();
    let mut common = Matched::default();
    let mut updates = 0;
    for source in files {
        let meter = Meter {
            source,
            unit: "crossings",
            cadence: "hour",
            span: 1,
        };
        let data = read_counts(source)?;
        let mut nested = Nested::default();
        let bill = score_observing(meter, &data, &[], false, |history, f, target| {
            if let Some(v) = target {
                let p = nested.step(history, v);
                common.score(history, f.value, p, v);
            }
        });
        updates += nested.updates;
        receipt(source, &bill);
        total.present += bill.present;
        for i in 0..3 {
            total.loss[i] += bill.loss[i];
            total.bits[i] += bill.bits[i];
            total.abstain[i] += bill.abstain[i];
        }
    }
    receipt("total", &total);
    println!(
        "matched(M/one/withhold/24h/168h/nested) targets={} points={:?} loss={:?} changed={} better={} worse={} updates={updates}",
        common.targets, common.points, common.loss, common.changed, common.better, common.worse
    );
    Ok(())
}

#[test]
fn a_new_scale_must_win_on_an_earlier_observation() {
    let mut nested = Nested::default();
    // Both one-hour and two-hour readers start tied. The target favors the
    // two-hour reader, but can change only the *next* issued forecast.
    assert_eq!(nested.step(&[Some(0), Some(10)], 0), Some(10));
    assert_eq!(nested.step(&[Some(0), Some(10), Some(0)], 10), Some(10));
}
