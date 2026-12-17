//! Deal the crystal and the walk at the heptagon's rests and time a dot;
//! the same loop runs native and in WebAssembly.
use morph::cover;
use std::{fmt::Write, hint::black_box};

const COUNTS: [u64; 4] = [500_000, 1 << 20, 1 << 22, 1 << 24];
const PASSES: usize = 7;

fn sums(dots: impl Iterator<Item = [f64; 3]>) -> [f64; 3] {
    dots.fold([0.; 3], |[a, b, c], [turn, height, rank]| {
        [a + turn, b + height, c + rank]
    })
}

/// Least nanoseconds per dot and separate sums of turn, height and rank.
fn timed(now: &impl Fn() -> f64, deal: impl Fn() -> [f64; 3], count: u64) -> (f64, [f64; 3]) {
    let mut least = f64::INFINITY;
    let mut sum = [0.; 3];
    for _ in 0..PASSES {
        let start = now();
        sum = black_box(deal());
        least = least.min(now() - start);
    }
    (least * 1e6 / count as f64, sum)
}

/// `now` reads milliseconds.
fn profile(now: impl Fn() -> f64) -> String {
    let seven = cover::real_rests([-1, -2, 1]).expect("the heptagon's rests");
    let mut text = String::new();
    for count in COUNTS {
        let count = black_box(count);
        let crystal = || sums(cover::crystal(count));
        let walk = || sums(cover::rests(seven, count).expect("the walk at the heptagon's rests"));
        let (a, crystal) = timed(&now, crystal, count);
        let (b, walk) = timed(&now, walk, count);
        writeln!(
            text,
            "{count} dots: crystal {a:.2} ns a dot, sums {crystal:?}; \
             walk at rests {b:.2} ns a dot, sums {walk:?}"
        )
        .unwrap();
    }
    text
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let epoch = std::time::Instant::now();
    print!("{}", profile(|| epoch.elapsed().as_secs_f64() * 1e3));
}

#[cfg(target_arch = "wasm32")]
fn main() {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn millis() -> f64;
        fn report(text: *const u8, len: usize);
    }
    // The host's clock takes no arguments and only returns a timestamp.
    let text = profile(|| unsafe { millis() });
    // The host copies these bytes before this returns, while the string lives.
    unsafe { report(text.as_ptr(), text.len()) };
}

#[test]
fn time_per_dot_uses_the_fastest_pass_and_keeps_three_separate_sums() {
    let tick = std::cell::Cell::new(0);
    let now = || {
        let i = tick.get();
        tick.set(i + 1);
        [0., 6., 10., 12.].get(i).copied().unwrap_or(10. * i as f64)
    };
    let deal = || sums([[1., 2., 3.], [5., 7., 9.]].into_iter());
    assert_eq!(timed(&now, deal, 2), (1_000_000., [6., 9., 12.]));
}
