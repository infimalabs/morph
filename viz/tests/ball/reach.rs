//! Standalone native / WebAssembly replay. Neither build changes the reader.
use morph::experimental::fill::BallRadii;
use std::hint::black_box;

type Site = [f64; 3];

fn profile(sites: &[Site], now: impl Fn() -> f64) -> String {
    // For interior sites near_radius first tries all sites within twice this
    // reach. If that cell extends farther, it calls Hull::radius. Conversely,
    // a point just past the trial reach is still nearer the owner than any
    // omitted site. Convexity then gives the final cell reach > trial too.
    let trial = 1.05 * (std::f64::consts::TAU * 2. / (3. * sites.len() as f64)).cbrt();
    let mut runs: Vec<(bool, usize)> = Vec::new();
    let mut counts = [0; 2];
    let mut margin = f64::INFINITY;
    let mut order = 0xcbf29ce484222325_u64;
    let input = sites
        .iter()
        .flatten()
        .fold(order, |h, x| mix(h, x.to_bits()));
    for (i, r) in BallRadii::new(sites).unwrap() {
        let wide = r > trial;
        counts[usize::from(wide)] += 1;
        margin = margin.min((r / trial - 1.).abs());
        order = mix(order, (i as u64) * 2 + u64::from(wide));
        if let Some((last, len)) = runs.last_mut()
            && *last == wide
        {
            *len += 1;
        } else {
            runs.push((wide, 1));
        }
    }
    // Label consecutive runs before timing. Neither lookup nor a clock call
    // is added inside a cell; the runs cover the original iterator in order.
    let start = now();
    let mut cells = BallRadii::new(sites).unwrap();
    let mut at = now();
    let setup = at - start;
    let mut ms = [0.; 2];
    for &(wide, len) in &runs {
        for _ in 0..len {
            black_box(cells.next().unwrap());
        }
        let end = now();
        ms[usize::from(wide)] += end - at;
        at = end;
    }
    assert_eq!(cells.len(), 0);
    format!(
        "sites {:016x}; owner/path order {:016x}; {} trial cells, {} wider cells, {} runs; closest relative distance to trial {:.3e}; ms setup {:.2}, trial {:.2}, wider {:.2}",
        input,
        order,
        counts[0],
        counts[1],
        runs.len(),
        margin,
        setup,
        ms[0],
        ms[1]
    )
}

fn mix(h: u64, word: u64) -> u64 {
    (h ^ word).wrapping_mul(0x100000001b3)
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use std::io::Write;
    let n = 65536;
    let sites: Vec<Site> = (0..n)
        .map(|i| {
            let [turn, height, vol] = morph::cover::plastic(i, n);
            let (s, c) = (std::f64::consts::TAU * turn).sin_cos();
            let ring = 2. * (height * (1. - height)).sqrt();
            let radius = vol.cbrt();
            [ring * c, ring * s, 1. - 2. * height].map(|v| v * radius)
        })
        .collect();
    let mut file = std::io::BufWriter::new(
        std::fs::File::create(std::env::args_os().nth(1).unwrap()).unwrap(),
    );
    for x in sites.iter().flatten() {
        file.write_all(&x.to_le_bytes()).unwrap();
    }
    file.flush().unwrap();
    let epoch = std::time::Instant::now();
    println!(
        "{}",
        profile(&sites, || epoch.elapsed().as_secs_f64() * 1e3)
    );
}

#[cfg(target_arch = "wasm32")]
fn main() {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn millis() -> f64;
        fn site_count() -> usize;
        fn coordinate(index: usize) -> f64;
        fn report(text: *const u8, len: usize);
    }
    // The host exposes three coordinates per site and a clock with no inputs.
    let count = unsafe { site_count() };
    let sites: Vec<Site> = (0..count)
        .map(|i| std::array::from_fn(|k| unsafe { coordinate(3 * i + k) }))
        .collect();
    let text = profile(&sites, || unsafe { millis() });
    // The page copies these bytes synchronously, before the string drops.
    unsafe { report(text.as_ptr(), text.len()) };
}

#[test]
fn ball_replay_charges_each_path_in_site_order() {
    // The first cell contains the opposite pole; the second is a small cap.
    let sites = [[0.75, 0., 0.], [0.875, 0., 0.]];
    let tick = std::cell::Cell::new(0);
    let text = profile(&sites, || {
        let i = tick.get();
        tick.set(i + 1);
        [0., 1., 3., 7.][i]
    });
    assert!(text.contains("1 trial cells, 1 wider cells, 2 runs;"));
    assert!(text.ends_with("ms setup 1.00, trial 4.00, wider 2.00"));
}
