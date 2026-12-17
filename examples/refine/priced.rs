//! Let a price on bits decide how far to refine, under a hard cap on leaves.
//!
//! The wire sends, in preorder, one shape flag for every visited square larger
//! than a pixel, then eight bits for each leaf value. A fixed grid's decoder
//! knows the depth, so the grid sends values only. Every arm here is an offline
//! encoder that has read all pixels; none is a perimeter-only sensor.
use super::{Cell, MAX_SPLITS, N, W, optimal, render, summarize};

const VALUE_BITS: u64 = 8;

fn flag(cell: &Cell) -> u64 {
    u64::from(cell.area > 1)
}

/// A set of leaves and what sending it costs.
#[derive(Debug)]
pub(super) struct Cut {
    pub(super) leaves: Vec<usize>,
    pub(super) distortion: u64,
    pub(super) bits: u64,
}

impl Cut {
    fn new(tree: &[Cell], leaves: Vec<usize>, flags: bool) -> Self {
        let distortion = leaves.iter().map(|&i| u64::from(tree[i].error)).sum();
        let mut bits = VALUE_BITS * leaves.len() as u64;
        if flags {
            // Each split square sends one flag; so does each leaf that could split.
            bits += (leaves.len() as u64 - 1) / 3;
            bits += leaves.iter().map(|&i| flag(&tree[i])).sum::<u64>();
        }
        Self {
            leaves,
            distortion,
            bits,
        }
    }

    pub(super) fn bill(&self, price: u64) -> u64 {
        self.distortion + price * self.bits
    }
}

/// Work after the shared summaries are built.
pub(super) struct Work {
    pub(super) visits: usize,
    pub(super) merges: usize,
    /// The cheapest cut without the cap had more leaves than the cap allows.
    pub(super) capped: bool,
}

/// The least `distortion + price × bits` over cuts with at most `cap` leaves.
/// Among equal bills it keeps the fewest leaves, so a flat square stays whole.
pub(super) fn priced(tree: &[Cell], price: u64, cap: usize) -> (Cut, Work) {
    assert!(cap >= 1);
    let leaf = |id: usize| u64::from(tree[id].error) + price * (flag(&tree[id]) + VALUE_BITS);
    // Without the cap each square compares itself with its children's best.
    let mut best = vec![(0, 1); tree.len()];
    for id in (0..tree.len()).rev() {
        let whole = leaf(id);
        best[id] = if tree[id].area == 1 {
            (whole, 1)
        } else {
            let (bill, n) = (4 * id + 1..=4 * id + 4)
                .fold((price, 0), |(b, n), c| (b + best[c].0, n + best[c].1));
            if bill < whole { (bill, n) } else { (whole, 1) }
        };
    }
    let mut work = Work {
        visits: tree.len(),
        merges: 0,
        capped: best[0].1 > cap,
    };
    let leaves = if !work.capped {
        fn collect(out: &mut Vec<usize>, id: usize, best: &[(u64, usize)]) {
            // A split always leaves at least four leaves.
            if best[id].1 == 1 {
                out.push(id);
            } else {
                for c in 4 * id + 1..=4 * id + 4 {
                    collect(out, c, best);
                }
            }
        }
        let mut out = Vec::with_capacity(best[0].1);
        collect(&mut out, 0, &best);
        out
    } else {
        // The cap binds: compare every split count it allows.
        let budget = ((cap - 1) / 3).min((tree[0].area - 1) / 3);
        assert!(budget <= MAX_SPLITS);
        let frontier = optimal::Frontier::new(tree, budget, leaf, |_| price);
        work.merges = frontier.merges;
        let splits = (0..=budget).min_by_key(|&b| frontier.cost(b)).unwrap();
        frontier.leaves(splits)
    };
    (Cut::new(tree, leaves, true), work)
}

/// The squares of a fixed grid `depth` splits below the root, in Morton order.
fn grid(tree: &[Cell], depth: u32) -> Cut {
    let first = (4usize.pow(depth) - 1) / 3;
    Cut::new(tree, (first..4 * first + 1).collect(), false)
}

/// Serialize a cut. A known `depth` sends values only.
fn wire(tree: &[Cell], cut: &Cut, depth: Option<u32>) -> Vec<bool> {
    let mut leaf = vec![false; tree.len()];
    for &i in &cut.leaves {
        leaf[i] = true;
    }
    let mut out = Vec::with_capacity(cut.bits as usize);
    let mut stack = vec![0];
    while let Some(id) = stack.pop() {
        if depth.is_none() && tree[id].area > 1 {
            out.push(!leaf[id]);
        }
        if leaf[id] {
            out.extend((0..8).rev().map(|k| tree[id].mean >> k & 1 == 1));
        } else {
            stack.extend((4 * id + 1..=4 * id + 4).rev());
        }
    }
    out
}

/// Rebuild a raster from bits and the square's width alone, counting how often
/// each pixel is painted.
fn decode(bits: &[bool], width: usize, depth: Option<u32>) -> (Vec<u8>, Vec<u8>) {
    let (mut raster, mut painted) = (vec![0; width * width], vec![0u8; width * width]);
    let mut at = 0;
    let mut take = || {
        let bit = bits[at];
        at += 1;
        bit
    };
    let mut stack = vec![(0, 0, width, 0)];
    while let Some((x, y, w, level)) = stack.pop() {
        let split = match depth {
            Some(d) => level < d,
            None => w > 1 && take(),
        };
        if split {
            let half = w / 2;
            for q in (0..4).rev() {
                stack.push((x + q % 2 * half, y + q / 2 * half, half, level + 1));
            }
        } else {
            let value = (0..8).fold(0, |v, _| v << 1 | u8::from(take()));
            for row in y..y + w {
                raster[row * width + x..row * width + x + w].fill(value);
                for n in &mut painted[row * width + x..row * width + x + w] {
                    *n += 1;
                }
            }
        }
    }
    assert_eq!(at, bits.len(), "every bit is read");
    (raster, painted)
}

/// Send the cut, decode it, and require the bill's units and distortion back.
fn verify(tree: &[Cell], pixels: &[u8], width: usize, cut: &Cut, depth: Option<u32>) {
    let bits = wire(tree, cut, depth);
    assert_eq!(bits.len() as u64, cut.bits);
    let (raster, painted) = decode(&bits, width, depth);
    assert!(painted.iter().all(|&n| n == 1), "every pixel exactly once");
    let distortion: u64 = raster
        .iter()
        .zip(pixels)
        .map(|(a, b)| u64::from(a.abs_diff(*b)).pow(2))
        .sum();
    assert_eq!(distortion, cut.distortion);
}

fn depths(tree: &[Cell], leaves: &[usize]) -> (u32, u32) {
    let depth = |i: usize| (N / tree[i].area).trailing_zeros() / 2;
    let all = leaves.iter().map(|&i| depth(i));
    (all.clone().min().unwrap(), all.max().unwrap())
}

/// Grids, the cut that spends the whole cap, and the priced cut on one raster.
pub(super) fn study(label: &str, pixels: &[u8; N], price: u64, cap: usize) -> [u64; 3] {
    let tree = summarize(pixels, W);
    let range = |id: usize| tree[id].contrast;
    println!(
        "{label}, price {price} per bit, at most {cap} leaves: perimeter range at the root and its quadrants {:?}",
        [range(0), range(1), range(2), range(3), range(4)]
    );
    let mut dest = [0; N];
    let mut show = |name: &str, mut cut: Cut, depth: Option<u32>| {
        verify(&tree, pixels, W, &cut, depth);
        assert_eq!(
            u64::from(render(&tree, &mut cut.leaves, pixels, &mut dest)),
            cut.distortion
        );
        let (shallow, deep) = depths(&tree, &cut.leaves);
        let shape = if cut.leaves == [0] {
            "1 leaf, the whole raster".to_string()
        } else {
            let mut quadrants = [0; 4];
            for &i in &cut.leaves {
                quadrants[tree[i].start * 4 / N] += 1;
            }
            let depth = if shallow == deep {
                format!("depth {deep}")
            } else {
                format!("depths {shallow}-{deep}")
            };
            format!(
                "{} leaves at {depth}, by quadrant {quadrants:?}",
                cut.leaves.len()
            )
        };
        println!(
            "  {name}: {shape}; {} bits, distortion {}, bill {}",
            cut.bits,
            cut.distortion,
            cut.bill(price)
        );
        cut.bill(price)
    };
    let mut best_grid = u64::MAX;
    for depth in (0..).take_while(|&d| 4usize.pow(d) <= cap) {
        best_grid = best_grid.min(show(
            &format!("grid depth {depth}"),
            grid(&tree, depth),
            Some(depth),
        ));
    }
    let splits = (cap - 1) / 3;
    let full = optimal::Frontier::new(&tree, splits, |id| tree[id].error.into(), |_| 0);
    let spent = show(
        "least error at the cap",
        Cut::new(&tree, full.leaves(splits), true),
        None,
    );
    let (cut, work) = priced(&tree, price, cap);
    let chosen = show("priced", cut, None);
    println!(
        "  work after reading {N} pixels into {} square summaries: priced {} visits and {} merges ({}); least error at the cap {} merges",
        tree.len(),
        work.visits,
        work.merges,
        if work.capped {
            "the cap binds"
        } else {
            "the cap does not bind"
        },
        full.merges
    );
    [best_grid, spent, chosen]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every cut of a square: its bill and leaf count, read from the pixels directly.
    fn every_cut(
        pixels: &[u8],
        width: usize,
        price: u64,
        (x, y, w): (usize, usize, usize),
    ) -> Vec<(u64, usize)> {
        let (mut sum, mut sq) = (0, 0);
        for row in y..y + w {
            for &v in &pixels[row * width + x..row * width + x + w] {
                sum += u64::from(v);
                sq += u64::from(v).pow(2);
            }
        }
        let area = (w * w) as u64;
        let mean = (sum + area / 2) / area;
        let flag = u64::from(w > 1);
        let mut cuts = vec![(
            sq + area * mean * mean - 2 * mean * sum + price * (flag + 8),
            1,
        )];
        if w > 1 {
            let half = w / 2;
            let quads: Vec<_> = (0..4)
                .map(|q| {
                    every_cut(
                        pixels,
                        width,
                        price,
                        (x + q % 2 * half, y + q / 2 * half, half),
                    )
                })
                .collect();
            for a in &quads[0] {
                for b in &quads[1] {
                    for c in &quads[2] {
                        for d in &quads[3] {
                            cuts.push((price + a.0 + b.0 + c.0 + d.0, a.1 + b.1 + c.1 + d.1));
                        }
                    }
                }
            }
        }
        cuts
    }

    fn noise(seed: u64, len: usize, spread: u8) -> Vec<u8> {
        let mut s = seed;
        (0..len)
            .map(|i| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                // Bright patches in one corner give regions different depths.
                let base: u8 = if i % 8 < 3 && i / 8 < 3 { 200 } else { 40 };
                let levels = u64::from(spread).min(256 - u64::from(base));
                base + (s % levels) as u8
            })
            .collect()
    }

    #[test]
    fn priced_cut_is_the_least_bill_then_fewest_leaves_of_every_cut_under_the_cap() {
        for seed in 1..=4 {
            for spread in [2, 30, 200] {
                let pixels = noise(seed, 64, spread);
                let tree = summarize(&pixels, 8);
                for price in [0, 1, 40, 600, 20_000] {
                    let all = every_cut(&pixels, 8, price, (0, 0, 8));
                    assert_eq!(all.len(), 83_522);
                    for cap in [1, 3, 4, 7, 13, 22, 40, 64] {
                        let best = all.iter().filter(|c| c.1 <= cap).min().unwrap();
                        let (cut, _) = priced(&tree, price, cap);
                        verify(&tree, &pixels, 8, &cut, None);
                        assert_eq!((cut.bill(price), cut.leaves.len()), *best);
                    }
                }
            }
        }
    }

    #[test]
    fn a_flat_square_or_a_zero_split_budget_keeps_the_root() {
        let flat = vec![77; 64];
        let tree = summarize(&flat, 8);
        for price in [0, 1, 1000] {
            let (cut, _) = priced(&tree, price, 64);
            assert_eq!((cut.leaves, cut.bits, cut.distortion), (vec![0], 9, 0));
        }
        let busy = noise(9, 64, 200);
        let tree = summarize(&busy, 8);
        for cap in 1..4 {
            let (cut, work) = priced(&tree, 0, cap);
            assert_eq!(cut.leaves, vec![0]);
            assert_eq!(work.merges, 0, "a zero budget compares no splits");
        }
    }

    #[test]
    fn a_grid_sends_no_shape_flags_and_decodes_by_depth() {
        let pixels = noise(5, 64, 90);
        let tree = summarize(&pixels, 8);
        for depth in 0..=3 {
            let cut = grid(&tree, depth);
            assert_eq!(cut.bits, 8 * 4u64.pow(depth));
            verify(&tree, &pixels, 8, &cut, Some(depth));
        }
    }
}
