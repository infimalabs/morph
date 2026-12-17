//! Replay the Lab twin-shadow mixer on three complex channels without a camera.

use std::array::from_fn;

type Vector = [f64; 3];

/// The area detector's signed contrasts and the power used to normalize them.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// Twice the cross product of the mixed real and imaginary parts, divided by power.
    pub q: [f64; 3],
    /// Unattenuated sum of squared amplitudes, including the reference.
    pub power: f64,
}

/// Mix `real + i imaginary` in time order; the real reference `t` bypasses the mixer.
/// `T` sends `(a,b,c)` to `(b,c,a+b)`, `G` to `(b,a+b,-c)`. An empty word reads
/// the input. Keep the input to try a different word: the reading alone won't do.
/// Use unit-scale amplitudes. Returns `None` for an unknown step, more than
/// 24 steps, or a zero or non-finite power or non-finite contrast.
///
/// ```
/// use morph_viz::scene::mixer::measure;
/// let detect = |y, word| measure(0.5, [0.5, y, 0.], [0., 0.5, 0.], word).unwrap();
/// assert_eq!(detect(0.5, "").q, detect(-0.5, "").q);
/// assert_eq!(detect(0.5, "T").q, [0., 0.25, 0.]);
/// assert_eq!(detect(-0.5, "T").q, [0., 0.5, 0.]);
/// ```
pub fn measure(t: f64, real: Vector, imaginary: Vector, word: &str) -> Option<Reading> {
    if word.len() > 24 || !word.bytes().all(|s| matches!(s, b'T' | b'G')) {
        return None;
    }
    let map = prefixes(word.bytes()).last()?;
    let u = map.apply(real);
    let v = map.apply(imaginary);
    let power = t * t + dot(u, u) + dot(v, v);
    if power == 0. || !power.is_finite() {
        return None;
    }
    let q = map.area(cross(real, imaginary)).map(|x| 2. * x / power);
    q.iter()
        .all(|x| x.is_finite())
        .then_some(Reading { q, power })
}

pub(super) fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross([a, b, c]: Vector, [x, y, z]: Vector) -> Vector {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

#[derive(Clone, Copy)]
pub(super) struct Map([Vector; 3]);

impl Map {
    pub fn apply(self, x: Vector) -> Vector {
        self.0.map(|row| dot(row, x))
    }

    // Both steps have determinant one. The cofactor matrix transports
    // the area directly, even when the mixed columns nearly coincide.
    pub fn area(self, x: Vector) -> Vector {
        let [a, b, c] = self.0;
        Self([cross(b, c), cross(c, a), cross(a, b)]).apply(x)
    }
}

// Advance the integer rows, not the rounded inputs. They stay exact for
// every 24-step word. The first item is always the unmodified launch.
pub(super) fn prefixes(mut steps: impl Iterator<Item = u8>) -> impl Iterator<Item = Map> {
    let identity = Map([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
    std::iter::successors(Some(identity), move |&Map([a, b, c])| {
        let step = steps.next()?;
        let sum = from_fn(|i| a[i] + b[i]);
        Some(Map(if step == b'T' {
            [b, c, sum]
        } else {
            [b, sum, c.map(|x| -x)]
        }))
    })
}
