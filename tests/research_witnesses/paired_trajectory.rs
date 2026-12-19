// Independently bin the reflected future maximum, the reversed past gap,
// and the folded Gaussian displacement. There is no time-discretized walk.
const SCALE: u64 = 64;
const LIMIT: usize = 8;
const BINS: usize = LIMIT * SCALE as usize;
const ROOT_DEN: u64 = 4096;
// Squaring brackets sqrt(3) between these numerators over ROOT_DEN.
const ROOT_LO: u64 = 7094;
const ROOT_HI: u64 = 7095;

struct FoldedNormal([f64; BINS + 1]);

impl FoldedNormal {
    fn new() -> Self {
        let step = 1.0 / SCALE as f64;
        let mut prefix = [0.0; BINS + 1];
        for i in 0..BINS {
            let x = (i as f64 + 0.5) * step;
            // Reduce the exponent to [-1/2, 0]. The omitted alternating
            // term is at most (1/2)^13/13! before the six squarings.
            let exponent = -x * x / 128.0;
            let mut exp = 1.0;
            let mut term = 1.0;
            for k in 1..=12 {
                term *= exponent / f64::from(k);
                exp += term;
            }
            for _ in 0..6 {
                exp *= exp;
            }
            prefix[i + 1] = prefix[i] + step * 0.797_884_560_802_865_4 * exp;
        }
        Self(prefix)
    }

    fn integrate(&self, read: impl Fn(u64) -> [f64; 2]) -> [f64; 2] {
        let mut sum = [0.0; 2];
        for (i, edges) in self.0.windows(2).enumerate() {
            let mass = edges[1] - edges[0];
            let [lo, hi] = read(i as u64);
            sum[0] += mass * lo;
            sum[1] += mass * hi;
        }
        sum
    }

    // Variance is in units 1/(SCALE * ROOT_DEN), radius in units 1/SCALE.
    fn near(&self, radius: u64, [v_min, v_max]: [u64; 2]) -> [f64; 2] {
        let cdf = |variance, extra_bin| match (radius, variance) {
            (_, 0) => self.0[BINS],
            (0, _) => 0.0,
            (r, v) => {
                let bin = (r * r * SCALE * ROOT_DEN / v).isqrt() + extra_bin;
                self.0[(bin as usize).min(BINS)]
            }
        };
        [cdf(v_max, 0), cdf(v_min, 1)]
    }
}

// |f''| <= 1 for the folded normal density. In each dimension the
// midpoint mass error sums to LIMIT/(24*SCALE^2). Product measures
// telescope; Mills' bound at 8 is <2e-15. The extra 1e-8 covers the
// truncated exponential, tails and roundoff of nonnegative sums.
fn enclose([lo, hi]: [f64; 2], dimensions: i32) -> [f64; 2] {
    let step = 1.0 / SCALE as f64;
    let error = (1.0 + LIMIT as f64 * step * step / 24.0).powi(dimensions) - 1.0 + 1e-8;
    [lo - error, hi + error]
}

#[test]
fn paired_trajectory_separates_near_still_reads_despite_error() {
    let h = FoldedNormal::new();
    let paused = |radius| {
        enclose(
            h.integrate(|gap| {
                h.integrate(|peak| {
                    h.near(
                        radius,
                        [
                            (ROOT_LO * peak).saturating_sub(ROOT_DEN * (gap + 1)),
                            (ROOT_HI * (peak + 1)).saturating_sub(ROOT_DEN * gap),
                        ],
                    )
                })
            }),
            3,
        )
    };
    // Displacement threshold 1/16 with 1/64 error at each end:
    // 1/32 guarantees a mark, while above 3/32 a mark is impossible.
    let [stall_lo, stall_hi] = paused(0);
    assert!(stall_lo > 0.31 && stall_hi < 0.36);
    assert!((stall_lo..=stall_hi).contains(&(1.0 / 3.0)));
    assert!(paused(SCALE / 32)[0] > 1.0 / 3.0);

    let possible = 3 * SCALE / 32;
    let [slow_lo, slow_hi] = enclose(
        h.integrate(|z| h.near(possible, [ROOT_DEN * z, ROOT_DEN * (z + 1)])),
        2,
    );
    assert!(slow_lo > 0.10 && slow_hi < 1.0 / 5.0);

    // Independent time-1 and time-4 positions: both clocks mix the same
    // variance H + 2H' (sum, not difference). Track identity bought the gap.
    let [paired_lo, paired_hi] = enclose(
        h.integrate(|x| {
            h.integrate(|y| {
                let v = ROOT_DEN * (x + 2 * y);
                h.near(possible, [v, v + 3 * ROOT_DEN])
            })
        }),
        3,
    );
    assert!(paired_lo > 0.03 && paired_hi < slow_lo);
}
