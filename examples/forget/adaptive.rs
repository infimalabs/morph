use super::{CAP, DIAL, GRID, Memory, cover, golden, greedy_drop, random};

const WARM_UP: u32 = 256;
const END: u32 = 1024;
const BANDS: usize = u32::BITS as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Record {
    id: u32,
    payload: u64,
}

#[derive(Clone, Copy)]
enum Rule {
    Adaptive,
    Freeze,
    Greedy,
    Lifetime,
}

impl Rule {
    fn learns(self, tick: u32) -> bool {
        match self {
            Self::Adaptive => true,
            Self::Freeze => tick <= WARM_UP,
            _ => false,
        }
    }
}

const RULES: [(&str, Rule); 4] = [
    ("adaptive", Rule::Adaptive),
    ("freeze after warm-up", Rule::Freeze),
    ("greedy", Rule::Greedy),
    ("fixed lifetime", Rule::Lifetime),
];

#[derive(Clone)]
struct Retained {
    records: Vec<Record>,
    requests: [u32; BANDS],
}

impl Retained {
    fn new() -> Self {
        Self {
            records: Vec::with_capacity(CAP),
            requests: [0; BANDS],
        }
    }

    fn receive(&mut self, tick: u32, payload: u64) -> u64 {
        let incoming = Record {
            id: tick - 1,
            payload,
        };
        if self.records.len() < CAP {
            self.records.push(incoming);
            return 0;
        }
        let id = |i: usize| {
            if i == CAP {
                incoming.id
            } else {
                self.records[i].id
            }
        };
        let active = self
            .requests
            .iter()
            .enumerate()
            .fold(0u32, |mask, (i, &count)| {
                mask | (u32::from(count != 0) << i)
            });
        let inspect = |i| {
            let age = tick - id(i);
            let old = tick - id(i - 1);
            let young = if i < CAP { tick - id(i + 1) } else { 0 };
            let mut loss = 0;
            let mut bands = active;
            while bands != 0 {
                let band = bands.trailing_zeros() as usize;
                bands &= bands - 1;
                let lower = 1u32 << band;
                let request = lower + lower / 2;
                if young < request
                    && request <= age
                    && usable(age, request)
                    && !usable(old, request)
                {
                    loss += u64::from(self.requests[band]);
                }
            }
            // Same exact tie-break as greedy coverage (including older on a tie).
            (loss, super::Factor(old, young + 1))
        };
        let mut drop = 1;
        let mut best = inspect(drop);
        for i in 2..=CAP {
            let candidate = inspect(i);
            if candidate
                .0
                .cmp(&best.0)
                .then_with(|| candidate.1.cmp(best.1))
                .is_lt()
            {
                drop = i;
                best = candidate;
            }
        }
        let work = (BANDS + CAP * (1 + active.count_ones() as usize)) as u64;
        if drop != CAP {
            self.records.remove(drop);
            self.records.push(incoming);
        }
        work
    }
}

fn usable(age: u32, request: u32) -> bool {
    age >= request && 4 * u64::from(age) <= 5 * u64::from(request)
}

#[derive(Clone)]
enum Store {
    Weighted { retained: Retained, rule: Rule },
    Greedy(Vec<Record>),
    Lifetime(Memory<u64>),
}

#[derive(Clone)]
struct Reader {
    tick: u32,
    store: Store,
}

impl Reader {
    fn new(rule: Rule) -> Self {
        let store = match rule {
            Rule::Adaptive | Rule::Freeze => Store::Weighted {
                retained: Retained::new(),
                rule,
            },
            Rule::Greedy => Store::Greedy(Vec::with_capacity(CAP)),
            Rule::Lifetime => Store::Lifetime(Memory::new(golden, u128::from(DIAL) * GRID)),
        };
        Self { tick: 0, store }
    }

    fn receive(&mut self, payload: u64) -> u64 {
        self.tick += 1;
        let tick = self.tick;
        match &mut self.store {
            Store::Weighted { retained, .. } => retained.receive(tick, payload),
            Store::Greedy(records) => {
                if records.len() == CAP {
                    let drop = greedy_drop(tick, CAP + 1, |i| {
                        if i == CAP { tick - 1 } else { records[i].id }
                    });
                    if drop == CAP {
                        return CAP as u64;
                    }
                    records.remove(drop);
                    records.push(Record {
                        id: tick - 1,
                        payload,
                    });
                    CAP as u64
                } else {
                    records.push(Record {
                        id: tick - 1,
                        payload,
                    });
                    0
                }
            }
            Store::Lifetime(memory) => memory.tick_fixed(tick, CAP, payload),
        }
    }

    fn retained(&self) -> impl DoubleEndedIterator<Item = Record> + '_ {
        let (records, memory) = match &self.store {
            Store::Weighted { retained, .. } => (&retained.records[..], None),
            Store::Greedy(records) => (&records[..], None),
            Store::Lifetime(memory) => (
                &[][..],
                Some(
                    memory
                        .records()
                        .map(|(id, &payload)| Record { id, payload }),
                ),
            ),
        };
        records.iter().copied().chain(memory.into_iter().flatten())
    }

    fn request(&mut self, age: u32) -> Option<Record> {
        let answer = self
            .retained()
            .rev()
            .find(|r| self.tick - r.id >= age)
            .filter(|r| usable(self.tick - r.id, age));
        if let Store::Weighted { retained, rule } = &mut self.store
            && rule.learns(self.tick)
        {
            let band = age.ilog2() as usize;
            retained.requests[band] += 1;
        }
        answer
    }
}

#[derive(Clone, Copy)]
enum Fixture {
    Stationary,
    Burst,
    AgedReturn,
}

const FIXTURES: [(&str, Fixture); 3] = [
    ("stationary", Fixture::Stationary),
    ("bursts", Fixture::Burst),
    ("aged return", Fixture::AgedReturn),
];

impl Fixture {
    fn requests(self, tick: u32, mut request: impl FnMut(u32)) {
        let salt = random(tick) >> 32;
        let recent = 1 + salt as u32 % 8;
        let (age, count) = match self {
            Self::Stationary => (recent, 1),
            Self::Burst if tick > WARM_UP && tick % 64 < 12 => (32 + salt as u32 % 64, 8),
            Self::AgedReturn if tick > WARM_UP => (256 + salt as u32 % 256, 1),
            _ => (recent, 1),
        };
        for i in 0..count {
            request((age + i).min(tick));
        }
    }
}

#[derive(Default)]
struct Score {
    queries: u32,
    misses: u32,
    work: u64,
    peak: usize,
    worst: Option<super::Factor>,
}

impl Score {
    fn step(&mut self, reader: &mut Reader, fixture: Fixture, payload: u64) {
        let work = reader.receive(payload);
        let scored = reader.tick > WARM_UP;
        fixture.requests(reader.tick, |age| {
            let found = reader.request(age);
            if scored {
                self.queries += 1;
                self.misses += u32::from(found.is_none());
            }
        });
        if scored {
            self.work += work;
            let coverage = cover(reader.tick, reader.retained().rev().map(|r| r.id));
            if self
                .worst
                .is_none_or(|worst| coverage.worst.cmp(worst).is_gt())
            {
                self.worst = Some(coverage.worst);
            }
        }
        self.peak = self.peak.max(reader.retained().count());
    }
}

pub(super) fn print() {
    println!(
        "A query pays one miss when no retained checkpoint is between its requested age and 5/4 of that age."
    );
    println!(
        "{CAP} checkpoint slots; scored on ticks {}–{END} after {WARM_UP} warm-up deliveries.",
        WARM_UP + 1
    );
    println!(
        "stream | policy | misses/queries | final slots/peak | final age reach | final ratio | worst suffix ratio | chooser work | query histogram bytes"
    );
    for (name, fixture) in FIXTURES {
        for (label, rule) in RULES {
            let mut reader = Reader::new(rule);
            let mut score = Score::default();
            for tick in 1..=END {
                score.step(&mut reader, fixture, random(tick));
            }
            let coverage = cover(END, reader.retained().rev().map(|r| r.id));
            let worst = score.worst.expect("the suffix is scored");
            let hist = if matches!(rule, Rule::Adaptive | Rule::Freeze) {
                size_of::<[u32; BANDS]>()
            } else {
                0
            };
            println!(
                "{name} | {label} | {}/{} | {}/{} | {} | {}/{} | {}/{} | {} | {hist}",
                score.misses,
                score.queries,
                coverage.count,
                score.peak,
                coverage.oldest,
                coverage.worst.0,
                coverage.worst.1,
                worst.0,
                worst.1,
                score.work
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adaptive_retention_only_answers_from_paid_slots() {
        for (_, fixture) in FIXTURES {
            for (_, rule) in RULES {
                let mut reader = Reader::new(rule);
                for t in 1..=END {
                    let before: Vec<_> = reader.retained().collect();
                    let payload = random(t ^ 0xa993_cdfa);
                    reader.receive(payload);
                    let after: Vec<_> = reader.retained().collect();
                    assert!(after.len() <= CAP);
                    assert_eq!(after.first().map(|r| r.id), Some(0));
                    assert!(
                        after
                            .iter()
                            .all(|r| before.contains(r) || *r == Record { id: t - 1, payload })
                    );
                    fixture.requests(t, |age| {
                        let expect = after.iter().rev().copied().find(|r| usable(t - r.id, age));
                        assert_eq!(reader.request(age), expect);
                    });
                }
            }
        }
    }

    #[test]
    fn adaptive_retention_is_causal_and_resumes_from_retained_state() {
        for (_, rule) in RULES {
            let mut a = Reader::new(rule);
            let mut b = Reader::new(rule);
            for t in 1..=WARM_UP {
                assert_eq!(a.receive(random(t)), b.receive(random(t)));
                Fixture::Stationary.requests(t, |age| {
                    assert_eq!(a.request(age), b.request(age));
                });
                assert!(a.retained().eq(b.retained()));
            }
            let mut resumed = a.clone();
            drop(a);
            let mut changed = b.clone();
            for t in WARM_UP + 1..=END {
                assert_eq!(resumed.receive(random(t)), b.receive(random(t)));
                Fixture::AgedReturn.requests(t, |age| {
                    assert_eq!(resumed.request(age), b.request(age));
                });
                assert!(resumed.retained().eq(b.retained()));
                changed.receive(random(t ^ 2853));
                Fixture::Burst.requests(t, |age| {
                    changed.request(age);
                });
            }
            assert!(!b.retained().eq(changed.retained()));
        }
    }

    #[test]
    fn adaptive_retention_matches_original_greedy_ids() {
        let mut reader = Reader::new(Rule::Greedy);
        let mut original = super::super::Greedy::new(CAP);
        for t in 1..=END {
            reader.receive(random(t));
            original.tick(t);
            let actual = cover(t, reader.retained().rev().map(|r| r.id));
            let expected = original.coverage(t);
            assert_eq!(actual.count, expected.count);
            assert_eq!(actual.oldest, expected.oldest);
            assert!(actual.worst.cmp(expected.worst).is_eq());
        }
    }
}
