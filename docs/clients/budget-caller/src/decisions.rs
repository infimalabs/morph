// These fixtures keep the approved host state separately. A shape check
// alone cannot authenticate a resumed scan or reservation book.
use core::ops::RangeInclusive;
use morph::credit::{Credit, ReservationError, Reservations, Share};
use morph::motion::Jerk;
use morph::partition::{Partition, RankSpan, SpanError, ordered};
use morph::price::{
    Alternative::{Ready, Unpriced},
    Price, Refusal, select,
};
use morph::search::{Cursor, Order, Pause, Probe, Scope, Step, UnchangedPrefix};

#[test]
fn price_boundary() {
    let menu = [
        Ready {
            benefit: 7,
            units: 2,
        },
        Ready {
            benefit: 3,
            units: 0,
        },
    ];
    let price = |points| Price {
        points,
        units: 1.try_into().unwrap(),
    };
    let cached = select(&menu, price(1)).unwrap();
    for fee in [1, 2, 3] {
        let score = 7 - 2 * fee;
        let direct = usize::from(score < 3);
        let next = if cached.wins(price(fee)) {
            cached
        } else {
            select(&menu, price(fee)).unwrap()
        };
        assert_eq!(next.index, direct);
    }
    assert!(!cached.strict(price(2))); // tie goes to the first eligible offer
    assert_eq!(
        select(&[menu[0], Unpriced], price(1)),
        Err(Refusal::Unpriced(1))
    );
}

#[test]
fn service() {
    use morph::clip::{Lengths, Reading};

    for (jobs, expected) in [([1, 2, 9], 1), ([1, 3, 8], 2)] {
        let mut sums = [0; 3];
        let lengths = Lengths::prepare(&jobs, &mut sums).unwrap();
        for horizon in [2, 3, 1] {
            let read = lengths.read(horizon);
            assert_eq!(read, Reading::scan(&jobs, horizon));
            let live = jobs.iter().filter(|&&d| d > horizon).count();
            assert_eq!(read.right_slope(), live);
        }
        let two = lengths.read(2);
        assert_eq!(two.total(), 5);
        assert_eq!(two.left_slope(), Some(2));
        assert_eq!(two.right_slope(), expected);
        assert_eq!(lengths.read(3).right_slope(), 1);

        // Remaining count only falls. Do both endpoints settle the action?
        let at_most_one = |lo, hi| {
            let enough = lengths.read(lo).right_slope() <= 1;
            (enough == (lengths.read(hi).right_slope() <= 1)).then_some(enough)
        };
        assert_eq!(at_most_one(1, 2), (expected == 2).then_some(false));
        assert_eq!(at_most_one(3, 7), Some(true));

        // Start over, not from the leftovers. A gets exactly 1 or 3/2.
        let exceeds = shared_pool(lengths);
        let more = jobs == [1, 3, 8];
        assert_eq!(exceeds(Some(jobs[0]), 5, 5, 1), Some(more));
        assert_eq!(leveled_sixths(jobs, 0, 5, 5), if more { 9 } else { 6 });
        assert_eq!(exceeds(None, 5, 5, 1), None);
        if !more {
            // Swap A and B. Every sorted reading survives, not A's answer.
            let mut swapped = jobs;
            swapped.swap(0, 1);
            assert_eq!(exceeds(Some(swapped[0]), 5, 5, 1), Some(true));
            assert_eq!(leveled_sixths(swapped, 0, 5, 5), 9);
        }
    }
    expired_lengths();
    check_shared_pool();
}

// The host supplies the verified original length of the named job, not
// its position in the sort. Each query changes only that job, once.
fn shared_pool(
    lengths: morph::clip::Lengths<'_>,
) -> impl Fn(Option<u64>, u64, u128, u128) -> Option<bool> {
    let total = lengths.read(u64::MAX).total();
    move |marked, growth, pool, threshold| {
        let growth = u128::from(growth);
        let updated = u128::from(marked?) + growth;
        if pool == 0 || pool > total.checked_add(growth)? {
            return None;
        }
        if threshold >= pool || threshold >= updated {
            return Some(false);
        }
        let height = updated - threshold;
        let excess = match u64::try_from(height) {
            Ok(h) => total - lengths.read(h).total(),
            Err(_) => 0, // above every original job
        };
        Some(excess.checked_add(threshold.min(growth))? < pool)
    }
}

// Independent three-job oracle: lower the tallest group until the next
// job joins it. Sixths divide exactly among one, two or three leaders.
fn leveled_sixths(jobs: [u64; 3], mark: usize, growth: u64, mut pool: u128) -> u128 {
    let mut levels = jobs.map(u128::from);
    levels[mark] += u128::from(growth);
    let start = levels[mark];
    levels.sort_unstable();
    let [a, b, c] = levels;
    for (top, next, leaders) in [(c, b, 1), (b, a, 2), (a, 0, 3)] {
        let cost = (top - next) * leaders;
        if pool <= cost {
            let finish = 6 * top - 6 * pool / leaders;
            return (6 * start).saturating_sub(finish);
        }
        pool -= cost;
    }
    unreachable!("pool exceeds available work")
}

fn check_shared_pool() {
    const BATCH_TOTAL: u128 = 1 + 2 + 9;
    let max = u64::MAX;
    for jobs in [[0, 0, 0], [0, 2, 2], [1, 2, 9], [1, 3, 8], [1, max, max]] {
        let mut sums = [0; 3];
        let exceeds = shared_pool(morph::clip::Lengths::prepare(&jobs, &mut sums).unwrap());
        for (mark, &length) in jobs.iter().enumerate() {
            for growth in [0, 1, 5, max] {
                let work = jobs.into_iter().map(u128::from).sum::<u128>() + u128::from(growth);
                let ask = |pool, c| exceeds(Some(length), growth, pool, c);
                assert_eq!(ask(0, 0), None);
                assert_eq!(ask(work + 1, 0), None);
                let small = 1..=work.min(BATCH_TOTAL);
                for pool in small.chain((work > BATCH_TOTAL).then_some(work)) {
                    let paid = leveled_sixths(jobs, mark, growth, pool);
                    for c in [0, 1, paid / 6, paid / 6 + 1, pool] {
                        assert_eq!(ask(pool, c), Some(paid > 6 * c));
                    }
                }
            }
        }
    }
}

// Possible active counts on the same snapshot, without the original lengths.
fn active(read: morph::clip::Reading, t: u64) -> RangeInclusive<usize> {
    let h = read.threshold();
    if t == u64::MAX {
        return 0..=0;
    }
    if t >= h {
        let n = read.right_slope();
        return (if t == h { n } else { 0 })..=n;
    }
    let certain = read.left_slope().unwrap(); // h > t, so h is positive
    if t == h - 1 {
        return certain..=certain;
    }
    let (m, s) = (read.below() as u128, read.sum_below());
    let excess = s.saturating_sub(m * u128::from(t));
    let lo = excess.div_ceil(u128::from(h - 1 - t));
    let hi = m.min(s / u128::from(t + 1));
    certain + lo as usize..=certain + hi as usize
}

fn expired_lengths() {
    use morph::clip::Reading;

    let saved = Reading::scan(&[0, 2, 4], 3);
    assert_eq!(saved, Reading::scan(&[1, 1, 4], 3));
    let possible = active(saved, 1);
    let fits = |slots| {
        let best = *possible.start() <= slots;
        (best == (*possible.end() <= slots)).then_some(best)
    };
    assert_eq!(fits(0), Some(false));
    assert_eq!(fits(1), None);
    assert_eq!(fits(2), Some(true));

    // Sorted triples suffice. Five leaves a witness above every tested limit.
    let triples = (0..=5).flat_map(|a| (a..=5).flat_map(move |b| (b..=5).map(move |c| [a, b, c])));
    for h in 0..=4 {
        for jobs in triples.clone() {
            let read = Reading::scan(&jobs, h);
            let mut seen = [[false; 4]; 5];
            for other in triples.clone().filter(|x| Reading::scan(x, h) == read) {
                for (t, row) in seen.iter_mut().enumerate() {
                    row[other.iter().filter(|&&x| x > t as u64).count()] = true;
                }
            }
            for (t, row) in seen.iter().enumerate() {
                let range = active(read, t as u64);
                assert_eq!(*row, core::array::from_fn(|n| range.contains(&n)));
            }
        }
    }
    let top = u64::MAX;
    let read = Reading::scan(&[top - 1, top - 1, top], top);
    assert_eq!(active(read, top), 0..=0);
    assert_eq!(active(read, top - 1), 1..=1);
    assert_eq!(active(read, top - 2), 3..=3);
    assert_eq!(active(Reading::scan(&[], 0), 1), 0..=0);
}

type CountSample = Option<(u64, RangeInclusive<u64>)>;

fn observed_jerk(samples: [CountSample; 3], next_tick: u64) -> Option<Jerk> {
    // This host has already checked sample identity, frame and count units.
    // A gap on the host's fixed tick clock isn't another count band.
    let [Some((a, x)), Some((b, y)), Some((c, z))] = samples else {
        return None;
    };
    if a.checked_add(1) != Some(b)
        || b.checked_add(1) != Some(c)
        || c.checked_add(1) != Some(next_tick)
    {
        return None;
    }
    Jerk::from_bands([x, y, z])
}

#[test]
fn sampled_jerk() {
    use morph::search::joint_cut;

    let read = |oldest| observed_jerk([Some((0, oldest)), Some((1, 4..=4)), Some((2, 4..=4))], 3);
    let four = read(4..=4).unwrap();
    let five = read(5..=5).unwrap();
    let uncertain = read(4..=5).unwrap();

    // Bind both prices to the same eight ordered targets. Apply the jerk
    // constraint only to jointly optimal cuts; don't silently relax either.
    let initial = joint_cut(8, 2, 3).unwrap();
    let changed = joint_cut(8, 1, 1).unwrap();
    assert_eq!(four.admissible(initial.left.clone(), 0), Some(4..=4));
    assert_eq!(five.admissible(initial.left.clone(), 0), Some(5..=5));
    assert_eq!(four.admissible(changed.left.clone(), 0), Some(4..=4));
    assert_eq!(five.admissible(changed.left, 0), None);
    assert_eq!(uncertain.admissible(initial.left.clone(), 0), None);
    assert_eq!(uncertain.admissible(initial.left, 1), Some(4..=5));
    // Holding the fixed cut at four works in one exact history, not both.
    assert_eq!(
        [four.worst(4), five.worst(4), uncertain.worst(4)],
        [0, 1, 1]
    );

    let missing = [Some((0, 4..=4)), None, Some((2, 4..=4))];
    assert!(observed_jerk(missing, 3).is_none());
    let gap = [Some((0, 4..=4)), Some((1, 4..=4)), Some((3, 4..=4))];
    assert!(observed_jerk(gap, 4).is_none());
    let stale = [Some((0, 4..=4)), Some((1, 4..=4)), Some((2, 4..=4))];
    assert!(observed_jerk(stale, 4).is_none());

    sampled_jerk_continuation();
    signed_positions();
}

fn signed_positions() {
    const OFFSET: i128 = 1 << 63;
    let count = |x: i64| u64::try_from(i128::from(x) + OFFSET).unwrap();
    let position = |n: u64| i64::try_from(i128::from(n) - OFFSET).unwrap();
    let band = |r: &RangeInclusive<i64>| count(*r.start())..=count(*r.end());
    let (lo, hi) = (i64::MIN, i64::MAX);

    for (oldest, b, c, legal) in [
        (-1..=1, -1, -1, -2..=2),
        (lo..=lo, lo, lo, lo..=lo + 2),
        (hi..=hi, hi, hi, hi - 2..=hi),
        (lo..=lo, hi, lo, hi..=hi),
    ] {
        let read = Jerk::from_bands([band(&oldest), band(&(b..=b)), band(&(c..=c))]).unwrap();
        let direct = |next: i64| {
            oldest
                .clone()
                .map(|a| {
                    let [a, b, c, d] = [a, b, c, next].map(i128::from);
                    (d - 3 * c + 3 * b - a).unsigned_abs()
                })
                .max()
                .unwrap()
        };
        for next in legal.clone() {
            assert_eq!(read.worst(count(next)), direct(next));
        }
        for cap in [0, 1, 2, 4 * u128::from(u64::MAX)] {
            let actual = read
                .admissible(band(&legal), cap)
                .map(|r| position(*r.start())..=position(*r.end()));
            let mut fits = legal.clone().filter(|&next| direct(next) <= cap);
            let expected = fits
                .next()
                .map(|first| first..=fits.next_back().unwrap_or(first));
            assert_eq!(actual, expected);
        }
    }
}

fn sampled_jerk_continuation() {
    let verified = |counts: [u64; 3], at| {
        let [a, b, c] = counts;
        observed_jerk(
            [
                Some((at, a..=a)),
                Some((at + 1, b..=b)),
                Some((at + 2, c..=c)),
            ],
            at + 3,
        )
        .unwrap()
    };
    // A changed service floor narrows the legal capacity, not the observations.
    let capacity = verified([2, 3, 4], 0);
    assert_eq!(capacity.admissible(3..=8, 1), Some(4..=6));
    assert_eq!(capacity.admissible(6..=8, 1), Some(6..=6));
    assert_eq!(capacity.admissible(7..=8, 1), None);

    for ([a, b, c], after) in [([0, 1, 4], 16), ([3, 2, 4], 17)] {
        let before = verified([a, b, c], 0);
        assert_eq!(before.admissible(0..=8, 0), None); // no fabricated sample
        assert_eq!(before.admissible(9..=17, 0), Some(9..=9));
        // Only now does the host observe 9 at tick 3 and shift the window.
        let resumed = verified([b, c, 9], 1);
        assert_eq!(resumed.admissible(9..=17, 0), Some(after..=after));
    }

    let current = verified([4, 4, 4], 0);
    let total = |first, forced| current.worst(first) + verified([4, 4, first], 1).worst(forced);
    assert_eq!([total(4, 4), total(5, 4)], [0, 4]);
    assert_eq!([total(4, 7), total(5, 7)], [3, 1]);
}

#[test]
fn grouping() {
    use ordered::{CountError, Cut, by_count, minimize};
    let mut scratch = [Cut::default(); 9];
    let plans = by_count(3, 3, &mut scratch, |i| super::spans(i, Some(0))).unwrap();
    assert_eq!(plans.cost(1), Err(CountError::NoCover));
    // Every k-group cover pays the same extra k * fee. No new span reads.
    for (cap, fee) in [(3, 3), (3, 2), (3, 1), (2, 1)] {
        let (bill, k) = (2..=cap)
            .map(|k| (plans.cost(k).unwrap() + k as u128 * fee, k))
            .min()
            .unwrap(); // prefer fewer groups at a tie
        // All covers, longest first: 2+1, 1+2, 1+1+1.
        let choices = [(&[2, 3][..], 4 + 1), (&[1, 3], 1 + 4), (&[1, 2, 3], 3)];
        let (ends, base) = choices
            .into_iter()
            .filter(|(e, _)| e.len() <= cap)
            .min_by_key(|(e, cost)| cost + e.len() as u128 * fee)
            .unwrap();
        assert_eq!(bill, base + ends.len() as u128 * fee);
        assert!(
            plans
                .ranges(k)
                .unwrap()
                .map(|r| r.end)
                .eq(ends.iter().copied())
        );
    }
    assert_eq!(
        minimize(3, &mut scratch, |i| super::spans(i, None)).unwrap_err(),
        ordered::Error::Unknown { start: 2, end: 3 }
    );
}

#[test]
fn priced_search() {
    use morph::search::joint_cut;

    const LEFT: u64 = 100;
    const TIE: u64 = 2 * LEFT;
    // Same six ordered identities. Only prices change. A missing quote
    // withholds the decision rather than restoring the previous bill.
    let quote = |n, right: Option<u64>| joint_cut(n, LEFT, right?);
    assert_eq!(quote(6, None), None);
    assert_eq!(quote(6, Some(0)), None);
    assert_eq!(joint_cut(6, 0, LEFT), None);
    assert_eq!(quote(1, Some(TIE)), None);
    assert_eq!(joint_cut(6, TIE, LEFT).unwrap().left, 2..=3);

    for right in [TIE + 1, TIE, TIE - 1] {
        let root = quote(6, Some(right)).unwrap();
        assert!(root.left.contains(&4));
        // A truthful left answer still selects the same first four.
        let child = quote(4, Some(right)).unwrap();
        assert_eq!(child.left.contains(&3), right >= TIE);
        if right < TIE {
            assert_eq!(child.left, 2..=2);
        }

        // Direct control: try every split, minimizing peak and sum separately.
        let (a, b) = (u128::from(LEFT), u128::from(right));
        let mut best = [(0, 0); 7];
        for n in 2..=6 {
            let bill = |k: usize| {
                let (l, r) = (best[k], best[n - k]);
                let peak = (a + l.0).max(b + r.0);
                let sum = a * k as u128 + b * (n - k) as u128 + l.1 + r.1;
                (peak, sum)
            };
            let peak = (1..n).map(|k| bill(k).0).min().unwrap();
            let sum = (1..n).map(|k| bill(k).1).min().unwrap();
            if n == 4 {
                assert_eq!(child.worst, peak);
                let loss = u128::from(right < TIE);
                assert_eq!(bill(3), (peak + loss, sum + loss));
            } else if n == 6 {
                assert_eq!(root.worst, peak);
                assert_eq!(bill(4), (peak, sum));
            }
            best[n] = (peak, sum);
        }
    }
}

#[test]
fn search() {
    let scope = Scope {
        view: 1,
        rule: 1,
        len: 3,
    };
    let first: [Probe<u8>; 3] = [Probe::NoMatch, Probe::Unknown, Probe::NoMatch];
    let Step::Paused(first_only, Pause::Unknown) =
        Cursor::<1>::new(scope, Order::First).inspect(scope, 3, |i| first[i])
    else {
        panic!("first must wait at B")
    };
    assert_eq!(first_only.position(), 1);
    let Step::Paused(cursor, Pause::Unknown) =
        Cursor::<1>::new(scope, Order::Any).inspect(scope, 3, |i| first[i])
    else {
        panic!("one slot is still unresolved")
    };
    let mut gaps = cursor.deferred();
    let approved = (scope, Order::Any, cursor.position(), [gaps.next().unwrap()]);
    let restore = |image| {
        let (view, order, next, slots) = approved;
        (image == approved).then(|| Cursor::<1>::restore(view, order, next, &slots).unwrap())
    };
    assert!(Cursor::<1>::restore(scope, Order::Any, 3, &[0]).is_some());
    assert!(restore((scope, Order::Any, 3, [0])).is_none()); // wrong gap
    let len = ['A', 'B', 'C']
        .into_iter()
        .zip(['A', 'B', 'D'])
        .take_while(|(a, b)| a == b)
        .count();
    let changed = Scope { view: 2, ..scope };
    for (current, fresh, expected_probes) in [
        (
            changed,
            [Probe::NoMatch, Probe::NoMatch, Probe::Match(9)],
            &[1, 2][..],
        ),
        (
            Scope { rule: 2, ..changed },
            [Probe::Match(7), Probe::NoMatch, Probe::NoMatch],
            &[0][..],
        ),
    ] {
        let Step::Stale(mut scan) = restore(approved)
            .unwrap()
            .recheck::<u8>(current, 1, |_| panic!("no stale probe"))
        else {
            panic!()
        };
        // The fixture certifies that old definitive rejections still hold
        // under this same rule. Matching IDs alone cannot certify a new rule.
        if current.rule == scope.rule {
            scan.transfer(UnchangedPrefix {
                from: scope,
                to: current,
                order: Order::Any,
                len,
            })
            .unwrap();
        } else {
            scan = Cursor::new(current, Order::Any);
        }
        let mut calls = expected_probes.iter().copied();
        let Step::Found(hit) = scan.recheck(current, fresh.len(), |i| {
            assert_eq!(Some(i), calls.next());
            fresh[i]
        }) else {
            panic!("identity-only reuse would miss the newly eligible A")
        };
        let direct = fresh
            .into_iter()
            .enumerate()
            .find_map(|(i, answer)| match answer {
                Probe::Match(value) => Some((i, value)),
                _ => None,
            });
        assert_eq!(Some((hit.slot, hit.evidence)), direct);
        assert_eq!((hit.scope, calls.next()), (current, None));
    }
}

#[test]
fn grant_after_lost_credit() {
    // The host has verified the pair, units, epoch and complete ordered receipts.
    fn feasible(rows: &[(Share, bool)]) -> Option<RangeInclusive<u64>> {
        const GRID: i128 = 1 << u64::BITS;
        let (mut low, mut high) = (0, GRID);
        for &(share, paid_a) in rows {
            let offset = share.numerator() as i128 - i128::from(paid_a) * GRID;
            // Each old endpoint is in [0, GRID]; offset is in [-GRID, GRID].
            low = (low + offset).max(0);
            high = (high + offset).min(GRID);
            if low >= high {
                return None;
            }
        }
        Some(low as u64..=(high - 1) as u64)
    }

    fn next(words: &Option<RangeInclusive<u64>>, share: Share) -> Option<u64> {
        let words = words.as_ref()?;
        let low = Credit::from_bits(*words.start()).grant(1, share).0;
        let high = Credit::from_bits(*words.end()).grant(1, share).0;
        (low == high).then_some(low)
    }

    let three = Share::of(3, 5).unwrap();
    let five = Share::of(5, 3).unwrap();
    let eighth = 1_u64 << (u64::BITS - 3);
    // All eight possible receipt strings, including contradictory evidence.
    for tape in 0..8 {
        let paid_a: [bool; 3] = core::array::from_fn(|i| tape & (1 << i) != 0);
        let words = feasible(&paid_a.map(|paid| (three, paid)));

        // Both sides of every interior cut, plus 0 and MAX. The history and
        // both next queries are constant on each opening cell of width D/8.
        let mut extremes = None::<(u64, u64)>;
        let mut grants = [0_u8; 2];
        for cell in 0..8 {
            let first = cell * eighth;
            for opening in [first, first + (eighth - 1)] {
                let mut credit = Credit::from_bits(opening);
                let actual = [(); 3].map(|()| {
                    let (grant, carry) = credit.grant(1, three);
                    credit = carry;
                    grant == 1
                });
                if actual == paid_a {
                    let b = credit.bits();
                    extremes = Some(extremes.map_or((b, b), |(lo, hi)| (lo.min(b), hi.max(b))));
                    for (seen, share) in grants.iter_mut().zip([three, five]) {
                        *seen |= 1 << credit.grant(1, share).0;
                    }
                }
            }
        }
        assert_eq!(words, extremes.map(|(lo, hi)| lo..=hi), "{paid_a:?}");
        let forecast = [three, five].map(|share| next(&words, share));
        assert_eq!(
            forecast,
            grants.map(|seen| match seen {
                1 => Some(0),
                2 => Some(1),
                _ => None,
            }),
            "{paid_a:?}",
        );
        match paid_a {
            [false, false, true] => assert_eq!(forecast[0], Some(0)), // BBA
            [false, true, false] => assert_eq!(forecast, [None, Some(1)]), // BAB
            [true, false, false] => assert_eq!(forecast[0], Some(1)), // ABB
            [false, false, false] => assert!(words.is_none()),        // BBB
            _ => {}
        }
    }

    let bab = feasible(&[(three, false), (three, true), (three, false)]);
    assert_eq!(
        feasible(&[
            (three, false),
            (Share::NOTHING, false),
            (three, true),
            (three, false),
        ]),
        bab,
    );
    assert_eq!(feasible(&[(Share::NOTHING, true)]), None);
}

#[test]
fn settle() {
    let mut winners = [0; 2];
    for (i, widths) in [[9, 7], [7, 9]].into_iter().enumerate() {
        let mut owed = [0, 0];
        let mut live = Reservations::new(i as u64, 10.try_into().unwrap(), 2, [[0; 2]; 2]).unwrap();
        let tickets = widths.map(|w| {
            live.issue(&mut owed, Partition::from_ends(&[w, 10]).unwrap(), None, 1)
                .unwrap()
        });
        assert_eq!(tickets.map(|t| t.recipient()), [0, 0]);
        assert_eq!(owed, [-4, 4]); // same balances, same recipients
        let receipt = tickets[0].parts();
        let saved = {
            let mut rows = live.open();
            core::array::from_fn(|_| rows.next().unwrap())
        };
        let approved = (live.header(), saved, owed);
        let reopen = |image: (
            morph::credit::ReservationHeader,
            [Option<morph::credit::OpenReservation<'_>>; 2],
            [i64; 2],
        )| {
            let (header, open, balances) = image;
            (image == approved).then(|| {
                (
                    Reservations::restore(header, open, [[0; 2]; 2]).unwrap(),
                    balances,
                )
            })
        };
        let mut altered = saved;
        altered[0].as_mut().unwrap().widths = saved[1].unwrap().widths;
        assert!(Reservations::restore(live.header(), altered, [[0; 2]; 2]).is_ok());
        assert!(reopen((live.header(), altered, owed)).is_none());
        let (mut book, mut balance) = reopen(approved).unwrap();
        let first = book.ticket(receipt).unwrap();
        let current = Partition::from_ends(&[7, 10]).unwrap();
        assert_eq!(
            book.issue(&mut balance, current, None, 1),
            Err(ReservationError::Full)
        );
        book.correct(&mut balance, first, 0).unwrap(); // cancel the first turn
        // Independent live continuation for comparison, not a second posting.
        live.correct(&mut owed, tickets[0], 0).unwrap();
        assert_eq!(balance, owed);
        // Only the second turn remains: A received ten and earned widths[1].
        let debt = 10 - widths[1] as i64;
        assert_eq!(balance, [-debt, debt]);
        winners[i] = book
            .issue(&mut balance, current, None, 1)
            .unwrap()
            .recipient();
        assert_eq!(winners[i], usize::from(7 - debt < 3 + debt));
        let post_pick = balance;
        assert_eq!(book.ticket(receipt), Err(ReservationError::Ticket));
        assert_eq!(
            book.correct(&mut balance, first, 0),
            Err(ReservationError::Ticket)
        );
        assert_eq!(balance, post_pick);
    }
    assert_eq!(winners, [1, 0]);
    suspension();
}

fn suspension() {
    let mut account = Reservations::new(2, 10.try_into().unwrap(), 2, [[0; 2]; 2]).unwrap();
    let mut balances = [0, 0];
    let ticket = account
        .issue(
            &mut balances,
            Partition::from_ends(&[7, 10]).unwrap(),
            None,
            1,
        )
        .unwrap();
    assert_eq!(ticket.recipient(), 0);
    account.correct(&mut balances, ticket, 2).unwrap();
    let settled = [2 * (7 - 10), 2 * 3]; // actual earnings minus A's charge
    assert_eq!(balances, settled);

    let offers = Partition::from_ends(&[10, 10]).unwrap();
    let scores = [settled[0] + 10, settled[1]];
    let suspended = &[true, false][..];
    for (mut book, mask) in [(account.clone(), None), (account, Some(suspended))] {
        let mut next = balances;
        let winner = usize::from(mask.is_none() && scores[1] > scores[0]);
        let bill = book.issue(&mut next, offers, mask, 1).unwrap();
        assert_eq!(bill.recipient(), winner);
        assert_eq!(
            next,
            core::array::from_fn(|i| scores[i] - 10 * i64::from(i == winner))
        );
        if mask.is_none() {
            // Suspend B while its bill is open. A takes this whole offer;
            // it does not change the balance, nor does it cancel B's bill.
            let before = next;
            assert_eq!(
                book.issue(&mut next, offers, Some(suspended), 1)
                    .unwrap()
                    .recipient(),
                0
            );
            assert_eq!(next, before);
            book.correct(&mut next, bill, 2).unwrap();
            assert_eq!(next, [before[0] + 10, before[1] - 10]);
        }
    }
}

#[test]
fn address() {
    let old = Partition::from_ends(&[3, 6]).unwrap();
    let ranks = old.range(1).unwrap(); // keep the interval, not an invented byte
    let saved = RankSpan::new(old.total(), ranks.clone()).unwrap();
    let repacked = Partition::from_ends(&[2, 2, 6]).unwrap();
    let (cell, offsets) = saved.locate(repacked).unwrap();
    let direct = [0, 0, 2, 2, 2, 2];
    assert!(ranks.clone().all(|i| direct[i as usize] == cell));
    assert_eq!((offsets.ranks(), offsets.exact()), (1..4, None));
    let split = Partition::from_ends(&[4, 6]).unwrap();
    assert_eq!(saved.locate(split), Err(SpanError::Split { cut: 4 }));
}
