//! Enumerate the actual faulty words, without a graph or majority recursion.
use super::*;

fn emit(
    alphabets: &[Vec<Value>],
    row: &mut Word,
    rows: &mut Vec<Word>,
    start: usize,
    faults: usize,
) {
    rows.push(*row);
    if faults == 0 {
        return;
    }
    for (id, alphabet) in alphabets.iter().enumerate().skip(start) {
        let honest = row.values[id];
        for alternate in alphabet.iter().copied().filter(|&value| value != honest) {
            row.values[id] = alternate;
            emit(alphabets, row, rows, id + 1, faults - 1);
        }
        row.values[id] = honest;
    }
}

pub(super) fn words<const N: usize>(
    bank: &[Offer],
    cells: &[[i16; N]],
    query: Span,
    faults: usize,
) -> Vec<Word> {
    let sum = |cells: &[i16; N], (a, b): Span| cells[a..b].iter().sum::<i16>();
    let alphabets: Vec<_> = bank
        .iter()
        .map(|offer| {
            let mut values: Vec<_> = cells.iter().map(|row| Some(sum(row, offer.span))).collect();
            values.sort_unstable();
            values.dedup();
            values.push(None);
            values
        })
        .collect();
    let mut rows = Vec::new();
    for cells in cells {
        let mut row = Word {
            target: sum(cells, query),
            values: [None; MAX_REPORTS],
        };
        for (value, offer) in row.values.iter_mut().zip(bank) {
            *value = Some(sum(cells, offer.span));
        }
        emit(&alphabets, &mut row, &mut rows, 0, faults);
    }
    rows
}

fn separators(words: &[Word]) -> [bool; 1 << MAX_REPORTS] {
    let mut present = [false; 1 << MAX_REPORTS];
    for (i, a) in words.iter().enumerate() {
        for b in &words[..i] {
            if a.target != b.target {
                let different = a
                    .values
                    .iter()
                    .zip(b.values)
                    .enumerate()
                    .fold(0, |mask, (r, (x, y))| mask | (usize::from(*x != y) << r));
                present[different] = true;
            }
        }
    }
    present
}

pub(super) fn batch_corrects(words: &[Word], batch: Mask) -> bool {
    separators(words)
        .iter()
        .enumerate()
        .all(|(different, &needed)| !needed || different & usize::from(batch) != 0)
}

pub(super) fn fixed(bank: &[Offer], words: &[Word], eligible: Mask) -> Option<usize> {
    let required = separators(words);
    let required: Vec<_> = required
        .iter()
        .enumerate()
        .filter_map(|(diff, &must_hit)| must_hit.then_some(diff as Mask))
        .collect();
    (0..=eligible)
        .filter(|&batch| {
            batch & !eligible == 0 && required.iter().all(|&distinction| batch & distinction != 0)
        })
        .map(|batch| {
            bank.iter()
                .enumerate()
                .filter(|(id, _)| batch & (1 << id) != 0)
                .map(|(_, report)| report.fee)
                .sum()
        })
        .min()
}

pub(super) struct Quote {
    pub fee: usize,
    first: Option<usize>,
}

fn exact(rows: &[&Word]) -> Option<i16> {
    let first = rows.first()?.target;
    rows.iter().all(|row| row.target == first).then_some(first)
}

pub(super) fn adaptive(bank: &[Offer], rows: &[&Word], available: Mask) -> Option<Quote> {
    if exact(rows).is_some() {
        return Some(Quote {
            fee: 0,
            first: None,
        });
    }
    (0..bank.len())
        .filter_map(|id| {
            let bit = 1 << id;
            if available & bit == 0 {
                return None;
            }
            // Only the next choice is symmetric. Other independently acquired
            // copies remain in the child mask and could still be purchased later.
            if bank[..id]
                .iter()
                .enumerate()
                .any(|(j, offer)| available & (1 << j) != 0 && *offer == bank[id])
            {
                return None;
            }
            let mut replies = BTreeMap::<Value, Vec<&Word>>::new();
            for &row in rows {
                replies.entry(row.values[id]).or_default().push(row);
            }
            let worst = replies.values().try_fold(0, |most, branch| {
                adaptive(bank, branch, available ^ bit).map(|tail| most.max(tail.fee))
            })?;
            Some(Quote {
                fee: bank[id].fee + worst,
                first: Some(id),
            })
        })
        .min_by_key(|quote| quote.fee)
}

pub(super) fn run(reader: &mut Reader<'_>, words: &[Word]) -> i16 {
    let mut rows: Vec<_> = words.iter().collect();
    loop {
        let choice = adaptive(reader.bank, &rows, reader.ready & reader.unread).unwrap();
        let Some(id) = choice.first else {
            return exact(&rows).unwrap();
        };
        let Delivery::Report(value) = reader.fetch(id) else {
            unreachable!()
        };
        rows.retain(|row| row.values[id] == value);
    }
}
