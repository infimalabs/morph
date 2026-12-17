//! Change the storage, not the controller or the actuator. Model work counts are
//! scalar arithmetic on the balance (including exact comparisons), not CPU time.
use super::{Bill, Load, PRICES, Plant, TICKS, population, quantity::Six};
use std::cmp::Ordering;
use std::mem::size_of;

const PHI: f64 = morph::ring::Golden::PHI;

#[derive(Default)]
struct Work {
    setup_adds: u32,
    adds: u32,
    muls: u32,
}

trait Balance {
    const NAME: &'static str;
    fn initial(near: bool, work: &mut Work) -> Self;
    fn credit(&mut self, count: i32, work: &mut Work) -> Option<()>;
    fn direction(&self, work: &mut Work) -> i32;

    fn step(&mut self, deficit: i32, active: i32, cap: i32, w: &mut Work) -> Option<i32> {
        self.credit(deficit, w)?;
        let next = (active + self.direction(w)).clamp(0, cap);
        if active != next {
            self.credit(active - next, w)?;
        }
        Some(next)
    }

    // Only the first coefficient of the two plastic traces is needed for this action.
    fn reveal(u: i128, v: i128) -> i32 {
        let n = u.strict_mul(3).strict_sub(v);
        assert_eq!(n % 5, 0);
        i32::try_from(n / 5).unwrap()
    }
}

impl Balance for f64 {
    const NAME: &'static str = "float";
    fn initial(near: bool, _: &mut Work) -> Self {
        if near {
            1.0 + PHI.recip().powi(81)
        } else {
            0.0
        }
    }
    fn credit(&mut self, count: i32, work: &mut Work) -> Option<()> {
        *self += PHI * f64::from(count);
        work.adds += 1;
        work.muls += 1;
        Some(())
    }
    fn direction(&self, _: &mut Work) -> i32 {
        i32::from(*self > 1.0) - i32::from(*self < -1.0)
    }
    fn reveal(u: i128, v: i128) -> i32 {
        ((3.0 * u as f64 - v as f64) / 5.0) as i32
    }
}

// Ordinary bookkeeping: an integral offset and a signed count of golden credits.
// F81 φ - F82 = +φ^-81, so the exact stress value is just over the upper threshold.
fn counts(near: bool) -> [i128; 2] {
    if !near {
        return [0, 0];
    }
    let (mut a, mut b) = (0_i128, 1_i128);
    for _ in 0..81 {
        (a, b) = (b, a.strict_add(b));
    }
    [1 - b, a]
}

fn above(a: i128, b: i128, threshold: i128, w: &mut Work) -> Ordering {
    // Twice the difference is x + b√5. Square only when the signs oppose.
    let z = a.strict_sub(threshold);
    let x = z.strict_add(z).strict_add(b);
    w.adds += 3;
    if x == 0 || b == 0 || x.signum() == b.signum() {
        return if x == 0 { b.cmp(&0) } else { x.cmp(&0) };
    }
    let order = x.strict_mul(x).cmp(&b.strict_mul(b).strict_mul(5));
    w.muls += 3;
    if x < 0 { order.reverse() } else { order }
}

fn exact_direction(a: i128, b: i128, w: &mut Work) -> i32 {
    if above(a, b, 1, w).is_gt() {
        1
    } else {
        -i32::from(above(a, b, -1, w).is_lt())
    }
}

fn credit_count(b: &mut i128, n: i32, w: &mut Work) -> Option<()> {
    *b = b.checked_add(n.into())?;
    w.adds += 1;
    Some(())
}

impl Balance for [i128; 2] {
    const NAME: &'static str = "counts";
    fn initial(near: bool, _: &mut Work) -> Self {
        counts(near)
    }
    fn credit(&mut self, n: i32, w: &mut Work) -> Option<()> {
        credit_count(&mut self[1], n, w)
    }
    fn direction(&self, w: &mut Work) -> i32 {
        exact_direction(self[0], self[1], w)
    }
}

impl Balance for Six {
    const NAME: &'static str = "six";
    fn initial(near: bool, _: &mut Work) -> Self {
        let [a, b] = counts(near);
        Six([[a, 0, 0], [b, 0, 0]])
    }
    fn credit(&mut self, n: i32, w: &mut Work) -> Option<()> {
        // The increment nφ has only one nonzero coefficient.
        credit_count(&mut self.0[1][0], n, w)
    }
    fn direction(&self, w: &mut Work) -> i32 {
        exact_direction(self.0[0][0], self.0[1][0], w)
    }
}

// Only b changes. Keep the inclusive hold interval in its coordinates.
#[derive(Clone, Copy)]
struct Band {
    lo: i128,
    hi: i128,
    b: i128,
}

impl Band {
    fn prepare([a, b]: [i128; 2], w: &mut Work) -> Self {
        // Greedily replace each F_k in |a| by F_(k-1), starting with F_2 = 1.
        // Even for |MIN| the first unused large term (F_185) fits u128.
        let mut left = a.unsigned_abs();
        w.setup_adds += u32::from(a < 0);
        let (mut prev, mut f) = (1_u128, 1_u128);
        let mut even = true;
        while f <= left {
            (prev, f) = (f, prev + f);
            even = !even;
            w.setup_adds += 1;
        }
        let mut end = 0;
        let mut last_even = true;
        while left != 0 {
            (prev, f) = (f - prev, prev);
            even = !even;
            w.setup_adds += 1;
            if f > left {
                continue;
            }
            left -= f;
            let digit = prev as i128;
            end = if a > 0 { end - digit } else { end + digit };
            w.setup_adds += 2;
            // A final F_2 admits one step back toward zero exactly when
            // the preceding selected index was even or there was none.
            if f == 1 && last_even {
                let other = end + a.signum();
                w.setup_adds += 1;
                return Self {
                    lo: end.min(other),
                    hi: end.max(other),
                    b,
                };
            }
            last_even = even;
        }
        Self {
            lo: end,
            hi: end,
            b,
        }
    }
}

impl Balance for Band {
    const NAME: &'static str = "band";
    fn initial(near: bool, w: &mut Work) -> Self {
        Self::prepare(counts(near), w)
    }
    fn credit(&mut self, n: i32, w: &mut Work) -> Option<()> {
        credit_count(&mut self.b, n, w)
    }
    fn direction(&self, _: &mut Work) -> i32 {
        match self.b {
            b if b > self.hi => 1,
            b if b < self.lo => -1,
            _ => 0,
        }
    }
}

type Actions = [Option<i8>; TICKS];

fn direct<B: Balance>(p: Plant, near: bool) -> (Actions, Bill, Work) {
    let mut actions = [None; TICKS];
    let (mut bill, mut work) = (Bill::default(), Work::default());
    let mut state = B::initial(near, &mut work);
    let (mut active, mut service, mut eligible) = (p.goal, p.goal, 0);
    let mut sensor = [p.goal; 13];
    for (t, action) in actions.iter_mut().enumerate() {
        let reading = p.observe(active, t, &mut service, &mut sensor);
        bill.error += i64::from((p.goal - service).abs());
        if t < eligible || t + 1 == TICKS {
            continue;
        }
        bill.decisions += 1;
        let next = state
            .step(p.goal - reading, active, 2 * p.goal, &mut work)
            .expect("scored balance fits");
        let delta = next - active;
        *action = Some(i8::try_from(delta).unwrap());
        if delta != 0 {
            bill.movement += i64::from(delta.abs());
            active = next;
            eligible = t + 1 + p.delay;
        }
    }
    bill.movement += i64::from((active - p.goal).abs());
    (actions, bill, work)
}

fn line<B: Balance>(
    p: Plant,
    near: bool,
    run: &(Actions, Bill, Work),
    reference: &Actions,
) -> usize {
    let (actions, b, w) = run;
    let differences = actions
        .iter()
        .zip(reference)
        .filter(|(x, y)| x != y)
        .count();
    let costs = PRICES.map(|price| b.cost(price));
    let updates = b.decisions as f64;
    println!(
        "{near} {:?} {} {} {} {} {differences} {} {} {} {} {} {:.3} {:.3} {} {} {costs:?}",
        p.load,
        p.goal,
        p.speed,
        p.delay,
        B::NAME,
        size_of::<B>(),
        b.decisions,
        w.setup_adds,
        w.adds,
        w.muls,
        f64::from(w.adds) / updates,
        f64::from(w.muls) / updates,
        b.error,
        b.movement
    );
    differences
}

fn compare(p: Plant, near: bool) -> [usize; 3] {
    let f = direct::<f64>(p, near);
    let c = direct::<[i128; 2]>(p, near);
    let s = direct::<Six>(p, near);
    let band = direct::<Band>(p, near);
    assert_eq!(band.0, c.0);
    assert_eq!(s.0, c.0);
    assert_eq!(s.1.cost(8), c.1.cost(8));
    line::<f64>(p, near, &f, &f.0);
    let cf = line::<[i128; 2]>(p, near, &c, &f.0);
    let sf = line::<Six>(p, near, &s, &f.0);
    let bf = line::<Band>(p, near, &band, &f.0);
    if near {
        println!(
            "near: first action float {:?}, exact {:?}; exact minus float bill {:?}",
            f.0[0],
            s.0[0],
            PRICES.map(|price| s.1.cost(price) - f.1.cost(price))
        );
    }
    [cf, sf, bf]
}

// One static hidden demand ±1, encoded with nuisance coefficients. Only the
// instrument, not the receiver, has direct access. Pay to visit AND leave the probe pose.
fn restricted<B: Balance>(hidden: Six, needed: i32) {
    let mut w = Work::default();
    let mut state = B::initial(false, &mut w);
    let mut pose = hidden;
    let mut first = 0;
    let mut demand = 0;
    let mut active = 0;
    let mut b = Bill::default();
    for t in 0..8 {
        b.error += i64::from((needed - active).abs());
        match t {
            0 => {
                first = pose.plastic_trace()[0];
                pose = pose.checked_golden().unwrap();
                b.movement += 1;
            }
            1 => {
                demand = B::reveal(first, pose.plastic_trace()[0]);
                // Reverse the golden step: (a,b)φ = (b,a+b).
                let [a, b1] = pose.0;
                pose = Six([std::array::from_fn(|i| b1[i].strict_sub(a[i])), a]);
                b.movement += 1;
            }
            2 => {
                state.credit(demand, &mut w).expect("unit credit fits");
                active = state.direction(&mut w);
                b.decisions += 1;
                b.movement += i64::from(active.abs());
            }
            _ => (),
        }
    }
    b.movement += i64::from(active.abs());
    assert_eq!((pose, active), (hidden, needed));
    let held = 8 * needed.abs();
    println!(
        "restricted {} first={first} recovered={demand} action={active} effective-at=3 error={} moves={} decisions={} bills={:?} still-hold={held} at each price",
        B::NAME,
        b.error,
        b.movement,
        b.decisions,
        PRICES.map(|price| b.cost(price))
    );
}

pub(super) fn report() {
    println!(
        "near load goal speed delay arm differing-decisions state-bytes updates setup-adds balance-adds balance-muls adds/update muls/update error movement bills[price=0,1,8]"
    );
    let mut totals = [0; 3];
    population(4, |_, p| {
        for (total, diff) in totals.iter_mut().zip(compare(p, false)) {
            *total += diff;
        }
    });
    println!(
        "2560 scored plants, differences from float: counts={} six={} band={}",
        totals[0], totals[1], totals[2]
    );
    compare(
        Plant {
            goal: 12,
            speed: 12,
            delay: 0,
            load: Load::Steady,
        },
        true,
    );
    for needed in [-1, 1] {
        let a = i128::from(needed);
        let hidden = Six([[a, 1, -2], [-2 * a, 3, 1]]);
        restricted::<f64>(hidden, needed);
        restricted::<[i128; 2]>(hidden, needed);
        restricted::<Six>(hidden, needed);
        restricted::<Band>(hidden, needed);
    }
    let mut pose = Six::whole(1);
    for request in 1.. {
        let Some(next) = pose.checked_golden() else {
            println!(
                "i128 probe limit: request {request} rejected before motion; held pose {}, no new reading or command",
                request - 1
            );
            break;
        };
        pose = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::ring::Golden;

    #[test]
    fn band_brackets_both_exact_thresholds_at_full_width() {
        let check = |a| {
            let Band { lo, hi, .. } = Band::prepare([a, 0], &mut Work::default());
            assert!((0..=1).contains(&(hi - lo)));
            for b in lo - 1..=hi + 1 {
                // Multiply by φ before subtracting the threshold so that
                // even a = MIN or MAX fits at the cancelling neighbours.
                let side = |t: i128| Golden([b, (a + b) - t]).signum();
                assert_eq!(b < lo, side(-1) < 0, "{a} {b}");
                assert_eq!(b > hi, side(1) > 0, "{a} {b}");
            }
        };
        for a in (-4096..=4096).chain([i128::MIN, i128::MAX]) {
            check(a);
        }
        let (mut f, mut g) = (0_i128, 1_i128);
        while let Some(next) = f.checked_add(g) {
            (f, g) = (g, next);
            for a in [g - 1, g, g + 1] {
                check(a);
                check(-a);
            }
        }
    }

    #[test]
    fn band_restart_debits_only_actual_motion_and_refuses_overflow() {
        let [a, b] = counts(true);
        for sign in [-1, 1] {
            let mut w = Work::default();
            let mut exact = [a * sign, b * sign];
            let saved = Band::prepare(exact, &mut w);
            let mut direct_work = Work::default();
            for active in [0, 12, 24] {
                let mut restored = saved;
                let mut reference = exact;
                let next = restored.step(0, active, 24, &mut w).unwrap();
                assert_eq!(
                    next,
                    reference.step(0, active, 24, &mut direct_work).unwrap()
                );
                assert_eq!(restored.b, saved.b - i128::from(next - active));
                assert_eq!(restored.b, reference[1]);
            }
            let mut restored = saved;
            for n in [0, -1, 1, 0] {
                let next = restored.step(n, 12, 24, &mut w);
                assert_eq!(next, exact.step(n, 12, 24, &mut direct_work));
                assert_eq!(restored.b, exact[1]);
            }
        }
        for b in [i128::MIN, i128::MAX] {
            let mut w = Work::default();
            let mut band = Band::prepare([0, b], &mut w);
            assert_eq!(band.step(b.signum() as i32, 12, 24, &mut w), None);
            assert_eq!(band.b, b);
        }
    }
}
