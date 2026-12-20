//! A free ring of unit springs. Only the observer and the analytic control
//! know the first reversal time; the local step never sees it.
use super::{Point, distance};
use std::array::from_fn;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3};

const N: usize = 6;
type Ring = [Point; N];
const REST: Ring = [[0.; 3]; N];
const COARSE: usize = 128;
const FINE: usize = 4 * COARSE;
const ROUND_OFF: f64 = 1e-11;
const MINIMUM: f64 = 7. / 16.;
const TURN_COSINE: f64 = -0.25;
const RELEASED: f64 = 15. / 2.;
const STOPPED: f64 = -5. / 4.;
const KICKED: f64 = 5. / 12.;
const INITIAL_ENERGY: f64 = 2.5;

#[derive(Clone, Copy)]
struct State {
    x: Ring,
    v: Ring,
}

fn hexagon() -> Ring {
    let y = 3_f64.sqrt() / 2.;
    [
        [1., 0., 1.],
        [0.5, y, -1.],
        [-0.5, y, 1.],
        [-1., 0., -1.],
        [-0.5, -y, 1.],
        [0.5, -y, -1.],
    ]
}

fn force(x: &Ring) -> Ring {
    from_fn(|i| {
        let left = x[(i + N - 1) % N];
        let right = x[(i + 1) % N];
        from_fn(|k| (left[k] - x[i][k]) + (right[k] - x[i][k]))
    })
}

fn advance(x: &mut Ring, rate: &Ring, dt: f64) {
    for (p, v) in x.iter_mut().zip(rate) {
        for (u, du) in p.iter_mut().zip(v) {
            *u += dt * du;
        }
    }
}

impl State {
    // Half kick, drift, half kick. Every edge sees one coherent position.
    fn evolve(mut self, duration: f64, steps: usize) -> Self {
        let dt = duration / steps as f64;
        let mut a = force(&self.x);
        for _ in 0..steps {
            advance(&mut self.v, &a, dt / 2.);
            advance(&mut self.x, &self.v, dt);
            a = force(&self.x);
            advance(&mut self.v, &a, dt / 2.);
        }
        self
    }
}

fn modes(t: f64) -> State {
    let (s, c) = t.sin_cos();
    let (u, w) = (2. * t).sin_cos();
    State {
        x: hexagon().map(|[x, y, z]| [x * c, y * c, z * w]),
        v: hexagon().map(|[x, y, z]| [-x * s, -y * s, -2. * z * u]),
    }
}

fn turn() -> f64 {
    TURN_COSINE.acos() / 2.
}

fn difference(a: Point, b: Point) -> Point {
    from_fn(|k| a[k] - b[k])
}

fn dot(a: Point, b: Point) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

// Centered moments without selecting a center; I = moment(x,x).
fn moment(x: &Ring, y: &Ring) -> f64 {
    let mut sum = 0.;
    for i in 0..N {
        for j in 0..i {
            sum += dot(difference(x[i], x[j]), difference(y[i], y[j]));
        }
    }
    sum / (N * N) as f64
}

fn size(x: &Ring) -> f64 {
    moment(x, x)
}

fn energy(state: &State) -> f64 {
    let springs = (0..N)
        .map(|i| distance(state.x[i], state.x[(i + 1) % N]).powi(2))
        .sum::<f64>();
    (size(&state.v) + springs / N as f64) / 2.
}

fn close(actual: f64, expected: f64, tol: f64) {
    assert!(
        (actual - expected).abs() <= tol,
        "{actual} vs {expected} at {tol}"
    );
}

fn trajectory_error(t: f64, steps: usize) -> f64 {
    let placed = State {
        x: hexagon(),
        v: REST,
    }
    .evolve(t, steps);
    let expected = modes(t);
    let mut worst = (energy(&placed) - INITIAL_ENERGY).abs();
    for i in 0..N {
        worst = worst.max(distance(placed.x[i], expected.x[i]));
        worst = worst.max(distance(placed.v[i], expected.v[i]));
    }
    worst
}

#[test]
fn two_modes_turn_before_any_collision() {
    const WINDOW: f64 = 1. / 32.;
    const PERTURB: f64 = 1. / 64.;
    let t = turn();
    let times = [t - WINDOW, t, t + WINDOW];
    for time in [t, FRAC_PI_3, FRAC_PI_2] {
        let rough = trajectory_error(time, COARSE);
        let fine = trajectory_error(time, FINE);
        assert!(fine < rough / 8. && fine < 4. / (FINE as f64).powi(2));
    }
    for steps in [COARSE, FINE] {
        for perturbation in [-PERTURB, 0., PERTURB] {
            let mut start = State {
                x: hexagon(),
                v: REST,
            };
            start.x[0][0] += perturbation;
            let [before, middle, after] = times.map(|time| start.evolve(time, steps));
            assert!(moment(&before.x, &before.v) < 0. && moment(&after.x, &after.v) > 0.);
            assert!(size(&middle.x) < size(&before.x).min(size(&after.x)));
            if perturbation == 0. {
                close(size(&middle.x), MINIMUM, 2. / (steps as f64).powi(2));
            }
        }
    }
    // A two-hop range governs this pair, not a certificate about the mean.
    let state = State {
        x: hexagon(),
        v: REST,
    };
    let [low, rising, collision] = [t, FRAC_PI_3, FRAC_PI_2].map(|time| state.evolve(time, FINE));
    let gap = |s: &State| distance(s.x[0], s.x[2]);
    let clears = |s: &State| gap(s) >= 1.;
    assert!(size(&low.x) < size(&rising.x) && size(&rising.x) < size(&collision.x));
    assert!(clears(&low) && !clears(&rising));
    assert!(gap(&collision) < 1e-5);
}

#[test]
fn the_interaction_has_no_fixed_origin_or_external_drive() {
    let origin = [2., -1., 0.5];
    let velocity = [-1., 0.5, 2.];
    let rotate = |[x, y, z]: Point| [z, x, y];
    let moving = |p: Point, t: f64| from_fn(|k| rotate(p)[k] + origin[k] + velocity[k] * t);
    let start = State {
        x: hexagon(),
        v: REST,
    };
    let shifted = State {
        x: start.x.map(|p| moving(p, 0.)),
        v: [velocity; N],
    };
    for time in [turn(), FRAC_PI_3] {
        let a = start.evolve(time, FINE);
        let b = shifted.evolve(time, FINE);
        close(energy(&a), energy(&b), ROUND_OFF);
        close(size(&a.x), size(&b.x), ROUND_OFF);
        for (p, q) in a.x.into_iter().zip(b.x) {
            close(distance(moving(p, time), q), 0., ROUND_OFF);
        }
    }
    let flat = State {
        x: start.x.map(|[x, y, _]| [x, y, 0.]),
        v: REST,
    };
    let later = flat.evolve(FRAC_PI_3, FINE);
    assert!(later.x.iter().chain(&later.v).all(|p| p[2] == 0.));
    let mut free = start.x;
    advance(&mut free, &start.v, FRAC_PI_3);
    assert_eq!(free, start.x);
    let mut diffusing = start.x;
    let dt = FRAC_PI_3 / FINE as f64;
    for _ in 0..FINE {
        let rate = force(&diffusing);
        let old = size(&diffusing);
        advance(&mut diffusing, &rate, dt);
        assert!(size(&diffusing) < old);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Report {
    velocity: Point,
    outgoing_squared: f64,
}

fn reports(s: &State) -> [Report; N] {
    from_fn(|i| Report {
        velocity: s.v[i],
        outgoing_squared: distance(s.x[i], s.x[(i + 1) % N]).powi(2),
    })
}

// Known size and reliable one-hop delivery give one record per member, in
// cyclic order. No zero-momentum assumption: subtract the collective drift.
fn curvature(inbox: &[Report]) -> Option<f64> {
    if inbox.len() != N {
        return None;
    }
    let mut sum = [0.; 3];
    let mut balance = 0.;
    for r in inbox {
        balance += dot(r.velocity, r.velocity) - r.outgoing_squared;
        for (component, v) in sum.iter_mut().zip(r.velocity) {
            *component += v;
        }
    }
    let n = N as f64;
    Some(2. * (balance - dot(sum, sum) / n) / n)
}

#[test]
fn a_restart_needs_relative_velocity_even_at_the_minimum() {
    const DURATION: f64 = 1. / 32.;
    let full = modes(turn());
    let stopped = State { x: full.x, v: REST };
    // The last unseen site can have a tangential velocity. No position,
    // other velocity, or first variation changes, but momentum is not given.
    let mut kicked = stopped;
    let [x, y, _] = kicked.x[N - 1];
    kicked.v[N - 1] = [-4. * y, 4. * x, 0.];
    let unchanged = reports(&stopped);
    let hidden = reports(&kicked);
    assert_eq!(unchanged[..N - 1], hidden[..N - 1]);
    assert_eq!(curvature(&hidden[..N - 1]), None);
    for (start, expected) in [(full, RELEASED), (stopped, STOPPED), (kicked, KICKED)] {
        assert_eq!(start.x, full.x);
        close(moment(&start.x, &start.v), 0., ROUND_OFF);
        let mut ring = reports(&start);
        for _ in 0..N {
            close(curvature(&ring).unwrap(), expected, ROUND_OFF);
            ring.rotate_left(1);
        }
        let resumed = start.evolve(DURATION, FINE);
        let change = size(&resumed.x) - size(&start.x);
        assert_eq!(change.signum(), expected.signum());
        if expected == RELEASED {
            let uninterrupted = State {
                x: hexagon(),
                v: REST,
            }
            .evolve(turn() + DURATION, FINE);
            close(size(&resumed.x), size(&uninterrupted.x), 1e-5);
        }
    }
}
