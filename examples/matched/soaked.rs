//! Match waiting, refusals and unfinished jobs before comparing worker rent.

use super::soaked_branches::open;
use super::{
    DAY, DIVISIONS, SLACK, STRICT, Size, WARM, cheapest, completed, divide, fixed, follow, least,
};

#[derive(Clone, Copy)]
struct Choice {
    width: usize,
    fixed: Option<(u64, usize)>,
}

fn train(rows: &[Vec<u64>], warm: u64, busy: bool) -> Choice {
    let size = follow(warm + 1, SLACK);
    if !busy {
        let ours = least(size, warm, rows);
        let rival = cheapest(&fixed(warm, rows), DIVISIONS, ours.out.waited);
        return Choice {
            width: ours.place,
            fixed: rival.map(|r| (r.pool, r.place)),
        };
    }
    let run = |size, place| open(rows, 1, warm, size, divide(place));
    let (width, ours) = (STRICT.len()..DIVISIONS)
        .map(|w| (w, run(size, w)))
        .min_by_key(|(w, r)| (r.waited, *w))
        .unwrap();
    let mut rival = None;
    for n in 6..=10 {
        for p in 0..DIVISIONS {
            let r = run(Size::Fixed(n), p);
            if r.waited <= ours.waited && r.shed <= ours.shed && r.end <= ours.end {
                let candidate = (r.paid, n, p);
                if rival.is_none_or(|old| candidate < old) {
                    rival = Some(candidate);
                }
            }
        }
    }
    Choice {
        width,
        fixed: rival.map(|(_, n, p)| (n, p)),
    }
}

fn score(rows: &[Vec<u64>], warm: u64, choice: Choice, busy: bool) -> Option<(u64, u64, bool)> {
    let (n, p) = choice.fixed?;
    let run = |size, place| {
        if busy {
            let r = open(rows, 1, warm, size, divide(place));
            Some((r.paid, [r.waited, r.shed, r.end]))
        } else {
            completed(size, warm, divide(place), rows)
                .map(|r| (r.paid as u64, [r.waited as u64, 0, 0]))
        }
    };
    let ours = run(follow(warm + 1, SLACK), choice.width)?;
    let rival = run(Size::Fixed(n), p)?;
    Some((
        ours.0,
        rival.0,
        rival.1.iter().zip(ours.1).all(|(&a, b)| a <= b),
    ))
}

pub(super) fn print(rows: &[Vec<u64>]) {
    super::soaked_branches::print_stock(rows[0].len(), 1);
    println!(
        "Width chosen by least waiting, narrowest on ties. Fixed size and division chosen by least rent at no more waiting; in open service also no more refused or remaining. Each daily trial starts under its host's own entry contract. No matching rival is not a win."
    );
    for warm in WARM {
        for busy in [false, true] {
            let host = if busy { "open" } else { "finite" };
            let pair = score(rows, warm, train(rows, warm, busy), busy);
            println!(
                "{host} warm {warm}: whole week (follower rent, fixed rent, service matched) {pair:?}"
            );
            let mut totals = [0; 2];
            let (mut priced, mut matched) = (0, 0);
            for (before, day) in rows.chunks_exact(DAY).zip(rows[DAY..].chunks_exact(DAY)) {
                if let Some((a, b, ok)) = score(day, warm, train(before, warm, busy), busy) {
                    totals[0] += a;
                    totals[1] += b;
                    priced += 1;
                    matched += usize::from(ok);
                }
            }
            println!(
                "  kept from previous day: rent {totals:?}, {priced}/6 priced and {matched}/6 matched on the judged day"
            );
        }
    }
}
