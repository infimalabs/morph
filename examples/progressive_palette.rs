//! Compare one append-only Morph palette with ordinary progressive quantizers.
use morph::{
    cubic::{CubicStep, Orientation},
    split::Weights,
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "progressive_palette/population.rs"]
mod population;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

const SIDE: usize = 64;
const PIXELS: usize = SIDE * SIDE;
const MAX_COLORS: usize = 64;
const METHODS: [&str; 5] = ["morph", "median", "octree", "kmeans++", "dyadic"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Rgb([u8; 3]);

struct Image {
    name: &'static str,
    family: &'static str,
    source: &'static str,
    pixels: Vec<Rgb>,
}

#[derive(Clone)]
struct Node {
    points: Vec<usize>,
    depth: usize,
    serial: usize,
}

#[derive(Clone, Copy)]
enum TreeKind {
    Morph,
    Median,
    Dyadic,
}

struct Stream {
    colors: Vec<Rgb>,
    build_reads: Vec<u64>,
}

#[derive(Clone, Copy)]
struct Worst {
    mse: f64,
    prefix: usize,
    image: &'static str,
}

impl Default for Worst {
    fn default() -> Self {
        Self {
            mse: -1.0,
            prefix: 0,
            image: "",
        }
    }
}

fn distance(a: Rgb, b: Rgb) -> u64 {
    a.0.into_iter()
        .zip(b.0)
        .map(|(x, y)| {
            let d = i32::from(x) - i32::from(y);
            (d * d) as u64
        })
        .sum()
}

fn centroid(pixels: &[Rgb], points: &[usize], reads: &mut u64) -> Rgb {
    let mut sums = [0_u64; 3];
    for &point in points {
        for (sum, value) in sums.iter_mut().zip(pixels[point].0) {
            *sum += u64::from(value);
            *reads += 1;
        }
    }
    let n = points.len() as u64;
    Rgb(sums.map(|sum| ((sum + n / 2) / n) as u8))
}

fn ranges(pixels: &[Rgb], points: &[usize], reads: &mut u64) -> ([u8; 3], [u8; 3]) {
    let mut low = [u8::MAX; 3];
    let mut high = [0; 3];
    for &point in points {
        for channel in 0..3 {
            let value = pixels[point].0[channel];
            low[channel] = low[channel].min(value);
            high[channel] = high[channel].max(value);
            *reads += 1;
        }
    }
    (low, high)
}

fn axis(pixels: &[Rgb], points: &[usize], reads: &mut u64) -> usize {
    let (low, high) = ranges(pixels, points, reads);
    (1..3).fold(0, |best, channel| {
        let span = high[channel] - low[channel];
        let old = high[best] - low[best];
        if span > old { channel } else { best }
    })
}

fn exact_cut(kind: TreeKind, depth: usize, count: usize) -> usize {
    if count < 2 {
        return 0;
    }
    let weights = match kind {
        TreeKind::Morph => {
            let charge = if depth.is_multiple_of(2) { 1.0 } else { 2.0 };
            let factor = CubicStep::new(charge, Orientation::Forward)
                .unwrap()
                .scale()
                .factor()
                .unwrap();
            [factor, 1.0]
        }
        TreeKind::Median | TreeKind::Dyadic => [1.0, 1.0],
    };
    let end = Weights::of(&weights)
        .unwrap()
        .ends(count as u64)
        .next()
        .unwrap() as usize;
    end.clamp(1, count - 1)
}

fn split_node(
    pixels: &[Rgb],
    node: &Node,
    kind: TreeKind,
    serial: &mut usize,
    reads: &mut u64,
) -> Option<(Node, Node)> {
    if node.points.len() < 2 {
        return None;
    }
    let channel = axis(pixels, &node.points, reads);
    let mut ordered = node.points.clone();
    ordered.sort_by_key(|&point| pixels[point].0[channel]);
    let cut = if matches!(kind, TreeKind::Dyadic) {
        let low = pixels[*ordered.first().unwrap()].0[channel];
        let high = pixels[*ordered.last().unwrap()].0[channel];
        let middle = (u16::from(low) + u16::from(high)) / 2;
        ordered
            .partition_point(|&point| u16::from(pixels[point].0[channel]) <= middle)
            .clamp(1, ordered.len() - 1)
    } else {
        exact_cut(kind, node.depth, ordered.len())
    };
    let right = ordered.split_off(cut);
    let left = ordered;
    let first = Node {
        points: left,
        depth: node.depth + 1,
        serial: *serial,
    };
    *serial += 1;
    let second = Node {
        points: right,
        depth: node.depth + 1,
        serial: *serial,
    };
    *serial += 1;
    Some((first, second))
}

fn node_priority(pixels: &[Rgb], node: &Node, kind: TreeKind, reads: &mut u64) -> f64 {
    let mut mass_span = || {
        let (low, high) = ranges(pixels, &node.points, reads);
        let span = (0..3).map(|ch| high[ch] - low[ch]).max().unwrap_or(0);
        node.points.len() as f64 * (f64::from(span) + 1.0)
    };
    match kind {
        TreeKind::Morph => {
            let plastic = CubicStep::new(1.0, Orientation::Forward)
                .unwrap()
                .scale()
                .factor()
                .unwrap();
            let golden = CubicStep::new(2.0, Orientation::Forward)
                .unwrap()
                .scale()
                .factor()
                .unwrap();
            let mut rung = 1.0;
            for depth in 0..node.depth {
                rung *= if depth.is_multiple_of(2) {
                    plastic
                } else {
                    golden
                };
            }
            mass_span() / rung
        }
        TreeKind::Median => mass_span(),
        TreeKind::Dyadic => {
            let center = centroid(pixels, &node.points, reads);
            *reads += 3 * node.points.len() as u64;
            node.points
                .iter()
                .map(|&point| distance(pixels[point], center))
                .sum::<u64>() as f64
        }
    }
}

fn tree_stream(pixels: &[Rgb], kind: TreeKind) -> Stream {
    let mut reads = 0;
    let all: Vec<usize> = (0..pixels.len()).collect();
    let root = centroid(pixels, &all, &mut reads);
    let mut colors = vec![root];
    let mut build_reads = vec![reads];
    let mut nodes = vec![Node {
        points: all,
        depth: 0,
        serial: 0,
    }];
    let mut serial = 1;
    while colors.len() < MAX_COLORS {
        let mut best = None;
        for (at, node) in nodes.iter().enumerate() {
            if node.points.len() < 2 {
                continue;
            }
            let priority = node_priority(pixels, node, kind, &mut reads);
            let key = (priority, std::cmp::Reverse(node.serial));
            if best.is_none_or(|(_, old)| key > old) {
                best = Some((at, key));
            }
        }
        let Some((at, _)) = best else { break };
        let node = nodes.swap_remove(at);
        let Some((left, right)) = split_node(pixels, &node, kind, &mut serial, &mut reads) else {
            continue;
        };
        let left_color = centroid(pixels, &left.points, &mut reads);
        let right_color = centroid(pixels, &right.points, &mut reads);
        let old = centroid(pixels, &node.points, &mut reads);
        let candidate = if distance(left_color, old) * left.points.len() as u64
            >= distance(right_color, old) * right.points.len() as u64
        {
            left_color
        } else {
            right_color
        };
        nodes.push(left);
        nodes.push(right);
        if !colors.contains(&candidate) {
            colors.push(candidate);
            build_reads.push(reads);
        }
    }
    while colors.len() < MAX_COLORS {
        colors.push(*colors.last().unwrap());
        build_reads.push(reads);
    }
    Stream {
        colors,
        build_reads,
    }
}

fn octree_stream(pixels: &[Rgb]) -> Stream {
    let mut colors = Vec::new();
    let mut reads = 0_u64;
    let all: Vec<usize> = (0..pixels.len()).collect();
    colors.push(centroid(pixels, &all, &mut reads));
    let mut build_reads = vec![reads];
    for depth in 1..=8 {
        let shift = 8 - depth;
        let mut cells: BTreeMap<(u8, u8, u8), Vec<usize>> = BTreeMap::new();
        for (point, pixel) in pixels.iter().enumerate() {
            let key = (
                pixel.0[0] >> shift,
                pixel.0[1] >> shift,
                pixel.0[2] >> shift,
            );
            cells.entry(key).or_default().push(point);
            reads += 3;
        }
        let mut ranked: Vec<_> = cells.into_values().collect();
        ranked.sort_by_key(|points| std::cmp::Reverse(points.len()));
        for points in ranked {
            let color = centroid(pixels, &points, &mut reads);
            if !colors.contains(&color) {
                colors.push(color);
                build_reads.push(reads);
                if colors.len() == MAX_COLORS {
                    return Stream {
                        colors,
                        build_reads,
                    };
                }
            }
        }
    }
    while colors.len() < MAX_COLORS {
        colors.push(*colors.last().unwrap());
        build_reads.push(reads);
    }
    Stream {
        colors,
        build_reads,
    }
}

#[derive(Clone, Copy)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

fn kmeans_stream(pixels: &[Rgb], seed: u64) -> Stream {
    let mut reads = 0;
    let all: Vec<usize> = (0..pixels.len()).collect();
    let first = centroid(pixels, &all, &mut reads);
    let mut colors = vec![first];
    let mut build_reads = vec![reads];
    let mut nearest: Vec<u64> = pixels.iter().map(|&pixel| distance(pixel, first)).collect();
    reads += 3 * pixels.len() as u64;
    let mut rng = Rng(seed);
    while colors.len() < MAX_COLORS {
        let total: u64 = nearest.iter().sum();
        if total == 0 {
            break;
        }
        let target = rng.next() % total;
        let mut sum = 0_u64;
        let mut chosen = 0;
        for (at, &weight) in nearest.iter().enumerate() {
            sum += weight;
            if sum > target {
                chosen = at;
                break;
            }
        }
        let color = pixels[chosen];
        // Only a strictly positive distance can supply the chosen weight.
        reads += 3;
        colors.push(color);
        build_reads.push(reads);
        if colors.len() == MAX_COLORS {
            break;
        }
        for (best, &pixel) in nearest.iter_mut().zip(pixels) {
            *best = (*best).min(distance(pixel, color));
            reads += 3;
        }
    }
    while colors.len() < MAX_COLORS {
        colors.push(*colors.last().unwrap());
        build_reads.push(reads);
    }
    Stream {
        colors,
        build_reads,
    }
}

fn trace_image(name: &'static str, path: &std::path::Path, width: usize) -> std::io::Result<Image> {
    let rows = week::counts(path, width)?;
    if rows.len() != 7 * week::DAY {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "palette recording requires seven days of one-minute counts",
        ));
    }
    let counts: Vec<u64> = rows.into_iter().map(|row| row.into_iter().sum()).collect();
    println!("Caller-supplied minute counts ({name}): {}", path.display());
    let bins: Vec<u64> = (0..PIXELS)
        .map(|at| {
            let start = at * counts.len() / PIXELS;
            let end = (at + 1) * counts.len() / PIXELS;
            counts[start..end].iter().sum()
        })
        .collect();
    let max = (*bins.iter().max().unwrap()).max(1);
    let shade = |value: u64| ((255 * value + max / 2) / max) as u8;
    let pixels = (0..PIXELS)
        .map(|at| {
            Rgb([
                shade(bins[at]),
                shade(bins[(at + PIXELS - 1) % PIXELS]),
                shade(bins[(at + 1) % PIXELS]),
            ])
        })
        .collect();
    Ok(Image {
        name,
        family: "recorded-demand",
        source: "seven days of caller counts rendered into 4,096 adjacent-load RGB bins",
        pixels,
    })
}

fn synthetic_images() -> Vec<Image> {
    let gradient = (0..PIXELS)
        .map(|at| {
            let x = at % SIDE;
            let y = at / SIDE;
            Rgb([
                (255 * x / (SIDE - 1)) as u8,
                (255 * y / (SIDE - 1)) as u8,
                (255 * (x + y) / (2 * SIDE - 2)) as u8,
            ])
        })
        .collect();
    let edges = (0..PIXELS)
        .map(|at| {
            let x = at % SIDE;
            let y = at / SIDE;
            let side = if x < 21 {
                0
            } else if x < 43 {
                1
            } else {
                2
            };
            let ramp = (4 * y).min(255) as u8;
            match side {
                0 => Rgb([240, ramp / 4, 20]),
                1 => Rgb([20, 240, ramp / 2]),
                _ => Rgb([ramp / 3, 20, 240]),
            }
        })
        .collect();
    let centers = [
        [24, 32, 210],
        [220, 36, 28],
        [32, 210, 44],
        [220, 190, 36],
        [180, 42, 190],
        [36, 190, 205],
    ];
    let clusters = (0..PIXELS)
        .map(|at| {
            let center = centers[(at * 17 + at / SIDE * 3) % centers.len()];
            let jitter = ((at * 73 + at / SIDE * 29) % 31) as i16 - 15;
            Rgb(center.map(|value| (value as i16 + jitter).clamp(0, 255) as u8))
        })
        .collect();
    let mut rng = Rng(0x0070_616c_6574_7465);
    let noise = (0..PIXELS)
        .map(|_| {
            let value = rng.next();
            Rgb([value as u8, (value >> 8) as u8, (value >> 16) as u8])
        })
        .collect();
    vec![
        Image {
            name: "gradient",
            family: "gradient",
            source: "synthetic 64x64 two-axis RGB gradient",
            pixels: gradient,
        },
        Image {
            name: "edges",
            family: "edges",
            source: "synthetic 64x64 three hard bands with vertical ramps",
            pixels: edges,
        },
        Image {
            name: "clusters",
            family: "clusters",
            source: "synthetic 64x64 six RGB clusters with deterministic jitter",
            pixels: clusters,
        },
        Image {
            name: "noise",
            family: "noise",
            source: "synthetic 64x64 SplitMix64 RGB noise, seed 0x70616c65747465",
            pixels: noise,
        },
    ]
}

fn ceil_log2(value: usize) -> usize {
    usize::BITS as usize - (value - 1).leading_zeros() as usize
}

fn evaluate(image: &Image, method: &str, stream: &Stream, worst: &mut Worst) {
    let mut prior = vec![usize::MAX; image.pixels.len()];
    let mut last_squared = u64::MAX;
    for prefix in 1..=MAX_COLORS {
        let palette = &stream.colors[..prefix];
        let mut squared = 0_u64;
        let mut max_squared = 0_u64;
        let mut reassigned = 0_usize;
        let mut assigned = Vec::with_capacity(image.pixels.len());
        for (point, &pixel) in image.pixels.iter().enumerate() {
            let (choice, error) = palette
                .iter()
                .enumerate()
                .map(|(at, &color)| (at, distance(pixel, color)))
                .min_by_key(|&(at, error)| (error, at))
                .unwrap();
            assigned.push(choice);
            squared += error;
            max_squared = max_squared.max(error);
            reassigned += usize::from(prior[point] != choice);
        }
        assert!(
            squared <= last_squared,
            "appending a fixed palette entry cannot worsen nearest-color error"
        );
        last_squared = squared;
        if prefix >= 2 {
            let mse = squared as f64 / (3 * image.pixels.len()) as f64;
            let index_bits = ceil_log2(prefix);
            let index_bytes = (image.pixels.len() * index_bits).div_ceil(8);
            println!(
                "row image={} family={} method={} k={} mse={:.6} max_rgb={:.6} palette_bytes={} index_bytes={} build_reads={} encode_distances={} reassigned={}",
                image.name,
                image.family,
                method,
                prefix,
                mse,
                (max_squared as f64).sqrt(),
                3 * prefix,
                index_bytes,
                stream.build_reads[prefix - 1],
                image.pixels.len() * prefix,
                reassigned,
            );
            if mse > worst.mse {
                *worst = Worst {
                    mse,
                    prefix,
                    image: image.name,
                };
            }
        }
        prior = assigned;
    }
}

fn stable_seed(name: &str) -> u64 {
    name.bytes().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let flag = args.next();
    let mut images = match flag.as_deref().and_then(std::ffi::OsStr::to_str) {
        None if flag.is_none() => synthetic_images(),
        Some("--held-out") if args.next().is_none() => {
            population::run();
            return Ok(());
        }
        Some("--recorded") => match (args.next(), args.next(), args.next()) {
            (Some(google), Some(helios), None) => vec![
                trace_image("google-demand", std::path::Path::new(&google), 4)?,
                trace_image("helios-demand", std::path::Path::new(&helios), 1)?,
            ],
            _ => return Err(usage()),
        },
        _ => return Err(usage()),
    };
    if flag.is_some() {
        images.extend(synthetic_images());
    }
    println!(
        "Progressive palette: prefixes 2..=64. MSE is mean squared channel error; max_rgb is Euclidean RGB error. Every prefix keeps earlier palette bytes. Index bytes describe the current packed map, not cumulative traffic. encode_distances counts pixel-to-palette distances. build_reads counts source RGB components for centroids, ranges, distances, octree keys and sampled colors up to prefix emission; excludes split sorting and boundary searches."
    );
    println!(
        "Morph alternates exact Weights::ends cuts at plastic then golden odds and ranks split nodes by the same alternating size ladder. Gate fixed before results: Morph must have strictly lower worst-prefix MSE than every rival in every non-noise family; ties fail."
    );
    for image in &images {
        println!(
            "source image={} family={}: {}",
            image.name, image.family, image.source
        );
    }
    let mut worst: BTreeMap<(&str, &str), Worst> = BTreeMap::new();
    for image in &images {
        let streams = [
            tree_stream(&image.pixels, TreeKind::Morph),
            tree_stream(&image.pixels, TreeKind::Median),
            octree_stream(&image.pixels),
            kmeans_stream(&image.pixels, stable_seed(image.name)),
            tree_stream(&image.pixels, TreeKind::Dyadic),
        ];
        for (method, stream) in METHODS.into_iter().zip(&streams) {
            let entry = worst.entry((image.family, method)).or_default();
            evaluate(image, method, stream, entry);
        }
    }
    let families: BTreeSet<_> = images.iter().map(|image| image.family).collect();
    let mut pass = true;
    println!("summary family method worst_mse prefix image");
    for family in &families {
        for method in METHODS {
            let value = worst[&(*family, method)];
            println!(
                "summary {} {} {:.6} {} {}",
                family, method, value.mse, value.prefix, value.image
            );
        }
        if *family != "noise" {
            let morph = worst[&(*family, "morph")].mse;
            let family_pass = METHODS[1..]
                .iter()
                .all(|method| morph < worst[&(*family, *method)].mse);
            println!(
                "gate family={} strict_all_rivals={}",
                family,
                if family_pass { "pass" } else { "fail" }
            );
            pass &= family_pass;
        }
    }
    println!(
        "Progressive-palette verdict: {}. This measures one append-only palette stream, not general image compression or the legality of palette sizes.",
        if pass { "PASS" } else { "FAIL" }
    );
    Ok(())
}

fn usage() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "usage: progressive_palette [--held-out | --recorded GOOGLE.tsv HELIOS.tsv]",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsent_parent_can_hide_the_only_bright_pixel() {
        let black = Rgb([0; 3]);
        let bright = Rgb([250, 251, 252]);
        let pixels = [black, black, black, bright];
        let colors = tree_stream(&pixels, TreeKind::Morph).colors;
        let root = colors[0];
        let mixed = centroid(&pixels, &[2, 3], &mut 0);
        assert_eq!(root, Rgb([63; 3]));
        assert_eq!(mixed, Rgb([125, 126, 126]));

        // Both splits have equal child counts. Black wins both without a tie.
        assert!(distance(black, root) > distance(mixed, root));
        assert!(distance(black, mixed) > distance(bright, mixed));
        assert_eq!(colors[1..], [black; MAX_COLORS - 1]);
        assert!(distance(bright, root) < distance(bright, black));
    }

    #[test]
    fn two_color_build_charges_source_reads_until_emission() {
        let pixels = [0, 32, 128, 255].map(|v| Rgb([v, 0, 0]));
        // Four RGB pixels: 12 reads per full pass. K-means reads a centroid,
        // one distance per pixel and one chosen color, but not the next update.
        assert_eq!(kmeans_stream(&pixels, 17).build_reads[..2], [12, 27]);
        // Dyadic: root centroid; priority centroid + distances; split axis range;
        // both child centroids together; parent centroid for color choice.
        assert_eq!(
            tree_stream(&pixels, TreeKind::Dyadic).build_reads[..2],
            [12, 72]
        );
    }
}
