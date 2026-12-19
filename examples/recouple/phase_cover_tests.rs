use super::*;

#[test]
fn phase_cover_matches_an_independent_subset_scorer() {
    let (_, window, mut offers) = fixture();
    let orders = [2, 3, 2, 6];
    for fee_word in 0..3_u16.pow(COUNT as u32) {
        for (i, offer) in offers.iter_mut().enumerate() {
            offer.fee = fee_word / 3_u16.pow(i as u32) % 3;
        }
        for eligible in 0..1_u8 << COUNT {
            for (i, offer) in offers.iter_mut().enumerate() {
                offer.expected = if eligible & (1 << i) != 0 { 5 } else { 6 };
            }
            for have in [1, 2, 3, 6] {
                for target in [1, 2, 3, 6] {
                    let best = (0..1_u8 << COUNT)
                        .filter(|mask| mask & !eligible == 0)
                        .filter(|&mask| {
                            // An independent observation table: k=0 is the actual
                            // value; all remaining candidates must answer like it.
                            (0..6)
                                .filter(|k| {
                                    k % have == 0
                                        && orders
                                            .iter()
                                            .enumerate()
                                            .all(|(i, q)| mask & (1 << i) == 0 || k % q == 0)
                                })
                                .all(|k| k % target == 0)
                        })
                        .map(|reads| {
                            let fee = offers
                                .iter()
                                .enumerate()
                                .filter(|(i, _)| reads & (1 << i) != 0)
                                .map(|(_, o)| u32::from(o.fee))
                                .sum::<u32>();
                            (fee, reads.count_ones(), reads)
                        })
                        .min();
                    let actual = cheapest(&offers, window, Residue { k: 0, order: have }, target);
                    assert_eq!(
                        actual.map(Plan::key),
                        best,
                        "{fee_word}/{eligible:b}/{have}/{target}"
                    );
                }
            }
        }
    }
}

#[test]
fn phase_cover_buys_complementary_reads_and_only_the_asked_divisor() {
    let (mut frozen, window, mut offers) = fixture();
    assert_eq!(offers.map(|o| o.source.order()), [2, 3, 2, 6]);
    let exact = cheapest(&offers, window, IDENTITY, 6).unwrap();
    assert_eq!(
        exact,
        Plan {
            fee: 5,
            reads: 0b0011
        }
    );
    assert_eq!(
        [Control::CheapFirst, Control::AllLocal, Control::Direct].map(|c| control(
            &offers, window, IDENTITY, 6, c
        )
        .unwrap()
        .fee),
        [7, 7, 9]
    );
    let parity = cheapest(&offers, window, IDENTITY, 2).unwrap();
    assert_eq!(parity, Plan { fee: 1, reads: 1 });
    let coarse = frozen.coarse();
    let paid = |plan| {
        receive(coarse, window, &offers, IDENTITY, plan, |source| {
            frozen.read(source)
        })
    };
    let half = paid(parity);
    assert_eq!((half.answer(2), half.answer(6)), (Some(0), None));
    let full = paid(exact);
    assert_eq!(full.answer(6), Some(2));
    assert_eq!(
        cheapest(&offers, window, full.phase.unwrap(), 6),
        Some(Plan::default())
    );

    // A primitive fine common shift is invisible even to both split orders
    // together and the direct global phase, but changes the absolute total.
    let old_total = frozen.total();
    for (pair, masses) in frozen.moments.iter_mut().zip(SPLITS) {
        for (moment, mass) in pair.iter_mut().zip(masses) {
            *moment += mass / 2;
        }
    }
    assert_eq!(frozen.total() - old_total, 18);
    assert_eq!(coarse, frozen.coarse());
    for &Offer { source, .. } in &offers {
        let shifted = decode(coarse, source, frozen.read(source).value).unwrap();
        assert_eq!(shifted.k, 2 % source.order());
    }
    offers[3].fee = 3;
    let direct = cheapest(&offers, window, IDENTITY, 6).unwrap();
    assert_eq!(
        direct,
        Plan {
            fee: 3,
            reads: 0b1000
        }
    );
    assert_eq!(
        receive(coarse, window, &offers, IDENTITY, direct, |s| frozen
            .read(s))
        .answer(6),
        Some(2)
    );
}

#[test]
fn phase_cover_skips_incompatible_quotes_and_never_spends_a_late_reply() {
    let (mut frozen, window, mut offers) = fixture();
    let coarse = frozen.coarse();
    offers[1].expected = window.deadline + 1;
    assert_eq!(
        cheapest(&offers, window, IDENTITY, 6).unwrap().reads,
        0b1000
    );
    offers[3].stamp.domain += 1;
    assert_eq!(cheapest(&offers, window, IDENTITY, 6), None);
    offers[1].expected = 4;
    offers[1].stamp.epoch += 1;
    assert_eq!(cheapest(&offers, window, IDENTITY, 6), None);
    offers[1].stamp = window.stamp;

    frozen.delivered[1] = window.deadline + 1;
    let plan = cheapest(&offers, window, IDENTITY, 6).unwrap();
    let mut issued = 0;
    let settled = receive(coarse, window, &offers, IDENTITY, plan, |source| {
        issued |= match source {
            Source::Local(i) => 1 << i,
            Source::Direct => 0b1000,
        };
        frozen.read(source)
    });
    assert_eq!((issued, plan.fee, settled.late), (0b0011, 5, 0b0010));
    assert_eq!((settled.answer(2), settled.answer(6)), (Some(0), None));
    assert_eq!(
        decode(
            coarse,
            Source::Local(1),
            frozen.read(Source::Local(1)).value
        )
        .unwrap()
        .k,
        2
    );

    frozen.delivered[1] = window.deadline;
    let wrong_domain = receive(coarse, window, &offers, IDENTITY, plan, |source| {
        let mut read = frozen.read(source);
        if source == Source::Local(1) {
            read.stamp.domain += 1;
        }
        read
    });
    assert_eq!(
        (wrong_domain.rejected, wrong_domain.answer(6)),
        (0b0010, None)
    );
    assert_eq!(
        receive(coarse, window, &offers, IDENTITY, plan, |s| frozen.read(s)).answer(6),
        Some(2)
    );
}
