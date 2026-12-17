//! A trend display buys one arrow after each independent acquisition.
use super::{LAWS, read, visit};
use morph::experimental::rank::{AfterMiss, Reader, Verdict};
use std::cmp::Ordering::{self, Equal, Greater, Less};

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Arrow(Ordering),
    Empty,
    Disagree,
    Exhausted,
}

fn certificate(words: &[i16], noisy: bool, budget: usize) -> (Decision, usize) {
    let (seed, tail) = words.split_first_chunk().unwrap();
    let mut decision = Decision::Empty;
    let visits = visit(&LAWS, seed, tail, noisy, budget, |_, last, next| {
        let arrow = Decision::Arrow(next.cmp(&last));
        if decision == Decision::Empty {
            decision = arrow;
        } else if decision != arrow {
            decision = Decision::Disagree;
        }
    });
    match visits {
        Some(n) => (decision, n),
        None => (Decision::Exhausted, budget),
    }
}

#[derive(Clone, Copy, Default)]
struct Bill {
    wrong: usize,
    blanks: usize,
    reads: usize,
    visits: usize,
    retained: usize, // peak observations, not work space
    forecast: usize, // peak populated words used by a point prediction
}

impl Bill {
    fn score(&mut self, arrow: Option<Ordering>, truth: Ordering) {
        match arrow {
            Some(sign) => self.wrong += usize::from(sign != truth),
            None => self.blanks += 1,
        }
    }

    fn cost(self, blank: usize) -> usize {
        1000 * self.wrong + self.reads + self.visits + blank * self.blanks
    }
}

// Only this function makes decisions; its input stops before the target.
fn predict(words: &[i16], noisy: bool, bills: &mut [Bill; 4]) -> [Option<Ordering>; 4] {
    let (decision, visits) = certificate(words, noisy, 243);
    bills[0].visits += visits;
    let joint = match decision {
        Decision::Arrow(sign) => Some(sign),
        _ => None,
    };
    let coefficients = LAWS
        .iter()
        .map(|l| {
            if l.reciprocal {
                vec![-1, 0, l.q, 1]
            } else {
                vec![-1, -l.q, 0, 1]
            }
        })
        .collect();
    let mut reader = Reader::new(
        coefficients,
        words.len(),
        u64::from(noisy),
        AfterMiss::Slide,
    )
    .unwrap();
    let mut point = None;
    for (tick, &word) in words.iter().enumerate() {
        if tick >= 3 {
            bills[1].visits += LAWS.len(); // one residual test per law, per eligible prefix
        }
        point = match reader.push(i64::from(word)) {
            Verdict::Forecast { value, .. } | Verdict::StepDown { value, .. } => {
                bills[1].forecast = 3;
                Some(value.cmp(&i64::from(word)))
            }
            Verdict::Overflow => panic!("fixture exceeds word range"),
            _ => None,
        };
    }
    for bill in &mut bills[..2] {
        bill.reads += words.len();
        bill.retained = bill.retained.max(words.len());
    }
    [joint, point, Some(Equal), None]
}

pub(super) fn run() {
    println!(
        "Trend display: raise, hold or lower an arrow for the next latent change, or leave it blank. One signed integer read per tick at a known zero. One request per episode after the given prefix; all acquisition is billed."
    );
    println!(
        "Nine cubics: next=a+q*b or a-q*c for q=-2..2 (unity counted once). Integer seeds within ±e of the first three readings; the same hard bound applies throughout. Five exact episodes, then one with e=1. Search cap: 243 law/seed visits."
    );
    println!(
        "Costs in credits: wrong arrow 1000, blank c (caller price 100), correct 0, each read and each candidate visit 1. No charge for storage. Repeating the last value always means hold; neither hold nor blank needs a read."
    );

    let exact = read(&[10, 1, 1, 9], false).unwrap();
    assert_eq!(exact.laws.count_ones(), 2);
    assert_eq!(exact.next, [-8, 0].into());
    assert_eq!(
        certificate(&[10, 1, 1, 9], false, 9),
        (Decision::Arrow(Less), 9)
    );
    assert_eq!(
        certificate(&[-10, -1, -1, -9], false, 9).0,
        Decision::Arrow(Greater)
    );
    assert_eq!(certificate(&[0, 0, 0, 1], false, 9).0, Decision::Empty);
    assert_eq!(certificate(&[1, 0, 0, 1], false, 9).0, Decision::Disagree);
    assert_eq!(
        certificate(&[10, 1, 1, 9], false, 8),
        (Decision::Exhausted, 8)
    );
    println!(
        "Exact [10,1,1,9]: next -8 or 0, both down. [0,0,0,1]: empty. [1,0,0,1]: directions disagree. Cap eight on the first prefix: exhausted, not down."
    );

    // Each label is a separate hidden trajectory, including the unobserved next tick.
    let episodes: &[(&[i16], &[i16], bool)] = &[
        (&[10, 1, 1, 9], &[10, 1, 1, 9, 0], false),
        (&[-10, -1, -1, -9], &[-10, -1, -1, -9, 8], false),
        (&[0, 0, 0, 0], &[0, 0, 0, 0, 0], false),
        (&[1, 0, 0, 1], &[1, 0, 0, 1, 0], false),
        (&[1, 2, 3, 3], &[1, 2, 3, 3, 5], false),
        (
            &[9, 9, 1, 11, 11, 1, 9],
            &[10, 10, 1, 10, 10, 1, 10, 10],
            true,
        ),
    ];
    let mut bills = [Bill::default(); 4];
    for &(words, latent, noisy) in episodes {
        let arrows = predict(words, noisy, &mut bills);
        assert_eq!(latent.len(), words.len() + 1);
        assert!(
            words
                .iter()
                .zip(latent)
                .all(|(&m, &x)| m.abs_diff(x) <= u16::from(noisy))
        );
        assert!(LAWS.iter().any(|law| {
            latent
                .windows(4)
                .all(|w| law.next([w[0].into(), w[1].into(), w[2].into()]) == i64::from(w[3]))
        }));
        let t = words.len();
        let truth = latent[t].cmp(&latent[t - 1]);
        if noisy {
            // The latent level stays at ten while the measured continuation rises from nine.
            assert_eq!(arrows[..2], [Some(Equal), Some(Greater)]);
        }
        for (bill, arrow) in bills.iter_mut().zip(arrows) {
            bill.score(arrow, truth);
        }
    }
    for (name, b) in ["joint", "point", "hold", "blank"].iter().zip(bills) {
        println!(
            "{name}: {} wrong, {} blank, {} reads, {} visits; peak retained readings {}, point forecast words {}; loss {} + {}c, total {} at c=100",
            b.wrong,
            b.blanks,
            b.reads,
            b.visits,
            b.retained,
            b.forecast,
            b.cost(0),
            b.blanks,
            b.cost(100)
        );
    }
    // These four affine bills determine every price, not just the sample at 100.
    assert_eq!(
        bills.map(|b| (b.cost(0), b.blanks)),
        [(315, 1), (1108, 4), (4000, 0), (0, 6)]
    );
    println!(
        "For c ≥ 0: blank wins below 63; blank and joint tie at 63; joint wins from there to 3685; joint and hold tie at 3685; hold wins above. Point is dominated by joint. This prices the six fixture arrows, not a deployment."
    );
}
