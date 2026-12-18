//! What a complete report proves for independent writers and for cyclic routing.
use morph::credit::{Credit, Share};

#[path = "ring.rs"]
mod ring;

type Offer = (u64, Share);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Total {
    units: u64,
    entitlement: u128,
}

impl Total {
    fn append(self, (n, share): Offer) -> Option<Self> {
        let units = self.units.checked_add(n)?;
        // Entitlement is at most units * 2^64.
        Some(Self {
            units,
            entitlement: self.entitlement + u128::from(n) * share.numerator(),
        })
    }

    fn join(self, other: Self) -> Self {
        Self {
            units: self.units.max(other.units),
            entitlement: self.entitlement.max(other.entitlement),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Report {
    issued: Total,
    withdrawn: Total,
}

impl Report {
    fn join(self, other: Self) -> Self {
        Self {
            issued: self.issued.join(other.issued),
            withdrawn: self.withdrawn.join(other.withdrawn),
        }
    }

    fn net(self) -> Total {
        Total {
            units: self.issued.units - self.withdrawn.units,
            entitlement: self.issued.entitlement - self.withdrawn.entitlement,
        }
    }
}

fn split(start: Credit, writers: &[Report]) -> Option<([u64; 2], Credit)> {
    let mut units = 0_u64;
    let mut due = u128::from(start.bits());
    for writer in writers {
        let net = writer.net();
        units = units.checked_add(net.units)?;
        due += net.entitlement;
    }
    let a = (due >> 64) as u64;
    Some(([a, units - a], Credit::from_bits(due as u64)))
}

#[test]
fn all_prefix_pairs_resume_like_the_surviving_offers() {
    let half = (1, Share::of(1, 1).unwrap());
    let left = [half, (7, Share::of(1, 2).unwrap())];
    let right = [half, (3, Share::of(5, 3).unwrap())];
    // Issue both, then withdraw in issue order. Deliver every prefix both
    // chronologically and newest first with a duplicate of the newest report.
    let prefixes = |[x, y]: [Offer; 2]| {
        let zero = Total::default();
        let one = zero.append(x).unwrap();
        let both = one.append(y).unwrap();
        let mut seen = Report::default();
        let mut reports = [Report::default(); 5];
        let events = [(one, zero), (both, zero), (both, one), (both, both)];
        for (i, (issued, withdrawn)) in events.into_iter().enumerate() {
            let report = Report { issued, withdrawn };
            seen = seen.join(report);
            let reversed = reports[..=i].iter().rev().copied();
            assert_eq!(reversed.fold(report.join(report), Report::join), seen);
            reports[i + 1] = seen;
        }
        reports
    };
    let [l, r] = [left, right].map(prefixes);
    let live = [0..0, 0..1, 0..2, 1..2, 2..2];
    let starts = [
        Credit::EVEN,
        Credit::from_bits(0),
        Credit::from_bits(u64::MAX),
    ];
    for (i, a) in live.iter().enumerate() {
        for (j, b) in live.iter().enumerate() {
            for start in starts {
                let mut serial = start;
                let mut grants = [0, 0];
                for &(n, p) in left[a.clone()].iter().chain(&right[b.clone()]) {
                    let (paid, next) = serial.grant(n, p);
                    grants[0] += paid;
                    grants[1] += n - paid;
                    serial = next;
                }
                let (actual, carry) = split(start, &[l[i], r[j]]).unwrap();
                assert_eq!((actual, carry.bits()), (grants, serial.bits()));
                assert_eq!(carry.grant(1, half.1), serial.grant(1, half.1));
            }
        }
    }

    // Rounding each writer's first offer locally would pay A twice.
    assert_eq!(split(Credit::EVEN, &[l[1]]).unwrap().0, [1, 0]);
    assert_eq!(split(Credit::EVEN, &[l[1], r[1]]).unwrap().0, [1, 1]);
    // Maximizing net reports instead resurrects a stale offer after cancellation.
    assert_eq!(l[4].net().join(l[1].net()).units, 1);
    assert_eq!(l[4].join(l[1]).net().units, 0);
}

#[test]
fn a_later_withdrawal_can_make_an_overwide_view_fit() {
    let start = Credit::from_bits(u64::MAX);
    let issued = Total::default().append((u64::MAX, Share::ALL)).unwrap();
    assert_eq!(issued.append((1, Share::NOTHING)), None);
    let full = Report {
        issued,
        withdrawn: Total::default(),
    };
    let expected = Some(([u64::MAX, 0], start));
    assert_eq!(split(start, &[full]), expected);
    let extra = Report {
        issued: Total::default().append((1, Share::NOTHING)).unwrap(),
        withdrawn: Total::default(),
    };
    assert_eq!(split(start, &[full, extra]), None);
    assert_eq!(split(start, &[full, full]), None);
    // Both gross numerators together exceed u128. Net each slot first.
    let canceled = full.join(Report {
        issued,
        withdrawn: issued,
    });
    assert_eq!(split(start, &[full, canceled]), expected);
    assert_eq!(split(start, &[canceled, full]), expected);
}

#[test]
fn a_common_pending_offer_separates_the_next_half_even_when_totals_agree() {
    let half = Share::of(1, 1).unwrap();
    let report = |p| Report {
        issued: Total::default().append((1, p)).unwrap(),
        ..Report::default()
    };
    let rate = |x| Share::of(x, 256 - x).unwrap();
    for y in 1..256 {
        for x in 0..y {
            let shift = if y - x <= 128 { 384 - y } else { 256 - x } % 256;
            let pending = report(rate(shift));
            let [low, high] = [x, y].map(|z| {
                let history = [report(half), report(rate(z)), pending];
                let (paid, carry) = split(Credit::EVEN, &history).unwrap();
                (paid, carry.grant(1, half).0)
            });
            assert_eq!(low.0, high.0);
            assert_eq!((low.1, high.1), (0, 1));
        }
    }

    // With only quarter shifts, disconnected cells can give the same answer.
    for (n, expected) in [1, 5, 9, 13, 16].into_iter().enumerate() {
        let rows = (0..16).map(|x| {
            [0, 64, 128, 192].map(|r| {
                let (_, mut c) = split(Credit::from_bits(x << 60), &[report(rate(r))]).unwrap();
                let mut winners = 0;
                for _ in 0..n {
                    let (a, next) = c.grant(1, rate(16));
                    winners = 2 * winners + a;
                    c = next;
                }
                winners
            })
        });
        assert_eq!(
            rows.collect::<std::collections::HashSet<_>>().len(),
            expected
        );
    }
}

// Exit on A, forward B to the next site. The last link feeds site zero.
#[derive(Debug, Eq, PartialEq)]
struct Batch<const N: usize> {
    visits: [u64; N],
    exits: [u64; N],
    words: [Credit; N],
}

impl<const N: usize> Batch<N> {
    fn returns(&self) -> u64 {
        self.visits[N - 1] - self.exits[N - 1]
    }

    // The only possible last-send cycle on this graph goes all the way around.
    fn rooted(&self, shares: &[Share; N]) -> bool {
        (0..N).any(|i| {
            self.visits[i] == 0 || u128::from(self.words[i].bits()) < shares[i].numerator()
        })
    }
}

fn feedback<const N: usize>(
    opening: [Credit; N],
    shares: [Share; N],
    supply: [u64; N],
) -> Option<Batch<N>> {
    let pass = |mut incoming: u64| {
        let mut visits = [0; N];
        let mut exits = [0; N];
        let mut words = opening;
        for i in 0..N {
            visits[i] = incoming.checked_add(supply[i])?;
            (exits[i], words[i]) = opening[i].grant(visits[i], shares[i]);
            incoming = visits[i] - exits[i];
        }
        Some(Batch {
            visits,
            exits,
            words,
        })
    };
    let (mut lo, mut hi) = (0, u64::MAX);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if pass(mid).is_some_and(|batch| batch.returns() > mid) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    pass(lo).filter(|batch| batch.returns() == lo && batch.rooted(&shares))
}

fn queue<const N: usize>(
    mut words: [Credit; N],
    shares: [Share; N],
    supply: [u64; N],
    fifo: bool,
) -> Batch<N> {
    let mut pending = std::collections::VecDeque::new();
    for (i, n) in supply.into_iter().enumerate() {
        pending.extend((0..n).map(|_| i));
    }
    let mut visits = [0; N];
    let mut exits = [0; N];
    while let Some(i) = pending.pop_front() {
        visits[i] += 1;
        let (exit, word) = words[i].grant(1, shares[i]);
        words[i] = word;
        if exit != 0 {
            exits[i] += 1;
        } else if fifo {
            pending.push_back((i + 1) % N);
        } else {
            pending.push_front((i + 1) % N);
        }
    }
    Batch {
        visits,
        exits,
        words,
    }
}

#[test]
fn feedback_balance_alone_can_reverse_the_next_local_grant() {
    let half = Share::of(1, 1).unwrap();
    let even = Credit::EVEN;
    let real = feedback([even; 2], [half; 2], [1; 2]).unwrap();
    let (paid, word) = even.grant(2, half);
    let extra = Batch {
        visits: [2; 2],
        exits: [paid; 2],
        words: [word; 2],
    };
    assert_eq!(1 + extra.returns(), 2);
    assert_eq!(real.exits, extra.exits);
    assert!(!extra.rooted(&[half; 2]));
    assert_eq!(real.words[0].grant(1, half).0, 0);
    assert_eq!(extra.words[0].grant(1, half).0, 1);
    let next = queue(real.words, [half; 2], [1, 0], true);
    let phantom = queue(extra.words, [half; 2], [1, 0], true);
    assert_eq!(next.exits, phantom.exits);
    assert_eq!(next.visits, [2, 1]);
    assert_eq!(phantom.visits, [1, 0]);

    let shut = Share::NOTHING;
    // Change site zero's share after one global event, not one local visit.
    let after_first = |first: usize| {
        let mut words = [even; 2];
        let mut supply = [1; 2];
        supply[first] -= 1;
        let (paid, closing) = words[first].grant(1, half);
        words[first] = closing;
        supply[1 - first] += 1 - paid;
        let mut exits = queue(words, [shut, half], supply, true).exits;
        exits[first] += paid;
        exits
    };
    assert_eq!(after_first(0), [1, 1]);
    assert_eq!(after_first(1), [0, 2]);

    assert!(feedback([even; 2], [shut; 2], [1, 0]).is_none());
    assert_eq!(
        feedback([even; 2], [shut; 2], [0; 2]).unwrap().visits,
        [0; 2]
    );
    let rare = [Share::of(1, u64::MAX).unwrap()];
    assert_eq!(
        feedback([Credit::from_bits(1)], rare, [1]).unwrap().visits,
        [u64::MAX]
    );
    assert!(feedback([Credit::from_bits(0)], rare, [1]).is_none());
}

#[test]
fn feedback_exits_identify_every_phase_after_removing_unfunded_laps() {
    for a in 1..4 {
        for b in 1..4 {
            for c in 1..4 {
                let shares = [a, b, c].map(|p| Share::of(p, 4 - p).unwrap());
                let reduced = [a, b, c].map(|p| if p == 2 { (2, 1) } else { (4, 4 - p) });
                let states = reduced.iter().map(|r| r.0).product::<u64>()
                    - reduced.iter().map(|r| r.1).product::<u64>();
                let mut tape = Vec::new();
                let start = [Credit::from_bits(0); 3];
                let mut words = start;
                for step in 0..states {
                    assert_eq!(words == start, step == 0);
                    let opening = words;
                    let single = queue(words, shares, [1, 0, 0], true);
                    tape.push(single.exits);
                    words = single.words;
                    let supply = [2, 0, 3];
                    let batch = feedback(opening, shares, supply).unwrap();
                    assert_eq!(batch, queue(opening, shares, supply, true));
                    assert_eq!(batch, queue(opening, shares, supply, false));
                    let next = feedback(batch.words, shares, [0, 1, 0]).unwrap();
                    let all = queue(opening, shares, [2, 1, 3], true);
                    assert_eq!(next.words, all.words);
                    for i in 0..3 {
                        assert_eq!(all.exits[i], batch.exits[i] + next.exits[i]);
                    }
                }
                assert_eq!(words, start);
                for shift in 1..tape.len() {
                    for exit in 0..3 {
                        let bits = tape.iter().map(|paid| paid[exit]);
                        let rotated = bits.clone().cycle().skip(shift).take(tape.len());
                        assert!(bits.ne(rotated));
                    }
                }
            }
        }
    }
}

#[test]
fn feedback_two_arms_need_every_acyclic_checkpoint() {
    for d in [2_usize, 4, 8, 16] {
        for p in (1..d).step_by(2) {
            let half = Share::of(1, 1).unwrap();
            let arm = Share::of(p as u64, (d - p) as u64).unwrap();
            let shifts = [63, 64 - d.ilog2(), 64 - d.ilog2()];
            let index = |[b, l, r]: [usize; 3]| (b * d + l) * d + r;
            let states = 0..2 * d * d;
            let decode = |i: usize| [i / (d * d), i / d % d, i % d];

            // A single queued unit, initially at the hub, left or right.
            let words = |i| -> [Credit; 3] {
                let phase = decode(i);
                std::array::from_fn(|j| Credit::from_bits((phase[j] as u64) << shifts[j]))
            };
            let step = |i, mut site: usize| {
                let mut words = words(i);
                loop {
                    let (paid, next) = words[site].grant(1, [half, arm, arm][site]);
                    words[site] = next;
                    if site == 0 {
                        site = 2 - paid as usize;
                    } else if paid == 0 {
                        site = 0;
                    } else {
                        let end = std::array::from_fn(|j| (words[j].bits() >> shifts[j]) as usize);
                        return (site, index(end));
                    }
                }
            };
            let edges: Vec<_> = states
                .clone()
                .map(|i| [0, 1, 2].map(|s| step(i, s)))
                .collect();
            if (p, d) == (3, 4) {
                assert_eq!(edges[index([0, 0, 1])][1].0, 2);
                assert_eq!(edges[index([0, 1, 2])][1].0, 1);
            }

            // Refine by one more observed exit at a time, without consulting last sends.
            for labelled in [false, true] {
                let mut class = vec![0; states.len()];
                let mut refined = Vec::with_capacity(states.len());
                loop {
                    let mut ids = std::collections::BTreeMap::new();
                    refined.clear();
                    for row in &edges {
                        let key = row.map(|(exit, next)| (labelled.then_some(exit), class[next]));
                        let id = ids.len();
                        refined.push(*ids.entry(key).or_insert(id));
                    }
                    if class == refined {
                        assert_eq!(ids.len(), if labelled { 2 * p * d } else { 1 });
                        break;
                    }
                    std::mem::swap(&mut class, &mut refined);
                }
                if !labelled {
                    continue;
                }
                for i in states.clone() {
                    let mut state = decode(i);
                    while state[1 + state[0]] >= p {
                        state[1 + state[0]] -= p;
                        state[0] ^= 1;
                    }
                    assert_eq!(class[i], class[index(state)]);
                }
                // Same future exits, opposite next payment at the hub.
                let [x, y] = [[0, p, 0], [1, 0, 0]].map(index);
                assert_eq!(class[x], class[y]);
                assert_ne!(words(x)[0].grant(1, half).0, words(y)[0].grant(1, half).0);
            }
        }
    }
}

fn line(words: &mut [Credit], mut at: usize) -> (usize, usize) {
    let half = Share::of(1, 1).unwrap();
    let mut ticks = 0;
    while (1..=words.len()).contains(&at) {
        let (right, word) = words[at - 1].grant(1, half);
        words[at - 1] = word;
        at = if right == 1 { at + 1 } else { at - 1 };
        ticks += 1;
    }
    (at, ticks)
}

#[test]
fn feedback_line_deadlines_read_every_arrow() {
    let right = |word: Credit| word.bits() >> 63 != 0;
    let inversions = |words: &[Credit]| {
        let (mut lefts, mut pairs) = (0, 0);
        for &word in words {
            if right(word) {
                pairs += lefts;
            } else {
                lefts += 1;
            }
        }
        pairs
    };
    for n in 1..=9 {
        for mask in 0..1_usize << n {
            // Vary the ignored low bits too.
            let opening: [Credit; 9] = std::array::from_fn(|j| {
                Credit::from_bits((((mask >> j) & 1) as u64) << 63 | j as u64)
            });
            let r = mask.count_ones() as usize;
            let pairs = inversions(&opening[..n]);
            for i in 1..=n {
                let mut words = opening;
                let (exit, ticks) = line(&mut words[..n], i);
                let left = i + r <= n;
                assert_eq!(exit, if left { 0 } else { n + 1 });
                let distance = i.abs_diff(exit);
                let mut sum = 0;
                let mut changed = 0;
                // Scan from the predicted exit. The distance-th arrow
                // pointing out ends the block to overwrite.
                for p in 1..=n {
                    let j = if left { p - 1 } else { n - p };
                    if changed < distance {
                        if right(opening[j]) != left {
                            sum += p;
                            changed += 1;
                        }
                        assert_eq!(right(words[j]), left);
                    } else {
                        assert_eq!(words[j], opening[j]);
                    }
                }
                assert_eq!(ticks, 2 * sum - distance * distance);
                let remaining = inversions(&words[..n]);
                let worst = distance * (2 * if left { r } else { n - r } + 1);
                assert_eq!(worst, ticks + 2 * (pairs - remaining));
                let rights = words[..n].iter().filter(|&&w| right(w)).count();
                assert_eq!(rights, i + r - exit);
            }
        }
    }
}

#[test]
fn feedback_line_undoing_a_cycle_can_miss_by_one_tick() {
    let (l, r) = (Credit::from_bits(0), Credit::EVEN);
    let arrivals = [[l, r, r], [r, l, r]].map(|mut words| {
        assert_eq!(line(&mut words, 3), (4, 1));
        let mut restored = words.map(|word| Credit::from_bits(word.bits()));
        line(&mut restored, 1)
    });
    assert_eq!(arrivals, [(0, 1), (0, 3)]);
}
