//! Four exact controls: a correct call against a deliberately incomplete one on enumerated input domains, not workload samples.
#[cfg(test)]
#[path = "control_cases/cm2.rs"]
mod cm2;
#[cfg(test)]
#[path = "control_cases/instruments.rs"]
mod instruments;
#[cfg(test)]
#[path = "control_cases/primegame.rs"]
mod primegame;
#[cfg(test)]
#[path = "control_cases/ratio_horizon.rs"]
mod ratio_horizon;

use morph::credit::{Credit, Share};
use morph::experimental::joining::{park, restore, short_next, short_prev};
use morph::partition::Partition;
use morph::split::Weights;

fn row(label: &str, hits: usize, n: usize) {
    assert!(n >= 100);
    println!(
        "{label}: {hits}/{n} ({:.2}%)",
        (100 * hits) as f64 / n as f64
    );
}

fn address() {
    let (mut exact, mut no_offset, mut n) = (0, 0, 0);
    for a in 0..=4 {
        for b in 0..=4 {
            for c in 0..=4 {
                let ends = [a, a + b, a + b + c];
                let p = Partition::from_ends(&ends).unwrap();
                for (cell, width) in [a, b, c].into_iter().enumerate() {
                    let start: u64 = [a, b, c][..cell].iter().sum();
                    for offset in 0..width {
                        let rank = start + offset;
                        let address = p.locate(rank).unwrap();
                        exact +=
                            usize::from(address == (cell, offset) && p.rank(address) == Some(rank));
                        no_offset += usize::from(p.rank((address.0, 0)) == Some(rank));
                        n += 1;
                    }
                }
            }
        }
    }
    assert!(exact == n && no_offset < exact);
    row("address / cell+offset", exact, n);
    row("address / discard offset", no_offset, n);
}

fn grant() {
    let (mut exact, mut reset, mut n) = (0, 0, 0);
    for a in 0..=16 {
        for b in 0..=16 {
            let (_, carry) = Credit::EVEN.grant(1, Share::of(a, 16 - a).unwrap());
            let share = Share::of(b, 16 - b).unwrap();
            let expected = (a + b + 8) / 16 - (a + 8) / 16;
            exact += usize::from(Credit::from_bits(carry.bits()).grant(1, share).0 == expected);
            reset += usize::from(Credit::EVEN.grant(1, share).0 == expected);
            n += 1;
        }
    }
    assert!(exact == n && reset < exact);
    row("second grant / carry", exact, n);
    row("second grant / reset", reset, n);
}

fn weights(start: u64) {
    let (mut match_ideal, mut conserved) = (0, 0);
    for i in 0..256 {
        let first = start + 2 * i;
        // Both weights are exactly representable. Only their sum can be lost.
        let input = [first as f64, 1.0];
        let budget = first + 1;
        let mut ends = Weights::of(&input).unwrap().ends(budget);
        let first_end = ends.next().unwrap();
        let total = ends.next().unwrap();
        match_ideal += usize::from(first_end == first && total == budget);
        conserved += usize::from(total == budget);
    }
    assert_eq!(conserved, 256);
    assert_eq!(match_ideal, if start == 2 { 256 } else { 0 });
    println!("two integer weights, first starts at {start}");
    row("conserves total", conserved, 256);
    row("returns ideal widths", match_ideal, 256);
}

fn windows() {
    for compatible in [true, false] {
        let (mut exact, mut zero_pair, mut n) = (0, 0, 0);
        for a in -4..4 {
            for b in -4..4 {
                for c in -4..4 {
                    // Embedded short trajectory; changing its oldest word leaves the live triple alone.
                    let entry = [a + b - c + i64::from(!compatible), c - a, a, b, c];
                    let (live, saved) = park(entry).unwrap();
                    let rewound = short_prev(short_next(live).unwrap()).unwrap();
                    exact += usize::from(restore(rewound, saved) == Some(entry));
                    zero_pair += usize::from(restore(rewound, [0, 0]) == Some(entry));
                    n += 1;
                }
            }
        }
        assert_eq!(exact, n);
        assert_eq!(zero_pair, if compatible { n } else { 0 });
        println!("restore after short detour, embedded = {compatible}");
        row("park two words", exact, n);
        row("impute zero words", zero_pair, n);
    }
}

fn main() {
    address();
    grant();
    weights(2);
    weights(1 << 53);
    windows();
}
