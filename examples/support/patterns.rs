//! Three 64×64 byte planes, each with sixteen copies of every byte.
pub(super) const WIDTH: usize = 64;

pub(super) fn planes() -> impl Iterator<Item = (&'static str, [u8; WIDTH * WIDTH])> {
    type Column = fn(usize, usize) -> usize;
    let layouts: [(&str, Column); 3] = [
        ("diagonal", |x, y| (x + y) % WIDTH),
        ("ramp", |x, _| x),
        ("weave", |x, _| x / 2 + (x % 2) * (WIDTH / 2)),
    ];
    layouts.into_iter().map(|(name, column)| {
        let pixels = std::array::from_fn(|i| {
            let (x, y) = (i % WIDTH, i / WIDTH);
            (4 * column(x, y) + y / 16) as u8
        });
        (name, pixels)
    })
}
