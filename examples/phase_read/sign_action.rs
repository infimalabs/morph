//! One noisy sign and a common action, with no estimate of the full scene.
#[cfg(test)]
#[path = "sign_action_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ray(i64, i64);

impl Ray {
    fn minus(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }

    const fn scale(self, by: i64) -> Self {
        Self(self.0 * by, self.1 * by)
    }

    fn dot(self, rhs: Self) -> i64 {
        self.0 * rhs.0 + self.1 * rhs.1
    }

    fn cross(self, rhs: Self) -> i64 {
        self.0 * rhs.1 - self.1 * rhs.0
    }

    fn perpendicular(self) -> Self {
        Self(-self.1, self.0)
    }
}

#[derive(Clone, Copy)]
enum Menu {
    Plane,
    Wedge(Ray, Ray),          // Counterclockwise, strictly less than a half turn.
    Discrete(&'static [Ray]), // No directions between mounts.
}

const X: Ray = Ray(1, 0);
const Y: Ray = Ray(0, 1);
const QUADRANT: Menu = Menu::Wedge(X, Y);
const AXES: Menu = Menu::Discrete(&[X, Y]);
const POS: i64 = 1;
const NEG: i64 = -1;

fn in_wedge(ray: Ray, lo: Ray, hi: Ray) -> bool {
    if lo == hi {
        lo.cross(ray) == 0 && lo.dot(ray) > 0
    } else {
        lo.cross(ray) >= 0 && ray.cross(hi) >= 0
    }
}

#[derive(Clone, Copy)]
struct Scene(Ray, i64);

impl Scene {
    fn signed(self, polarity: i64) -> Ray {
        self.0.scale(self.1 * polarity)
    }
}

// Error is a nonnegative rational numerator / denominator. Comparisons are
// exact on the small integer catalogue, with no normalization roundoff.
#[derive(Clone, Copy)]
struct Error(i64, i64);

#[derive(Clone, Copy, Debug)]
struct View {
    ray: Ray,
    polarity: i64,
    projection: i64,
}

impl View {
    fn margin_sq(self) -> (i128, i128) {
        (
            i128::from(self.projection).pow(2),
            i128::from(self.ray.dot(self.ray)),
        )
    }

    fn clears(self, Error(num, den): Error) -> bool {
        let (sq, norm) = self.margin_sq();
        sq * i128::from(den).pow(2) > norm * i128::from(num).pow(2)
    }
}

// Between wedge boundaries and a switch of minimizing scene, the objective
// is one cosine. A positive maximum there points at the minimizing scene.
fn positive_margin(scenes: &[Scene], menu: Menu, polarity: i64) -> Option<View> {
    let mut best: Option<View> = None;
    let mut consider = |ray: Ray| {
        if ray == Ray(0, 0) || matches!(menu, Menu::Wedge(lo, hi) if !in_wedge(ray, lo, hi)) {
            return;
        }
        let projection = scenes
            .iter()
            .map(|&s| ray.dot(s.signed(polarity)))
            .min()
            .unwrap();
        if projection <= 0 {
            return;
        }
        let next = View {
            ray,
            polarity,
            projection,
        };
        let (a, b) = next.margin_sq();
        if best.is_none_or(|old| {
            let (c, d) = old.margin_sq();
            a * d > c * b
        }) {
            best = Some(next);
        }
    };
    match menu {
        Menu::Plane => {}
        Menu::Wedge(lo, hi) => [lo, hi].into_iter().for_each(&mut consider),
        Menu::Discrete(mounts) => {
            mounts.iter().copied().for_each(consider);
            return best;
        }
    }
    for (i, &scene) in scenes.iter().enumerate() {
        let signed = scene.signed(polarity);
        consider(signed);
        for &other in &scenes[..i] {
            let normal = signed.minus(other.signed(polarity)).perpendicular();
            consider(normal);
            consider(normal.scale(NEG));
        }
    }
    best
}

fn steer(scenes: &[Scene], menu: Menu, error: Error, invert: bool) -> Option<View> {
    [POS, NEG]
        .into_iter()
        .take(if invert { 2 } else { 1 })
        .find_map(|polarity| {
            positive_margin(scenes, menu, polarity).filter(|view| view.clears(error))
        })
}

// A hold is not a certified action. Probe and act take distinct slots; the
// read is charged even if the terminal slot is gone. The fixed mount pays
// no steering charge. These are chosen fixture prices, not geometric units.
const READ: u8 = 1;
const STEER: u8 = 1;
const ACT: u8 = 1;

#[derive(Debug, PartialEq, Eq)]
struct Delivery {
    charge: u8,
    action: Option<i64>,
}

fn constant(scenes: &[Scene]) -> Option<Delivery> {
    let action = scenes.first()?.1;
    scenes
        .iter()
        .all(|scene| scene.1 == action)
        .then_some(Delivery {
            charge: ACT,
            action: Some(action),
        })
}

fn issue(scene: Scene, view: View, error: f64, slots: u8, steered: bool) -> Delivery {
    let charge = READ + u8::from(steered) * STEER;
    let voltage = view.ray.dot(scene.0) as f64 / (view.ray.dot(view.ray) as f64).sqrt() + error;
    let action = if slots > 1 && voltage != 0.0 {
        Some(if voltage > 0.0 {
            view.polarity
        } else {
            -view.polarity
        })
    } else {
        None
    };
    Delivery {
        charge: charge + u8::from(action.is_some()) * ACT,
        action,
    }
}

const QUARTER: Error = Error(1, 4);
const ZERO: Error = Error(0, 1);
const TRIANGLE: [Scene; 3] = [
    Scene(Ray(2, 0), POS),
    Scene(Ray(0, 2), POS),
    Scene(Ray(1, 1), NEG),
];
const PERTURBED: [Scene; 3] = [TRIANGLE[0], TRIANGLE[1], Scene(Ray(-1, 1), NEG)];
const AXIS_CASE: [Scene; 2] = [Scene(X, POS), Scene(Y.scale(NEG), NEG)];
const INVERTED: [Scene; 2] = [Scene(Ray(-1, 0), POS), Scene(Y, NEG)];

pub(super) fn demo() {
    println!(
        "origin inside signed triangle: {:?}",
        steer(&TRIANGLE, Menu::Plane, ZERO, false)
    );
    let view = steer(&PERTURBED, Menu::Plane, QUARTER, false).unwrap();
    let (sq, norm) = view.margin_sq();
    println!(
        "outside-cone scene: ray {:?}, margin² {sq}/{norm}",
        view.ray
    );
    println!(
        "same scenes, free final slot: {:?}",
        issue(PERTURBED[2], view, 0.25, 2, true)
    );
    println!(
        "same scenes, shared final slot: {:?}",
        issue(PERTURBED[2], view, 0.25, 1, true)
    );
    println!(
        "convex quadrant vs axes only: {:?} vs {:?}",
        steer(&AXIS_CASE, QUADRANT, QUARTER, false),
        steer(&AXIS_CASE, AXES, QUARTER, false)
    );
    let fixed = positive_margin(&AXIS_CASE, Menu::Wedge(Ray(1, 1), Ray(1, 1)), POS).unwrap();
    println!(
        "unchanged fixed diagonal: {:?}",
        issue(AXIS_CASE[0], fixed, -0.25, 2, false)
    );
    println!("only one chute remains: {:?}", constant(&AXIS_CASE[..1]));
    let inverted = steer(&INVERTED, QUADRANT, QUARTER, true).unwrap();
    println!(
        "wired vs free polarity: {:?} vs {}; action with 1 vs 2 slots: {:?} vs {:?}",
        steer(&INVERTED, QUADRANT, QUARTER, false),
        inverted.polarity,
        issue(INVERTED[0], inverted, 0.25, 1, true),
        issue(INVERTED[0], inverted, 0.25, 2, true),
    );
}
