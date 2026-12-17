//! Scorer only: unlike any fitted arm, this reference knows the generator's
//! initial native state and its future regime schedule. Never read target data
//! while constructing its forecast.
use super::{ALIAS_EDGE, CAMERA_EDGE, HORIZONS, Point, alias, camera, mixture, point};
use std::array;

#[derive(Clone, Copy)]
pub(super) enum Generator {
    Mixed { seed: [i128; 2], switch: bool },
    Line { fork: bool },
}

impl Generator {
    fn start(self) -> [i128; 2] {
        match self {
            Self::Mixed { seed, .. } => seed,
            Self::Line { .. } => [0, 0],
        }
    }

    fn advance(self, [x, y]: [i128; 2], target: usize) -> [i128; 2] {
        match self {
            Self::Mixed { .. } => [x + 2, -y],
            Self::Line { fork } => [x + 1, if fork && target == ALIAS_EDGE { -1 } else { -y }],
        }
    }

    pub(super) fn predict(self, mut native: [i128; 2], origin: usize, h: usize) -> Point {
        for next in origin + 1..=origin + h {
            native = self.advance(native, next);
        }
        match self {
            Self::Mixed { switch, .. } => {
                let [u, v] = camera(origin + h, switch);
                point(array::from_fn(|i| native[0] * u[i] + native[1] * v[i]))
            }
            Self::Line { .. } => point(native),
        }
    }

    pub(super) fn report(self, len: usize) {
        let edge = match self {
            Self::Mixed { switch: true, .. } => Some(CAMERA_EDGE),
            Self::Line { fork: true } => Some(ALIAS_EDGE),
            _ => None,
        };
        println!(
            "  planted generator ceiling (not a learner): native state, law and future regime labels supplied; outside work comparisons"
        );
        for h in HORIZONS {
            let mut native = self.start();
            let (mut exact, mut crossed, mut exact_crossed) = (0, 0, 0);
            let origins = len.saturating_sub(h);
            for origin in 0..origins {
                let target = origin + h;
                let prediction = self.predict(native, origin, h);
                let actual = match self {
                    Self::Mixed { seed, switch } => mixture(target, seed, switch),
                    Self::Line { fork } => alias(target, fork),
                };
                let hit = usize::from(prediction == actual);
                exact += hit;
                if edge.is_some_and(|e| origin < e && e <= target) {
                    crossed += 1;
                    exact_crossed += hit;
                }
                native = self.advance(native, origin + 1);
            }
            println!(
                "    h={h}: exact={exact}/{origins}; issued before edge and landing on/after it={exact_crossed}/{crossed}"
            );
        }
    }
}
