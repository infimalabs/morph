use morph::experimental::bend::Bend;

pub(super) type Point = [f64; 3];

pub(super) fn at(bend: Bend, shares: Point, amount: f64) -> Point {
    bend.place(&shares, amount).unwrap()
}

pub(super) fn distance(a: Point, b: Point) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b) * (a - b))
        .sum::<f64>()
        .sqrt()
}
