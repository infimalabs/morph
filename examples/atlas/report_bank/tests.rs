use super::*;

// Independent oracle: stay on the original boundaries. Enumerate paid
// subsets, then test all separating cuts that don't split a fixed cell.
fn by_cuts(offers: &[Offer]) -> Option<Cost> {
    let cuts = (0usize..1 << (CELLS.len() + 1)).filter(|&side| {
        bit(side, QUERY.0) != bit(side, QUERY.1)
            && FIXED
                .iter()
                .enumerate()
                .all(|(i, cell)| cell.is_none() || bit(side, i) == bit(side, i + 1))
    });
    let mut best = None;
    for subset in 0..1 << offers.len() {
        let selected = || offers.iter().enumerate().filter(|&(i, _)| bit(subset, i));
        if selected().any(|(_, r)| {
            !r.allowed || r.epoch != EPOCH || r.sealed > ISSUE || r.arrival > DEADLINE
        }) {
            continue;
        }
        let cost = (
            selected().map(|(_, r)| i64::from(r.fee)).sum(),
            i64::from(subset.count_ones()),
        );
        if best.is_some_and(|old| old <= cost) {
            continue;
        }
        if cuts.clone().all(|side| {
            selected()
                .filter(|(_, r)| bit(side, r.span.0) != bit(side, r.span.1))
                .count()
                >= CORRECTION_PATHS
        }) {
            best = Some(cost);
        }
    }
    best
}

fn bit(mask: usize, i: usize) -> bool {
    mask & (1 << i) != 0
}

fn check_certificate(offers: &[Offer], layout: &Layout, certificate: &Certificate) -> Cost {
    let mut selected = 0;
    let mut fee = 0;
    for path in &certificate.paths {
        let mut at = layout.span(QUERY).0.0;
        for &Leg { id, sign } in path {
            let offer = offers[id];
            assert!(offer.available());
            assert!(!bit(selected, id));
            selected |= 1 << id;
            fee += i64::from(offer.fee);
            let ((a, b), _) = layout.span(offer.span);
            assert_ne!(a, b);
            let (from, to) = if sign == 1 { (a, b) } else { (b, a) };
            assert_eq!(at, from);
            at = to;
        }
        assert_eq!(at, layout.span(QUERY).0.1);
    }
    (fee, i64::from(selected.count_ones()))
}

// Buy the shortest remaining simple path and permanently remove its edges.
fn walk(
    edges: &[Edge],
    blocked: usize,
    seen: usize,
    at: usize,
    to: usize,
) -> Option<(Cost, usize)> {
    if at == to {
        return Some(((0, 0), 0));
    }
    edges
        .iter()
        .enumerate()
        .filter_map(|(id, edge)| {
            let (a, b) = edge.ends;
            let next = if a == at {
                b
            } else if b == at {
                a
            } else {
                return None;
            };
            if bit(blocked, id) || bit(seen, next) {
                return None;
            }
            let ((fee, packets), rest) = walk(edges, blocked, seen | (1 << next), next, to)?;
            Some(((fee + i64::from(edge.fee), packets + 1), rest | (1 << id)))
        })
        .min()
}

fn greedy(offers: &[Offer], layout: &Layout) -> Option<Cost> {
    let edges: Vec<_> = offers
        .iter()
        .map(|offer| Edge {
            ends: layout.span(offer.span).0,
            fee: offer.fee,
        })
        .collect();
    let ((from, to), _) = layout.span(QUERY);
    let mut blocked = 0;
    let mut bill = (0, 0);
    for _ in 0..CORRECTION_PATHS {
        let (cost, used) = walk(&edges, blocked, 1 << from, from, to)?;
        blocked |= used;
        bill = (bill.0 + cost.0, bill.1 + cost.1);
    }
    Some(bill)
}

#[test]
fn report_bank_beats_sequential_purchases_and_matches_subset_cuts() {
    let layout = Layout::new(FIXED);
    let mut offers = bank();
    let certificate = Certificate::buy(&offers, &layout).unwrap();
    assert!(certificate.legs().any(|leg| leg.sign == -1));
    assert_eq!(check_certificate(&offers, &layout, &certificate), (10, 5));
    assert_eq!(greedy(&offers, &layout), Some((10, 6)));
    assert_eq!(by_cuts(&offers), Some((10, 5)));

    offers[2].allowed = false;
    let certificate = Certificate::buy(&offers, &layout).unwrap();
    assert_eq!(check_certificate(&offers, &layout, &certificate), (11, 5));
    assert_ne!(layout.span(offers[5].span).1, layout.span(offers[6].span).1);
    offers[7].arrival += 1;
    let certificate = Certificate::buy(&offers, &layout).unwrap();
    assert_eq!(check_certificate(&offers, &layout, &certificate), (12, 4));
    assert!(certificate.legs().any(|leg| leg.id == 5));
    assert!(certificate.legs().any(|leg| leg.id == 6));
    offers[6].epoch -= 1;
    assert!(Certificate::buy(&offers, &layout).is_none());
    assert_eq!(by_cuts(&offers), None);

    for shift in 0..offers.len() {
        for denied in 0..offers.len() {
            let mut offers = bank();
            offers[denied].allowed = false;
            offers.rotate_left(shift);
            let actual = Certificate::buy(&offers, &layout)
                .map(|certificate| check_certificate(&offers, &layout, &certificate));
            assert_eq!(actual, by_cuts(&offers), "shift {shift}, denied {denied}");
        }
    }
}

#[test]
fn report_bank_corrects_literal_values_but_not_invalid_copies() {
    let layout = Layout::new(FIXED);
    let mut offers = bank();
    offers[2].allowed = false;
    offers[7].arrival += 1;
    let certificate = Certificate::buy(&offers, &layout).unwrap();
    for cells in [CELLS, [-4, 7, -6, 3, -8], [5, 7, 0, 0, 0]] {
        let truth = cells[QUERY.0..QUERY.1]
            .iter()
            .copied()
            .map(i128::from)
            .sum();
        let clean: Vec<_> = certificate
            .legs()
            .map(|leg| offers[leg.id].read(leg.id, &cells))
            .collect();
        for pos in 0..clean.len() {
            for total in [i64::MIN, i64::MAX, clean[pos].total + 1] {
                let mut received = clean.clone();
                received[pos].total = total;
                assert_eq!(
                    certificate.recover(&offers, &layout, &received),
                    Some(truth)
                );
            }
            let mut copies = clean.clone();
            let packet = copies.remove(pos);
            copies.extend([
                Packet {
                    epoch: EPOCH - 1,
                    ..packet
                },
                Packet {
                    arrival: DEADLINE + 1,
                    ..packet
                },
                clean[(pos + 1) % clean.len()],
            ]);
            assert_eq!(certificate.recover(&offers, &layout, &copies), None);
            copies.push(packet);
            assert_eq!(certificate.recover(&offers, &layout, &copies), Some(truth));
        }
    }
}
