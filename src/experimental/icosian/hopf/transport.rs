use super::{ONE, Q, ZERO, bar, mul, norm, tap};

mod noise;

const I: Q = [0, 1, 0, 0];
const J: Q = [0, 0, 1, 0];
const K: Q = [0, 0, 0, 1];

fn scale(q: Q, by: i128) -> Q {
    q.map(|x| x * by)
}

fn plus(a: Q, b: Q) -> Q {
    std::array::from_fn(|i| a[i] + b[i])
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn reduce(q: Q, den: i128) -> (Q, i128) {
    let common = q.into_iter().fold(den, gcd);
    (q.map(|x| x / common), den / common)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reading {
    cross: Q,
    height: i128,
    den: i128,
}

impl Reading {
    fn new(cross: Q, height: i128, den: i128) -> Self {
        let common = cross.into_iter().fold(gcd(height, den), gcd);
        Self {
            cross: cross.map(|x| x / common),
            height: height / common,
            den: den / common,
        }
    }

    fn from_pair([p, q]: [Q; 2]) -> Self {
        let (cross, height) = tap(p, q);
        Self::new(cross, height, norm(p) + norm(q))
    }

    fn anchor(self) -> usize {
        usize::from(self.height < 0)
    }
}

struct Chart {
    anchor: usize,
    coeff: [Q; 2], // A homogeneous pair obtained only from the reading.
}

impl Chart {
    fn at(reading: Reading, anchor: usize) -> Option<Self> {
        let coeff = if anchor == 0 {
            [scale(ONE, reading.den + reading.height), bar(reading.cross)]
        } else {
            [reading.cross, scale(ONE, reading.den - reading.height)]
        };
        (coeff[anchor] != ZERO).then_some(Self { anchor, coeff })
    }

    fn mixed(&self, a: i128, b: i128) -> [Q; 2] {
        let [p, q] = self.coeff;
        [
            plus(scale(p, a), scale(q, -b)),
            plus(scale(p, b), scale(q, a)),
        ]
    }

    fn forecast(&self, turn: [Q; 2], axis: Option<Axis>) -> Option<Reading> {
        let [p, q] = self.coeff;
        let current = Reading::from_pair(self.coeff);
        if current.cross == ZERO {
            return Some(current);
        }
        let [a, b] = turn; // Each turn numerator has the same squared norm.
        let relative = mul(a, bar(b));
        let (mapped, den) = if relative[1..] == [0; 3] {
            (relative, 1)
        } else {
            axis?.map(relative)?
        };
        let cross = scale(mul(mul(p, mapped), bar(q)), 2);
        let scale = den * norm(a);
        Some(Reading::new(
            cross,
            (norm(p) - norm(q)) * scale,
            (norm(p) + norm(q)) * scale,
        ))
    }
}

#[derive(Clone, Copy)]
struct Axis {
    index: usize,
    image: Q,
    den: i128,
}

impl Axis {
    fn measured(index: usize, denominator: Q) -> Self {
        let mut direction = ZERO;
        direction[index] = 1;
        Self {
            index,
            image: direction,
            den: 1,
        }
        .transport(denominator)
    }

    fn transport(self, left: Q) -> Self {
        let (image, den) = reduce(mul(mul(left, self.image), bar(left)), self.den * norm(left));
        Self { image, den, ..self }
    }

    fn map(self, [s, x, y, z]: Q) -> Option<(Q, i128)> {
        let direction = [0, x, y, z];
        if (1..4).any(|i| i != self.index && direction[i] != 0) {
            return None;
        }
        let image = plus(
            scale(ONE, s * self.den),
            scale(self.image, direction[self.index]),
        );
        Some((image, self.den))
    }

    fn right(self, turn: Q) -> Option<Self> {
        let mut direction = ZERO;
        direction[self.index] = 1;
        let (image, den) = self.map(mul(mul(turn, direction), bar(turn)))?;
        let (image, den) = reduce(image, den * norm(turn));
        Some(Self { image, den, ..self })
    }
}

struct Carry {
    reading: Reading,
    axis: Option<Axis>,
}

impl Carry {
    fn restore(reading: Reading, binding: u32, saved: (u32, Axis)) -> Self {
        Self {
            reading,
            axis: (binding == saved.0).then_some(saved.1),
        }
    }

    fn chart(&self) -> Chart {
        Chart::at(self.reading, self.reading.anchor()).unwrap()
    }

    fn mixed(self, a: i128, b: i128) -> Self {
        let coeff = self.chart().mixed(a, b);
        let reading = Reading::from_pair(coeff);
        let axis = self
            .axis
            .map(|axis| axis.transport(coeff[reading.anchor()]));
        Self { reading, axis }
    }

    fn advance(self, turn: [Q; 2]) -> Option<Self> {
        let chart = self.chart();
        let reading = chart.forecast(turn, self.axis)?;
        let axis = self.axis.and_then(|axis| axis.right(turn[chart.anchor]));
        Some(Self { reading, axis })
    }
}

fn right([p, q]: [Q; 2], [a, b]: [Q; 2]) -> [Q; 2] {
    [mul(p, a), mul(q, b)]
}

fn assert_charts(carry: &Carry, full: [Q; 2], turn: [Q; 2]) {
    assert_eq!(carry.reading, Reading::from_pair(full));
    let best = carry.chart();
    for anchor in 0..2 {
        let chart = Chart::at(carry.reading, anchor);
        assert_eq!(chart.is_some(), full[anchor] != ZERO);
        if let Some(chart) = chart {
            assert_eq!(Reading::from_pair(chart.coeff), carry.reading);
            let axis = carry.axis.map(|axis| axis.transport(best.coeff[anchor]));
            assert_eq!(
                chart.forecast(turn, axis),
                Some(Reading::from_pair(right(full, turn)))
            );
        }
    }
}

#[test]
fn hopf_transport_known_and_late_queries_require_different_state() {
    let mut initial = None;
    let pairs = [ONE, I, J, K].map(|u| {
        let full = [scale(u, 3), scale(u, 4)];
        let reading = Reading::from_pair(full);
        assert_eq!(reading, *initial.get_or_insert(reading));
        let anchor = reading.anchor();
        [I, J].map(|axis| {
            let index = axis.into_iter().position(|x| x == 1).unwrap();
            let turn = [axis, ONE];
            let direct = Reading::from_pair(right(full, turn));
            let chart = Chart::at(reading, anchor).unwrap();
            assert_eq!(chart.forecast(turn, None), None);
            assert_eq!(
                chart.forecast(turn, Some(Axis::measured(index, full[anchor]))),
                Some(direct)
            );
            direct.cross[index] > 0
        })
    });
    assert_eq!(
        pairs,
        [[true, true], [true, false], [false, true], [false, false]]
    );
    let valid = |codes: [u8; 4], queries: &[usize]| {
        (0..4).all(|a| {
            (0..a).all(|b| {
                codes[a] != codes[b] || queries.iter().all(|&j| pairs[a][j] == pairs[b][j])
            })
        })
    };
    // For each known query, keep its answer. When the query arrives later,
    // check every one-bit assignment and store two bits for the passing arm.
    for j in 0..2 {
        assert!(valid(pairs.map(|x| u8::from(x[j])), &[j]));
    }
    for code in 0..(1 << pairs.len()) {
        assert!(!valid(std::array::from_fn(|i| (code >> i) & 1), &[0, 1]));
    }
    assert!(valid(
        pairs.map(|[x, y]| 2 * u8::from(x) + u8::from(y)),
        &[0, 1]
    ));
}

#[test]
fn hopf_transport_checks_each_step_in_both_charts() {
    let mut full = [scale(I, 3), scale(J, 4)];
    let reading = Reading::from_pair(full);
    let mut carry = Carry::restore(reading, 1, (1, Axis::measured(1, full[1])));
    assert_eq!(carry.chart().anchor, 1);
    let turn = [I, ONE];
    assert_charts(&carry, full, turn);
    carry = carry.advance(turn).unwrap();
    full = right(full, turn);
    assert_charts(&carry, full, turn);

    // Real orthogonal mixing, (3,-4;4,3)/5. Omit the common denominator.
    carry = carry.mixed(3, 4);
    let [p, q] = full;
    full = [
        plus(scale(p, 3), scale(q, -4)),
        plus(scale(p, 4), scale(q, 3)),
    ];
    assert_eq!(carry.chart().anchor, 0);
    assert_charts(&carry, full, turn);

    // The new denominator takes a non-real right turn itself; it preserves i.
    carry = carry.advance(turn).unwrap();
    full = right(full, turn);
    assert_charts(&carry, full, turn);
    assert_eq!(carry.chart().forecast([J, ONE], carry.axis), None);

    // A common right turn always preserves the tap, but can invalidate a
    // saved axis for the next command. h i h^-1 = j for h=(1+k)/sqrt(2).
    let h = plus(ONE, K);
    let same = carry.reading;
    let lost = carry.advance([h; 2]).unwrap();
    full = right(full, [h; 2]);
    assert_eq!(lost.reading, same);
    assert_eq!(lost.reading, Reading::from_pair(full));
    assert_eq!(lost.chart().forecast(turn, lost.axis), None);
}

#[test]
fn hopf_transport_poles_hide_the_axis_until_mixing() {
    for anchor in 0..2 {
        let mut opened = [None; 2];
        for (i, u) in [ONE, J].into_iter().enumerate() {
            let mut full = [ZERO; 2];
            full[anchor] = u;
            let reading = Reading::from_pair(full);
            let saved = (42, Axis::measured(1, u));
            let held = Carry::restore(reading, 42, saved);
            let stale = Carry::restore(reading, 43, saved);
            assert_charts(&held, full, [I, J]);
            assert_eq!(stale.chart().forecast([I, J], stale.axis), Some(reading));
            let carry = held.mixed(3, 4);
            let [p, q] = full;
            let after = [
                plus(scale(p, 3), scale(q, -4)),
                plus(scale(p, 4), scale(q, 3)),
            ];
            assert_charts(&carry, after, [I, ONE]);
            let stale = stale.mixed(3, 4);
            assert_eq!(stale.reading, carry.reading);
            assert_eq!(stale.chart().forecast([I, ONE], stale.axis), None);
            opened[i] = Some((carry.reading, Reading::from_pair(right(after, [I, ONE]))));
        }
        let (a, next_a) = opened[0].unwrap();
        let (b, next_b) = opened[1].unwrap();
        assert_eq!(a, b);
        assert_ne!(next_a, next_b);
    }
}
