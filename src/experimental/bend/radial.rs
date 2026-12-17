/// Place a point on a family of concentric spheres whose union has
/// Hausdorff dimension 2½.
/// Returns the point about the origin and its radius in `[1, 2]`, not
/// scaled to the ball chart. Refuses any share outside `[0, 1]`.
///
/// The first two shares give the direction on [`Chart::Sphere`]. Each
/// binary digit of the third keeps the inner (0) or outer (1) quarter
/// of the remaining radial interval, splitting probability equally.
/// Use terminating digits at dyadics: ½ picks 1¾, not 1¼. At 1 take
/// all outer quarters. The radial quantile jumps at each interior dyadic.
///
/// Each digit becomes `00` or `11` after the radius's binary point.
/// Thus 26 choices fit exactly in the 52 fraction bits. The next pair
/// leaves at most ¼ of a step to the nearer endpoint, so the returned
/// radius is correctly rounded with absolute error at most `2⁻⁵⁴`.
/// The coordinates also incur the sphere and scaling arithmetic; use
/// the returned radius rather than measuring the length of the point.
///
/// **Proof.** A level `j` interval has length `4^(-j)` and mass `2^(-j)`.
/// At that scale a ball centered on the set meets only a bounded number
/// of intervals and a patch of directions of area comparable to `16^(-j)`,
/// since radii stay between 1 and 2. Conversely a smaller patch and
/// the next interval containing the center fit inside. Thus mass scales
/// as distance to the power 2½, giving that dimension in the infinite
/// limit. With `n` evenly spaced order shares, all radial prefixes occur
/// through `floor(log₂ n)` levels (up to 26 exact choices). Resolving
/// directions at the same scale costs about `32ʲ` dots in all.
#[must_use]
pub fn cantor(shares: [f64; 3]) -> Option<([f64; 3], f64)> {
    let share = shares[2];
    if !(0.0..=1.0).contains(&share) {
        return None;
    }
    let [x, y, z] = Chart::Sphere.place(&shares)?;
    let radius = cantor_radius(share);
    let center = DISK / 2.0;
    let scale = radius / center;
    Some(([x * scale, (y - center) * scale, z * scale], radius))
}

fn cantor_radius(share: f64) -> f64 {
    // Cap 1 at the all-ones prefix. Bit 27 rounds the preceding
    // pairs; carrying out of the fraction gives exactly 2.
    const END: u64 = 1 << 27;
    let prefix = ((share * END as f64) as u64).min(END - 1);
    let fraction = 3 * super::spread_bits(prefix >> 1) + (prefix & 1);
    f64::from_bits(1.0_f64.to_bits() + fraction)
}

/// The volume share at which [`Chart::Ball`] lays the point that the ball
/// of real `dimension` d puts at the third share `share`: the uniform
/// d-ball seen on three of its axes, its shadow.
///
/// That shadow has density proportional to `(1 − r²)^((d − 3)/2)` in the
/// unit ball, the same in every direction, so the first two shares keep
/// their places on the ball chart and only the third moves. It is the
/// shadow's mass inside the point's radius `r`, the regularized incomplete
/// beta function `I(r²; 3/2, (d − 1)/2)`, and the share returned is `r³`.
/// At d = 3 that is `share` itself; at d = 4 it is the 4-ball with one
/// axis dropped. As d falls toward 1 the mass gathers onto the sphere,
/// and as d grows it gathers toward the center. Lay
/// `[first, second, shadow(d, third)?]` on [`Chart::Ball`].
///
/// The ordinary ball returns the input exactly. Other dimensions invert the
/// radial probability between enclosing radii, scaled by the concentration
/// of the ball. The returned volume can underflow even when the radius does not.
/// `None` for a dimension that is not finite and above 1, or a share off
/// `[0, 1]`.
#[must_use]
pub fn shadow(dimension: f64, share: f64) -> Option<f64> {
    if !(dimension > 1.0 && dimension.is_finite() && (0.0..=1.0).contains(&share)) {
        return None;
    }
    if dimension == 3.0 || share == 0.0 || share == 1.0 {
        return Some(share);
    }
    Some(ShadowLaw::new(dimension).radius(share).powi(3))
}

/// Constants shared by all quantiles of one projected ball.
#[derive(Clone, Copy, Debug)]
struct ShadowLaw {
    b: f64,
    scale: f64,
    norm: f64,
}

impl ShadowLaw {
    fn new(dimension: f64) -> Self {
        let b = (dimension - 1.0) / 2.0;
        Self {
            b,
            scale: b.max(1.0).sqrt(),
            norm: scaled_log_beta(b),
        }
    }

    fn radius(self, share: f64) -> f64 {
        if share == 0.0 || share == 1.0 {
            return share;
        }
        let Self { b, scale, norm } = self;
        let (lower, upper) = (share.ln(), (-share).ln_1p());
        let (mut low, mut high) = (0.0, scale);
        let mut r = share.cbrt();
        // r = scale * physical radius. At large b a typical r stays of order
        // one. Work with the smaller tail directly rather than subtracting it
        // from one. Newton uses dI/dr = 2 * front / (r * (1-x)).
        loop {
            let x = (r / scale).powi(2);
            if x >= 1.0 {
                high = r;
            } else {
                let front = 3.0 * r.ln() + b * (-x).ln_1p() - norm;
                let (weight, target, sign) = if x < 2.5 / (b + 3.5) {
                    (lower_beta_weight(b, x), lower, 1.0)
                } else {
                    (upper_beta_weight(b, x), upper, -1.0)
                };
                let error = target - (front + weight.ln());
                if error == 0.0 {
                    break;
                }
                if sign * error > 0.0 {
                    low = r;
                } else {
                    high = r;
                }
                let next = r + (sign * 0.5 * r * (1.0 - x) * weight) * error.exp_m1();
                if next > low && next < high {
                    r = next;
                    continue;
                }
            }
            // Bisect the positive float encodings: this also shrinks an
            // exponent-wide bracket and terminates at adjacent radii.
            let bits = low.to_bits().midpoint(high.to_bits());
            if bits == low.to_bits() {
                r = high;
                break;
            }
            r = f64::from_bits(bits);
        }
        r / scale
    }
}

/// ln(B(3/2,b) max(1,b)^(3/2)). Difference Stirling's formula before
/// evaluation: the b ln b terms cancel, including at b near f64::MAX/2.
fn scaled_log_beta(b: f64) -> f64 {
    let gamma = (PI.sqrt() / 2.0).ln();
    if b < 32.0 {
        return gamma + ln_gamma(b) - ln_gamma(b + 1.5) + 1.5 * b.max(1.0).ln();
    }
    let correction = |z: f64| {
        let t = z.recip().powi(2);
        (1.0 / 12.0 + t * (-1.0 / 360.0 + t * (1.0 / 1260.0 - t / 1680.0))) / z
    };
    gamma + (1.5 - (b + 1.0) * (1.5 / b).ln_1p()) + (correction(b) - correction(b + 1.5))
}

/// I(x;3/2,b) divided by x^(3/2)(1-x)^b/B. The positive incomplete-beta
/// series is used only left of the continued-fraction crossover.
fn lower_beta_weight(b: f64, x: f64) -> f64 {
    let (mut sum, mut term, mut a) = (1.0 / 1.5, 1.0 / 1.5, 1.5);
    loop {
        term *= ((b + a) * x) / (a + 1.0);
        sum += term;
        if term <= f64::EPSILON * sum {
            return sum;
        }
        a += 1.0;
    }
}

/// Complementary probability with the same prefactor removed. Contract
/// successive terms of the incomplete-beta continued fraction for
/// I(1-x;b,3/2), scaling denominator m by b+2m. Expand 1+odd before
/// evaluation: even when 1-x rounds to one, the product b*x survives.
fn upper_beta_weight(b: f64, x: f64) -> f64 {
    let y = 1.0 - x;
    let mut c = (b / (b + 1.0)) * ((b + 1.5) * x - 0.5);
    let (mut fraction, mut d, mut m) = (c, 0.0, 1.0);
    loop {
        let s = b + 2.0 * m;
        let even = m * (1.5 - m) * y / (s - 1.0);
        let numerator = ((b + (m - 1.0)) / (s - 1.0)) * ((b + m + 0.5) * even) * y;
        let denominator = b / (s + 1.0) * (2.0 * m - 0.5)
            + m * (3.0 * m + 0.5) / (s + 1.0)
            + ((b + m) * x) * ((b + m + 1.5) / (s + 1.0))
            + even;
        c = denominator + numerator / c;
        d = (denominator + numerator * d).recip();
        let step = c * d;
        fraction *= step;
        if (step - 1.0).abs() <= 4.0 * f64::EPSILON {
            return fraction.recip();
        }
        m += 1.0;
    }
}

/// `ln Γ(x)` for positive `x`, by Lanczos' series (g = 7, nine terms).
fn ln_gamma(x: f64) -> f64 {
    const LANCZOS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return ln_gamma(x + 1.0) - x.ln();
    }
    let x = x - 1.0;
    let t = x + 7.5;
    let series = (1..9).fold(LANCZOS[0], |sum, k| sum + LANCZOS[k] / (x + k as f64));
    0.5 * (2.0 * PI).ln() + (x + 0.5) * t.ln() - t + series.ln()
}
