//! Buy at most one midpoint per port per round from pilot and granted reads.
//! These budget controls use generated tapes.
use super::*;
use crate::credit::{Credit, Share};
use crate::experimental::unit_law::gcd;

struct Bid {
    left: usize,
    middle: i64,
    price: (u128, u128),
}

struct Port {
    ticks: Vec<i64>,
    values: Vec<i64>,
    bid: Option<Bid>,
    owed: bool,
    wait: usize,
    longest_wait: usize,
}

impl Port {
    fn offer(&self) -> Result<Option<Bid>, Error> {
        let Some(gap) = gaps(&self.ticks, &self.values)?.into_iter().next() else {
            return Ok(None);
        };
        // All ports cover the same time span. Dividing by pooled step
        // variance thus needs only division by the sum of squared changes.
        let (num, den) = gap.removes;
        let price = if num == 0 {
            (0, 1)
        } else {
            let total = self
                .values
                .windows(2)
                .try_fold(0_u128, |sum, pair| {
                    sum.checked_add(u128::from(pair[0].abs_diff(pair[1])).pow(2))
                })
                .ok_or(Error::Refused)?;
            let g = gcd(num, total);
            (num / g, den.checked_mul(total / g).ok_or(Error::Refused)?)
        };
        Ok(Some(Bid {
            left: gap.left,
            middle: gap.middle,
            price,
        }))
    }
}

fn replay(
    n: usize,
    pilot: &[i64],
    rounds: usize,
    budget: usize,
    mut read: impl FnMut(usize, i64) -> i64,
) -> Result<(Vec<Port>, usize), Error> {
    let mut ports: Vec<_> = (0..n)
        .map(|p| Port {
            ticks: pilot.to_vec(),
            values: pilot.iter().map(|&t| read(p, t)).collect(),
            bid: None,
            owed: false,
            wait: 0,
            longest_wait: 0,
        })
        .collect();
    let floor = Share::of(1, 3).unwrap();
    let mut credit = Credit::EVEN;
    let mut unused = 0;
    let mut open = Vec::with_capacity(n);
    for round in 0..rounds {
        open.clear();
        for (p, port) in ports.iter_mut().enumerate() {
            if port.bid.is_none() {
                port.bid = port.offer()?;
            }
            if port.bid.is_some() {
                open.push(p);
            }
        }
        // Reserve turns for the longest waiting bidders. Settle a split
        // tie before a new price can reward one of its winners twice.
        let (turns, next) = credit.grant(budget as u64, floor);
        credit = next;
        let granted = budget.min(open.len());
        unused += budget - granted;
        for i in 0..granted {
            let best = (i..open.len())
                .max_by(|&a, &b| {
                    let (a, b) = (&ports[open[a]], &ports[open[b]]);
                    let age = a.wait.cmp(&b.wait);
                    if i < turns as usize {
                        age
                    } else if a.owed || b.owed {
                        a.owed.cmp(&b.owed).then(age)
                    } else {
                        sampling::compare(
                            a.bid.as_ref().unwrap().price,
                            b.bid.as_ref().unwrap().price,
                        )
                        .then(age)
                    }
                })
                .unwrap();
            open.swap(i, best);
        }
        for &p in &open[granted..] {
            let price = ports[p].bid.as_ref().unwrap().price;
            if open[..granted]
                .iter()
                .any(|&q| ports[q].bid.as_ref().unwrap().price == price)
            {
                ports[p].owed = true;
            }
        }
        for &p in &open[..granted] {
            let port = &mut ports[p];
            let bid = port.bid.take().unwrap();
            port.ticks.insert(bid.left + 1, bid.middle);
            port.values.insert(bid.left + 1, read(p, bid.middle));
            port.wait = 0;
            port.owed = false;
        }
        for &p in &open[granted..] {
            let port = &mut ports[p];
            port.wait += 1;
            port.longest_wait = port.longest_wait.max(port.wait);
        }
        let spent: usize = ports.iter().map(|p| p.ticks.len() - pilot.len()).sum();
        assert_eq!(spent + unused, (round + 1) * budget);
    }
    Ok((ports, unused))
}

#[test]
fn a_burst_draws_reads_but_the_quiet_walk_keeps_its_turn() {
    let pilot: Vec<i64> = (0..=4096).step_by(32).collect();
    let walk = |burst| {
        let mut y = vec![0];
        for (t, bit) in noise(4096, 2, 7).into_iter().enumerate() {
            let size = if burst && t < 256 { 32 } else { 1 };
            y.push(y[t] + size * (2 * bit - 1));
        }
        y
    };
    let pair = [walk(true), walk(false)];
    let run = |factor| {
        replay(2, &pilot, 16, 1, |p, t| {
            pair[p][t as usize] * if p == 1 { factor } else { 1 }
        })
        .unwrap()
    };
    let (ports, unused) = run(1);
    assert_eq!(unused, 0);
    assert!(ports[0].ticks.len() > ports[1].ticks.len());
    assert!(ports[1].longest_wait < 8);
    for (a, b) in ports.iter().zip(run(-1000).0) {
        assert_eq!(a.ticks, b.ticks);
        std::println!(
            "{} grants, longest wait {}",
            a.ticks.len() - pilot.len(),
            a.longest_wait
        );
    }
}

#[test]
fn identical_ports_flat_ports_and_exhaustion() {
    let mut reads = [0_usize; 2];
    let (pair, unused) = replay(2, &[0, 32, 64], 41, 1, |p, t| {
        reads[p] += 1;
        5 * t
    })
    .unwrap();
    assert_eq!(unused, 0);
    assert!(reads[0].abs_diff(reads[1]) <= 1);
    assert!(pair.iter().all(|p| p.longest_wait <= 1));
    let (flat, unused) = replay(3, &[0, 4], 6, 2, |_, _| 7).unwrap();
    assert_eq!(unused, 3);
    assert!(flat.iter().all(|p| p.ticks == [0, 1, 2, 3, 4]));
    let refusal = replay(2, &[0, 2, 4], 1, 1, |_, t| match t {
        0 | 4 => i64::MIN,
        2 => i64::MAX,
        _ => panic!("ungranted read"),
    });
    assert!(matches!(refusal, Err(Error::Refused)));
}
