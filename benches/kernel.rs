use morph::credit::{Credit, Share, serve};
use morph::cubic::{CubicStep, Orientation};
use morph::partition::Partition;
use morph::{LogScale, cut, split, turn};
use std::hint::black_box;
use std::time::Instant;

fn measure(label: &str, steps: usize, mut run: impl FnMut()) {
    run();
    let mut times = [0.0; 9];
    for time in &mut times {
        let start = Instant::now();
        run();
        *time = start.elapsed().as_secs_f64() * 1e9 / steps as f64;
    }
    times.sort_by(f64::total_cmp);
    println!(
        "{label:26} {:8.3} ns/op   [{:.3}, {:.3}]   n={steps}",
        times[4], times[0], times[8]
    );
}

fn main() {
    let changes = black_box([0.125, -0.0625, -0.125, 0.0625]);
    let scales = changes.map(|x| LogScale::from_ln(x).unwrap());
    let hot = 1 << 22;
    let cold = 1 << 18;
    println!("Median and full range of 9 elapsed-time samples after one warmup");
    measure("raw log addition", hot, || {
        let inputs = black_box(&scales);
        let mut state = black_box(0.0);
        for i in 0..hot {
            state += inputs[i % 4].ln();
        }
        black_box(state);
    });
    measure("checked log composition", hot, || {
        let inputs = black_box(&scales);
        let mut state = black_box(LogScale::IDENTITY);
        for i in 0..hot {
            state = state.compose(inputs[i % 4]).unwrap();
        }
        black_box(state);
    });
    measure("binary share pair", cold, || {
        for i in 0..cold {
            black_box(split::shares(black_box(scales[i % 4])));
        }
    });
    measure("split margin", cold, || {
        for i in 0..cold {
            black_box(split::margin(black_box(scales[i % 4])));
        }
    });
    let cuts = black_box([0.05, 0.36, 0.5, 0.9]);
    measure("cut transport", cold, || {
        for i in 0..cold {
            black_box(cut::transport(
                black_box(cuts[i % 4]),
                black_box(scales[i % 4]),
            ));
        }
    });
    let charges = black_box([-2.0, -0.25, 1.0, 2.0]);
    measure("cubic charge to log scale", cold, || {
        for i in 0..cold {
            let step = CubicStep::new(black_box(charges[i % 4]), Orientation::Forward).unwrap();
            black_box(step.scale());
        }
    });
    let ends: [u64; 16] = std::array::from_fn(|cell| (cell as u64 + 1) << 28);
    let owners = Partition::from_ends(black_box(&ends)).unwrap();
    measure("golden turn to owner", cold, || {
        for i in 0..cold {
            let unit = turn::rank(turn::golden(black_box(i as u64)), owners.total());
            black_box(owners.locate(unit));
        }
    });
    let offers = black_box([
        Share::of(1, 3),
        Share::of(3, 1),
        Share::of(1, 2),
        Share::of(5, 1),
    ]);
    measure("credit grant", hot, || {
        let mut credit = black_box(Credit::EVEN);
        let mut granted = 0u64;
        for i in 0..hot {
            let (grant, carried) = credit.grant(3, offers[i % 4].unwrap());
            granted = granted.wrapping_add(grant);
            credit = carried;
        }
        black_box((granted, credit));
    });
    let sixteenths: [u64; 16] = std::array::from_fn(|cell| (cell as u64 + 1) << 28);
    let shares = black_box(Partition::from_ends(&sixteenths).unwrap());
    let mut owed = black_box([0i64; 16]);
    measure("serve one of sixteen", cold, || {
        for _ in 0..cold {
            black_box(serve(&mut owed, shares));
        }
    });
}
