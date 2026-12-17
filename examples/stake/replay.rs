//! Integer wealth in base 2^32. The tested split is exactly 3:1; neither stakes nor payouts depend on a floating-point balance.
struct Account(Vec<u32>);

impl Account {
    fn pay(&mut self, first: bool) {
        // Winner's target is P/4 where P = 3W or W. A 2x payout makes the next balance 2 round_even(P/4).
        if first {
            let mut carry = 0;
            for x in &mut self.0 {
                let v = 3 * u64::from(*x) + carry;
                *x = v as u32;
                carry = v >> 32;
            }
            if carry != 0 {
                self.0.push(carry as u32);
            }
        }
        let low = self.0[0] & 7;
        let mut carry = 0;
        for x in self.0.iter_mut().rev() {
            let bit = *x << 31;
            *x = (*x >> 1) | carry;
            carry = bit;
        }
        self.0[0] &= !1;
        if low & 3 > 2 || (low & 3 == 2 && low & 4 != 0) {
            let mut increment = 2;
            for x in &mut self.0 {
                let (v, c) = x.overflowing_add(increment);
                *x = v;
                if !c {
                    increment = 0;
                    break;
                }
                increment = 1;
            }
            if increment != 0 {
                self.0.push(increment);
            }
        }
        while self.0.len() > 1 && self.0.last() == Some(&0) {
            self.0.pop();
        }
    }
    fn log(&self) -> f64 {
        let top = self.0.len() - 1;
        let hi = f64::from(self.0[top]);
        let fraction = if top == 0 {
            0.0
        } else {
            f64::from(self.0[top - 1]) / 4294967296.0
        };
        (hi + fraction).ln() + top as f64 * (32.0 * std::f64::consts::LN_2)
    }
}

pub(super) fn run() {
    // Cross-check the multi-limb transition at ties, at a limb carry and above two limbs.
    for w in [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        (1u128 << 32) - 2,
        1u128 << 32,
        (1u128 << 64) + 6,
    ] {
        let mut limbs = vec![w as u32];
        if w >> 32 != 0 {
            limbs.push((w >> 32) as u32);
        }
        if w >> 64 != 0 {
            limbs.push((w >> 64) as u32);
        }
        let mut sum = 0;
        for first in [true, false] {
            let mut account = Account(limbs.clone());
            account.pay(first);
            let got = account
                .0
                .iter()
                .rev()
                .fold(0u128, |n, &x| (n << 32) + u128::from(x));
            let p = if first { 3 * w } else { w };
            let (q, r) = (p / 4, p % 4);
            let stake = q + u128::from(r > 2 || (r == 2 && q % 2 == 1));
            assert_eq!(got, 2 * stake);
            sum += stake;
        }
        assert_eq!(sum, w);
    }
    let mut account = Account(vec![1 << 20]);
    let initial = account.log();
    let mut state = 7u64;
    let mut hits = 0;
    const N: u32 = 65536;
    for _ in 0..N {
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut v = state;
        v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
        v ^= v >> 31;
        let first = v >> 62 != 0;
        hits += u32::from(first);
        account.pay(first);
    }
    let actual = (account.log() - initial) / f64::from(N);
    let realized = f64::from(hits) / f64::from(N);
    let sample = realized * 1.5f64.ln() + (1.0 - realized) * 0.5f64.ln();
    let bits =
        32 * (account.0.len() - 1) + (32 - account.0.last().unwrap().leading_zeros()) as usize;
    println!(
        "integer replay: {N} rounds, {hits} first outcomes, final balance {bits} bits; log growth/round {actual:.9}, fractional stakes on identical draws {sample:.9}, model {:.9}",
        0.75 * 1.5f64.ln() + 0.25 * 0.5f64.ln()
    );
}
