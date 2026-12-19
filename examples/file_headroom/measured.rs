use super::{history::Frame, *};
use std::path::Path;

const WARM: usize = 16;
const START: usize = WARM + 48;
const END: usize = START + 56;
const HORIZON: usize = 8;
const CUT: std::ops::Range<usize> = START + 16..END - 16;
const SERVICE: i64 = 16;
// One current inventory lookup per file, plus one per historical size used.
const READS: [i64; RULES] = [1, 1, 2, 3, 3, 3, 1, 1];

pub(super) fn prepare(prefix: &[Frame], cap: i64, previous: Option<&Round>) -> Round {
    let t = prefix.len() - 1;
    let at = |lag| &prefix[t.saturating_sub(lag)].files;
    grants(at(0), at(4), at(WARM), cap, previous)
}

#[derive(Default)]
struct Sample {
    bills: [Bill; RULES],
    files: i64,
    empty: usize,
}

impl Sample {
    fn add(&mut self, bills: [Bill; RULES], files: usize, cap: i64) {
        self.files += files as i64;
        self.empty += usize::from(bills[0].demand == 0);
        for (total, b) in self.bills.iter_mut().zip(bills) {
            assert_eq!(b.unused + b.demand - b.durable_short - b.temp_short, cap);
            total.add(b);
        }
    }

    fn cost(&self, rule: usize) -> i64 {
        let b = self.bills[rule];
        b.priced() + self.files * READS[rule] + SERVICE * b.requests
    }

    fn simple(&self) -> usize {
        [0, 1, 2, STICKY]
            .into_iter()
            .min_by_key(|&r| self.cost(r))
            .unwrap()
    }

    fn report(&self, basis: &str, frozen: usize) {
        let first = self.bills[0];
        println!(
            "{basis}: empty={} demand={} lasting={} frozen={}",
            self.empty, first.demand, first.lasting, NAMES[frozen]
        );
        println!(
            "rule lasting-short temporary-short unused movement reads central-requests cost16"
        );
        for (r, b) in self.bills.iter().enumerate() {
            println!(
                "{} {} {} {} {} {} {} {}",
                NAMES[r],
                b.durable_short,
                b.temp_short,
                b.unused,
                b.moves,
                self.files * READS[r],
                b.requests,
                self.cost(r)
            );
        }
        // All local rules share the same birth service. Only the pool takes
        // additional requests, so changing its price cannot reorder locals.
        let best = self.simple();
        let extra = self.bills[POOL].requests - self.bills[best].requests;
        let room = self.cost(best) - self.cost(POOL) + SERVICE * extra;
        println!(
            "best simple={} pool advantage before extra service={room} minus {extra} * price16",
            NAMES[best]
        );
    }
}

fn evaluate(h: &[Frame], frozen: Option<usize>) -> usize {
    assert_eq!(h.len(), END + HORIZON + 1);
    let mut previous = None;
    let mut training = Sample::default();
    let mut net = Sample::default();
    let mut gross = Sample::default();
    let mut selected = frozen;
    let mut quiet = 0;
    for t in 0..END {
        if t == START && selected.is_none() {
            selected = Some(training.simple());
        }
        let now = &h[t].files;
        let cap = headroom(now) / if CUT.contains(&t) { 2 } else { 1 };
        let round = prepare(&h[..=t], cap, previous.as_ref());
        let tune = frozen.is_none() && (WARM..START - HORIZON).contains(&t);
        if tune || t >= START {
            let child = &h[t + 1].files;
            let mut demand = needs(now, child, &h[t + 1 + HORIZON].files);
            let score = |rows: &[Need]| {
                totals(
                    now,
                    &h[t - 1].files,
                    &round,
                    previous.as_ref().unwrap(),
                    rows,
                )
            };
            let sample = if tune {
                &mut training
            } else {
                quiet += usize::from(std::rc::Rc::ptr_eq(now, child));
                gross.add(score(&demand), now.len(), cap);
                &mut net
            };
            deduct_shrink(&mut demand, (mass(child) - mass(now)).max(0));
            sample.add(score(&demand), now.len(), cap);
        }
        previous = Some(round);
    }
    let rule = selected.unwrap();
    println!(
        "scored={} quiet={} full/half/full=16/24/16",
        END - START,
        quiet
    );
    net.report("net", rule);
    gross.report("gross", rule);
    rule
}

pub(super) fn compare(json: &Path, bytes: &Path) -> Result<(), String> {
    let rule = evaluate(&repository::load(json, repository::JSON)?, None);
    evaluate(&repository::load(bytes, repository::BYTES)?, Some(rule));
    Ok(())
}
