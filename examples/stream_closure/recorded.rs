//! One-step, original-unit forecasts; the class pairing is fixed, not inferred.
use super::chart::{Math, Point, point};
use super::exact::{Q, int};
use super::runner::{Issued, Mode, Runner};

#[allow(dead_code)]
#[path = "../day_ahead/week.rs"]
mod week;

const MODES: [Mode; 3] = [Mode::Adaptive, Mode::Unsplit, Mode::Persistence];
type Reading = [u64; 4];

pub(super) const WARMUP: usize = week::DAY;

pub(super) fn receipts() -> impl Iterator<Item = [Point; 2]> {
    week::minutes().map(pairs)
}

fn pairs(row: Reading) -> [Point; 2] {
    let [a, b, c, d] = row.map(i128::from);
    [point([a, b]), point([c, d])]
}

#[derive(Default, Debug, PartialEq)]
struct Errors {
    minutes: usize,
    covered: [usize; 2],
    full: [f64; 4],
    issued_only: [f64; 4],
}

impl Errors {
    fn score(
        &mut self,
        proposals: [Option<Point>; 2],
        last: Reading,
        actual: Reading,
    ) -> Math<([Q; 4], f64)> {
        let mut forecast = last.map(|x| int(i128::from(x)));
        for (pair, proposal) in proposals.iter().enumerate() {
            if let Some(p) = proposal {
                self.covered[pair] += 1;
                forecast[2 * pair..2 * pair + 2].copy_from_slice(p);
            }
        }
        self.minutes += 1;
        let mut total = 0.;
        for i in 0..4 {
            let (n, d) = forecast[i].try_sub(int(i128::from(actual[i])))?.parts();
            // Exact forecasts and comparisons; only displayed absolute-error totals are floating point.
            let error = n.unsigned_abs() as f64 / d as f64;
            self.full[i] += error;
            total += error;
            if proposals[i / 2].is_some() {
                self.issued_only[i] += error;
            }
        }
        Ok((forecast, total))
    }
}

struct Arm {
    readers: [Runner; 2],
    errors: Errors,
    initial: usize,
    up: usize,
    down: usize,
    split: usize,
    revoked: usize,
}

impl Arm {
    fn new(mode: Mode) -> Self {
        Self {
            readers: std::array::from_fn(|_| Runner::new(mode)),
            errors: Errors::default(),
            initial: 0,
            up: 0,
            down: 0,
            split: 0,
            revoked: 0,
        }
    }

    fn issue(&self) -> Math<[Issued; 2]> {
        Ok([self.readers[0].issue()?, self.readers[1].issue()?])
    }

    fn accept(&mut self, issued: [Issued; 2], t: usize, row: Reading, scored: bool) -> Math<()> {
        for ((r, forecast), p) in self.readers.iter_mut().zip(issued).zip(pairs(row)) {
            let v = r.receive(forecast, t as u64, p)?;
            if scored {
                self.revoked += usize::from(v.split_revoked);
                if v.changed {
                    let model = v.kept.unwrap();
                    self.split += usize::from(model.split);
                    match v.from_rank {
                        None => self.initial += 1,
                        Some(k) if k < model.chart.rank => self.up += 1,
                        Some(k) if k > model.chart.rank => self.down += 1,
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}

pub(super) fn run() -> Math<()> {
    let mut arms = MODES.map(Arm::new);
    let mut last = None;
    let mut different = 0;
    let mut different_coverage = 0;
    let mut on_difference = [0.; 2];
    let mut input = week::minutes();
    for t in 0..7 * week::DAY {
        // Commit every arm before consuming the next input row; scoring never trains the reader.
        let issued = [arms[0].issue()?, arms[1].issue()?, arms[2].issue()?];
        let row = input.next().expect("seven complete recorded days");
        let scored = t >= week::DAY;
        if scored {
            let proposals = issued.map(|pair| pair.map(|f| f.primary.map(|p| p.read)));
            let mut scores = [([int(0); 4], 0.); 3];
            for (i, arm) in arms.iter_mut().enumerate() {
                scores[i] = arm.errors.score(proposals[i], last.unwrap(), row)?;
            }
            if scores[0].0 != scores[1].0 {
                different += 1;
                on_difference[0] += scores[0].1;
                on_difference[1] += scores[1].1;
            }
            different_coverage +=
                usize::from(proposals[0].map(|p| p.is_some()) != proposals[1].map(|p| p.is_some()));
        }
        for (arm, prediction) in arms.iter_mut().zip(issued) {
            arm.accept(prediction, t, row, scored)?;
        }
        last = Some(row);
    }
    assert!(input.next().is_none());
    println!(
        "Google scheduling classes [0,1] and [2,3]; first day warm-up. Subsequent errors are summed absolute job counts, not error rates. Each abstaining pair uses persistence."
    );
    for (mode, arm) in MODES.into_iter().zip(arms) {
        let e = arm.errors;
        println!(
            "{mode:?}: minutes={} issued per pair={:?} abs_error all={:.3?} total={:.3}; issued_only={:.3?} total={:.3}; accepted first/up/down/split={} / {} / {} / {}, split revoked={}",
            e.minutes,
            e.covered,
            e.full,
            e.full.iter().sum::<f64>(),
            e.issued_only,
            e.issued_only.iter().sum::<f64>(),
            arm.initial,
            arm.up,
            arm.down,
            arm.split,
            arm.revoked
        );
        for (pair, r) in arm.readers.into_iter().enumerate() {
            println!(
                "  pair {pair} work/state including warm-up: {:?}",
                r.account
            );
        }
    }
    println!(
        "Split vs unsplit: {different} minutes with different delivered forecasts; absolute error there (split / unsplit) {:.3} / {:.3} jobs. Coverage differs on {different_coverage} minutes.",
        on_difference[0], on_difference[1]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abstaining_pair_uses_its_own_last_counts_without_receiving_coverage() {
        let mut e = Errors::default();
        let (read, loss) = e
            .score([None, Some(point([5, 3]))], [7, 1, 8, 0], [6, 4, 5, 2])
            .unwrap();
        assert_eq!(read, [7, 1, 5, 3].map(int));
        assert_eq!(loss, 5.);
        assert_eq!(e.full, [1., 3., 0., 1.]);
        assert_eq!(e.issued_only, [0., 0., 0., 1.]);
        assert_eq!(e.covered, [0, 1]);
    }

    #[test]
    fn boundary_forecast_and_rank_do_not_depend_on_the_unread_suffix() {
        fn play(tail: Reading) -> (Vec<[Option<(Point, usize, bool)>; 2]>, f64) {
            let mut arm = Arm::new(Mode::Adaptive);
            let mut before = Vec::new();
            let mut last = [0; 4];
            let mut loss = 0.;
            for (t, row) in (0..7u64)
                .map(|i| [i, 2 * i, 1, 1])
                .chain([tail])
                .enumerate()
            {
                let issued = arm.issue().unwrap();
                before.push(issued.map(|f| {
                    f.primary.map(|p| {
                        let m = p.chart.unwrap();
                        (p.read, m.chart.rank, m.split)
                    })
                }));
                loss = arm
                    .errors
                    .score(issued.map(|f| f.primary.map(|p| p.read)), last, row)
                    .unwrap()
                    .1;
                arm.accept(issued, t, row, true).unwrap();
                last = row;
            }
            (before, loss)
        }
        let (normal, hit) = play([7, 14, 1, 1]);
        let (changed, miss) = play([7, 15, 1, 1]);
        assert_eq!(normal, changed);
        assert_eq!(normal.last().unwrap()[0], Some((point([7, 14]), 1, false)));
        assert_eq!((hit, miss), (0., 1.));
    }
}
