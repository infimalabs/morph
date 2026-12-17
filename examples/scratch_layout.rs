//! Test whether fixed irrational-turn layouts limit contiguous erasures.
use morph::turn::{golden, plastic};
use std::collections::BTreeMap;

const SIZES: [usize; 4] = [47, 48, 53, 64];
const AREAS: [usize; 2] = [16, 36];
const TUNED_SIZE: usize = 48;
const REPAIR: usize = 2;
const RANDOM_SEED: u64 = 1811;
/// Fixed odd step approximating a turn of `1 / sqrt(2)` on the u64 grid.
const ROOT_TWO: u64 = 0xB504_F333_F9DE_6485;

#[derive(Clone)]
struct Patch {
    name: &'static str,
    offsets: Vec<(usize, usize)>,
}

#[derive(Clone, Copy)]
struct Score {
    worst: usize,
    survived: usize,
    total: usize,
}

#[derive(Clone, Copy)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn shapes(area: usize) -> Vec<Patch> {
    let side = (area as f64).sqrt() as usize;
    assert_eq!(side * side, area);
    let line = |dx: usize, dy: usize| (0..area).map(|i| (dx * i, dy * i)).collect();
    vec![
        Patch {
            name: "horizontal",
            offsets: line(1, 0),
        },
        Patch {
            name: "vertical",
            offsets: line(0, 1),
        },
        Patch {
            name: "diagonal+",
            offsets: line(1, 1),
        },
        Patch {
            name: "diagonal-",
            offsets: (0..area).map(|i| (i, area - 1 - i)).collect(),
        },
        Patch {
            name: "square",
            offsets: (0..side)
                .flat_map(|y| (0..side).map(move |x| (x, y)))
                .collect(),
        },
        Patch {
            name: "wide-slab",
            offsets: (0..2)
                .flat_map(|y| (0..area / 2).map(move |x| (x, y)))
                .collect(),
        },
        Patch {
            name: "tall-slab",
            offsets: (0..area / 2)
                .flat_map(|y| (0..2).map(move |x| (x, y)))
                .collect(),
        },
        Patch {
            name: "slope-2",
            offsets: line(1, 2),
        },
        Patch {
            name: "slope-half",
            offsets: line(2, 1),
        },
    ]
}

fn score(labels: &[usize], size: usize, patch: &Patch) -> Score {
    let mut worst = 0;
    let mut survived = 0;
    let mut counts = vec![0_u8; size];
    for origin_y in 0..size {
        for origin_x in 0..size {
            counts.fill(0);
            let mut local = 0;
            for &(dx, dy) in &patch.offsets {
                let x = (origin_x + dx) % size;
                let y = (origin_y + dy) % size;
                let label = labels[y * size + x];
                counts[label] += 1;
                local = local.max(usize::from(counts[label]));
            }
            worst = worst.max(local);
            survived += usize::from(local <= REPAIR);
        }
    }
    Score {
        worst,
        survived,
        total: size * size,
    }
}

fn lattice(size: usize, coefficient: usize) -> Vec<usize> {
    (0..size * size)
        .map(|cell| {
            let x = cell % size;
            let y = cell / size;
            (x + coefficient * y) % size
        })
        .collect()
}

fn balanced_random(size: usize) -> Vec<usize> {
    let mut labels: Vec<_> = (0..size * size).map(|cell| cell % size).collect();
    let mut rng = Rng(RANDOM_SEED);
    for end in (1..labels.len()).rev() {
        labels.swap(end, rng.next() as usize % (end + 1));
    }
    labels
}

fn turn_layout(size: usize, steps: (u64, u64)) -> Vec<usize> {
    let order = |step: u64| {
        let mut indices: Vec<_> = (0..size).collect();
        indices.sort_unstable_by_key(|&i| (i as u64).wrapping_mul(step));
        indices
    };
    let xs = order(steps.0);
    let ys = order(steps.1);
    let mut labels = vec![0; size * size];
    for (ry, y) in ys.into_iter().enumerate() {
        let row = &mut labels[y * size..(y + 1) * size];
        for (rx, &x) in xs.iter().enumerate() {
            row[x] = (rx + ry) % size;
        }
    }
    labels
}

fn worst_for_layout(labels: &[usize], size: usize) -> (usize, usize) {
    let mut largest = 0;
    let mut sum = 0;
    for area in AREAS {
        let area_worst = shapes(area)
            .iter()
            .map(|patch| score(labels, size, patch).worst)
            .max()
            .unwrap();
        largest = largest.max(area_worst);
        sum += area_worst;
    }
    (largest, sum)
}

fn tuned_coefficient() -> usize {
    (1..TUNED_SIZE)
        .min_by_key(|&coefficient| {
            let (largest, sum) = worst_for_layout(&lattice(TUNED_SIZE, coefficient), TUNED_SIZE);
            (largest, sum, coefficient)
        })
        .unwrap()
}

fn main() {
    let tuned = tuned_coefficient();
    println!(
        "Scratch layout: wrapping square sheets {:?}, one codeword per row count; equal-area patches {:?}; repair {} erasures/codeword. Every patch origin is scored. Balanced random seed {}.",
        SIZES, AREAS, REPAIR, RANDOM_SEED
    );
    println!(
        "The ordinary lattice coefficient is tuned only on {}x{} by minimizing (largest loss over both areas and all shapes, sum of the two area worsts, coefficient). Chosen layout: x+{}y mod {}. Sizes 47, 53 and 64 are untuned transfer sizes.",
        TUNED_SIZE, TUNED_SIZE, tuned, TUNED_SIZE
    );
    println!(
        "Each axis is ranked by sorting its N turn positions, not by binning their phases. Add the ranks mod N: every row contains every codeword once. Golden uses morph::turn::golden plus odd root-two step 0x{ROOT_TWO:016x}; plastic uses the two morph::turn::plastic coordinates."
    );
    println!(
        "Gate fixed before transfer scoring: a turn is useful only if it is no worse than the tuned lattice on size 48 at both areas and strictly better on every untuned size and area. Survival at repair={} is diagnostic only.",
        REPAIR
    );
    println!("row size tuned area shape layout worst_loss survived patches fraction");
    let summaries = score_layouts(tuned);
    print_summary(&summaries, tuned);
}

type Scores = BTreeMap<(usize, usize, &'static str), Score>;

fn score_layouts(tuned: usize) -> Scores {
    let mut summaries = Scores::new();
    for size in SIZES {
        let row: Vec<_> = (0..size * size).map(|cell| cell / size).collect();
        let diagonal: Vec<_> = (0..size * size)
            .map(|cell| (cell % size + cell / size) % size)
            .collect();
        let random = balanced_random(size);
        let fixed_seven = lattice(size, 7);
        let tuned_lattice = lattice(size, tuned);
        let layouts = [
            ("row", row),
            ("diagonal", diagonal),
            ("balanced-random", random),
            ("lattice-x+7y", fixed_seven),
            ("lattice-tuned", tuned_lattice),
            ("plastic-turn", turn_layout(size, plastic(1))),
            (
                "golden-root2-turn",
                turn_layout(size, (golden(1), ROOT_TWO)),
            ),
        ];
        let mut occupancy = vec![0; size];
        for (name, labels) in &layouts {
            occupancy.fill(0);
            for &label in labels {
                occupancy[label] += 1;
            }
            assert!(occupancy.iter().all(|&n| n == size), "{name} at {size}");
        }
        for area in AREAS {
            for patch in shapes(area) {
                for (name, labels) in &layouts {
                    let result = score(labels, size, &patch);
                    println!(
                        "row {} {} {} {} {} {} {} {} {:.6}",
                        size,
                        if size == TUNED_SIZE { "yes" } else { "no" },
                        area,
                        patch.name,
                        name,
                        result.worst,
                        result.survived,
                        result.total,
                        result.survived as f64 / result.total as f64,
                    );
                    let summary = summaries.entry((size, area, name)).or_insert(Score {
                        worst: 0,
                        survived: 0,
                        total: 0,
                    });
                    summary.worst = summary.worst.max(result.worst);
                    summary.survived += result.survived;
                    summary.total += result.total;
                }
            }
        }
    }
    summaries
}

fn print_summary(summaries: &Scores, tuned: usize) {
    println!("summary size tuned area layout worst_loss survived fraction");
    for (&(size, area, layout), result) in summaries {
        println!(
            "summary {} {} {} {} {} {}/{} {:.6}",
            size,
            if size == TUNED_SIZE { "yes" } else { "no" },
            area,
            layout,
            result.worst,
            result.survived,
            result.total,
            result.survived as f64 / result.total as f64,
        );
    }

    let lattice_worst = |size, area| summaries[&(size, area, "lattice-tuned")].worst;
    let mut any = false;
    for layout in ["plastic-turn", "golden-root2-turn"] {
        let (mut wins, mut ties, mut losses, mut beat_random) = (0, 0, 0, 0);
        let (mut tuned_ok, mut transfer_ok) = (true, true);
        for size in SIZES {
            for area in AREAS {
                let loss = summaries[&(size, area, layout)].worst;
                let reference = lattice_worst(size, area);
                match loss.cmp(&reference) {
                    std::cmp::Ordering::Less => wins += 1,
                    std::cmp::Ordering::Equal => ties += 1,
                    std::cmp::Ordering::Greater => losses += 1,
                }
                beat_random +=
                    usize::from(loss < summaries[&(size, area, "balanced-random")].worst);
                if size == TUNED_SIZE {
                    tuned_ok &= loss <= reference;
                } else {
                    transfer_ok &= loss < reference;
                }
            }
        }
        println!(
            "{layout} worst loss vs x+{tuned}y: {wins} wins {ties} ties {losses} losses; beat balanced random on {beat_random} rows"
        );
        let pass = tuned_ok && transfer_ok;
        println!(
            "gate layout={} tuned_no_worse={} untuned_strictly_better={} result={}",
            layout,
            tuned_ok,
            transfer_ok,
            if pass { "pass" } else { "fail" }
        );
        any |= pass;
    }
    println!(
        "Scratch-layout verdict: {}. {}",
        if any {
            "KEEP A TURN LAYOUT"
        } else {
            "ORDINARY LATTICE SUFFICES"
        },
        if any {
            "At least one fixed turn passed the predeclared tuned-and-transfer gate."
        } else {
            "No fixed turn passed the predeclared tuned-and-transfer gate."
        }
    );
}
