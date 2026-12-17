use super::{advance, warped_fraction};
use morph::credit::{Credit, Share};
use std::f64::consts::{PI, TAU};

// The certificate applies to a unit conjugate of the stated Salem number,
// not an arbitrary rotation of a similar size. See the derivation in the sheet.
fn ceiling(scale: f64, warp: f64, degree: u32) -> f64 {
    let h = scale.sqrt();
    let a = warp.abs();
    assert!(a * h < 1.0);
    (1 << (degree / 2 - 2)) as f64 * (4.0 / PI) * ((1.0 - a / h) / (1.0 - a * h)).ln()
}

// The span of the prefix errors (including prefix zero) is the largest
// absolute error over ALL contiguous subblocks in this particular replay.
fn blocks(mut start: f64, f: f64, a: f64, step: f64, ticks: usize) -> (f64, f64) {
    let (mut error, mut low, mut high) = (0.0, 0.0_f64, 0.0_f64);
    for _ in 0..ticks {
        error += warped_fraction(a, start, f).unwrap() - f;
        low = low.min(error);
        high = high.max(error);
        start = advance(start, step);
    }
    (error, high - low)
}

// One primitive rational lap visits all h phases in some order. Folding the
// endpoints leaves one residual arc at warp -(-a)^h (see the math sheet).
fn lap_excess(h: u16, a: f64, start: f64, width: f64) -> f64 {
    let residual = (f64::from(h) * width).fract();
    if residual == 0.0 {
        return 0.0;
    }
    let warp = -(-a).powi(i32::from(h));
    warped_fraction(warp, f64::from(h) * start, residual).unwrap() - residual
}

// A normalized super clock turns by the bearing ω of a nonreal root β of
// r³ − p r² − 1. The six ratios of distinct roots multiply to a nonzero
// integer, so 1/|1 − ω^k| ≤ 2(R^{k/2} + R^{−k/2})² with R = r^{3/2} (see the
// sheet). Summing against the warp's harmonics gives a ceiling for every
// block, or `None` when |a|R ≥ 1 and this sufficient test gives no verdict.
fn super_ceiling(r: f64, warp: f64) -> Option<f64> {
    let big = r * r.sqrt();
    let a = warp.abs();
    let log = |x: f64| -(-x).ln_1p();
    (a * big < 1.0).then(|| 8.0 / PI * (log(a * big) + 2.0 * log(a) + log(a / big)))
}

// Replays every block of a super clock in both directions at warp 1/20
// against its ceiling; with no warp every grant is exact.
pub(super) fn super_clock(r: f64, turn: f64) -> f64 {
    let warp = 1.0 / 20.0;
    let ceiling = super_ceiling(r, warp).unwrap();
    for step in [turn, -turn] {
        for (start, f) in [(0.5, 1.0 / 3.0), (0.97, 0.75), (-0.31, 0.05), (0.13, 1.0)] {
            assert!(blocks(start, f, warp, step, 1536).1 <= ceiling);
            assert_eq!(blocks(start, f, 0.0, step, 1536), (0.0, 0.0));
        }
    }
    ceiling
}

/// One unit offered per tick, split by carried credit between a warped arc
/// (the first recipient) and its complement. Index `n` of `smooth` and `owed`
/// holds the state after `n` ticks.
struct Issue {
    grants: Vec<u64>,
    credit: Credit,
    phase: f64,
    // Σ represented shares in multiples of 2^-64, computed apart from `grant`.
    represented: u128,
    // Σ (binary64 share − f): the continuous discrepancy as evaluated.
    smooth: Vec<f64>,
    owed: Vec<f64>,
}

fn issue(
    credit: Credit,
    phase: f64,
    f: f64,
    a: f64,
    step: f64,
    ticks: usize,
    reset: bool,
) -> Issue {
    let mut out = Issue {
        grants: Vec::with_capacity(ticks),
        credit,
        phase,
        represented: 0,
        smooth: vec![0.0],
        owed: vec![credit.owed()],
    };
    for _ in 0..ticks {
        let x = warped_fraction(a, out.phase, f).unwrap();
        // `Share::from_fraction` truncates x·2^64; this replica is the ledger.
        out.represented += (x * 18_446_744_073_709_551_616.0) as u128;
        let (grant, next) = out.credit.grant(1, Share::from_fraction(x).unwrap());
        out.grants.push(grant);
        out.credit = if reset { Credit::EVEN } else { next };
        out.smooth.push(out.smooth.last().unwrap() + x - f);
        out.owed.push(out.credit.owed());
        out.phase = advance(out.phase, step);
    }
    out
}

impl Issue {
    /// Grants minus baseline after each tick, from zero.
    fn errors(&self, f: f64) -> Vec<f64> {
        let mut total = 0;
        let mut errors = vec![0.0];
        for (n, grant) in self.grants.iter().enumerate() {
            total += grant;
            errors.push(total as f64 - (n + 1) as f64 * f);
        }
        errors
    }
}

// Whole grants from EVEN obey grants − Nf = D_N + Q_N − c_N: continuous
// discrepancy, representation error, end credit. Any block (m, n] instead
// carries c_m − c_n, which can approach a whole unit. Returns the largest
// block error of the grants and of the continuous shares.
fn credit_blocks(start: f64, f: f64, a: f64, step: f64, ticks: usize, ceiling: f64) -> (f64, f64) {
    let run = issue(Credit::EVEN, start, f, a, step, ticks, false);
    let granted: u64 = run.grants.iter().sum();
    // The separate ledger: Σ grants + c_N − c_0 = Σ represented shares, exactly.
    let shifted = (i128::from(granted) << 64) + i128::from(run.credit.bits()) - (1_i128 << 63);
    assert_eq!(shifted, run.represented as i128);
    // A stored credit resumes the same history; it does not reset entitlement.
    let head = issue(Credit::EVEN, start, f, a, step, ticks / 2, false);
    let restored = Credit::from_bits(head.credit.bits());
    let tail = issue(restored, head.phase, f, a, step, ticks - ticks / 2, false);
    assert_eq!([head.grants, tail.grants].concat(), run.grants);
    assert_eq!(tail.credit, run.credit);
    let errors = run.errors(f);
    let (mut whole, mut smooth) = (0.0_f64, 0.0_f64);
    for n in 0..=ticks {
        // Q_N: truncation below 2^-64 per tick plus binary64 summation.
        assert!((errors[n] - (run.smooth[n] - run.owed[n])).abs() < 1e-9);
        for m in 0..n {
            let credit = run.owed[m] - run.owed[n];
            let block = errors[n] - errors[m];
            assert!(credit.abs() < 1.0);
            assert!(block.abs() <= ceiling + credit.abs() + 1e-9);
            whole = whole.max(block.abs());
            smooth = smooth.max((run.smooth[n] - run.smooth[m]).abs());
        }
    }
    (whole, smooth)
}

fn sample(a: f64, theta: f64) -> f64 {
    let mut worst = 0.0_f64;
    for step in [-theta / TAU, theta / TAU] {
        for (start, f) in [(0.5, 1.0 / 3.0), (0.97, 0.75), (-0.31, 0.05), (0.13, 1.0)] {
            worst = worst.max(blocks(start, f, a, step, 1536).1);
        }
    }
    worst
}

pub(super) fn print(s: f64, a: f64, theta: f64) {
    let quartic = ceiling(s, a, 4);
    let worst = sample(a, theta);
    assert!(worst <= quartic && quartic < 0.26);
    let (lambda, turns) = crate::lehmer_modes();
    let matched = (lambda - 1.0) / (lambda + 1.0);
    let lehmer = ceiling(lambda, matched, 10);
    assert!(lehmer < 0.15);
    for angle in turns {
        assert!(sample(matched, angle) <= lehmer);
        assert!(sample(a, angle) <= ceiling(lambda, a, 10));
    }
    println!(
        "Any block, one unit/tick: quartic error ceiling ≈{quartic:.6}; four Lehmer turns <0.15 with their matched warp."
    );
    let f = 1.0 / 3.0;
    let four = lap_excess(4, a, 0.5, f);
    let (observed, _) = blocks(0.5, f, a, 0.25, 1536);
    assert!((blocks(0.5, f, a, 0.25, 4).0 - four).abs() < 1e-14);
    assert!((observed - 384.0 * four).abs() < 1e-12 && observed > 0.5);
    assert!(blocks(0.135, 0.5, a, 0.25, 4).0.abs() < 1e-14);
    for (start, width) in super::ARCS {
        assert!(blocks(start + 0.23, width, a, 1.0 / 6.0, 6).0.abs() < 1e-14);
    }
    assert!(blocks(0.0, 1.0 / 24.0, a, 1.0 / 6.0, 6).0 > 1e-6);
    println!(
        "1/3 of 1536 = 512. Quarter-turn excess {observed:+.6}; sixth-turn repays all three grid widths every six ticks."
    );
    let (whole, smooth) = credit_blocks(0.5, f, a, theta / TAU, 1536, quartic);
    assert!(smooth <= quartic && whole > quartic && whole < quartic + 1.0);
    println!(
        "Whole grants by carried credit, 1/3 arc: worst block {whole:.6} vs continuous {smooth:.6}; the credit term, not the share, sets the gap."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folded_lap_matches_separate_grants() {
        for (h, p, warp, start, width) in [
            (1, 0, -0.5, 0.31, 0.5), // hold
            (4, 1, 0.5, 0.13, 0.25),
            (6, -1, -0.5, 0.93, 1.0 / 3.0),
            (5, 2, -0.75, -0.37, 0.125), // numerator permutes the phases
            (5, -2, 0.0, 0.1, 0.125),
            (3, 1, 0.75, 0.4, 1.0),
        ] {
            let lap = lap_excess(h, warp, start, width);
            let replay = blocks(
                start,
                width,
                warp,
                f64::from(p) / f64::from(h),
                usize::from(h),
            )
            .0;
            assert!((lap - replay).abs() < 2e-14, "{h}, {p}: {lap} vs {replay}");
        }
    }

    #[test]
    fn off_grid_laps_can_overpay_underpay_or_accidentally_balance() {
        let magnitude = 2.0 * (1.0_f64 / 16.0).atan() / PI;
        for (start, expected) in [
            (1.0 / 16.0, -magnitude),
            (-1.0 / 16.0, magnitude),
            (0.0, 0.0),
        ] {
            assert!((lap_excess(4, 0.5, start, 0.125) - expected).abs() < 1e-15);
            let replay = blocks(start, 0.125, 0.5, 0.25, 32).0;
            assert!((replay - 8.0 * expected).abs() < 1e-14);
        }
    }

    fn gain(p: u8) -> f64 {
        use morph::cubic::{CubicStep, Orientation};
        CubicStep::new(-f64::from(p), Orientation::Reciprocal)
            .unwrap()
            .scale()
            .factor()
            .unwrap()
    }

    fn gcd(a: u128, b: u128) -> u128 {
        if b == 0 { a } else { gcd(b, a % b) }
    }

    fn mul((a, b): (u128, u128), (c, d): (u128, u128)) -> (u128, u128) {
        let (g, h) = (gcd(a, d), gcd(c, b));
        ((a / g) * (c / h), (b / h) * (d / g))
    }

    fn add((a, b): (u128, u128), (c, d): (u128, u128)) -> (u128, u128) {
        let l = b / gcd(b, d) * d;
        let n = a * (l / b) + c * (l / d);
        let g = gcd(n, l);
        (n / g, l / g)
    }

    // An exact upper bound, in millionths rounded up, on −log(1 − n/d):
    // eight terms of its series plus the tail x⁹/(9(1 − x)).
    fn log_upper_micro(n: u128, d: u128) -> u128 {
        let (mut sum, mut power) = ((0, 1), (1, 1));
        for k in 1..=8 {
            power = mul(power, (n, d));
            sum = add(sum, mul(power, (1, k)));
        }
        sum = add(sum, mul(mul(power, (n, d)), (d, 9 * (d - n))));
        let (num, den) = sum;
        let (mut value, mut rest) = (num / den, num % den);
        for _ in 0..6 {
            rest *= 10;
            value = value * 10 + rest / den;
            rest %= den;
        }
        value + u128::from(rest > 0)
    }

    #[test]
    fn super_clock_certificates_are_rational_at_one_twentieth() {
        // Brackets r_lo < r < r_hi in ten-thousandths, an upper bound H and a
        // lower bound R_lo on r^{3/2} in thousandths, and the certified
        // ceiling in millionths, all checked in integers.
        for (p, lo, hi, upper, lower, certified) in [
            (1_i128, 14_655, 14_656, 1_775, 1_770, 572_000),
            (2, 22_055, 22_056, 3_280, 3_270, 758_000),
        ] {
            let law = |x: i128| x.pow(3) - p * x.pow(2) * 10_000 - 10_000_i128.pow(3);
            assert!(law(lo) < 0 && law(hi) > 0);
            assert!(upper * upper * 1_000_000 >= hi.pow(3));
            assert!(lower * lower * 1_000_000 <= lo.pow(3));
            // a = 1/20: −log(1 − aH) + 2(−log(1 − a)) − log(1 − a/R_lo).
            let (upper, lower) = (upper as u128, lower as u128);
            let total = log_upper_micro(upper, 20_000)
                + 2 * log_upper_micro(1, 20)
                + log_upper_micro(50, lower);
            // 8/π < 8/3.14.
            assert!(800 * total < 314 * certified, "{p}: {total}");
            let r = gain(p as u8);
            assert!(super_ceiling(r, 0.05).unwrap() * 1e6 < certified as f64);
            assert!(super_ceiling(r, -0.05) == super_ceiling(r, 0.05));
        }
    }

    #[test]
    fn super_clock_near_returns_stay_inside_the_ceiling() {
        for (p, near, gap) in [(1, 44, 4e-3), (2, 164, 4e-4)] {
            let r = gain(p);
            let big = r * r.sqrt();
            let turn = (-0.5 / big).acos() / TAU;
            // |1 − ω^k| = 2|sin(πk·turn)|.
            let distance = |k: usize| 2.0 * (PI * turn * k as f64).sin().abs();
            let closest = (1..=300)
                .min_by(|&i, &j| distance(i).total_cmp(&distance(j)))
                .unwrap();
            assert_eq!(closest, near);
            assert!(distance(near) < gap);
            // The small-divisor bound from the integer norm, where binary64
            // can still hold it.
            for k in 1..=60 {
                let half = big.powf(k as f64 / 2.0);
                assert!(1.0 / distance(k) <= 2.0 * (half + 1.0 / half).powi(2));
            }
            let ceiling = super_ceiling(r, 0.05).unwrap();
            for step in [turn, -turn] {
                for (start, f) in [(0.5, 1.0 / 3.0), (0.97, 0.75), (-0.31, 0.05)] {
                    for ticks in [near, 8 * near] {
                        assert!(blocks(start, f, 0.05, step, ticks).1 <= ceiling);
                    }
                }
            }
        }
        // At warp 2/5 the test certifies supergolden and refuses supersilver;
        // a refusal is not a claim that its errors grow.
        assert!(super_ceiling(gain(1), 0.4).is_some());
        assert_eq!(super_ceiling(gain(2), 0.4), None);
        assert!(blocks(0.5, 1.0 / 3.0, 0.4, 0.274_39, 1536).1.is_finite());
    }

    #[test]
    fn carried_credit_keeps_a_dyadic_share_where_a_reset_drifts() {
        // Warp zero, share 1/4: every share is exact, so Q_N = 0.
        let carry = issue(Credit::EVEN, 0.3, 0.25, 0.0, 0.274_39, 1536, false);
        assert_eq!(carry.represented, 1536 << 62);
        assert_eq!(carry.grants[..4], [0, 1, 0, 0]);
        let errors = carry.errors(0.25);
        assert!(errors.iter().all(|e| (-0.25..=0.75).contains(e)));
        assert_eq!(errors[1536], 0.0);
        // Resetting the credit every tick rounds 1/4 down every time.
        let reset = issue(Credit::EVEN, 0.3, 0.25, 0.0, 0.274_39, 1536, true);
        assert!(reset.grants.iter().all(|&g| g == 0));
        assert_eq!(reset.errors(0.25)[1536], -384.0);
    }

    #[test]
    fn whole_grants_split_every_offer_and_track_both_clocks() {
        // The complement receives 1 − g each tick, so its error is the negation.
        let run = issue(Credit::EVEN, 0.97, 0.75, 0.2, 0.29547, 1024, false);
        let first: u64 = run.grants.iter().sum();
        let second: u64 = run.grants.iter().map(|g| 1 - g).sum();
        assert_eq!(first + second, 1024);
        assert!((second as f64 - 1024.0 * 0.25 + run.errors(0.75)[1024]).abs() < 1e-9);
        // Supergolden at warp 1/20: the certified ceiling bounds the shares;
        // the credit term carries the rest, below one unit.
        let r = gain(1);
        let big = r * r.sqrt();
        let turn = (-0.5 / big).acos() / TAU;
        let ceiling = super_ceiling(r, 0.05).unwrap();
        for step in [turn, -turn] {
            let (whole, smooth) = credit_blocks(0.13, 1.0 / 3.0, 0.05, step, 400, ceiling);
            assert!(smooth <= ceiling && whole < ceiling + 1.0);
        }
    }

    // Per-tick share errors x_n − f of one arc at a fixed turn.
    fn tick_errors(start: f64, f: f64, a: f64, step: f64, ticks: usize) -> Vec<f64> {
        let mut phase = start;
        (0..ticks)
            .map(|_| {
                let error = warped_fraction(a, phase, f).unwrap() - f;
                phase = advance(phase, step);
                error
            })
            .collect()
    }

    fn weighted(offers: &[f64], errors: &[f64]) -> f64 {
        offers.iter().zip(errors).map(|(u, e)| u * e).sum()
    }

    // Σ over thresholds t = 0..top of the number of runs where u > t: the
    // superlevel multiplier for integer offers.
    fn runs(offers: &[f64], top: u32) -> f64 {
        (0..top)
            .map(|t| {
                let above = |u: &f64| *u > f64::from(t);
                let starts = offers.windows(2).filter(|w| !above(&w[0]) && above(&w[1]));
                (starts.count() + usize::from(offers.first().is_some_and(above))) as f64
            })
            .sum()
    }

    fn quartic_clock() -> (f64, f64, f64) {
        let (s, angle) = crate::shared_quartic();
        let a = (s - 1.0) / (s + 1.0);
        (a, angle / TAU, ceiling(s, a, 4))
    }

    #[test]
    fn a_burst_pays_its_height_and_varying_offers_pay_their_variation() {
        let (a, step, bound) = quartic_clock();
        let errors = tick_errors(0.5, 1.0 / 3.0, a, step, 1536);
        // A nonnegative burst of any duration: height times the block bound.
        for height in [1.0, 5.0, 40.0] {
            for m in (0..1536).step_by(37) {
                for n in (m + 1..=1536).step_by(41) {
                    let mut offers = vec![0.0; 1536];
                    offers[m..n].fill(height);
                    assert!(weighted(&offers, &errors).abs() <= height * bound + 1e-9);
                }
            }
        }
        // Arbitrary integer offers: the endpoint plus total variation, and the
        // tighter superlevel count, both bound the weighted error.
        for offers in [
            (0..1536).map(|n| f64::from(1 + n % 7)).collect::<Vec<_>>(),
            (0..1536).map(|n| f64::from((n / 200) % 4)).collect(),
        ] {
            let total = weighted(&offers, &errors).abs();
            let variation: f64 = offers.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
            assert!(total <= bound * (offers[1535] + variation));
            assert!(total <= bound * runs(&offers, 7) + 1e-9);
        }
    }

    #[test]
    fn phase_correlated_offers_and_charged_holds_grow_without_bound() {
        let (a, step, bound) = quartic_clock();
        let errors = tick_errors(0.5, 1.0 / 3.0, a, step, 3072);
        // One unit only when the share runs above baseline: offers stay in
        // {0, 1}, yet the debt grows with the horizon.
        let offers: Vec<f64> = errors
            .iter()
            .map(|e| f64::from(u8::from(*e > 0.0)))
            .collect();
        let half = weighted(&offers[..1536], &errors[..1536]);
        let full = weighted(&offers, &errors);
        assert!(half > 20.0 * bound && (full / half - 2.0).abs() < 0.05);
        // A hold freezes the phase while offers continue: linear growth.
        let frozen = warped_fraction(a, 0.5, 1.0 / 3.0).unwrap() - 1.0 / 3.0;
        assert!(frozen.abs() > 0.05 && (1000.0 * frozen).abs() > 10.0 * bound);
        // Pausing clock and budget together skips nothing: the resumed errors
        // are the unpaused sequence, so every block keeps the bound.
        let head = tick_errors(0.5, 1.0 / 3.0, a, step, 700);
        let resume = advance(0.5, 700.0 * step);
        let tail = tick_errors(resume, 1.0 / 3.0, a, step, 836);
        for (paused, plain) in [head, tail].concat().iter().zip(&errors) {
            assert!((paused - plain).abs() < 1e-9);
        }
    }
}
