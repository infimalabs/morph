//! A modeled, bit-framed request/reply link on a stored pair. No fitted thresholds.
use std::array;

#[path = "../support/patterns.rs"]
mod patterns;

type Pair = u16; // big-endian left and right bytes
const N: usize = 1 << 16;
const QUESTIONS: [&str; 2] = ["left>right", "sum>=255"];
fn answer(pair: Pair, q: usize) -> bool {
    let [l, r] = pair.to_be_bytes();
    if q == 0 {
        l > r
    } else {
        u16::from(l) + u16::from(r) >= 255
    }
}

// Both endpoint enclosures must round to the same shift for every possible gap.
fn shifts(name: &str) -> [i16; 511] {
    let s = 1_000_000_000_000i128;
    let (lo, hi) = match name {
        "golden" | "plastic" => {
            let polynomial = |x: i128| {
                if name == "golden" {
                    x * x - 3 * x * s + s * s
                } else {
                    (s - x).pow(3) - s * x * x
                }
            };
            let lo = if name == "golden" {
                381_966_011_249
            } else {
                430_159_709_001
            };
            assert!(polynomial(lo) > 0 && polynomial(lo + 2) < 0);
            (lo, lo + 2)
        }
        "quarter" => (s / 4, s / 4),
        "half" => (s / 2, s / 2),
        "raw-left" => (s, s),
        _ => unreachable!(),
    };
    array::from_fn(|i| {
        let round = |w: i128| ((i as i128 - 255) * w + s / 2).div_euclid(s) as i16;
        assert_eq!(round(lo), round(hi));
        round(lo)
    })
}

struct Codec {
    // Per-pair costs cached by the scorer; neither end transmits these tables.
    bits: Vec<[u8; 2]>,
    largest: usize,
}
impl Codec {
    fn build(name: &str) -> Self {
        let shift = shifts(name);
        let mut classes: [Vec<Pair>; 256] = array::from_fn(|_| Vec::new());
        for pair in 0..=Pair::MAX {
            let [l, r] = pair.to_be_bytes().map(i16::from);
            classes[(r + shift[(l - r + 255) as usize]) as usize].push(pair);
        }
        let mut bits = vec![[0; 2]; N];
        let mut witness = None;
        for class in &classes {
            // Shared lexicographic ordering; divide a rank interval in halves.
            // The receiver sees only its interval. The sender's rank selects a half.
            for (rank, &pair) in class.iter().enumerate() {
                for (q, cost) in bits[usize::from(pair)].iter_mut().enumerate() {
                    let (mut lo, mut hi) = (0, class.len());
                    let mut wire = 9; // first byte + final STOP flag
                    loop {
                        let candidate = answer(class[lo], q);
                        if class[lo..hi].iter().all(|&p| answer(p, q) == candidate) {
                            assert_eq!(candidate, answer(pair, q));
                            break;
                        }
                        if witness.is_none() && q == 0 && lo == 0 && hi == class.len() {
                            witness = class
                                .iter()
                                .copied()
                                .find(|&p| answer(p, q) != candidate)
                                .map(|p| (class[0], p));
                        }
                        // MORE (one bit) and the question-blind half selector (one bit).
                        wire += 2;
                        let mid = lo + (hi - lo) / 2;
                        if rank < mid {
                            hi = mid;
                        } else {
                            lo = mid;
                        }
                    }
                    *cost = wire;
                }
            }
        }
        let (a, b) = witness.unwrap();
        println!(
            "{name}: same first byte, different left>right: {:?} vs {:?}; repeating it cannot decide",
            a.to_be_bytes(),
            b.to_be_bytes()
        );
        Self {
            bits,
            largest: classes.iter().map(Vec::len).max().unwrap(),
        }
    }
}

fn image(pixels: &[u8]) -> Vec<u32> {
    let mut counts = vec![0; N];
    for row in pixels.chunks_exact(patterns::WIDTH) {
        for &pair in row.as_chunks::<2>().0 {
            counts[usize::from(Pair::from_be_bytes(pair))] += 1;
        }
    }
    counts
}

fn report(name: &str, counts: &[u32], codec: &Codec, raw: &Codec, q: usize) {
    // Columns: occurrences, stops on first byte, progressive bits, raw-first bits.
    let mut rows = [[0u64; 4]; 2];
    for (pair, &n) in counts.iter().enumerate().filter(|&(_, &n)| n > 0) {
        let [l, r] = (pair as Pair).to_be_bytes();
        let b = codec.bits[pair][q];
        let row = &mut rows[usize::from(l != r)];
        let n = u64::from(n);
        row[0] += n;
        row[1] += n * u64::from(b == 9);
        row[2] += n * u64::from(b);
        row[3] += n * if raw.bits[pair][q] == 9 { 9 } else { 17 };
    }
    for (label, [n, stop, progressive, raw_first]) in ["equal", "changed"].into_iter().zip(rows) {
        println!(
            "  {name} {} {label}: n={n} coarse-stops={stop} bits progressive={progressive} raw-first={raw_first} raw={} informed-after-coarse={}",
            QUESTIONS[q],
            16 * n,
            10 * n
        );
    }
}
pub(super) fn run() {
    let mut sources: Vec<_> = patterns::planes()
        .map(|(name, pixels)| (name, image(&pixels)))
        .collect();
    let mut random = vec![0; N];
    let mut x = 0x8172_0031u32;
    for _ in 0..N {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        random[(x >> 16) as usize] += 1;
    }
    sources.push(("seeded-uniform", random));
    assert!(!answer(0x8080, 0) && answer(0x7f80, 1) && !answer(0x7f7f, 1));
    let raw = Codec::build("raw-left");
    for weight in ["golden", "plastic", "quarter", "half"] {
        let codec = Codec::build(weight);
        for q in 0..2 {
            let worst = codec.bits.iter().map(|b| b[q]).max().unwrap();
            println!(
                "{weight} {}: worst {worst} bits including requests and STOP; largest class {}",
                QUESTIONS[q], codec.largest
            );
            for (name, counts) in &sources {
                report(name, counts, &codec, &raw, q);
            }
        }
    }
}
