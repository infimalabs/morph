#![no_std]
use morph::menu::{Error, Offer, Table};
use morph::partition::ordered::{Cut, Span, minimize};

#[cfg(test)]
mod decisions;

pub type Range = (usize, usize);

fn spans(start: usize, fee: Option<u128>) -> impl Fn(usize) -> Span {
    move |end| {
        let n = (end - start) as u128;
        if n > 2 {
            Span::End
        } else {
            fee.map_or(Span::Unknown, |f| Span::Cost(f + n * n))
        }
    }
}

pub fn ranges() -> [Range; 2] {
    let mut scratch = [Cut::default(); 3];
    let mut groups = minimize(3, &mut scratch, |i| spans(i, Some(3)))
        .unwrap()
        .ranges();
    let ranges = core::array::from_fn(|_| {
        let r = groups.next().unwrap();
        (r.start, r.end)
    });
    assert_eq!(groups.next(), None);
    ranges
}

pub fn menu(
    ranges: [Range; 2],
    live: Option<usize>,
    eligible: [[bool; 2]; 2],
    tariff: u32,
) -> Result<Table<2, 4>, Error> {
    let leaf = |i: usize, terms: [(u64, u64); 2]| {
        let (a, b) = ranges[i];
        let offer = |j: usize| {
            let (saving, units) = terms[j];
            (live != Some(i) && eligible[i][j]).then_some(Offer {
                spend: b - a,
                saving,
                transition: units * u64::from(tariff),
                ..Offer::default()
            })
        };
        Table::leaf(i, 0, &[Some(Offer::default()), offer(0), offer(1)])
    };
    leaf(0, [(8, 2), (5, 0)])?.join(&leaf(1, [(5, 1), (3, 1)])?)
}
