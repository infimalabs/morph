use morph::cubic::{CubicStep, Orientation};
use morph::price::{self, Alternative};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Eq)]
struct Price(i32, i32);

impl Ord for Price {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.0 * other.1).cmp(&(other.0 * self.1))
    }
}

impl PartialOrd for Price {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Price {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

type Offer = (i32, i32); // Size, benefit.
type Menus<'a> = [&'a [Offer]; 2];
type Choice = [usize; 2];
const INDIVISIBLE: Menus<'static> = [&[(0, 0), (2, 3)], &[(0, 0), (1, 2)]];
const MARGINAL: Menus<'static> = [&[(0, 0), (1, 3), (2, 5)], &[(0, 0), (1, 2), (2, 3)]];

fn choices(menus: Menus<'_>) -> impl Iterator<Item = Choice> {
    (0..menus[0].len()).flat_map(move |a| (0..menus[1].len()).map(move |b| [a, b]))
}

fn totals([a, b]: Menus<'_>, [i, j]: Choice) -> Offer {
    (a[i].0 + b[j].0, a[i].1 + b[j].1)
}

// Intersect the two local closed supports, not just their first winners.
fn support(menus: Menus<'_>, chosen: Choice) -> Option<(Price, Option<Price>)> {
    let (mut lo, mut hi) = (Price(0, 1), None::<Price>);
    for (menu, index) in menus.into_iter().zip(chosen) {
        let mut lines = [Alternative::Disabled; 3];
        for (i, &(size, value)) in menu.iter().enumerate() {
            lines[i] = Alternative::Ready {
                benefit: value.try_into().unwrap(),
                units: size.try_into().unwrap(),
            };
        }
        let range = price::support(&lines[..menu.len()], index).unwrap()?;
        let crossing = |edge: price::Edge| {
            Price(
                edge.price.points.try_into().unwrap(),
                edge.price.units.get().try_into().unwrap(),
            )
        };
        if let Some(edge) = range.lower {
            lo = lo.max(crossing(edge));
        }
        if let Some(edge) = range.upper {
            let cap = crossing(edge);
            hi = Some(hi.map_or(cap, |h| h.min(cap)));
        }
    }
    hi.is_none_or(|h| lo <= h).then_some((lo, hi))
}

// Independent check: all points of equality and one price in each open region.
fn breakpoints(menus: Menus<'_>) -> Vec<Price> {
    let mut cuts = vec![Price(0, 1)];
    for menu in menus {
        for (i, &(s, v)) in menu.iter().enumerate() {
            for &(larger, better) in &menu[i + 1..] {
                if larger > s && better >= v {
                    cuts.push(Price(better - v, larger - s));
                }
            }
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut prices = Vec::with_capacity(2 * cuts.len());
    for pair in cuts.windows(2) {
        let [Price(a, b), Price(c, d)] = [pair[0], pair[1]];
        prices.extend([pair[0], Price(a + c, b + d)]);
    }
    let &Price(a, b) = cuts.last().unwrap();
    prices.extend([Price(a, b), Price(a + b, b)]);
    prices
}

fn replies(menus: Menus<'_>, Price(num, den): Price) -> [u8; 2] {
    menus.map(|menu| {
        let scores = menu
            .iter()
            .map(|&(size, benefit)| den * benefit - num * size);
        let best = scores.clone().max().unwrap();
        scores
            .enumerate()
            .fold(0, |mask, (i, score)| mask | (u8::from(score == best) << i))
    })
}

fn offered([a, b]: [u8; 2], [i, j]: Choice) -> bool {
    a & (1 << i) != 0 && b & (1 << j) != 0
}

#[test]
fn posted_price_intervals_match_local_replies_and_rescale() {
    assert_eq!(support(INDIVISIBLE, [1, 0]), None);
    assert_eq!(
        support(INDIVISIBLE, [1, 1]),
        Some((Price(0, 1), Some(Price(3, 2))))
    );
    assert_eq!(
        support(INDIVISIBLE, [0, 1]),
        Some((Price(3, 2), Some(Price(2, 1))))
    );
    assert_eq!(
        support(MARGINAL, [2, 0]),
        Some((Price(2, 1), Some(Price(2, 1))))
    );
    for menus in [INDIVISIBLE, MARGINAL] {
        let scaled = menus.map(|menu| menu.iter().map(|&(s, v)| (3 * s, v)).collect::<Vec<_>>());
        for choice in choices(menus) {
            let interval = support(menus, choice);
            let mut observed = false;
            for price in breakpoints(menus) {
                let local = replies(menus, price);
                let in_interval =
                    interval.is_some_and(|(lo, hi)| lo <= price && hi.is_none_or(|hi| price <= hi));
                observed |= in_interval;
                assert_eq!(offered(local, choice), in_interval);
                assert_eq!(
                    local,
                    replies([&scaled[0], &scaled[1]], Price(price.0, 3 * price.1))
                );
            }
            assert_eq!(observed, interval.is_some());
        }
    }
}

#[derive(Clone, Copy)]
enum Policy<'a> {
    Direct,
    Fixed,
    Posted { prices: &'a [Price], permits: bool },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Round {
    benefit: i32,
    lost: i32,
    over_at_held_price: usize,
    over_at_new_price: usize,
    messages: i32,
    switches: i32,
}

impl Round {
    fn net(self) -> i32 {
        8 * self.benefit - self.messages - 2 * self.switches
    }
}

fn play(menus: Menus<'_>, policy: Policy<'_>) -> [Round; 3] {
    let (mut held, mut committed) = (None, [0; 2]);
    [3, 2, 3].map(|cap| {
        let benefit = |choice| totals(menus, choice).1;
        let fits = |choice| totals(menus, choice).0 <= cap;
        let switches = |choice: Choice| {
            i32::from(choice[0] != committed[0]) + i32::from(choice[1] != committed[1])
        };
        let over = |local| {
            choices(menus)
                .filter(|&c| offered(local, c) && !fits(c))
                .count()
        };
        let over_at_held_price = held.map_or(0, |p| over(replies(menus, p)));
        let best = choices(menus)
            .filter(|&c| fits(c))
            .map(benefit)
            .max()
            .unwrap();
        let measure = |choice, messages, over_at_new_price| Round {
            benefit: benefit(choice),
            lost: best - benefit(choice),
            over_at_held_price,
            over_at_new_price,
            messages,
            switches: switches(choice),
        };
        let (round, choice, price) = match policy {
            Policy::Direct | Policy::Fixed => {
                let fixed = matches!(policy, Policy::Fixed);
                let quota = [(cap + 1) / 2, cap / 2];
                choices(menus)
                    .filter(|&c| {
                        fits(c) && (!fixed || (0..2).all(|i| menus[i][c[i]].0 <= quota[i]))
                    })
                    .map(|c| (measure(c, if fixed { 0 } else { switches(c) }, 0), c, None))
                    .max_by_key(|(r, c, _)| (r.net(), *c))
                    .unwrap()
            }
            Policy::Posted { prices, permits } => prices
                .iter()
                .filter_map(|&p| {
                    let local = replies(menus, p);
                    let unsafe_replies = over(local);
                    if !permits && unsafe_replies != 0 {
                        return None;
                    }
                    let messages = i32::from(held != Some(p))
                        + if permits {
                            local.into_iter().filter(|m| m.count_ones() > 1).count() as i32
                        } else {
                            0
                        };
                    let smallest = local.map(|m| m.trailing_zeros() as usize);
                    choices(menus)
                        .filter(|&c| offered(local, c) && fits(c) && (permits || c == smallest))
                        .map(|c| (measure(c, messages, unsafe_replies), c, Some(p)))
                        .max_by_key(|(r, c, _)| (r.net(), *c))
                })
                .max_by_key(|(r, c, p)| (r.net(), *c, std::cmp::Reverse(*p)))
                .expect("price menu includes a safe option at all three caps"),
        };
        (held, committed) = (price, choice);
        round
    })
}

fn stations() -> [Price; 5] {
    [-2.0, -1.0, 0.0, 1.0, 2.0].map(|q| {
        let factor = CubicStep::new(q, Orientation::Forward)
            .unwrap()
            .scale()
            .factor()
            .unwrap();
        Price((2.0 * factor * 4.0).round_ties_even() as i32, 4)
    })
}

#[test]
fn posted_price_compares_cut_return_and_five_station_controls() {
    let cubic = stations();
    // None of these rationals is halfway between two quarter-price ticks.
    let rational = [
        Price(1, 2),
        Price(2, 3),
        Price(1, 1),
        Price(4, 3),
        Price(5, 3),
    ]
    .map(|Price(num, den)| Price((8 * num + den / 2) / den, 4));
    assert_eq!(
        cubic,
        [
            Price(4, 4),
            Price(5, 4),
            Price(8, 4),
            Price(11, 4),
            Price(13, 4)
        ]
    );
    assert_eq!(cubic, rational);
    assert_eq!(
        cubic.map(|p| replies(INDIVISIBLE, p)),
        [[2, 2], [2, 2], [1, 3], [1, 1], [1, 1]]
    );
    assert_eq!(
        cubic.map(|p| replies(MARGINAL, p)),
        [[4, 6], [4, 2], [6, 3], [2, 1], [1, 1]]
    );
    // Before rounding, the lowest cubic price is below one. After rounding
    // B's second unit is optional and the same quote can oversubscribe cap 3.
    let factor = CubicStep::new(-2.0, Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    assert!(2.0 * factor < 1.0);
    assert_eq!(replies(MARGINAL, Price(9, 10)), [4, 4]);
    assert_eq!(replies(MARGINAL, cubic[0]), [4, 6]);
    for (menus, expected) in [
        (INDIVISIBLE, [92, 88, 85, 85, 65, 84]),
        (MARGINAL, [140, 144, 121, 139, 121, 139]),
    ] {
        let exact = breakpoints(menus);
        let policies = [
            Policy::Direct,
            Policy::Fixed,
            Policy::Posted {
                prices: &exact,
                permits: false,
            },
            Policy::Posted {
                prices: &exact,
                permits: true,
            },
            Policy::Posted {
                prices: &cubic,
                permits: false,
            },
            Policy::Posted {
                prices: &cubic,
                permits: true,
            },
        ];
        for (policy, net) in policies.into_iter().zip(expected) {
            let rounds = play(menus, policy);
            assert_eq!(rounds.into_iter().map(Round::net).sum::<i32>(), net);
            println!("{rounds:?} net={net}");
        }
        let bare = play(menus, policies[2]);
        let permits = play(menus, policies[3]);
        assert_eq!(bare[1].over_at_held_price, 1);
        assert_eq!(bare[1].over_at_new_price, 0);
        if menus == MARGINAL {
            assert_eq!((bare[1].lost, permits[1].lost), (2, 0));
            assert_eq!((permits[1].over_at_new_price, permits[1].messages), (1, 3));
        } else {
            assert_eq!((bare[1].lost, permits[1].lost), (1, 1));
        }
        for permits in [false, true] {
            assert_eq!(
                play(
                    menus,
                    Policy::Posted {
                        prices: &cubic,
                        permits
                    }
                ),
                play(
                    menus,
                    Policy::Posted {
                        prices: &rational,
                        permits
                    }
                )
            );
        }
    }
}
