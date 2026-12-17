use morph::{LogScale, credit::serve, partition::Partition, split::Weights};
use std::error::Error;

pub const BRANCHES: usize = 3;
const GRID: u64 = 4096;
const FLOOR: u64 = 64;

pub struct Job<'a> {
    pub file: usize,
    pub line: usize,
    fingerprint: u64,
    text: &'a str,
    shock: u64,
}

pub fn load(files: &[String]) -> Result<Vec<Job<'_>>, Box<dyn Error>> {
    let mut jobs = Vec::new();
    for (file, text) in files.iter().enumerate() {
        for (lineno, line) in text.lines().enumerate() {
            let hash = line.bytes().fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
            // Same draw for this job in every arm, irrespective of arrival tick or branch.
            let shock = morph::turn::golden(jobs.len() as u64 + 1) ^ hash;
            jobs.push(Job {
                file,
                line: lineno + 1,
                fingerprint: hash,
                text: line,
                shock: shock % 100,
            });
        }
    }
    if jobs.is_empty() {
        return Err("need at least one line in the input files".into());
    }
    Ok(jobs)
}

pub struct Router {
    scores: [LogScale; BRANCHES],
    credit: [i64; BRANCHES],
    pub sent: [usize; BRANCHES],
}
impl Router {
    pub fn new() -> Self {
        Self {
            scores: [LogScale::IDENTITY; BRANCHES],
            credit: [0; BRANCHES],
            sent: [0; BRANCHES],
        }
    }
    pub fn ends(&self) -> [u64; BRANCHES] {
        let mass = self.scores.map(|s| s.factor().unwrap());
        let mut ends = Weights::of(&mass)
            .unwrap()
            .ends(GRID - FLOOR * BRANCHES as u64);
        std::array::from_fn(|i| ends.next().unwrap() + FLOOR * (1 + i as u64))
    }
    pub fn pick(&mut self, p: Partition<'_>) -> usize {
        let b = serve(&mut self.credit, p).unwrap();
        self.sent[b] += 1;
        b
    }
    pub fn feedback(&mut self, b: usize, width: u64, failed: bool) {
        if failed {
            let penalty = LogScale::from_ln(-0.04 * GRID as f64 / width as f64).unwrap();
            self.scores[b] = self.scores[b].compose(penalty).unwrap();
        }
        for s in &mut self.scores {
            *s = s.fraction(0.998).unwrap();
        }
    }
}

pub struct Ticket {
    pub id: usize,
    pub branch: usize,
    pub width: u64,
}

pub struct Book {
    // Write-once by source ID; None means no terminal report yet.
    receipts: Vec<Option<u64>>,
    pub issued: usize,
    pub ok: usize,
    pub failed: usize,
    pub words: usize,
    pub unique: bool,
}
impl Book {
    pub fn new(n: usize) -> Self {
        Self {
            receipts: vec![None; n],
            issued: 0,
            ok: 0,
            failed: 0,
            words: 0,
            unique: true,
        }
    }
    pub fn finish(&mut self, ticket: &Ticket, jobs: &[Job], planted: usize) -> bool {
        let id = ticket.id;
        let job = &jobs[id];
        // The outgoing audit stamp, even on failure, is taken from this line. Flip one bit
        // in the planted row. A service failure is a different event, not a missing receipt.
        let stamp = job.fingerprint ^ u64::from(id == planted);
        let rates = if id < jobs.len() / 2 {
            [5, 35, 75]
        } else {
            [65, 30, 5]
        };
        let failed = job.shock < rates[ticket.branch];
        if self.receipts[id].is_some() {
            self.unique = false;
        } else {
            self.receipts[id] = Some(stamp);
            if failed {
                self.failed += 1;
            } else {
                self.ok += 1;
                self.words += job.text.split_whitespace().count();
            }
        }
        failed
    }
    pub fn mismatch(&self, jobs: &[Job], lo: usize, hi: usize) -> bool {
        self.receipts[lo..hi]
            .iter()
            .zip(&jobs[lo..hi])
            .any(|(r, j)| *r != Some(j.fingerprint))
    }
    pub fn reported(&self, id: usize) -> bool {
        self.receipts[id].is_some()
    }
    pub fn complete(&self) -> bool {
        self.unique && self.receipts.iter().all(Option::is_some)
    }
}
