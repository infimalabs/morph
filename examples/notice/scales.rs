//! Two pairs of classes share eight slots. Only the lifetime of their rate histories varies.

const TICKS: usize = 48;
const SPAN: i32 = 4;
const QUARTERS: i32 = 4;
type Pair = [i32; 2];

#[derive(Clone, Copy, Debug)]
enum Rule {
    Immediate,
    Shallow,
    Always,
    Global,
    Local,
    // Act only when Local would; pay to keep both histories hot throughout.
    LocalHot,
}

#[derive(Default)]
struct Block {
    count: i32,
    sum: i32,
    held: Option<i32>,
}

impl Block {
    // A sum over SPAN quarter-unit readings represents their mean in sixteenths.
    fn read(&mut self, reading: i32) -> Option<i32> {
        self.count += 1;
        self.sum += reading;
        if self.count == SPAN {
            self.held = Some(self.sum);
            self.count = 0;
            self.sum = 0;
        }
        self.held
    }
}

// A signed remainder preserves fractional demand without ever issuing a fractional job or slot.
fn whole(remainder: &mut i32, increment: i32, unit: i32) -> i32 {
    *remainder += increment;
    let step = *remainder / unit;
    *remainder %= unit;
    step
}

fn split(offset: Pair) -> [i32; 4] {
    let [a, b] = offset;
    [2 + a, 2 - a, 2 + b, 2 - b]
}

#[derive(Default)]
struct Bill {
    served: i32,
    waiting: i32,
    moved: i32,
    changed: i32,
    detects: i32,
    carries: i32,
    updates: i32,
    births: i32,
    retires: i32,
    warming: i32,
}

fn replay(readings: &[Pair; TICKS], jobs: &[[i32; 4]; TICKS], rule: Rule) -> (Bill, [u8; TICKS]) {
    let mut bill = Bill::default();
    let mut field = [0; TICKS];
    let mut blocks = [None, None];
    let mut carry = [0; 2];
    let mut last = [0; 2];
    let mut previous_slots = [0; 2];
    let mut queue = [0; 4];
    for (t, arrivals) in jobs.iter().enumerate() {
        let mut slots = [0; 2];
        if t > 0 {
            let seen = readings[t - 1];
            let mut use_slow = [false; 2];
            match rule {
                Rule::Immediate | Rule::Shallow => (),
                Rule::Always => use_slow.fill(true),
                Rule::Local | Rule::LocalHot | Rule::Global => {
                    for i in 0..2 {
                        use_slow[i] = seen[i] != 0 && seen[i] == last[i];
                    }
                    bill.detects += 2;
                    last = seen;
                    if matches!(rule, Rule::Global) {
                        use_slow = [use_slow.contains(&true); 2];
                    }
                }
            }
            for i in 0..2 {
                let mut rate = seen[i] * SPAN;
                if use_slow[i] || matches!(rule, Rule::LocalHot) {
                    field[t] |= 1 << i;
                    bill.births += i32::from(blocks[i].is_none());
                    let held = blocks[i].get_or_insert_with(Block::default).read(seen[i]);
                    bill.updates += 1;
                    if use_slow[i] {
                        if let Some(mean) = held {
                            rate = mean;
                        } else {
                            bill.warming += 1;
                        }
                    }
                } else if blocks[i].take().is_some() {
                    bill.retires += 1;
                }
                if matches!(rule, Rule::Immediate) {
                    slots[i] = rate / (QUARTERS * SPAN);
                } else {
                    slots[i] = whole(&mut carry[i], rate, QUARTERS * SPAN);
                    bill.carries += 1;
                }
                bill.moved += (slots[i] - previous_slots[i]).abs();
            }
        }
        bill.changed += i32::from(slots != [0; 2]);
        previous_slots = slots;
        for ((q, &arrived), grant) in queue.iter_mut().zip(arrivals).zip(split(slots)) {
            *q += arrived;
            let served = grant.min(*q);
            *q -= served;
            bill.served += served;
            bill.waiting += *q;
        }
    }
    (bill, field)
}

fn report(name: &str, rates: [Pair; TICKS]) {
    // Materialize integer jobs once. Quantizing a reading must never quantize away a job.
    let mut remainder = [0; 2];
    let jobs = rates.map(|rate| {
        split(std::array::from_fn(|i| {
            whole(&mut remainder[i], rate[i], QUARTERS)
        }))
    });
    for (label, readings) in [
        ("quarters", rates),
        ("whole", rates.map(|r| r.map(|x| x / QUARTERS * QUARTERS))),
    ] {
        println!(
            "\n{name}, {label}: rule | served (delta) | wait (delta) | slots moved | changed ticks | detector/carry/block updates | births/retirements/cold reads | resident field tick:mask"
        );
        let mut baseline = (0, 0);
        for rule in [
            Rule::Immediate,
            Rule::Shallow,
            Rule::Always,
            Rule::Global,
            Rule::Local,
            Rule::LocalHot,
        ] {
            let (b, field) = replay(&readings, &jobs, rule);
            if matches!(rule, Rule::Immediate) {
                baseline = (b.served, b.waiting);
            }
            print!(
                "{rule:?} | {} ({:+}) | {} ({:+}) | {} | {} | {}/{}/{} | {}/{}/{} |",
                b.served,
                b.served - baseline.0,
                b.waiting,
                b.waiting - baseline.1,
                b.moved,
                b.changed,
                b.detects,
                b.carries,
                b.updates,
                b.births,
                b.retires,
                b.warming
            );
            for (t, mask) in field.iter().enumerate() {
                if t == 0 || field[t - 1] != *mask {
                    print!(" {t}:{mask:02b}");
                }
            }
            println!();
        }
    }
}

pub(super) fn print() {
    println!(
        "48 ticks, four classes, eight whole jobs and eight slots each tick. Reading after service: a signed quarter-job rate shift within each pair, not the realized arrivals. No drain or queue feedback."
    );
    println!(
        "Wait = unfinished jobs after each tick summed in job-ticks; moved = slots reassigned within a pair. Changed compares commands to Immediate. Mask bits: pair 1/right, pair 2/left. One resident history-tick = one block update. No catch-up or state restored. No caller settings."
    );
    let alternating = |t| if t % 2 == 0 { 1 } else { -1 };
    report("persistent", [[1, -1]; TICKS]);
    report(
        "canceling",
        std::array::from_fn(|t| [alternating(t), -alternating(t)]),
    );
    report(
        "returning",
        std::array::from_fn(|t| {
            if t / 12 % 2 == 0 {
                [1, alternating(t)]
            } else {
                [alternating(t), -1]
            }
        }),
    );
}
