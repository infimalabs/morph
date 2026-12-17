//! Exact audit grid, not the narrower grid of the public scheduler. A redraw can
//! introduce any denominator through 7N+1, including at the forks of the chain.
//! lcm(1..=449) and 20,000 units times 2,000 (for display) fit in 704 bits.
use std::cmp::Reverse;

#[path = "burst.rs"]
mod burst;
#[path = "dated.rs"]
mod dated;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Count([i64; 22]); // Big-endian radix 2^32, signed leading digit.

impl Count {
    const ZERO: Self = Self([0; 22]);

    fn add(&mut self, other: Self, factor: i64) {
        let mut carry = 0;
        for (digit, rhs) in self.0[1..].iter_mut().zip(&other.0[1..]).rev() {
            let v = *digit + rhs * factor + carry;
            *digit = v & 0xffff_ffff;
            carry = v >> 32;
        }
        self.0[0] += other.0[0] * factor + carry;
    }

    fn times(self, factor: i64) -> Self {
        let mut out = Self::ZERO;
        out.add(self, factor);
        out
    }

    fn divided(mut self, by: usize) -> Self {
        let mut rem = 0;
        for digit in &mut self.0 {
            let v = (rem << 32) + *digit;
            *digit = v / by as i64;
            rem = v % by as i64;
        }
        assert_eq!(rem, 0);
        self
    }
}

pub(super) struct Grid {
    unit: Count,
    half: Count,
    /// 1 - 1/N, the sharp absolute error of reassignable grants.
    band: Count,
    // Only the proportions drawn by this experiment: weights 0..=8 over a total.
    parts: Vec<[Count; 9]>,
}

impl Grid {
    pub(super) fn new(n: usize) -> Self {
        let max = 7 * n + 1;
        let mut unit = Count::ZERO;
        *unit.0.last_mut().unwrap() = 1;
        for p in (2..=max).filter(|&p| (2..=p.isqrt()).all(|i| p % i != 0)) {
            let mut power = p;
            while power <= max / p {
                power *= p;
            }
            unit = unit.times(power as i64);
        }
        let parts: Vec<[Count; 9]> = (0..=max)
            .map(|den| {
                let part = unit.divided(den.max(1));
                std::array::from_fn(|i| part.times(i as i64))
            })
            .collect();
        let mut band = unit;
        band.add(parts[n][1], -1);
        Self {
            unit,
            half: unit.divided(2),
            band,
            parts,
        }
    }

    fn thousandths(&self, value: Count) -> i64 {
        let negative = value < Count::ZERO;
        let twice = value.times(if negative { -2000 } else { 2000 });
        let (mut lo, mut hi) = (0, 1);
        while self.unit.times(2 * hi) <= twice {
            hi *= 2;
        }
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if self.unit.times(2 * mid) <= twice {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let mid = self.unit.times(2 * lo + 1);
        let answer = lo + i64::from(twice > mid || (twice == mid && lo % 2 == 1));
        if negative { -answer } else { answer }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Rule {
    OwedMost,
    Chain,
    LeadingGroups,
    LargestRemainder,
    RepairOnDemand,
    Capped,
    Guarded,
}

pub(super) struct Run<'a> {
    grid: &'a Grid,
    rule: Rule,
    owed: Vec<Count>,
    carry: Vec<Count>,
    order: Vec<usize>,
    received: Vec<i32>,
    min: Count,
    max: Count,
    taken: i64,
    burst: i64,
    // Comparisons between owners to select extrema or rank remainders/debts.
    comparisons: usize,
}

impl<'a> Run<'a> {
    pub(super) fn new(grid: &'a Grid, n: usize, rule: Rule) -> Self {
        Self {
            grid,
            rule,
            owed: vec![Count::ZERO; n],
            carry: vec![Count::ZERO; n],
            order: (0..n).collect(),
            received: vec![0; n],
            min: Count::ZERO,
            max: Count::ZERO,
            taken: 0,
            burst: 0,
            comparisons: 0,
        }
    }

    /// Return the actual increments, including revocations by the reassigning rules.
    pub(super) fn turn(&mut self, weights: &[usize]) -> &[i32] {
        let g = self.grid;
        let total: usize = weights.iter().sum();
        self.received.fill(0);
        for (owed, &w) in self.owed.iter_mut().zip(weights) {
            if w != 0 {
                owed.add(g.parts[total][w], 1);
            }
        }
        match self.rule {
            Rule::OwedMost | Rule::RepairOnDemand | Rule::Capped | Rule::Guarded => {
                // Reverse the index to resolve equal balances toward the first recipient.
                self.comparisons += weights.len() - 1;
                let best = (0..weights.len())
                    .rev()
                    .max_by_key(|&i| self.owed[i])
                    .unwrap();
                self.received[best] = 1;
            }
            Rule::Chain => {
                let mut rest = total;
                for (i, &w) in weights.iter().enumerate() {
                    if w != 0 {
                        self.carry[i].add(g.parts[rest][w], 1);
                        if self.carry[i] >= g.half {
                            self.carry[i].add(g.unit, -1);
                            self.received[i] = 1;
                            break;
                        }
                    }
                    rest -= w;
                }
            }
            Rule::LeadingGroups => {
                // Each prefix's entitlement increases by at most one. Carry its
                // rounding error instead of re-summing its entire history.
                let (mut prefix, mut previous) = (Count::ZERO, 0);
                for (i, &w) in weights.iter().enumerate() {
                    if w != 0 {
                        prefix.add(g.parts[total][w], 1);
                    }
                    self.carry[i].add(prefix, 1);
                    let rounded = i32::from(self.carry[i] >= g.half);
                    self.carry[i].add(g.unit, -i64::from(rounded));
                    self.received[i] = rounded - previous;
                    previous = rounded;
                }
            }
            Rule::LargestRemainder => {
                // Past grants are whole, so the floor of the owed balance moves each
                // allocation to the floor of its entitlement; the fraction is the entitlement's.
                let mut bonuses = 1;
                for ((part, grants), owed) in self
                    .carry
                    .iter_mut()
                    .zip(&mut self.received)
                    .zip(&self.owed)
                {
                    *part = *owed;
                    while *part < Count::ZERO {
                        part.add(g.unit, 1);
                        *grants -= 1;
                    }
                    while *part >= g.unit {
                        part.add(g.unit, -1);
                        *grants += 1;
                    }
                    bonuses -= *grants;
                }
                let part = &self.carry;
                self.order.sort_unstable_by(|&i, &j| {
                    self.comparisons += 1;
                    (Reverse(part[i]), i).cmp(&(Reverse(part[j]), j))
                });
                for &i in &self.order[..bonuses as usize] {
                    self.received[i] += 1;
                }
            }
        }
        for (owed, &grants) in self.owed.iter_mut().zip(&self.received) {
            if grants != 0 {
                owed.add(g.unit, -i64::from(grants));
            }
        }
        if matches!(
            self.rule,
            Rule::RepairOnDemand | Rule::Capped | Rule::Guarded
        ) {
            self.repair();
        }
        assert_eq!(self.received.iter().sum::<i32>(), 1);
        let mut taken = 0;
        for (owed, &grants) in self.owed.iter().zip(&self.received) {
            taken += i64::from((-grants).max(0));
            self.max = self.max.max(*owed);
            self.min = self.min.min(*owed);
        }
        self.taken += taken;
        self.burst = self.burst.max(taken);
        if matches!(
            self.rule,
            Rule::LargestRemainder | Rule::RepairOnDemand | Rule::Capped | Rule::Guarded
        ) {
            assert!(self.max <= g.band && self.min.times(-1) <= g.band);
        }
        if let Rule::LargestRemainder = self.rule {
            assert!(taken <= (weights.len() as i64 - 1) / 2);
        }
        &self.received
    }

    /// Worst owed and worst ahead in thousandths, units taken back, most in one turn.
    pub(super) fn result(&self) -> [i64; 4] {
        [
            self.grid.thousandths(self.max),
            self.grid.thousandths(self.min),
            self.taken,
            self.burst,
        ]
    }

    /// Neither the worst owed nor the worst ahead exceeds the other run's.
    pub(super) fn no_worse_than(&self, other: &Self) -> bool {
        self.max <= other.max && self.min >= other.min
    }

    pub(super) fn check_shrinking(&self, n: usize) -> i64 {
        let mut limit = Count::ZERO;
        for k in 2..=n {
            limit.add(self.grid.parts[k][1], 1);
        }
        assert!(self.max >= limit || self.taken > 0);
        if matches!(self.rule, Rule::OwedMost) {
            assert_eq!(self.max, limit);
        }
        self.grid.thousandths(limit)
    }
}
