//! Spend a leaf budget on a grayscale raster, or let a price on bits choose it under a hard cap.
//! Read a 64x64 row-major byte plane from stdin with `--raw` or `--priced`.
use morph::partition::Partition;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::error::Error;
use std::io::{Read, Write};
use std::path::Path;

#[path = "refine/crop.rs"]
mod crop;
#[path = "refine/locate.rs"]
mod locate;
#[path = "refine/optimal.rs"]
mod optimal;
#[path = "support/patterns.rs"]
mod patterns;
#[path = "refine/priced.rs"]
mod priced;
#[path = "support/probe_share.rs"]
mod probe_share;
const W: usize = patterns::WIDTH;
const N: usize = W * W;
const MAX_SPLITS: usize = 85; // 256 leaves

#[derive(Clone, Copy, Default)]
struct Cell {
    start: usize,
    area: usize,
    mean: u8,
    contrast: u8,
    error: u32,
}

/// Sums and squares of the square at `(x, y)` of side `w`, filling its subtree.
fn build(
    pixels: &[u8],
    width: usize,
    tree: &mut [Cell],
    id: usize,
    start: usize,
    (x, y, w): (usize, usize, usize),
) -> (u32, u32) {
    let area = w * w;
    let p = |x, y| pixels[y * width + x];
    if w == 1 {
        let v = p(x, y);
        tree[id] = Cell {
            start,
            area,
            mean: v,
            ..Cell::default()
        };
        return (u32::from(v), u32::from(v).pow(2));
    }
    let (mut lo, mut hi) = (255, 0);
    for i in 0..w {
        for v in [
            p(x + i, y),
            p(x + i, y + w - 1),
            p(x, y + i),
            p(x + w - 1, y + i),
        ] {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    let mut sum = 0;
    let mut sq = 0;
    let half = w / 2;
    for q in 0..4 {
        let (s, s2) = build(
            pixels,
            width,
            tree,
            4 * id + 1 + q,
            start + q * area / 4,
            (x + (q % 2) * half, y + (q / 2) * half, half),
        );
        sum += s;
        sq += s2;
    }
    let mean = (sum + area as u32 / 2) / area as u32;
    tree[id] = Cell {
        start,
        area,
        mean: mean as u8,
        contrast: hi - lo,
        error: sq + area as u32 * mean.pow(2) - 2 * mean * sum,
    };
    (sum, sq)
}

/// Every square's summary for a `width × width` raster, in a complete four-way heap.
fn summarize(pixels: &[u8], width: usize) -> Vec<Cell> {
    let mut tree = vec![Cell::default(); (4 * width * width - 1) / 3];
    build(pixels, width, &mut tree, 0, 0, (0, 0, width));
    tree
}

fn greedy(tree: &[Cell], splits: usize, score: fn(Cell) -> u32) -> Vec<usize> {
    let key = |id: usize| (score(tree[id]), tree[id].area, Reverse(tree[id].start), id);
    let mut open = BinaryHeap::with_capacity(3 * splits + 1);
    open.push(key(0));
    for _ in 0..splits {
        let (_, area, _, id) = open.pop().unwrap();
        assert!(area > 1);
        open.extend((4 * id + 1..=4 * id + 4).map(key));
    }
    open.into_iter().map(|(_, _, _, id)| id).collect()
}

fn morton_spread(v: usize) -> usize {
    (0..W.ilog2()).fold(0, |bits, k| bits | (((v >> k) & 1) << (2 * k)))
}

fn render(tree: &[Cell], leaves: &mut [usize], pixels: &[u8; N], dest: &mut [u8; N]) -> u32 {
    leaves.sort_unstable_by_key(|&id| tree[id].start);
    let ends: Vec<_> = leaves
        .iter()
        .map(|&i| (tree[i].start + tree[i].area) as u64)
        .collect();
    let partition = Partition::from_ends(&ends).unwrap();
    assert_eq!(partition.total(), N as u64);
    let interleaved: [_; W] = std::array::from_fn(morton_spread);
    let mut error = 0;
    for (i, (&src, out)) in pixels.iter().zip(dest).enumerate() {
        let rank = interleaved[i % W] | (interleaved[i / W] << 1);
        let (j, offset) = partition.locate(rank as u64).unwrap();
        let cell = tree[leaves[j]];
        assert_eq!(cell.start + offset as usize, rank);
        *out = cell.mean;
        error += u32::from(src.abs_diff(*out)).pow(2);
    }
    assert_eq!(error, leaves.iter().map(|&i| tree[i].error).sum::<u32>());
    error
}

fn study(
    label: &str,
    pixels: &[u8; N],
    leaves: usize,
    output: Option<&Path>,
) -> Result<[u32; 4], Box<dyn Error>> {
    let tree = summarize(pixels, W);
    let splits = (leaves - 1) / 3;
    let mut dest = [0; N];
    let mut errors = [0; 4];
    let (mut best, certified) = optimal::cut(&tree, splits);
    let score: [fn(Cell) -> u32; 3] = [
        |_| 0,
        |c| c.area as u32 * u32::from(c.contrast).pow(2),
        |c| c.error,
    ];
    for (j, f) in score.into_iter().enumerate() {
        let mut cut = greedy(&tree, splits, f);
        assert_eq!(cut.len(), leaves);
        errors[j] = render(&tree, &mut cut, pixels, &mut dest);
        assert!(errors[j] >= certified);
    }
    assert_eq!(best.len(), leaves);
    errors[3] = render(&tree, &mut best, pixels, &mut dest);
    assert_eq!(errors[3], certified);
    println!(
        "{label}, {leaves} leaves: squared pixel error (uniform, boundary, interior, optimum) = {errors:?}"
    );
    if let Some(path) = output {
        let mut file = std::fs::File::create_new(path)?;
        writeln!(file, "P5\n{W} {W}\n255")?;
        file.write_all(&dest)?;
    }
    Ok(errors)
}

fn read_raster() -> Result<[u8; N], Box<dyn Error>> {
    let mut pixels = [0; N];
    let mut input = std::io::stdin().lock();
    input.read_exact(&mut pixels)?;
    if input.read(&mut [0])? != 0 {
        return Err("expected one 64x64 raw grayscale raster".into());
    }
    Ok(pixels)
}

fn number(arg: Option<std::ffi::OsString>, default: &str) -> Result<u64, Box<dyn Error>> {
    let text = arg.map(|s| s.into_string().map_err(|_| "invalid number"));
    Ok(text.transpose()?.as_deref().unwrap_or(default).parse()?)
}

/// Every bit costs this much squared pixel error in the built-in comparison.
const PRICE: u64 = 1024;
// Bound every cut, including the unconstrained pass before applying the cap.
// At most one byte per pixel and one flag per non-pixel square. The frontier
// reserves u64::MAX for unreachable states.
const MAX_PRICE: u64 = (u64::MAX - 1 - N as u64 * 255 * 255) / (8 * N as u64 + (N as u64 - 1) / 3);

fn main() -> Result<(), Box<dyn Error>> {
    const USAGE: &str = "usage: refine [--raw [LEAVES [NEW_OUTPUT.pgm]] | --priced [PRICE [CAP]] | --patterns | --locate | --crop MODE]";
    let mut args = std::env::args_os().skip(1);
    match args.next() {
        None => {}
        Some(arg) if arg == "--crop" => return crop::run(args),
        Some(arg) if arg == "--raw" => return raw_input(args),
        Some(arg) if arg == "--priced" => return priced_input(args),
        Some(arg) if arg == "--patterns" && args.next().is_none() => {
            for (name, pixels) in patterns::planes() {
                for leaves in [16, 64, 256] {
                    study(name, &pixels, leaves, None)?;
                }
            }
            return Ok(());
        }
        Some(arg) if arg == "--locate" && args.next().is_none() => {
            locate::run();
            return Ok(());
        }
        Some(_) => return Err(USAGE.into()),
    }
    demo()
}

fn raw_input(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<(), Box<dyn Error>> {
    let leaves = usize::try_from(number(args.next(), "64")?)?;
    if !(1..=256).contains(&leaves) || !(leaves - 1).is_multiple_of(3) {
        return Err("use 1+3k leaves, from 1 through 256".into());
    }
    let path = args.next();
    if args.next().is_some() {
        return Err("too many arguments".into());
    }
    study(
        "input",
        &read_raster()?,
        leaves,
        path.as_deref().map(Path::new),
    )?;
    demo()
}

fn priced_input(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<(), Box<dyn Error>> {
    let price = number(args.next(), &PRICE.to_string())?;
    if price > MAX_PRICE {
        return Err(format!("price must be at most {MAX_PRICE} per bit").into());
    }
    let cap = usize::try_from(number(args.next(), "256")?)?;
    if !(1..=256).contains(&cap) {
        return Err("cap the leaves from 1 through 256".into());
    }
    if args.next().is_some() {
        return Err("too many arguments".into());
    }
    priced::study("input", &read_raster()?, price, cap);
    Ok(())
}

fn demo() -> Result<(), Box<dyn Error>> {
    let mut hidden = Vec::new();
    for (label, shift) in [("hidden northwest", 0), ("hidden southeast", 32)] {
        let mut image = [0; N];
        for y in 3..15 {
            image[(y + shift) * W + 3 + shift..(y + shift) * W + 15 + shift].fill(255);
        }
        let [_, edge, inside, opt] = study(label, &image, 7, None)?;
        assert_eq!(inside, opt);
        if shift == 0 {
            assert_eq!(edge, opt);
        } else {
            assert!(edge > opt);
        }
        hidden.push((label, image));
    }
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let faint = std::array::from_fn(|_| 126 + (next() % 5) as u8);
    let loud = std::array::from_fn(|_| next() as u8);
    let mut fixtures = vec![
        ("flat gray", [128; N]),
        ("faint noise", faint),
        ("loud noise", loud),
    ];
    fixtures.extend(hidden);
    for (label, image) in fixtures {
        let [grid, spent, chosen] = priced::study(label, &image, PRICE, 256);
        // Detail earns refinement; noise and flat squares do not earn the cap.
        assert!(chosen < spent);
        if label.starts_with("hidden") {
            assert!(chosen < grid);
        }
    }
    // A binding cap leaves the price only the split counts it allows.
    let [_, spent, chosen] = priced::study("loud noise", &loud, PRICE, 64);
    assert!(chosen <= spent);
    Ok(())
}
