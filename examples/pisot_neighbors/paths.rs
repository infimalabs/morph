//! Scorer only: open every prefix after the causal forecasts have been made.
use super::*;

fn floors<const N: usize>(
    entry: usize,
    fee: i64,
    rows: impl Iterator<Item = [i64; N]>,
) -> (i64, i64) {
    // Cost to enter each count from the common boundary, before the first bill.
    let mut end: [i64; N] = array::from_fn(|k| fee * i64::from(k != entry));
    let mut free = 0;
    for row in rows {
        free += row.iter().min().unwrap();
        let change = end.iter().min().unwrap() + fee;
        for (stay, bill) in end.iter_mut().zip(row) {
            *stay = (*stay).min(change) + bill;
        }
    }
    (free, *end.iter().min().unwrap())
}

pub(super) fn report(
    name: &str,
    view: [Reader; 2],
    offers: &Offers<'_>,
    tree: &[Node],
    arms: &[Scored; 7],
) {
    let entry = arms[ADAPT].entry;
    let rows = (SPLIT..offers.x.len()).map(|target| {
        let t = target - 1;
        let truth = direction(offers.x, target);
        let mut node = direction(offers.x, t);
        array::from_fn::<_, 5, _>(|k| {
            if k > 0 {
                node = child(node, offers.open(t, k - 1));
            }
            k as i64 + LOSS as i64 * i64::from(tree[node].guess != truth)
        })
    });
    let fee = SWITCH as i64;
    let (free, paid) = floors(entry, fee, rows);
    // Fixed arms finished training already at k: their held bills contain no switches.
    let fixed = (0..5)
        .map(|k| held(&arms[k]) + fee * i64::from(k != entry))
        .min()
        .unwrap();
    let causal = held(&arms[ADAPT]);
    assert!(free <= paid && paid <= fixed && paid <= causal);
    println!(
        "{name} {view:?} path millibills entry={entry} switch={fee} free={free} paid={paid} fixed={fixed} causal={causal} tariff_effect={} causal_gap={}",
        paid - free,
        causal - paid
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_floor_matches_all_short_schedules_including_the_entry_switch() {
        // One bit per tick: enumerate every two-count path, paying for each edge directly.
        fn literal(rows: &[[i64; 2]], entry: usize, fee: i64) -> i64 {
            (0..1_usize << rows.len())
                .map(|bits| {
                    let mut prev = entry;
                    rows.iter()
                        .enumerate()
                        .map(|(t, row)| {
                            let k = (bits >> t) & 1;
                            let bill = row[k] + if k == prev { 0 } else { fee };
                            prev = k;
                            bill
                        })
                        .sum()
                })
                .min()
                .unwrap()
        }
        for (rows, entry, fee, expected) in [
            (&[[2, 2]][..], 1, 10, 2),                    // tied observations
            (&[[6, 0]], 0, 2, 2),                         // first tick switches
            (&[[6, 0]], 1, 2, 0),                         // same menu, different entry
            (&[[0, 9], [4, 0], [0, 9]], 0, 3, 4),         // stay through a short excursion
            (&[[0, 9], [4, 0], [4, 0], [0, 9]], 0, 3, 6), // switch and return
            (&[[0, 9], [4, 0], [0, 9]], 0, 0, 0),
            (&[[0, 9], [4, 0], [4, 0]], 0, 20, 8),
        ] {
            assert_eq!(literal(rows, entry, fee), expected);
            assert_eq!(
                floors(entry, fee, rows.iter().copied()),
                (literal(rows, entry, 0), expected)
            );
        }
    }
}
