use super::*;

#[test]
fn off_hold_still_owes_every_clock_check_on_a_working_block() {
    let mut tape = [Tick::default(); 6];
    tape[1].offers = 1;
    let mut arm = Arm {
        name: "off".into(),
        rule: Rule::Fixed(0),
        quiet: None,
        carry: None,
        warning: Warning::Unheard,
    };
    let (run, seen) = arm.run(&tape, 0, Even::at(1));
    assert_eq!(run.waits, [1]); // A worker started and served the offer.
    let skipped = seen.iter().filter(|s| s.skipped_clock).count();
    assert_eq!(skipped, tape.len());
}

#[test]
fn the_charge_of_a_gap_counts_the_clock_and_the_look_a_run_out_forces() {
    // A hold of ten, a hold spanning the block and no hold, on gaps of six and thirty
    // minutes, with a break-even amount of ten.
    let costs = |charge: Charge| {
        [(10, 6), (120, 6), (10, 30), (0, 30)]
            .map(|(hold, gap)| charge.spent(hold, gap, Even::at(4), 120))
    };
    assert_eq!(costs(Charge::Minutes), [6, 6, 20, 10]);
    // Sixteen a minute; two a held minute, one where the hold spans the block.
    assert_eq!(costs(Charge::Ledger), [108, 102, 340 + 5, 160]);
}

#[test]
fn a_held_worker_reads_its_age_after_an_offer_though_the_offer_says_it_is_zero() {
    let mut tape = [Tick::default(); 6];
    (tape[0].offers, tape[2].offers) = (1, 1);
    let walk = |hold| {
        let mut arm = Arm {
            name: "hold".into(),
            rule: Rule::Fixed(hold),
            quiet: None,
            carry: None,
            warning: Warning::Unheard,
        };
        let (run, seen) = arm.run(&tape, 0, Even::at(1));
        let fresh: Vec<usize> = (0..seen.len()).filter(|&t| seen[t].fresh()).collect();
        (run.work, fresh)
    };
    // A hold of two starts a worker at 0, serves at 1 and 2, idles at 3 and 4 and lets go at
    // 5. It reads and tests its age at openings 1 to 5, on top of the dispatcher's six.
    let (work, fresh) = walk(2);
    assert_eq!([work.reads, work.predicates], [11, 11]);
    assert_eq!([work.idle, work.warm, work.serving], [2, 1, 2]);
    assert_eq!([work.waits, work.moves], [1, 2]);
    assert_eq!(work.bill(&prices(1)).unwrap(), 150);
    // Openings 1 and 3 follow an offer; at 2, 4 and 5 the age is one, one and two.
    assert_eq!(fresh, [1, 3]);
    assert!(walk(0).1.is_empty()); // no hold, no clock
    assert!(walk(tape.len()).1.is_empty()); // spanning holds are outside the recount
}

#[test]
fn an_account_with_slack_puts_off_the_summing_and_is_behind_by_no_more_than_it_granted() {
    // The same price, blocks and rungs. A summing is 14 reads and 12 tests, 26, and 28 where
    // the slack grows. With offers in minutes zero, three and seven of the third block the gap
    // of 14 moves the stepper to no hold with 41 + 26 = 67 of room; the gaps of two and of
    // three take 30 and 13, and it does not sum again where the account without slack does and
    // moves nothing. With offers in minutes zero, three, six and nine the gaps of two take 30
    // each: the room is 37, 7 and then -23, so it moves to the rung of two at the third gap of
    // two, one gap later than the account without slack, with 36 + 26 = 62 of room.
    let name = "doze-slack-ladder-reach-2-golden";
    let walk = |third: &[usize]| {
        let mut arms = sparse_arms(Even::at(1), "--account=slack-strides");
        let arm = arms.iter_mut().find(|arm| arm.name == name).unwrap();
        let record: [&[usize]; 4] = [&[9], &[], third, &[11]];
        let holds = record.map(|offers| {
            let mut tape = [Tick::default(); 12];
            for &t in offers {
                tape[t].offers = 1;
            }
            arm.run(&tape, 0, Even::at(1));
            let Rule::Sparse(sparse) = &arm.rule else {
                panic!("a sparse arm");
            };
            sparse.tally.step.hold()
        });
        let Rule::Sparse(sparse) = &arm.rule else {
            panic!("a sparse arm");
        };
        let kept = sparse.tally.kept.clone().unwrap();
        let sums: Vec<i64> = sparse.tally.account.iter().map(|(_, sum)| *sum).collect();
        let book = kept.book.unwrap();
        (
            holds,
            sums,
            book.allowance().0,
            book.summings(),
            book.allowance().2,
        )
    };
    assert_eq!(
        walk(&[0, 3, 7]),
        ([4, 4, 0, 0], vec![192, 246, 231, 267, 339, 323], 26, 1, 1)
    );
    assert_eq!(
        walk(&[0, 3, 6, 9]),
        ([4, 4, 2, 2], vec![256, 213, 249, 285, 357, 340], 64, 2, 1)
    );
    // Gaps of 14, six of three, 14 and four of three: the first summing moves to no hold, the
    // next two move nothing, with no hold at 448 and 768 and the rung of four at 465 and 822.
    // The room is then 54 + 2 x 28, and the spacing grown by the ratio is four.
    let arms = sparse_arms(Even::at(1), "--account=slack-strides");
    let arm = arms.iter().find(|arm| arm.name == name).unwrap();
    let Rule::Sparse(sparse) = &arm.rule else {
        panic!("a sparse arm");
    };
    let mut tally = sparse.tally.clone();
    for gap in [14, 3, 3, 3, 3, 3, 3, 14, 3, 3, 3, 3] {
        tally.weigh(gap, Even::at(1), 12, 1);
    }
    let kept = tally.kept.as_ref().unwrap();
    let book = kept.book.as_ref().unwrap();
    assert_eq!(
        (
            tally.step.hold(),
            book.allowance().0,
            book.allowance().2,
            kept.summed()
        ),
        (0, 110, 4, 3)
    );
}

#[test]
fn the_accounts_kept_by_bracket_are_billed_on_the_plastic_and_doubling_ladders_too() {
    // The same price and blocks, offers in minutes zero, three, six and nine of the third
    // block. Plastic rungs are 0, 1, 2, 3, 4, 5, 7, 9 and 12, doubling 0, 1, 2, 4, 8 and 16.
    // The gap of 14 moves every account to no hold. On both ladders the rung of one is
    // charged 87 against 64, so 23 of room is left where the golden ladder has 41, and each
    // gap of two takes 30. A summing of nine rungs is 38 looks and of six 26, two more as the
    // slack grows: the plastic room is 63, 33, 3 and -27, moving at the third gap of two as on
    // the golden ladder, and the doubling room 51, 21 and -9, moving at the second, where the
    // held worker serves the offer of minute nine.
    let walk = |ladder: &str| {
        let mut arms = sparse_arms(Even::at(1), "--account=slack-strides");
        let name = format!("doze-slack-ladder-{ladder}");
        let arm = arms.iter_mut().find(|arm| arm.name == name).unwrap();
        let record: [&[usize]; 4] = [&[9], &[], &[0, 3, 6, 9], &[11]];
        let mut work = Work::default();
        for offers in record {
            let mut tape = [Tick::default(); 12];
            for &t in offers {
                tape[t].offers = 1;
            }
            work = work.join(arm.run(&tape, 0, Even::at(1)).0.work).unwrap();
        }
        let Rule::Sparse(sparse) = &arm.rule else {
            panic!("a sparse arm");
        };
        let tally = &sparse.tally;
        let rungs: Vec<usize> = tally.account.iter().map(|(rung, _)| rung.hold()).collect();
        let looks = [work.reads, work.predicates];
        let rest = [work.idle, work.warm, work.serving, work.waits, work.moves];
        let summed = tally.kept.as_ref().unwrap().summed();
        (rungs, tally.step.hold(), looks, rest, summed)
    };
    let golden = vec![0, 2, 4, 6, 10, 16];
    let plastic = vec![0, 1, 2, 3, 4, 5, 7, 9, 12];
    let doubling = vec![0, 1, 2, 4, 8, 16];
    // idle, warming, serving and waiting minutes and moves, moving at the third gap of two
    // and at the second
    let (late, soon) = ([2, 6, 6, 6, 12], [4, 5, 6, 5, 10]);
    for (ladder, rungs, looks, rest) in [
        ("reach-2-golden", &golden, [108, 112], late),
        ("reach-3-plastic", &plastic, [120, 128], late),
        ("reach-1-doubling", &doubling, [111, 115], soon),
    ] {
        assert_eq!(walk(ladder), (rungs.clone(), 2, looks, rest, 2), "{ladder}");
    }
    // The rungs of each ladder in a block of two hours at prices 1, 2, 4, 8, 16 and 32, off
    // among them: what a summing reads and tests.
    for (kind, counts) in [
        ("golden", [11, 11, 11, 11, 12, 10]),
        ("plastic", [18, 17, 15, 15, 16, 15]),
        ("doubling", [9; 6]),
    ] {
        let found = [1, 2, 4, 8, 16, 32].map(|price| rungs(kind, 2 * price + 2, 120).len());
        assert_eq!(found, counts, "{kind}");
    }
}

#[test]
fn a_ladder_that_takes_its_law_more_than_once_a_rung_is_every_such_rung_of_the_same_one() {
    // Price 8, a break-even hold of 18, a block of 120 minutes. From 18 the golden law goes
    // down by 11, 7, 4, 3 and 1 and up by 29, 47, 76, 123, 199 and 322. Twice a rung that is
    // 7 and 3 below, and no 1, which is one step under 3, and 47 and 123 above. Three times
    // it is 4 below, and above 76 and then 322, the first such rung to span a block, 123
    // being one step over 76. From 18 the plastic law goes down by 14, 10, 8, 6, 4 and 2 and
    // up by 24, 32, 42, 56, 74, 98, 130, 172 and 228.
    for (kind, hand) in [
        ("golden2", &[0, 3, 7, 18, 47, 123][..]),
        ("golden3", &[0, 4, 18, 76, 322]),
        ("plastic2", &[0, 2, 6, 10, 18, 32, 56, 98, 172]),
        ("plastic3", &[0, 2, 8, 18, 42, 98, 228]),
        // The other every second golden rung: 29 and 11, one step above and below 18, then
        // 4 and 1 below and 76 and 199 above, from either.
        ("golden2a", &[0, 1, 4, 11, 29, 76, 199]),
        ("golden2b", &[0, 1, 4, 11, 29, 76, 199]),
    ] {
        assert_eq!(rungs(kind, 18, 120), hand, "{kind}");
        // From off and from every rung a step up and one down is that rung again, and so is
        // a step down and one up; the rung that spans the block has none above it.
        let mut step = Step::seed(kind, 18);
        while step.on {
            step = step.down();
        }
        for (&below, &hold) in hand.iter().zip(&hand[1..]) {
            let up = step.up(120);
            assert_eq!((step.hold(), up.hold()), (below, hold), "{kind}");
            assert_eq!(up.down().hold(), below, "{kind}");
            assert_eq!(up.down().up(120).hold(), hold, "{kind}");
            step = up;
        }
        assert_eq!(step.up(120), step, "{kind}");
    }
}

fn stride_account(mode: &str, name: &str) -> (Vec<usize>, usize, u64) {
    let mut arms = sparse_arms(Even::at(1), mode);
    let arm = arms.iter_mut().find(|arm| arm.name == name).unwrap();
    let record: [&[usize]; 4] = [&[9], &[], &[0, 3, 6, 9], &[11]];
    for offers in record {
        let mut tape = [Tick::default(); 12];
        for &t in offers {
            tape[t].offers = 1;
        }
        arm.run(&tape, 0, Even::at(1));
    }
    let Rule::Sparse(sparse) = &arm.rule else {
        panic!("a sparse arm");
    };
    let tally = &sparse.tally;
    let rungs: Vec<usize> = tally.account.iter().map(|(rung, _)| rung.hold()).collect();
    let summed = tally.kept.as_ref().unwrap().summed();
    (rungs, tally.step.hold(), summed)
}

#[test]
fn stride_accounts_bill_each_growth_on_the_same_record() {
    // The record of the test above, price 1 in blocks of twelve minutes: a gap of 14, then
    // three of two. The gap of 14 is charged 64 at no hold, 141 at four, 105 at two and 87 at
    // one, and moves every account to no hold; each gap of two then takes 30 of its room. A
    // summing is two reads a bracket and two tests a rung, and two more for the slack.
    // Golden twice, 0, 4, 10 and 26: room 141 - 64 = 77 and a summing of 20, 97, then 67, 37
    // and 7, so it sums once and stays at no hold. Golden three times, 0, 4 and 16: 77 and
    // 16, 93, then 63, 33 and 3, the same. Plastic twice, 0, 2, 4, 7 and 12: 105 - 64 = 41
    // and 24, 65, then 35, 5 and -25, a second summing at the third gap of two, where two is
    // charged 105 and three times 36, 213, against 256 at no hold: it moves to two. Plastic
    // three times, 0, 1, 4, 9 and 21: 87 - 64 = 23 and 24, 47, then 17 and -13, a second
    // summing at the second gap of two, where no hold at 192 is still the least, four being
    // at 141 and twice 36, 213: it moves nothing, and its room is 213 - 192 = 21 and one
    // summing, 45, of which the last gap takes 30. Only the summing after that would be
    // granted more, three times as much by the ratio of the ladder and twice by that of the
    // law.
    let strides = "--account=slack-strides";
    for (kind, rungs, hold, summed) in [
        ("2-golden2", vec![0, 4, 10, 26], 0, 1),
        ("2-golden3", vec![0, 4, 16], 0, 1),
        ("3-plastic2", vec![0, 2, 4, 7, 12], 2, 2),
        ("3-plastic3", vec![0, 1, 4, 9, 21], 0, 2),
    ] {
        for growth in ["ladder", "law"] {
            let name = format!("doze-slack-{growth}-reach-{kind}");
            assert_eq!(
                stride_account(strides, &name),
                (rungs.clone(), hold, summed),
                "{name}"
            );
        }
    }
    let arms = sparse_arms(Even::at(1), strides);
    assert_eq!(
        arms.iter().filter(|arm| arm.name.contains("-law-")).count(),
        4
    );
    // The record never sums after a summing that moved nothing, so its two growths are billed
    // alike. They are the ratio between the rungs and the ratio of the law: from a spacing
    // of one, the golden ratio goes to two, four and seven and its square to three and eight.
    for (kind, law, times) in [
        ("2-golden2", GOLDEN, 2),
        ("2-golden3", GOLDEN, 3),
        ("3-plastic2", PLASTIC, 2),
        ("3-plastic3", PLASTIC, 3),
    ] {
        for (growth, ratio) in [("ladder", law.powi(times)), ("law", law)] {
            let name = format!("doze-slack-{growth}-reach-{kind}");
            let arm = arms.iter().find(|arm| arm.name == name).unwrap();
            let Rule::Sparse(sparse) = &arm.rule else {
                panic!("a sparse arm");
            };
            let slack = sparse.tally.kept.as_ref().unwrap().slack;
            assert!(
                matches!(slack, Some(Grow::Ladder(by)) if by == ratio),
                "{name}"
            );
        }
    }
    let spaces = |ratio: f64| {
        let grow = Grow::Ladder(ratio);
        [grow.next(1), grow.next(grow.next(1))]
    };
    assert_eq!(spaces(GOLDEN), [2, 4]);
    assert_eq!(Grow::Ladder(GOLDEN).next(4), 7);
    assert_eq!(spaces(GOLDEN.powi(2)), [3, 8]);
}

#[test]
fn the_other_golden_twin_exchanges_rungs_and_keeps_its_bill() {
    // The other every second golden rung is one ladder from one step above the break-even
    // hold and from one below, without that hold. The break-even holds of prices 1, 2 and 4
    // are 4, 6 and 10, one after another on 2, 4, 6, 10, 16, 26, 42, 68, 110, 178, 288, so
    // the two ladders there are the same pair and exchange places at price 2. On the record
    // above the twin is 0, 2, 6 and 16, begun at 6 or at 2: the gap of 14 moves it to no
    // hold, its room is 105 - 64 = 41 and a summing of 20, 61, then 31, 1 and -29, a second
    // summing at the third gap of two, where two is charged 213 against 256 at no hold: it
    // moves to two.
    let twins = "--account=slack-twins";
    let four: &[usize] = &[0, 4, 10, 26, 68, 178];
    let six: &[usize] = &[0, 2, 6, 16, 42, 110, 288];
    for (price, twice, other) in [
        (1, four, six),
        (2, six, four),
        (4, four, six),
        (
            8,
            &[0, 3, 7, 18, 47, 123][..],
            &[0, 1, 4, 11, 29, 76, 199][..],
        ),
        (
            16,
            &[0, 2, 5, 13, 34, 89, 233][..],
            &[0, 1, 3, 8, 21, 55, 144][..],
        ),
        (
            32,
            &[0, 2, 9, 25, 66, 173][..],
            &[0, 7, 16, 41, 107, 280][..],
        ),
    ] {
        let even = 2 * price + 2;
        assert_eq!(rungs("golden2", even, 120), twice, "{price}");
        assert_eq!(rungs("golden2a", even, 120), other, "{price}");
        assert_eq!(rungs("golden2b", even, 120), other, "{price}");
        assert!(!other.contains(&even), "{price}");
    }
    assert_eq!(Step::seed("golden2a", 18).hold(), 29);
    assert_eq!(Step::seed("golden2b", 18).hold(), 11);
    for kind in ["2-golden2a", "2-golden2b"] {
        let name = format!("doze-slack-law-reach-{kind}");
        assert_eq!(
            stride_account(twins, &name),
            (vec![0, 2, 6, 16], 2, 2),
            "{name}"
        );
    }
    // Its bill there: a learned gap is four reads and three tests and three more to find its
    // rung among four, a summing eleven reads and nine tests, and all else 62 of each as for
    // the ladder of five rungs that moves at the same gap: 62 + 16 + 22 = 100 reads and 62 +
    // 24 + 18 = 104 tests. Two idle minutes at two, six offers each warmed, served and waited
    // for, twelve moves: 204 + 16 * 32 = 716.
    for kind in ["2-golden2a", "2-golden2b"] {
        let mut arms = sparse_arms(Even::at(1), twins);
        let name = format!("doze-slack-law-reach-{kind}");
        let arm = arms.iter_mut().find(|arm| arm.name == name).unwrap();
        let record: [&[usize]; 4] = [&[9], &[], &[0, 3, 6, 9], &[11]];
        let mut work = Work::default();
        for offers in record {
            let mut tape = [Tick::default(); 12];
            for &t in offers {
                tape[t].offers = 1;
            }
            work = work.join(arm.run(&tape, 0, Even::at(1)).0.work).unwrap();
        }
        let looks = [work.reads, work.predicates];
        let rest = [work.idle, work.warm, work.serving, work.waits, work.moves];
        assert_eq!((looks, rest), ([100, 104], [2, 6, 6, 6, 12]), "{name}");
        let units = 16 * rest.iter().sum::<u64>();
        assert_eq!(looks.iter().sum::<u64>() + units, 716, "{name}");
    }
    // That mode bills the twin beside the golden ladder and golden twice with the spacing
    // grown by the ratio of the law, and nothing else; those two are the accounts of the mode
    // above.
    let names = [
        "doze-slack-ladder-reach-2-golden",
        "doze-slack-law-reach-2-golden2",
        "doze-slack-law-reach-2-golden2a",
        "doze-slack-law-reach-2-golden2b",
    ];
    let found = sparse_arms(Even::at(1), twins);
    let found: Vec<&str> = found
        .iter()
        .map(|arm| arm.name.as_str())
        .filter(|name| name.contains("-slack-"))
        .collect();
    assert_eq!(found, names);
    for name in &names[..2] {
        assert_eq!(
            stride_account(twins, name),
            stride_account("--account=slack-strides", name),
            "{name}"
        );
    }
}

#[test]
fn the_break_even_hold_and_the_charges_follow_the_tariff_they_are_billed_at() {
    // At price p a move is 16p and a warming, a waiting and an idle minute are 16 each: a
    // restart is two moves, a warming and a waiting minute, 32p + 32, and the least whole
    // minute of idling that costs as much is 2p + 2. A waiting minute at 8 makes the restart
    // 32p + 24, more than 2p + 1 idle minutes, so the hold stays at 2p + 2; at 32 it is
    // 32p + 48, three idle minutes above 2p, so the hold is 2p + 3. A free release takes its
    // move of 16p off the reopening alone.
    for p in [1, 2, 4, 8, 16, 32] {
        let billed = |wait: u64, release: bool| {
            let mut tariff = prices(p);
            tariff[WAITS] = wait;
            Even::of(&tariff, release)
        };
        let parts = |e: Even| (e.hold, e.restart, e.reopen);
        let (h, r) = (2 * p as usize + 2, 32 * p as i64 + 32);
        assert_eq!(parts(Even::at(p)), (h, r, r), "{p}");
        assert_eq!(billed(16, true), Even::at(p), "{p}");
        assert_eq!(parts(billed(8, true)), (h, r - 8, r - 8), "{p}");
        assert_eq!(parts(billed(32, true)), (h + 1, r + 16, r + 16), "{p}");
        assert_eq!(parts(billed(16, false)), (h, r, r - 16 * p as i64), "{p}");
        // The hold reference is named for the hold the tariff gives.
        let arms = sparse_arms(billed(32, true), "--account=slack-strides");
        assert_eq!(arms[0].name, format!("hold-{}", h + 1), "{p}");
    }
}

#[test]
fn charged_looks_follow_their_own_prices() {
    let even = Even::of(&[3, 7, 16, 16, 16, 16, 16], true);
    // Regular age clock: one read and one test per held minute.
    // A spanning hold needs only the test. A run-out adds three reads and two tests.
    assert_eq!(
        Charge::Ledger.spent(2, 3, even, 8),
        2 * (16 + 3 + 7) + 64 + 23
    );
    assert_eq!(Charge::Ledger.spent(8, 2, even, 8), 2 * (16 + 7));
    let mut account =
        GapAccount::on_ladder(even.tariff, vec![0, even.hold], even.hold, Slack::Linear).unwrap();
    account.learn(20, 8, 1).unwrap();
    // Three brackets read twice, two rungs tested twice, one extra read and test.
    assert_eq!(account.allowance().1, 7 * 3 + 5 * 7);
}

#[test]
fn the_break_even_hold_is_added_to_the_twin_or_taken_from_golden_twice_at_a_fixed_start() {
    // At each price, with its break-even hold: the twin with that hold, begun where the twin
    // begins, one golden step above it; and golden twice without it, begun on the rung of
    // golden twice next above it, two golden steps above, where golden twice is begun again.
    let evens = "--account=slack-even";
    let begun = |price: u64, kind: &str| {
        let arms = sparse_arms(Even::at(price), evens);
        let name = format!("doze-slack-law-reach-2-{kind}");
        let arm = arms.iter().find(|arm| arm.name == name).unwrap();
        let Rule::Sparse(sparse) = &arm.rule else {
            panic!("a sparse arm");
        };
        sparse.tally.step.hold()
    };
    for (price, with, above) in [
        (1, &[0, 2, 4, 6, 16, 42, 110, 288][..], 6),
        (2, &[0, 4, 6, 10, 26, 68, 178], 10),
        (4, &[0, 2, 6, 10, 16, 42, 110, 288], 16),
        (8, &[0, 1, 4, 11, 18, 29, 76, 199], 29),
        (16, &[0, 1, 3, 8, 21, 34, 55, 144], 55),
        (32, &[0, 7, 16, 41, 66, 107, 280], 107),
    ] {
        let even = Even::at(price).hold;
        assert_eq!(rungs("golden2a+even", even, 120), with, "{price}");
        for kind in ["golden2a", "golden2a+even"] {
            assert_eq!(begun(price, kind), above, "{price} {kind}");
        }
    }
    for (price, without, higher) in [
        (1, &[0, 10, 26, 68, 178][..], 10),
        (2, &[0, 2, 16, 42, 110, 288], 16),
        (4, &[0, 4, 26, 68, 178], 26),
        (8, &[0, 3, 7, 47, 123], 47),
        (16, &[0, 2, 5, 13, 89, 233], 89),
        (32, &[0, 2, 9, 25, 173], 173),
    ] {
        let even = Even::at(price).hold;
        assert_eq!(rungs("golden2aa", even, 120), rungs("golden2", even, 120));
        assert_eq!(rungs("golden2aa-even", even, 120), without, "{price}");
        assert_eq!(begun(price, "golden2"), even, "{price}");
        for kind in ["golden2aa", "golden2aa-even"] {
            assert_eq!(begun(price, kind), higher, "{price} {kind}");
        }
    }
}

#[test]
fn the_break_even_hold_is_added_to_the_twin_or_taken_from_golden_twice_at_a_fixed_start_bill() {
    let evens = "--account=slack-even";
    // The record of the tests above, price 1 in blocks of twelve minutes. The twin with the
    // hold is 0, 2, 4, 6 and 16, begun at 6: the gap of 14 is charged 177 there and 64 at no
    // hold, where it moves; its room is 105 - 64 = 41 and a summing of 24, two reads for
    // each of six brackets, two tests for each of five rungs and two more, 65; then 35, 5
    // and -25, a second summing at the third gap of two, where two at 213 is least, four
    // being at 141 + 108 = 249 and no hold at 256: it moves to two, as the twin does. It
    // looks as the twin does but for the fifth rung in each of its two summings, two reads
    // and two tests: 104 and 108, 724. Golden twice begun at 10, 0, 4, 10 and 26: the gap of
    // 14 is charged 249 there, a summing and a move to no hold, room 141 - 64 + 20 = 97, as
    // from 4; it never sums again and is billed as from 4, 674, since a block that starts
    // cold and ends one minute after its offer bills either hold alike. Without 4, 0, 10 and
    // 26: room 238 - 64 = 174 and a summing of 16, 190, and it never sums again. A learned
    // gap tests two times to find its bracket among three rungs, not three, and its summing
    // is nine reads and seven tests: 59 + 16 + 9 = 84 reads, 59 + 20 + 7 = 86 tests, 666.
    let walk = |mode: &str, name: &str| {
        let mut arms = sparse_arms(Even::at(1), mode);
        let arm = arms.iter_mut().find(|arm| arm.name == name).unwrap();
        let record: [&[usize]; 4] = [&[9], &[], &[0, 3, 6, 9], &[11]];
        let mut work = Work::default();
        for offers in record {
            let mut tape = [Tick::default(); 12];
            for &t in offers {
                tape[t].offers = 1;
            }
            work = work.join(arm.run(&tape, 0, Even::at(1)).0.work).unwrap();
        }
        let Rule::Sparse(sparse) = &arm.rule else {
            panic!("a sparse arm");
        };
        let tally = &sparse.tally;
        let rungs: Vec<usize> = tally.account.iter().map(|(rung, _)| rung.hold()).collect();
        let looks = [work.reads, work.predicates];
        let rest = [work.idle, work.warm, work.serving, work.waits, work.moves];
        let units = looks.iter().sum::<u64>() + 16 * rest.iter().sum::<u64>();
        let summed = tally.kept.as_ref().unwrap().summed();
        (rungs, tally.step.hold(), summed, looks, rest, units)
    };
    let names = [
        "doze-slack-ladder-reach-2-golden",
        "doze-slack-law-reach-2-golden2",
        "doze-slack-law-reach-2-golden2a",
        "doze-slack-law-reach-2-golden2a+even",
        "doze-slack-law-reach-2-golden2aa",
        "doze-slack-law-reach-2-golden2aa-even",
    ];
    let found = sparse_arms(Even::at(1), evens);
    let found: Vec<&str> = found
        .iter()
        .map(|arm| arm.name.as_str())
        .filter(|name| name.contains("-slack-"))
        .collect();
    assert_eq!(found, names);
    let twins = "--account=slack-twins";
    for name in &names[..3] {
        assert_eq!(walk(evens, name), walk(twins, name), "{name}");
    }
    for (name, hand) in [
        (
            names[3],
            (
                vec![0, 2, 4, 6, 16],
                2,
                2,
                [104, 108],
                [2, 6, 6, 6, 12],
                724,
            ),
        ),
        (
            names[4],
            (vec![0, 4, 10, 26], 0, 1, [86, 92], [1, 6, 6, 6, 12], 674),
        ),
        (
            names[5],
            (vec![0, 10, 26], 0, 1, [84, 86], [1, 6, 6, 6, 12], 666),
        ),
    ] {
        assert_eq!(walk(evens, name), hand, "{name}");
    }
}

#[test]
fn a_worker_still_held_when_a_block_ends_is_released_once_after_it() {
    // The hand record, price 1 in blocks of twelve minutes. The break-even hold of 4 still
    // holds a worker when blocks 1 and 3 end, and serves the offer of minute 11 of block 4
    // after its end before letting the worker go: three releases. Golden twice holds through
    // minute 11 of block 1 on the hold of 4, holds none in block 3 once the gap of 14 has
    // moved it to no hold, and releases after block 4: two. On demand lets its worker go in
    // minute 11 of blocks 1 and 3 and releases after block 4 alone: one. Keep one releases
    // after every block it started a worker in: three.
    let record: [&[usize]; 4] = [&[9], &[], &[0, 3, 6, 9], &[11]];
    let tapes = record.map(|offers| {
        let mut tape = [Tick::default(); 12];
        for &t in offers {
            tape[t].offers = 1;
        }
        tape
    });
    for (policy, hand) in [("on-demand", 1), ("band-1", 3)] {
        let released: u64 = tapes
            .iter()
            .map(|tape| replay(tape, policy, Even::at(1).hold).released)
            .sum();
        assert_eq!(released, hand, "{policy}");
    }
    for mode in ["--account=slack-strides", "--account=slack-twins"] {
        let mut arms = sparse_arms(Even::at(1), mode);
        for (name, hand) in [("hold-4", 3), ("doze-slack-law-reach-2-golden2", 2)] {
            let arm = arms.iter_mut().find(|arm| arm.name == name).unwrap();
            let released: u64 = tapes
                .iter()
                .map(|tape| arm.run(tape, 0, Even::at(1)).0.released)
                .sum();
            assert_eq!(released, hand, "{mode} {name}");
        }
    }
}

#[test]
fn a_start_that_nothing_follows_costs_a_warming_minute_and_two_moves() {
    // Eight empty minutes cost eight reads and tests. A start at opening three warms for a
    // minute and moves a worker in and, at opening four, out: 16 and two moves more.
    let empty = [Tick::default(); 8];
    let bill = |run: &Run, price| run.work.bill(&prices(price)).unwrap();
    let (quiet, bet) = (
        replay_by(&empty, |_, _| (false, 0, 0)),
        replay_by(&empty, |t, _| (t == 3, 0, 0)),
    );
    for price in [1, 32] {
        let wasted = u128::from(16 + 32 * price);
        assert_eq!(bill(&bet, price) - bill(&quiet, price), wasted);
    }
    // After an offer in minute one a worker started on demand serves at two and leaves at
    // three. Kept through three for nothing, it idles one minute: 16 more at any price.
    let mut tape = empty;
    tape[1].offers = 1;
    let (left, kept) = (
        replay_by(&tape, |_, _| (false, 0, 0)),
        replay_by(&tape, |t, _| (t == 3, 0, 0)),
    );
    for price in [1, 32] {
        assert_eq!(bill(&kept, price) - bill(&left, price), 16);
    }
}

// Reads, tests, idle, warm, serving, waits and moves of one arm of `told_arms` on one block
// of sixteen minutes at price 1.
fn told(mode: &str, tape: &[Tick], name: &str) -> [u64; 7] {
    let mut arms = told_arms(mode, Even::at(1));
    let at = arms.iter().position(|arm| arm.name == name).unwrap();
    let work = arms[at].run(tape, 0, Even::at(1)).0.work;
    [
        work.reads,
        work.predicates,
        work.idle,
        work.warm,
        work.serving,
        work.waits,
        work.moves,
    ]
}

#[test]
fn a_warning_keeps_a_worker_that_is_present_and_starts_one_that_is_absent() {
    // Price 1, sixteen minutes, offers in minutes 3 and 6 and two in minute 11. Per rule:
    // reads, tests, idle, warm, serving, waits, moves.
    // On demand: starts at 3, 6 and 11 and leaves at 5, 8 and 14; five waiting minutes.
    // Kept: stays through 5 for the offer of 6, one idle minute for a start and a wait.
    // Warned: starts at 2, 5 and 10 and leaves at 4, 7 and 13; only the second job of
    // minute 11 waits.
    // The hold of four is there from 3 to the end and has nothing to keep. Warned, it
    // starts at 2, serves at 3 with no look at its age and idles at 4: one wait less and
    // one idle minute more, the same bill.
    let mut tape = [Tick::default(); 16];
    (tape[3].offers, tape[6].offers, tape[11].offers) = (1, 1, 2);
    let counts = |name: &str| told("--warned", &tape, name);
    assert_eq!(counts("demand"), [16, 16, 0, 3, 4, 5, 6]);
    assert_eq!(counts("kept-demand"), [16, 16, 1, 2, 4, 4, 4]);
    assert_eq!(counts("warned-demand"), [16, 16, 0, 3, 4, 1, 6]);
    assert_eq!(counts("hold-4"), [29, 29, 8, 1, 4, 2, 2]);
    assert_eq!(counts("kept-hold-4"), [29, 29, 8, 1, 4, 2, 2]);
    assert_eq!(counts("warned-hold-4"), [29, 29, 9, 1, 4, 1, 2]);
}

#[test]
fn an_echo_asks_for_the_minute_a_repeat_of_the_last_gap_would_bring_an_offer() {
    // Price 1, sixteen minutes, one offer in minutes 1, 5, 9 and 14: gaps of three, three
    // and four empty minutes. Per rule: reads, tests, idle, warm, serving, waits, moves.
    // On demand starts at 1, 5, 9 and 14 and every job waits a minute.
    // The echo asks at opening 8, two empty minutes into a gap after one of three: the
    // worker warms through 8 and the job of minute 9 does not wait. It asks again at 12;
    // nothing comes at 13, a warming minute and two moves for nothing.
    // The twin asks only at 12, once it has seen two gaps of three.
    // The hold of four is there from 1 to the end; each ask adds a read and a test.
    let mut tape = [Tick::default(); 16];
    for t in [1, 5, 9, 14] {
        tape[t].offers = 1;
    }
    let counts = |name: &str| told("--echo", &tape, name);
    assert_eq!(counts("demand"), [17, 17, 0, 4, 4, 4, 8]);
    assert_eq!(counts("echo-demand"), [19, 19, 0, 5, 4, 3, 10]);
    assert_eq!(counts("twin-demand"), [18, 18, 0, 5, 4, 4, 10]);
    assert_eq!(counts("hold-4"), [31, 31, 10, 1, 4, 1, 2]);
    assert_eq!(counts("echo-hold-4"), [33, 33, 10, 1, 4, 1, 2]);
    assert_eq!(counts("twin-hold-4"), [32, 32, 10, 1, 4, 1, 2]);
}
