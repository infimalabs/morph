//! Exact replies, paid in advance or stopped on delivered evidence.
use std::collections::BTreeMap;

#[path = "report_adaptive_oracle.rs"]
mod oracle;

const MAX_REPORTS: usize = 9;
type Span = (usize, usize);
type Mask = u16;
type Value = Option<i16>; // None: outside this receipt's honest alphabet

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Offer {
    span: Span,
    fee: usize,
}

fn offer(a: usize, b: usize, fee: usize) -> Offer {
    Offer { span: (a, b), fee }
}

fn full(offers: &[Offer]) -> Mask {
    (1 << offers.len()) - 1
}

#[derive(Clone, Copy, Debug)]
struct Word {
    values: [Value; MAX_REPORTS],
    target: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Delivery {
    Report(Value),
    Timeout,
}

struct Reader<'a> {
    bank: &'a [Offer],
    word: &'a Word,
    ready: Mask,
    unread: Mask,
    fee: usize,
    trace: Vec<(usize, Delivery)>,
}

impl<'a> Reader<'a> {
    fn new(bank: &'a [Offer], word: &'a Word, ready: Mask) -> Self {
        Self {
            bank,
            word,
            ready,
            unread: full(bank),
            fee: 0,
            trace: Vec::new(),
        }
    }

    fn fetch(&mut self, id: usize) -> Delivery {
        assert_ne!(self.unread & (1 << id), 0);
        self.unread ^= 1 << id;
        self.fee += self.bank[id].fee;
        let delivery = if self.ready & (1 << id) == 0 {
            Delivery::Timeout
        } else {
            Delivery::Report(self.word.values[id])
        };
        self.trace.push((id, delivery));
        delivery
    }

    fn cell(&mut self, index: usize) -> Value {
        let id = self
            .bank
            .iter()
            .enumerate()
            .position(|(i, offer)| self.unread & (1 << i) != 0 && offer.span == (index, index + 1))
            .unwrap();
        let Delivery::Report(answer) = self.fetch(id) else {
            panic!("late singleton")
        };
        answer
    }

    fn singleton(&mut self, cell: usize, remaining: &mut usize) -> i16 {
        let mut count = BTreeMap::new();
        for used in 1.. {
            let value = self.cell(cell);
            let votes = count.entry(value).or_insert(0);
            *votes += 1;
            if *votes > *remaining {
                *remaining -= used - *votes;
                return value.unwrap();
            }
        }
        unreachable!()
    }
}

fn singleton_bank<const N: usize>(faults: usize) -> Vec<Offer> {
    (0..N)
        .flat_map(|i| std::iter::repeat_n(offer(i, i + 1, 1), 2 * faults + 1))
        .collect()
}

fn check_singletons<const N: usize>(cells: &[[i16; N]], faults: usize) {
    let bank = singleton_bank::<N>(faults);
    let all = full(&bank);
    let words = oracle::words(&bank, cells, (0, N), faults);
    let rows: Vec<_> = words.iter().collect();
    let adaptive = (faults + 1) * N + faults;
    assert_eq!(
        oracle::fixed(&bank, &words, all),
        Some((2 * faults + 1) * N)
    );
    assert_eq!(oracle::adaptive(&bank, &rows, all).unwrap().fee, adaptive);
    let worst_trace = words
        .iter()
        .map(|word| {
            let mut reader = Reader::new(&bank, word, all);
            let mut budget = faults;
            let answer: i16 = (0..N).map(|i| reader.singleton(i, &mut budget)).sum();
            assert_eq!(answer, word.target);
            reader.fee
        })
        .max();
    assert_eq!(worst_trace, Some(adaptive));
}

#[test]
fn report_adaptive_singletons_spend_verified_faults_only() {
    check_singletons(&[[0], [4]], 1);
    check_singletons(&[[0], [4]], 2);
    check_singletons(&[[0, -1], [0, 3], [2, -1], [2, 3]], 1);

    let bank = singleton_bank::<1>(1);
    let mut word = Word {
        values: [Some(4); MAX_REPORTS],
        target: 4,
    };
    let mut agreed = Reader::new(&bank, &word, full(&bank));
    assert_eq!(agreed.singleton(0, &mut 1), 4);
    assert_eq!(agreed.fee, 2);
    word.values[0] = None;
    let mut disagreed = Reader::new(&bank, &word, full(&bank));
    assert_eq!(disagreed.singleton(0, &mut 1), 4);
    assert_eq!(disagreed.fee, 3);
}

fn fork(reader: &mut Reader<'_>) -> i16 {
    let first = reader.cell(0);
    let second = reader.cell(0);
    let (branch, mut budget) = if first == second {
        (first, 1)
    } else {
        (reader.cell(0), 0)
    };
    let branch = branch.unwrap();
    branch + reader.singleton(if branch == 0 { 1 } else { 2 }, &mut budget)
}

#[test]
fn report_adaptive_correlated_fork_has_sharp_worst_fee_five() {
    let bank = singleton_bank::<3>(1);
    let all = full(&bank);
    let worlds = [[0, 0, 0], [0, 1, 0], [2, 0, 0], [2, 0, 1]];
    let words = oracle::words(&bank, &worlds, (0, 3), 1);
    let rows: Vec<_> = words.iter().collect();
    assert_eq!(oracle::fixed(&bank, &words, all), Some(9));
    assert_eq!(oracle::adaptive(&bank, &rows, all).unwrap().fee, 5);
    assert_eq!(
        words
            .iter()
            .map(|word| {
                let mut reader = Reader::new(&bank, word, all);
                assert_eq!(fork(&mut reader), word.target);
                reader.fee
            })
            .max(),
        Some(5)
    );
}

#[test]
fn report_adaptive_prices_signed_overlaps_and_a_paid_timeout() {
    let bank = [
        offer(0, 2, 1),
        offer(0, 2, 1),
        offer(1, 2, 2),
        offer(1, 2, 2),
        offer(0, 1, 4),
        offer(0, 2, 3),
    ];
    let ready = full(&bank) ^ (1 << 5); // The final acquisition has not delivered by cutoff.
    let words = oracle::words(&bank, &[[0, 0], [0, 1], [1, 0], [1, 1]], (0, 1), 1);
    let rows: Vec<_> = words.iter().collect();
    let prepaid = oracle::fixed(&bank, &words, ready).unwrap();
    assert_eq!(prepaid, 10);
    let worst = oracle::adaptive(&bank, &rows, ready).unwrap().fee;
    let before_direct = ready ^ (1 << 4);
    assert_eq!(oracle::fixed(&bank, &words, before_direct), None);
    assert!(oracle::adaptive(&bank, &rows, before_direct).is_none());
    let realized = words
        .iter()
        .map(|word| {
            let mut reader = Reader::new(&bank, word, ready);
            let answer = oracle::run(&mut reader, &words);
            assert_eq!(answer, word.target);
            reader.fee
        })
        .max();
    assert_eq!(realized, Some(worst));

    let clean = oracle::words(&bank, &[[0, 1]], (0, 1), 0)[0];
    let mut on_time = Reader::new(&bank, &clean, ready);
    assert_eq!(oracle::run(&mut on_time, &words), clean.target);
    let clean_fee = on_time.fee;
    assert!(clean_fee < prepaid);
    let mut reader = Reader::new(&bank, &clean, ready);
    assert_eq!(reader.fetch(5), Delivery::Timeout);
    assert_eq!(oracle::run(&mut reader, &words), clean.target);
    assert_eq!(reader.trace[1..], on_time.trace);
    assert_eq!(reader.fee, clean_fee + bank[5].fee);

    // At the shorter deadline the same reports fit only in one batch.
    // Commit to the full bank before receiving even the first value.
    assert!(oracle::batch_corrects(&words, ready));
    assert!(!oracle::batch_corrects(&words, before_direct));
    let mut batch = Reader::new(&bank, &clean, ready);
    for id in 0..bank.len() {
        if ready & (1 << id) != 0 {
            assert_eq!(batch.fetch(id), Delivery::Report(clean.values[id]));
        }
    }
    assert_eq!(batch.fee, prepaid);
    println!(
        "signed trace {:?}: clean {}, charged with timeout {}, worst {}, one batch {}",
        reader.trace, clean_fee, reader.fee, worst, prepaid
    );
}
