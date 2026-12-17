//! Synthetic jobs in start order. A finish tied with a start is too late.
use super::{Settings, Stream};

#[derive(Clone, Copy)]
struct Job {
    start: i64,
    end: i64,
    verdict: bool,
}

// Forecast and persistence at each start. Only persistence carries across a gap.
fn replay(jobs: &[Job]) -> Vec<(Option<i64>, Option<i64>)> {
    let mut by_end: Vec<_> = jobs.iter().collect();
    by_end.sort_by_key(|job| job.end);
    let mut finishes = by_end.into_iter().peekable();
    let mut stream = Stream::new(&Settings::default(), &[1.0], 1).unwrap();
    let mut last = None;
    jobs.iter()
        .map(|job| {
            while let Some(done) = finishes.next_if(|j| j.end < job.start) {
                if done.verdict {
                    let duration = done.end - done.start;
                    stream.push(duration);
                    last = Some(duration);
                } else {
                    stream.miss();
                }
            }
            (stream.pending.map(|(_, value)| value), last)
        })
        .collect()
}

fn alternating() -> [Job; 41] {
    std::array::from_fn(|i| {
        let start = 10 * i as i64;
        Job {
            start,
            end: start + if i % 2 == 0 { 3 } else { 5 },
            verdict: true,
        }
    })
}

#[test]
fn a_forecast_never_reads_its_own_job_or_one_still_running() {
    let mut jobs = alternating().to_vec();
    // The next job starts later but finishes first. Its 5 s are visible
    // at 200, not the missing verdict that arrives exactly then.
    jobs.insert(
        19,
        Job {
            start: 189,
            end: 200,
            verdict: false,
        },
    );
    let offers = replay(&jobs);
    assert_eq!(offers[21], (Some(3), Some(5)));
    let mut changed = jobs.clone();
    for (k, job) in jobs.iter().enumerate() {
        changed[k].verdict = !job.verdict;
        changed[k].end += 500;
        let through = jobs.partition_point(|j| j.start <= job.end);
        assert_eq!(replay(&changed)[..through], offers[..through], "job {k}");
        changed[k] = *job;
    }
}

#[test]
fn an_alternating_duration_is_read_and_restarted_after_a_missing_verdict() {
    let mut jobs = alternating();
    jobs[20].verdict = false;
    let offers = replay(&jobs);
    assert_eq!(offers[20].0, Some(3));
    assert_eq!(offers[21], (None, Some(5)));
    assert_eq!(offers[24].0, Some(3));
    let mut scored = 0;
    let mut misses = 0;
    for (job, (forecast, last)) in jobs.iter().zip(offers) {
        if job.verdict {
            let duration = job.end - job.start;
            if let Some(value) = forecast {
                assert_eq!(value, duration);
            }
            if let Some(previous) = last {
                scored += 1;
                misses += usize::from(previous != duration);
            }
        }
    }
    assert_eq!((scored, misses), (39, 38));
}
