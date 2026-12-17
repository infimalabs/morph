pub(super) const W: i64 = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Rule {
    Freeze,
    Reset,
    Cap,
    /// Return with what the task owes, never with what it is owed.
    Debt,
    HandOn,
    Front,
}

pub(super) const RULES: [Rule; 6] = [
    Rule::Freeze,
    Rule::Reset,
    Rule::Cap,
    Rule::Debt,
    Rule::HandOn,
    Rule::Front,
];

// Nearest/even running ends on small nonnegative integers. The fixture's
// operating sizes and balances fit i64; these are not unchecked kernel APIs.
fn split<const N: usize>(weights: [i64; N], amount: i64) -> [i64; N] {
    let sum: i64 = weights.iter().sum();
    if sum == 0 {
        return [0; N];
    }
    let (mut prefix, mut prev) = (0, 0);
    weights.map(|w| {
        prefix += w * amount;
        let q = prefix / sum;
        let twice = 2 * (prefix % sum);
        let end = q + i64::from(twice > sum || (twice == sum && q % 2 == 1));
        let grant = end - prev;
        prev = end;
        grant
    })
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub(super) struct Ledger<const N: usize> {
    pub b: [i64; N],
    pub widths: [i64; N],
}

impl<const N: usize> Ledger<N> {
    pub fn new() -> Self {
        Self {
            b: [0; N],
            widths: [0; N],
        }
    }

    pub fn change(&mut self, weights: [i64; N], rule: Rule, largest: i64) {
        let w = split(weights, W);
        let front = if rule == Rule::Front {
            (0..N)
                .filter(|&i| w[i] > 0 && self.widths[i] > 0)
                .map(|i| self.b[i])
                .max()
                .unwrap_or(0)
        } else {
            0
        };
        for i in 0..N {
            if self.widths[i] == 0 && w[i] > 0 {
                self.b[i] = match rule {
                    Rule::Reset => 0,
                    Rule::Cap => self.b[i].clamp(-largest * W / 4, largest * W / 4),
                    Rule::Debt => self.b[i].min(0),
                    Rule::Front => front,
                    _ => self.b[i],
                };
            } else if self.widths[i] > 0 && w[i] == 0 && rule == Rule::HandOn {
                let amount = std::mem::take(&mut self.b[i]);
                for (balance, share) in self.b.iter_mut().zip(split(w, amount.abs())) {
                    *balance += share * amount.signum();
                }
            }
        }
        self.widths = w;
    }

    pub fn pick(&self, largest: i64) -> Option<usize> {
        // A sleeping balance can be positive. Zero width alone does not
        // disqualify a winner in the kernel's unrestricted service operation.
        (0..N)
            .filter(|&i| self.widths[i] > 0)
            .max_by_key(|&i| (self.b[i] + largest * self.widths[i], std::cmp::Reverse(i)))
    }

    pub fn charge(&mut self, i: usize, cost: i64) {
        for (b, w) in self.b.iter_mut().zip(self.widths) {
            *b += cost * w;
        }
        self.b[i] -= cost * W;
    }
}
