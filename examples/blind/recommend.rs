//! Recommend one scheduling class before a minute starts; settle all its jobs afterwards.

use super::{LADDERS, week};

#[path = "recommend_batch.rs"]
pub(super) mod batch;

const CLASSES: usize = 4;
const DAYS: usize = 7;

#[derive(Clone, Copy, Default)]
struct Score {
    wrong: u64,
    bits: f64,
}

impl Score {
    fn add(&mut self, other: Self) {
        self.wrong += other.wrong;
        self.bits += other.bits;
    }
}

#[derive(Default)]
struct Record {
    days: [Score; DAYS],
    total: Score,
}

impl Record {
    fn add(&mut self, day: usize, loss: Score) {
        self.days[day].add(loss);
        self.total.add(loss);
    }
}

#[derive(Default)]
struct Counts([f64; CLASSES]);

fn score_mass(mass: &[f64; CLASSES], total: f64, jobs: &[u64; CLASSES], arrivals: u64) -> Score {
    let mut pick = 0;
    let mut bits = 0.0;
    for (class, &n) in jobs.iter().enumerate() {
        if mass[class] > mass[pick] {
            pick = class;
        }
        bits += n as f64 * (total / mass[class]).log2();
    }
    Score {
        wrong: arrivals - jobs[pick],
        bits,
    }
}

impl Counts {
    fn mass(&self) -> ([f64; CLASSES], f64) {
        (
            self.0.map(|c| c + 1.0),
            self.0.iter().sum::<f64>() + CLASSES as f64,
        )
    }

    fn score(&self, jobs: &[u64; CLASSES], arrivals: u64) -> Score {
        let (mass, total) = self.mass();
        score_mass(&mass, total, jobs, arrivals)
    }

    fn update(&mut self, jobs: &[u64; CLASSES], keep: f64) {
        for (count, &n) in self.0.iter_mut().zip(jobs) {
            *count = *count * keep + n as f64;
        }
    }
}

#[derive(Default)]
struct Expert {
    counts: Counts,
    record: Record,
}

pub(super) fn print() {
    let minutes = week::submits();
    assert_eq!(minutes.len(), DAYS * week::DAY);
    let rungs = LADDERS.map(|ladder| ladder.rungs(minutes.len() as u64));
    let mut spans: Vec<_> = rungs.iter().flatten().copied().collect();
    spans.sort_unstable();
    spans.dedup();
    let indices = rungs.map(|v| {
        v.into_iter()
            .map(|w| spans.binary_search(&w).unwrap())
            .collect::<Vec<_>>()
    });
    let keep: Vec<_> = spans.iter().map(|&w| 1.0 - 1.0 / w as f64).collect();
    let mut experts: Vec<_> = spans.iter().map(|_| Expert::default()).collect();
    let mut choices: [Record; LADDERS.len()] = std::array::from_fn(|_| Record::default());
    let mut losses = vec![Score::default(); spans.len()];
    let (mut common, mut falling) = (Expert::default(), Expert::default());
    for (t, row) in minutes.iter().enumerate() {
        let jobs: &[u64; CLASSES] = row.as_slice().try_into().expect("four recorded classes");
        let arrivals = jobs.iter().sum();
        let day = t / week::DAY;
        // Freeze all recommendations before charging or updating any predictor.
        let leaders = indices.each_ref().map(|ids| {
            *ids.iter()
                .min_by(|&&a, &&b| {
                    experts[a]
                        .record
                        .total
                        .bits
                        .total_cmp(&experts[b].record.total.bits)
                })
                .unwrap()
        });
        for ((expert, &decay), loss) in experts.iter_mut().zip(&keep).zip(&mut losses) {
            *loss = expert.counts.score(jobs, arrivals);
            expert.record.add(day, *loss);
            expert.counts.update(jobs, decay);
        }
        for (choice, leader) in choices.iter_mut().zip(leaders) {
            choice.add(day, losses[leader]);
        }
        for (arm, decay) in [
            (&mut common, 1.0),
            (&mut falling, 1.0 - 1.0 / ((t + 1) as f64).sqrt()),
        ] {
            arm.record.add(day, arm.counts.score(jobs, arrivals));
            arm.counts.update(jobs, decay);
        }
    }
    print_totals(
        minutes.len(),
        &spans,
        &experts,
        [&common, &falling],
        &choices,
        &indices,
    );
    print_daily(&experts, &choices);
}

fn print_totals(
    minutes: usize,
    spans: &[u64],
    experts: &[Expert],
    [common, falling]: [&Expert; 2],
    choices: &[Record; LADDERS.len()],
    indices: &[Vec<usize>; LADDERS.len()],
) {
    let observed = common.counts.0.map(|n| n as u64);
    let jobs = observed.iter().sum();
    let constant = common.counts.score(&observed, jobs);
    println!(
        "One pick before each minute, scored on every arriving job; no within-minute order assumed. {} minutes, {} jobs.",
        minutes, jobs
    );
    println!(
        "Caller settings: 0. Study: four classes, one prior count each, seven recorded days, smallest class or span on a tie. Spans start at 1, stop at week length; seven growth rules: 5:4, plastic, 3:2, golden, doubling, silver, tripling. Rate = 1/span; falling rate = 1/sqrt(minute number). Selection loss = bits."
    );
    println!("arm | mistakes | bits | four-class scores and updates/min | leader comparisons/min");
    for (&span, expert) in spans.iter().zip(experts) {
        let s = expert.record.total;
        println!("fixed {span} | {} | {:.2} | 1 | 0", s.wrong, s.bits);
    }
    for (name, arm) in [("commonest so far", common), ("falling", falling)] {
        let s = arm.record.total;
        println!("{name} | {} | {:.2} | 1 | 0", s.wrong, s.bits);
    }
    println!(
        "Constant week-wide commonest (uses the future; one fitted split): {} mistakes, {:.2} bits.",
        constant.wrong, constant.bits
    );
    let scores = |i: usize| experts[i].record.total;
    let bits_best = (0..spans.len())
        .min_by(|&a, &b| scores(a).bits.total_cmp(&scores(b).bits))
        .unwrap();
    let top_best = (0..spans.len()).min_by_key(|&i| scores(i).wrong).unwrap();
    for (metric, best) in [("bits", bits_best), ("mistakes", top_best)] {
        let s = scores(best);
        println!(
            "Best fixed afterwards by {metric}: span {}, {} mistakes, {:.2} bits.",
            spans[best], s.wrong, s.bits
        );
    }
    for ((ladder, choice), ids) in LADDERS.iter().zip(choices).zip(indices) {
        let s = choice.total;
        println!(
            "{} | {} | {:.2} | {} | {}",
            ladder.name,
            s.wrong,
            s.bits,
            ids.len(),
            ids.len() - 1
        );
    }
}

fn print_daily(experts: &[Expert], choices: &[Record; LADDERS.len()]) {
    println!(
        "Signed daily gaps to each day's best fixed span from the full union (separate comparators for mistakes and bits; no midnight reset):"
    );
    let mut worst_bits = (f64::NEG_INFINITY, "", 0);
    let mut worst_wrong = (i64::MIN, "", 0);
    for day in 0..DAYS {
        let best_bits = experts
            .iter()
            .map(|e| e.record.days[day].bits)
            .fold(f64::INFINITY, f64::min);
        let best_wrong = experts
            .iter()
            .map(|e| e.record.days[day].wrong)
            .min()
            .unwrap();
        for (ladder, record) in LADDERS.iter().zip(choices) {
            let s = record.days[day];
            let bits = s.bits - best_bits;
            let wrong = s.wrong as i64 - best_wrong as i64;
            println!(
                "day {} {}: {wrong:+} mistakes, {bits:+.2} bits",
                day + 1,
                ladder.name
            );
            if bits > worst_bits.0 {
                worst_bits = (bits, ladder.name, day + 1);
            }
            if wrong > worst_wrong.0 {
                worst_wrong = (wrong, ladder.name, day + 1);
            }
        }
    }
    println!(
        "Worst across days and ladders: {:+.2} bits ({} day {}); {:+} mistakes ({} day {}).",
        worst_bits.0, worst_bits.1, worst_bits.2, worst_wrong.0, worst_wrong.1, worst_wrong.2
    );
}
