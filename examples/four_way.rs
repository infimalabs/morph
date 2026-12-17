//! Offline SENSE.VALUE witness. All risks are in units of one wrong identification.
use morph::cubic::{
    CubicStep,
    Orientation::{Forward, Reciprocal},
};
use std::array::from_fn;
use std::f64::consts::TAU;

type Four = [f64; 4];
const PRIOR: Four = [0.25; 4];
const STOP: usize = 9;
const FEE: f64 = 0.1;
const N: usize = 40_000;
const NAMES: [&str; 10] = [
    "entry/real",
    "entry/+",
    "entry/-",
    "plastic/real",
    "plastic/+",
    "plastic/-",
    "pair/real",
    "pair/+",
    "pair/-",
    "stop",
];

// All candidates are a real coefficient times a common complex multiplier at each port.
// Use that multiplier's direction as axis; the six-register embeddings are ring maps.
fn calibrate(shifted: bool, sigma: f64) -> [Four; 9] {
    let root = |q, dir| CubicStep::new(q, dir).unwrap().scale().factor().unwrap();
    let (g, r) = (root(2., Forward), root(1., Forward));
    // beta + conj(beta) = -rho, beta*conj(beta) = 1/rho.
    let beta = (1. / r).sqrt();
    let table = from_fn(|a| {
        let port = a % 3;
        let phi = if port == 2 { 1. - g } else { g };
        let rho = if port == 0 { r } else { beta };
        let shift = if !shifted {
            1.
        } else if port == 0 {
            g * (r - 1.)
        } else {
            phi.abs() * (1. + r + 1. / r).sqrt()
        };
        let scale = shift * [1., rho, rho * phi.abs()][a / 3];
        [0., 1., 2. - phi, phi - 0.75].map(|v| (1. / 64. + v / 32.) * scale / sigma)
    });
    // Both GP and PG have first boundary (binary left share) * rho^-3.
    for q in -2..=2 {
        for dir in [Forward, Reciprocal] {
            if q == 0 && dir == Reciprocal {
                continue;
            }
            let first = 1. / ((1. + root(f64::from(q), dir)) * r.powi(3));
            for stage in [0, 3, 6] {
                assert!(
                    table[stage]
                        .iter()
                        .all(|m| (0.0..first).contains(&(m * sigma)))
                );
            }
        }
    }
    table
}
fn winner(p: Four) -> usize {
    (1..4).fold(0, |best, i| if p[i] > p[best] { i } else { best })
}
fn normalize(p: Four) -> Four {
    let s = p.iter().sum::<f64>();
    p.map(|x| x / s)
}
fn stop(p: Four) -> f64 {
    1. - p[winner(p)]
}
fn posterior(p: Four, means: Four, [y, z]: [f64; 2], plain: bool) -> Four {
    if plain {
        // Ordinary Gaussian likelihood on both real coordinates in the port's frame.
        return normalize(from_fn(|i| {
            p[i] * (-0.5 * ((y - means[i]).powi(2) + z * z)).exp()
        }));
    }
    // The perpendicular residual cancels; remove the common y² from the log likelihood.
    let logw: Four = from_fn(|i| p[i].ln() + means[i] * (y - 0.5 * means[i]));
    let top = logw[winner(logw)];
    normalize(logw.map(|l| (l - top).exp()))
}
fn density(x: f64) -> f64 {
    (-0.5 * x * x).exp() / TAU.sqrt()
}
// A&S 26.2.17: absolute normal CDF error < 7.5e-8, below the quadrature tolerance.
fn cdf(x: f64) -> f64 {
    let t = 1. / (1. + 0.2316419 * x.abs());
    let tail = density(x)
        * t
        * (0.319381530
            + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
    if x < 0. { tail } else { 1. - tail }
}
// MAP chooses i where its affine log likelihood dominates all three rivals.
fn after_read(mu: Four, p: Four) -> f64 {
    let logs = p.map(f64::ln);
    let mut error = 0.;
    for i in 0..4 {
        if p[i] == 0. {
            continue;
        }
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        for j in 0..4 {
            if i == j || p[j] == 0. {
                continue;
            }
            let gap = mu[j] - mu[i];
            let cut = (mu[j] + mu[i]) / 2. + (logs[i] - logs[j]) / gap;
            if gap > 0. {
                hi = hi.min(cut);
            } else {
                lo = lo.max(cut);
            }
        }
        error += p[i]
            * if lo < hi {
                cdf(lo - mu[i]) + cdf(mu[i] - hi)
            } else {
                1.
            };
    }
    error
}
#[derive(Clone, Copy)]
struct Choice {
    action: usize,
    risk: f64,
}
impl Choice {
    fn offer(&mut self, action: usize, risk: f64) {
        if risk < self.risk {
            *self = Self { action, risk };
        }
    }
}
struct Model {
    mu: [Four; 9],
    fee: f64,
    repeat: bool,
}
impl Model {
    fn legal(&self, a: usize, b: usize) -> bool {
        b / 3 >= a / 3 && (self.repeat || a % 3 != b % 3)
    }
    fn second(&self, a: usize, p: Four, mut priced: impl FnMut(usize, f64)) -> Choice {
        let mut next = Choice {
            action: STOP,
            risk: stop(p),
        };
        for b in 0..9 {
            if self.legal(a, b) {
                let cost = self.fee + after_read(self.mu[b], p);
                priced(b, cost);
                next.offer(b, cost);
            }
        }
        next
    }
    fn plan(&self, panels: usize) -> Plan {
        let mut plan = Plan {
            adaptive: Choice {
                action: STOP,
                risk: 0.75,
            },
            single: Choice {
                action: STOP,
                risk: f64::INFINITY,
            },
            pair: (STOP, STOP, f64::INFINITY),
            risks: [0.; 9],
        };
        for (a, &mu) in self.mu.iter().enumerate() {
            plan.single.offer(a, self.fee + after_read(mu, PRIOR));
            let lo = mu.into_iter().fold(f64::INFINITY, f64::min) - 9.;
            let hi = mu.into_iter().fold(f64::NEG_INFINITY, f64::max) + 9.;
            let dx = (hi - lo) / panels as f64;
            let mut conditional = 0.;
            let mut fixed = [0.; 9];
            for k in 0..=panels {
                let y = lo + k as f64 * dx;
                let mass = mu.map(|m| 0.25 * density(y - m));
                let w = mass.iter().sum::<f64>() * dx / 3.
                    * if k == 0 || k == panels {
                        1.
                    } else if k % 2 == 1 {
                        4.
                    } else {
                        2.
                    };
                conditional += w * self
                    .second(a, normalize(mass), |b, r| fixed[b] += w * r)
                    .risk;
            }
            plan.risks[a] = self.fee + conditional;
            plan.adaptive.offer(a, plan.risks[a]);
            for (b, c) in fixed.into_iter().enumerate() {
                if self.legal(a, b) && self.fee + c < plan.pair.2 {
                    plan.pair = (a, b, self.fee + c);
                }
            }
        }
        plan
    }
}
struct Plan {
    adaptive: Choice,
    single: Choice,
    pair: (usize, usize, f64),
    risks: [f64; 9],
}
// STOP means no acquisition. A fixed second action can also be STOP. None means price it online.
fn walk(
    model: &Model,
    first: usize,
    fixed: Option<usize>,
    read: impl Fn(usize) -> [f64; 2],
    plain: bool,
) -> (usize, [usize; 2]) {
    let mut p = PRIOR;
    let mut second = STOP;
    if first != STOP {
        p = posterior(p, model.mu[first], read(first), plain);
        second = fixed.unwrap_or_else(|| model.second(first, p, |_, _| {}).action);
        if second != STOP {
            assert!(model.legal(first, second));
            p = posterior(p, model.mu[second], read(second), plain);
        }
    }
    (winner(p), [first, second])
}
fn uniform(s: &mut u64) -> f64 {
    *s = s.wrapping_add(0x9e3779b97f4a7c15);
    let mut x = *s;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    (((x ^ (x >> 31)) >> 12) as f64 + 0.5) / (1u64 << 52) as f64
}
fn score(model: &Model, plan: &Plan) {
    let mut seed = 20261203;
    let mut errors = [0usize; 4];
    let mut reads = [[0usize; 9]; 4];
    let mut paired = [[0.; 2]; 4];
    for t in 0..N {
        let h = t % 4;
        let obs: [[f64; 2]; 9] = from_fn(|a| {
            let radius = (-2. * uniform(&mut seed).ln()).sqrt();
            let (s, c) = (TAU * uniform(&mut seed)).sin_cos();
            [
                model.mu[a][h] + radius * c,
                if a % 3 == 0 { 0. } else { radius * s },
            ]
        });
        let mut bills = [0.; 4];
        for (i, (first, fixed)) in [
            (STOP, Some(STOP)),
            (plan.single.action, Some(STOP)),
            (plan.pair.0, Some(plan.pair.1)),
            (plan.adaptive.action, None),
        ]
        .into_iter()
        .enumerate()
        {
            let (guess, buys) = walk(model, first, fixed, |a| obs[a], false);
            if i == 3 {
                assert_eq!((guess, buys), walk(model, first, None, |a| obs[a], true));
            }
            let wrong = usize::from(guess != h);
            errors[i] += wrong;
            bills[i] = wrong as f64;
            for a in buys {
                if a != STOP {
                    reads[i][a] += 1;
                    bills[i] += model.fee;
                }
            }
        }
        let d = bills[3] - bills[2];
        paired[h][0] += d;
        paired[h][1] += d * d;
    }
    if plan.adaptive.action == 2 && [6, 7].contains(&plan.pair.1) {
        let next = reads[3][plan.pair.1];
        assert!(next > 0 && next < N);
        assert_eq!(reads[3].iter().sum::<usize>(), N + next);
    }
    let risks = [0.75, plan.single.risk, plan.pair.2, plan.adaptive.risk];
    for (i, name) in ["none", "single", "pair", "adaptive"]
        .into_iter()
        .enumerate()
    {
        let n = reads[i].iter().sum::<usize>();
        let tenths = 10 * errors[i] + n;
        assert_eq!(model.fee, FEE);
        let total = tenths as f64 / 10.;
        let mean = total / N as f64;
        assert!((mean - risks[i]).abs() < 0.01);
        println!(
            "{name:8} errors {:5}, exposures {:?}, accuracy {:.3}%, total {total:.1}, mean {mean:.6} (model {:.6})",
            errors[i],
            reads[i],
            100. * (1. - errors[i] as f64 / N as f64),
            risks[i]
        );
    }
    let group = (N / 4) as f64;
    let difference = paired.iter().map(|s| s[0]).sum::<f64>() / N as f64;
    let se = (paired
        .iter()
        .map(|[s, q]| (q - s * s / group) / (group - 1.))
        .sum::<f64>()
        * group)
        .sqrt()
        / N as f64;
    println!(
        "adaptive minus fixed-pair mean bill {difference:+.6} (two paired SE {:.6}); ordinary Gaussian choices and guesses agree {N}/{N}",
        2. * se
    );
}
fn receipts(m: &Model) {
    for (y, z, expected, b) in [
        (0.03501139720847125, 0.020158885938373762, 6, 0.61773077),
        (0.05389497748211982, -0.009181785245711116, STOP, 0.92774926),
    ] {
        let p = posterior(PRIOR, m.mu[2], [64. * y, 64. * z], false);
        let next = m.second(2, p, |_, _| {});
        assert!((p[1] - b).abs() < 1e-7);
        assert_eq!(next.action, expected);
        println!(
            "B receipt: p(B) {:.6}, stop {:.6}, choose {}, remaining {:.6}",
            p[1],
            stop(p),
            NAMES[next.action],
            next.risk
        );
        if expected != STOP {
            let q = posterior(p, m.mu[expected], [64. * 0.08683739340208012, 0.], false);
            assert!((q[1] - 0.996527525).abs() < 1e-7);
            println!("endpoint real: p(B) {:.6}, two fees, correct", q[1]);
        }
    }
}
fn main() {
    for (shifted, sigma) in [(false, 1. / 64.), (true, 1. / 64.), (false, 2. / 64.)] {
        let m = Model {
            mu: calibrate(shifted, sigma),
            fee: FEE,
            repeat: false,
        };
        let p = m.plan(4096);
        let coarse = m.plan(2048);
        assert!(
            p.risks
                .iter()
                .zip(coarse.risks)
                .all(|(a, b)| (a - b).abs() < 1e-5)
        );
        println!("shifted={shifted} sigma={sigma} stop 0.750000");
        for (i, r) in p.risks.iter().enumerate() {
            println!("first {:14} {r:.6}", NAMES[i]);
        }
        println!(
            "best single {}, fixed pair {} then {}, adaptive first {}",
            NAMES[p.single.action], NAMES[p.pair.0], NAMES[p.pair.1], NAMES[p.adaptive.action]
        );
        if sigma == 1. / 64. {
            assert_eq!(p.adaptive.action, 2);
            assert_eq!(p.pair.1, if shifted { 7 } else { 6 });
            if !shifted {
                assert!((p.adaptive.risk - 0.181895).abs() < 0.00002);
                receipts(&m);
                let repeat = Model { repeat: true, ..m }.plan(4096);
                println!(
                    "fresh repeat exposures permitted: model {:.6}",
                    repeat.adaptive.risk
                );
                assert!((repeat.adaptive.risk - 0.17979).abs() < 0.00002);
            }
        }
        score(&m, &p);
        let costly = Model { fee: 1., ..m };
        let first = costly.plan(2048).adaptive;
        assert_eq!(first.action, STOP);
        assert_eq!(
            walk(
                &costly,
                first.action,
                None,
                |_| panic!("unpaid exposure"),
                false
            )
            .1,
            [STOP; 2]
        );
    }
}
