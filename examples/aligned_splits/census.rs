//! What can a second paid histogram tell us that a coarse one cannot?
use super::{cumulative, merge_prefixes, read};

fn rulers(scale: u64) -> ([u64; 8], [u64; 9]) {
    (
        std::array::from_fn(|i| (i as u64 + 1) * 9 * scale),
        std::array::from_fn(|i| (i as u64 + 1) * 8 * scale),
    )
}

// Same origin, units and represented ends throughout each trial. The fine
// receipt must also belong to this coarse window. No access to site or load.
fn target(
    scale: u64,
    coarse: &[u64; 8],
    epoch: usize,
    fine: Option<(usize, [u64; 9])>,
) -> Option<u64> {
    let Some((_, bins)) = fine.filter(|(stamp, _)| *stamp == epoch) else {
        return (coarse[0] == 0).then_some(0);
    };
    let (a, b) = rulers(scale);
    let mut mass = None;
    merge_prefixes(
        cumulative(&a, coarse),
        cumulative(&b, &bins),
        |lo, hi, n| {
            assert!(n >= 0);
            if (lo, hi) == (8 * scale, 9 * scale) {
                mass = Some(n as u64);
            }
        },
    );
    mass
}

fn hidden(scale: u64) {
    let (a, b) = rulers(scale);
    let mut guessed = 0;
    let mut points = [0; 255];
    for n in 0..=255 {
        if n > 0 {
            points[n - 1] = 8 * scale;
        }
        let coarse = read(&a, &points);
        let fine = read(&b, &points);
        assert_eq!(coarse, [255, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(target(scale, &coarse, 0, Some((0, fine))), Some(n as u64));
        assert_eq!(coarse[0] - fine[0], n as u64);
        guessed += usize::from((coarse[0] > 127) == (n > 127));
    }
    assert_eq!(guessed, 128);
    println!(
        "scale {scale}: 128 opposite-majority pairs; overlay and subtraction 256/256, coarse guess {guessed}/256"
    );
}

#[derive(Clone, Copy, Debug)]
enum Policy {
    Coarse,
    Fine,
    Gated,
    Needed,
}

#[derive(Default, Clone, Copy)]
struct Bill {
    reads: usize,
    misses: usize,
}

impl Bill {
    fn cost(self, price: usize) -> usize {
        self.reads + self.misses * price
    }
}

fn tape(mut digits: usize, site: u64, policy: Policy, stale: Option<usize>) -> (Bill, bool) {
    let (a, b) = rulers(1);
    let points = [site; 4];
    let mut hot = false;
    let mut guess_exact = true;
    let mut bill = Bill::default();
    let mut nonempty = 0;
    for epoch in 0..4 {
        let load = [0, 1, 3, 4][digits % 4];
        digits /= 4;
        nonempty += usize::from(load != 0);
        let source = &points[..load];
        let coarse = read(&a, source);
        bill.reads += a.len();
        hot = coarse[0] >= 4 || (hot && coarse[0] > 2);
        let buy = match policy {
            Policy::Coarse => false,
            Policy::Fine => true,
            Policy::Gated => hot,
            Policy::Needed => coarse[0] > 0,
        };
        let receipt = buy.then(|| {
            bill.reads += b.len();
            let stamp = epoch + usize::from(stale != Some(epoch));
            (stamp, read(&b, source))
        });
        let answer = target(1, &coarse, epoch + 1, receipt);
        let truth = if site == 8 { load as u64 } else { 0 };
        if matches!(policy, Policy::Needed) {
            assert_eq!(answer, (load == 0 || stale != Some(epoch)).then_some(truth));
        }
        if let Some(n) = answer {
            assert_eq!(n, truth);
        } else {
            bill.misses += 1;
        }
        guess_exact &= coarse[0] == truth;
    }
    if matches!(policy, Policy::Needed) {
        assert_eq!(bill.reads, 32 + 9 * nonempty);
    }
    (bill, guess_exact)
}

pub(super) fn witness() {
    for scale in [1, 2, 4] {
        hidden(scale);
    }
    for site in [0, 8] {
        let mut guesses = 0;
        for digits in 0..256 {
            let (bill, guessed) = tape(digits, site, Policy::Needed, None);
            assert_eq!(bill.misses, 0);
            guesses += usize::from(guessed);
        }
        assert_eq!(guesses, if site == 8 { 256 } else { 1 });
        println!("site {site}: needed exact on 256 tapes, coarse guess exact on {guesses}");
    }
    let arms = [Policy::Coarse, Policy::Fine, Policy::Gated, Policy::Needed];
    for (price, stale) in [(20, None), (20, Some(2)), (5, None)] {
        let mut totals = [Bill::default(); 4];
        let mut ranks = [[0; 3]; 4];
        for digits in 0..256 {
            let bills = arms.map(|p| tape(digits, 8, p, stale).0);
            let reference = bills[3].cost(price);
            for (i, bill) in bills.into_iter().enumerate() {
                totals[i].reads += bill.reads;
                totals[i].misses += bill.misses;
                let cost = bill.cost(price);
                ranks[i][usize::from(cost >= reference) + usize::from(cost > reference)] += 1;
            }
        }
        for (i, bill) in totals.into_iter().enumerate() {
            println!(
                "price {price} stale {stale:?} {:?}: {} reads, {} refusals, {} bill; {:?} cheaper/tied/dearer than needed",
                arms[i],
                bill.reads,
                bill.misses,
                bill.cost(price),
                ranks[i]
            );
        }
    }
}
