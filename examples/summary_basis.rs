//! Choose a lossless tree for eight frozen block sums, paying to tell the decoder which one.
//! `cargo run --release --example summary_basis`

use morph::partition::Partition;
use morph::split::Weights;

#[path = "summary_basis/command.rs"]
mod command;
#[path = "summary_basis/packet.rs"]
mod packet;
#[path = "support/snapshot.rs"]
pub mod snapshot;

const N: usize = 8;
const TREES: [usize; N + 1] = [0, 1, 1, 2, 5, 14, 42, 132, 429];
type Shape = [[usize; 3]; N - 1];

// Number shapes by left subtree size, left rank, then right rank.
fn shape(id: usize) -> Shape {
    fn visit(lo: usize, hi: usize, mut id: usize, out: &mut [[usize; 3]]) {
        for mid in lo + 1..hi {
            let rights = TREES[hi - mid];
            let block = TREES[mid - lo] * rights;
            if id < block {
                out[0] = [lo, mid, hi];
                let (left, right) = out[1..].split_at_mut(mid - lo - 1);
                visit(lo, mid, id / rights, left);
                visit(mid, hi, id % rights, right);
                return;
            }
            id -= block;
        }
        assert_eq!((hi - lo, id), (1, 0));
    }
    let mut out = [[0; 3]; N - 1];
    visit(0, N, id, &mut out);
    out
}

struct Frame {
    mass: [i32; N + 1],
    sums: [i32; N + 1],
}

impl Frame {
    fn detail(&self, lo: usize, mid: usize, hi: usize) -> i32 {
        let delta = |x: &[i32; N + 1], i| x[i] - x[lo];
        delta(&self.sums, mid)
            - delta(&self.sums, hi) * delta(&self.mass, mid) / delta(&self.mass, hi)
    }

    fn choose(&self, mut record: impl FnMut(usize, usize, usize, u8)) -> (u32, usize) {
        let mut best = [[(0, 0); N + 1]; N]; // (detail bits, Catalan rank)
        for span in 2..=N {
            for lo in 0..=N - span {
                let hi = lo + span;
                let mut choice = (u32::MAX, 0);
                let mut offset = 0;
                for mid in lo + 1..hi {
                    let local = 1 + 2 * (packet::unsigned(self.detail(lo, mid, hi)) + 1).ilog2();
                    record(lo, mid, hi, local as u8);
                    let (l, li) = best[lo][mid];
                    let (r, ri) = best[mid][hi];
                    choice = choice.min((local + l + r, offset + li * TREES[hi - mid] + ri));
                    offset += TREES[mid - lo] * TREES[hi - mid];
                }
                best[lo][hi] = choice;
            }
        }
        best[0][N]
    }
}

fn report(
    name: &str,
    mass: [i32; N + 1],
    frames: impl Iterator<Item = [i32; N]>,
    catalog: &[Shape],
) {
    let raw_bits: u32 = mass
        .windows(2)
        .map(|m| (255 * (m[1] - m[0])).ilog2() + 1)
        .sum();
    let mut fixed = [0; TREES[N]];
    let mut delta_bytes = 0;
    let (mut count, mut free_shape, mut paid_shape) = (0, 0, 0);
    for leaf in frames {
        let mut sums = [0; N + 1];
        for i in 0..N {
            sums[i + 1] = sums[i] + leaf[i];
        }
        let mut delta_bits = (255 * mass[1]).ilog2() + 1;
        for i in 1..N {
            let prediction = leaf[i - 1] * (mass[i + 1] - mass[i]) / (mass[i] - mass[i - 1]);
            delta_bits += 1 + 2 * (packet::unsigned(leaf[i] - prediction) + 1).ilog2();
        }
        delta_bytes += delta_bits.div_ceil(8);
        let f = Frame { mass, sums };
        let mut costs = [[[0; N + 1]; N]; N];
        let (best, id) = f.choose(|l, m, h, cost| costs[l][m][h] = cost);
        let mut oracle = (u32::MAX, 0);
        for (i, nodes) in catalog.iter().enumerate() {
            let bits: u32 = nodes
                .iter()
                .map(|&[l, m, h]| u32::from(costs[l][m][h]))
                .sum();
            fixed[i] += (14 + bits).div_ceil(8);
            oracle = oracle.min((bits, i));
        }
        assert_eq!(oracle, (best, id));
        let wire = packet::pack(&f, &catalog[id], id);
        assert_eq!(wire.bits, (9 + 14 + best) as usize);
        assert_eq!(packet::unpack(wire.bytes(), &mass), Some(leaf));
        free_shape += (14 + best).div_ceil(8);
        paid_shape += wire.bytes().len();
        count += 1;
    }
    let fixed_best = fixed.iter().min().unwrap();
    println!(
        "{name}: {count} frames; raw {} B, delta {delta_bytes} B, best fixed {fixed_best} B, adaptive free {free_shape} B, adaptive paid {paid_shape} B",
        count * raw_bits.div_ceil(8)
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let weights = [3.0, 2.0, 3.0, 2.0, 3.0, 2.0, 3.0, 2.0];
    let mut end = Weights::of(&weights).unwrap().ends(64);
    let ends: [_; N] = std::array::from_fn(|_| end.next().unwrap());
    let cells = Partition::from_ends(&ends).unwrap();
    let ranges: [_; N] = std::array::from_fn(|i| {
        let r = cells.range(i).unwrap();
        r.start as usize..r.end as usize
    });
    let mut mass = [0; N + 1];
    for (x, e) in mass[1..].iter_mut().zip(ends) {
        *x = e as i32;
    }
    let mut args = std::env::args().skip(1);
    if let Some(mode) = args.next() {
        return command::run(&mode, args, mass);
    }
    let catalog: Vec<_> = (0..TREES[N]).map(shape).collect();
    println!(
        "64 samples, fixed ends {ends:?}; 429 shapes, 9-bit adaptive header, byte-aligned frames"
    );
    let levels = |i, value| (mass[i + 1] - mass[i]) * value;
    report(
        "constant",
        mass,
        (0..256).map(|v| std::array::from_fn(|i| levels(i, v))),
        &catalog,
    );
    report(
        "moving edge",
        mass,
        (1..N)
            .cycle()
            .take(252)
            .map(|k| std::array::from_fn(|i| levels(i, if i < k { 17 } else { 231 }))),
        &catalog,
    );
    let mut seed = 17_u32;
    report(
        "unrelated cell levels",
        mass,
        (0..256).map(|_| {
            std::array::from_fn(|i| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                levels(i, (seed >> 24) as i32)
            })
        }),
        &catalog,
    );
    let text = snapshot::FIELD_RECORDS.chunks_exact(64);
    report(
        "source text",
        mass,
        text.map(|frame| {
            std::array::from_fn(|i| frame[ranges[i].clone()].iter().map(|&x| i32::from(x)).sum())
        }),
        &catalog,
    );
    Ok(())
}
