//! Read the two allocators' own results as counts, without change labels.

use super::{Adaptive, Contest, Desk, HORIZONS, Rule, movement, reader, served};

// Two fixed choices, three forecasts of Local minus Count, and the tie rule alone.
const PATHS: [&str; 6] = [
    "Count",
    "Local",
    "Last gain",
    "Read gain",
    "Corrected",
    "Moves only",
];

#[derive(Default)]
struct Feedback {
    last: i64,
    prior: [usize; PATHS.len()],
}

struct Readers {
    gain: Adaptive,
    error: Adaptive,
    moves: [Adaptive; 2],
}

struct Decision {
    pick: [usize; PATHS.len()],
    moves: [u64; PATHS.len()],
    predicted: [i128; 3],
    alternatives: [u64; 2],
}

impl Readers {
    fn new() -> Self {
        let next = || reader(HORIZONS[0]);
        Self {
            gain: next(),
            error: next(),
            moves: [next(), next()],
        }
    }

    fn issue(&self, state: &Feedback, before: &[Vec<u64>; 2], now: [&[u64]; 2]) -> Decision {
        let cost = before
            .each_ref()
            .map(|old| now.map(|new| movement(old, new)));
        let forecast = |r: &Adaptive| r.forecast().map_or(0, |f| i128::from(f.value));
        let gain = forecast(&self.gain);
        let predicted = [i128::from(state.last), gain, gain + forecast(&self.error)];
        let mut pick = [0, 1, 0, 0, 0, 0];
        // A zero forecast every tick isolates the effect of the tie rule.
        for (i, value) in predicted.into_iter().chain([0]).enumerate() {
            let previous = state.prior[i + 2];
            let [count, local] = cost[previous];
            pick[i + 2] = if value != 0 {
                usize::from(value > 0)
            } else if count != local {
                usize::from(local < count)
            } else {
                previous
            };
        }
        Decision {
            pick,
            moves: std::array::from_fn(|i| cost[state.prior[i]][pick[i]]),
            predicted,
            // Both costs start at Read gain's actual last allocation.
            alternatives: cost[state.prior[3]],
        }
    }

    fn settle(&mut self, state: &mut Feedback, decision: &Decision, gain: i64) -> [u128; 2] {
        let error = i64::try_from(i128::from(gain) - decision.predicted[1])
            .expect("feedback error must fit a signed count");
        self.gain.push(gain);
        self.error.push(error);
        state.prior = decision.pick;
        state.last = gain;
        std::array::from_fn(|i| {
            let r = &mut self.moves[i];
            let predicted = r.forecast().map_or(0, |f| f.value);
            let actual = i64::try_from(decision.alternatives[i]).expect("bounded by budget");
            r.push(actual);
            u128::from(predicted.abs_diff(actual))
        })
    }
}

#[derive(Default)]
struct Report {
    jobs: [u128; PATHS.len()],
    moves: [u128; PATHS.len()],
    error: [u128; 3],
    move_error: [u128; 2],
    ties: usize,
    first_switch: Option<usize>,
    first_win: Option<usize>,
}

impl Report {
    fn print(&self, label: &str) {
        print!("{label}: jobs/moves");
        for (i, name) in PATHS.iter().enumerate() {
            print!("  {name} {}/{}", self.jobs[i], self.moves[i]);
        }
        println!(
            "; gain errors {:?}, move errors {:?}; Read gain ties {}, first switch {:?}, first strict win {:?}",
            self.error, self.move_error, self.ties, self.first_switch, self.first_win,
        );
    }
}

/// Segment length only groups the report. Neither reader sees the boundaries.
fn run<'a>(
    budget: u64,
    queues: usize,
    segments: impl IntoIterator<Item = &'a [Vec<u64>]>,
    mut observe: impl FnMut(&Decision),
) -> Report {
    assert!(
        i64::try_from(budget).is_ok(),
        "feedback needs signed counts"
    );
    let mut desk = Desk::new(Rule::Forecast, queues, HORIZONS[0]);
    let mut contest = Contest::new(queues, HORIZONS[0]);
    let mut readers = Readers::new();
    let mut state = Feedback::default();
    let mut before = [Vec::with_capacity(queues), Vec::with_capacity(queues)];
    let mut total = Report::default();
    let mut elapsed = 0;
    for (segment, ticks) in segments.into_iter().enumerate() {
        let mut part = Report::default();
        for (offset, requests) in ticks.iter().enumerate() {
            let [count, _] = contest.issue(&desk.readers, budget);
            let now = [
                contest.candidates[count].units.as_slice(),
                &contest.local_units,
            ];
            let decision = readers.issue(&state, &before, now);
            observe(&decision);
            let jobs = now.map(|units| served(units, requests));
            let gain = jobs[1] as i64 - jobs[0] as i64;
            let switched = state.prior[3] != decision.pick[3];
            let move_error = readers.settle(&mut state, &decision, gain);
            for (report, at) in [(&mut part, offset), (&mut total, elapsed + offset)] {
                for (i, &pick) in decision.pick.iter().enumerate() {
                    report.jobs[i] += u128::from(jobs[pick]);
                    report.moves[i] += u128::from(decision.moves[i]);
                }
                for (sum, prediction) in report.error.iter_mut().zip(decision.predicted) {
                    *sum += prediction.abs_diff(i128::from(gain));
                }
                for (sum, loss) in report.move_error.iter_mut().zip(move_error) {
                    *sum += loss;
                }
                report.ties += usize::from(decision.predicted[1] == 0);
                if switched {
                    report.first_switch.get_or_insert(at);
                }
                if decision.predicted[1] * i128::from(gain) > 0 {
                    report.first_win.get_or_insert(at);
                }
            }
            contest.receive(requests);
            desk.receive(requests);
            std::mem::swap(&mut before[0], &mut contest.candidates[count].units);
            std::mem::swap(&mut before[1], &mut contest.local_units);
        }
        part.print(&format!("segment {segment}"));
        elapsed += ticks.len();
    }
    total
}

pub(super) fn study(cases: &[super::Case], week: &[Vec<u64>]) {
    println!("Feedback: periodic, sparse, exchanged; budget 12");
    let segments = [0, 3, 4].map(|i| cases[i].ticks.as_slice());
    run(12, 3, segments, |_| {}).print("constructed");
    println!("Feedback: recorded days; budget 15");
    run(15, 4, week.chunks(super::week::DAY), |_| {}).print("week");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_pays_for_the_allocation_actually_left() {
        let mut readers = Readers::new();
        let mut state = Feedback::default();
        let first = readers.issue(&state, &[vec![], vec![]], [&[12, 0], &[0, 12]]);
        assert_eq!(first.moves, [0; PATHS.len()]);
        readers.settle(&mut state, &first, 1);
        let before = [vec![12, 0], vec![0, 12]];
        let next = readers.issue(&state, &before, [&[12, 0], &[0, 12]]);
        assert_eq!(next.pick[2], 1);
        assert_eq!(next.moves, [0, 0, 12, 12, 12, 0]);
    }

    #[test]
    #[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
    fn movement_alone_can_serve_more_than_either_input_on_the_week() {
        let week = super::super::week::submits();
        let result = run(15, 4, week.chunks(super::super::week::DAY), |_| {});
        let [count, local, _, read, corrected, moves] = result.jobs;
        assert!(moves > count.max(local));
        assert!(result.moves[5] < result.moves[0].min(result.moves[1]));
        assert!(corrected < read && result.error[2] > result.error[1]);
    }

    #[test]
    #[should_panic(expected = "feedback needs signed counts")]
    fn feedback_refuses_a_budget_outside_its_word_range() {
        run(u64::MAX, 1, [], |_| {});
    }

    #[test]
    fn a_future_change_cannot_rewrite_the_choice_already_due() {
        let trace = |ticks: &[Vec<u64>]| {
            let mut path = Vec::new();
            run(12, 3, [ticks], |d| path.push((d.pick, d.moves)));
            path
        };
        let mut cases = super::super::cases();
        let ticks = &mut cases[4].ticks;
        let old = trace(ticks);
        for row in &mut ticks[120..] {
            row.fill(0);
        }
        let changed = trace(ticks);
        assert_eq!(old[..=120], changed[..=120]);
        assert_ne!(old[121..], changed[121..]);
    }
}
