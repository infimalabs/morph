//! Independent six-word stencil on the published `joining_return --order` tape.
//! No rank reader, cached verdict, switch label or published bill enters the fit.
fn fit(w: &[i64]) -> Option<i64> {
    let [a, b, c, d, e, f] = *w else {
        return None;
    };
    let cubic = d == a + b && e == b + c && f == c + d;
    let turn = c == b - a && d == c - b && e == d - c && f == e - d;
    match (cubic, turn) {
        (true, false) => Some(d + e),
        (false, true) => Some(f - e),
        (false, false) if f == a + e => Some(b + f),
        _ => None,
    }
}

fn ledger() -> [(usize, usize); 4] {
    let mut clean = [0; 36];
    clean[..3].copy_from_slice(&[1, -2, 3]);
    for t in 3..36 {
        clean[t] = clean[t - 3] + clean[t - 2];
    }
    for (t, v) in clean[12..24].iter_mut().enumerate() {
        *v += [1, 0, -1, -1, 0, 1][t % 6];
    }
    let mut bills = [(0, 0); 4];
    let mut start = 0;
    for (t, &v) in clean.iter().enumerate() {
        let w = &clean[start.max(t.saturating_sub(6))..t];
        let checked = fit(w);
        let quintic = (t >= 5).then(|| clean[t - 5] + clean[t - 1]);
        let cubic = (t >= 3).then(|| clean[t - 3] + clean[t - 2]);
        for ((miss, withheld), p) in bills.iter_mut().zip([None, checked, quintic, cubic]) {
            match p {
                None => *withheld += 1,
                Some(x) => *miss += usize::from(x != v),
            }
        }
        if checked.is_some_and(|x| x != v) {
            start = t;
        }
    }
    bills
}

pub(super) fn check() {
    let bills = ledger();
    assert_eq!(bills, [(0, 36), (2, 16), (8, 5), (14, 3)]);
    // Compare all four at endpoints, each adjacent crossing, and interiors.
    for (num, den, winners) in [
        (0, 1, 1),
        (1, 10, 3),
        (1, 4, 2),
        (6, 11, 6),
        (1, 1, 4),
        (3, 1, 12),
        (4, 1, 8),
    ] {
        let loss = bills.map(|(wrong, omit)| wrong * den + omit * num);
        let best = loss.iter().min().unwrap();
        let mask = loss
            .iter()
            .enumerate()
            .fold(0, |a, (i, x)| a | (usize::from(x == best) << i));
        assert_eq!(mask, winners);
    }
    println!(
        "36 ticks: (wrong,withheld), silence/handoff/quintic/cubic={bills:?}; adjacent minima tie at c=1/10, 6/11, 3 per withheld forecast, wrong=1."
    );
}

#[test]
fn all_enrolled_slots_set_the_withholding_crossovers() {
    check();
}
