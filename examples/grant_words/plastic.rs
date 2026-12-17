use morph::credit::serve;
use morph::cubic::{CubicStep, Orientation};
use morph::partition::Partition;
use morph::split::Weights;

const HORIZON: usize = 8192;
// Third iterate of A->B, B->CA, C->A; this power begins A's image with A.
const IMAGES: [&[u8]; 3] = [&[0, 1], &[1, 2, 0], &[2, 0]];

fn substitution() -> Vec<u8> {
    fn emit(letter: u8, depth: u32, out: &mut Vec<u8>) {
        if depth == 0 {
            out.push(letter);
        } else {
            for &next in IMAGES[letter as usize] {
                if out.len() == HORIZON {
                    break;
                }
                emit(next, depth - 1, out);
            }
        }
    }
    let mut lengths = [1; 3];
    let mut depth = 0;
    while lengths[0] < HORIZON {
        lengths = IMAGES.map(|s| s.iter().map(|&x| lengths[x as usize]).sum());
        depth += 1;
    }
    let mut word = Vec::with_capacity(HORIZON);
    emit(0, depth, &mut word);
    word
}

// At fixed image lengths, the target prefix forces the contents at the first
// occurrence of each letter. No enumeration over 3^length candidate strings.
fn agrees(word: &[u8], lengths: [usize; 3]) -> bool {
    let mut images: [Option<&[u8]>; 3] = [None; 3];
    let mut pos = 0;
    for &symbol in word {
        let i = symbol as usize;
        let take = lengths[i].min(word.len() - pos);
        let next = &word[pos..pos + take];
        if let Some(image) = images[i] {
            if next != &image[..take] {
                return false;
            }
        } else {
            images[i] = Some(next);
        }
        pos += take;
        if pos == word.len() {
            return true;
        }
    }
    unreachable!("nonerasing images cover at least the input length")
}

fn report(label: &str, word: &[u8]) {
    let mut worst = (0, 0, 0);
    for width in 1..=256 {
        let mut count = [0_i32; 3];
        for &x in &word[..width] {
            count[x as usize] += 1;
        }
        let (mut low, mut high) = (count, count);
        for (&old, &new) in word.iter().zip(&word[width..]) {
            count[old as usize] -= 1;
            count[new as usize] += 1;
            for i in 0..3 {
                low[i] = low[i].min(count[i]);
                high[i] = high[i].max(count[i]);
            }
        }
        for i in 0..3 {
            if high[i] - low[i] > worst.0 {
                worst = (high[i] - low[i], width, i);
            }
        }
    }
    let mut rules = 0;
    for a in 1..=6 {
        for b in 1..=6 {
            for c in 1..=6 {
                if a + b + c > 3 && agrees(word, [a, b, c]) {
                    rules += 1;
                }
            }
        }
    }
    let shown: String = word[..32].iter().map(|&x| char::from(b'A' + x)).collect();
    println!(
        "{label}: {shown}; max equal-window count gap {} at width {} for {}; {rules} expanding aligned rules with image lengths 1..6 agree with prefix",
        worst.0,
        worst.1,
        char::from(b'A' + worst.2 as u8)
    );
}

pub(super) fn compare() {
    let t = CubicStep::new(1.0, Orientation::Reciprocal)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    let weights = [t.powi(3), t.powi(4), t.powi(5)];
    let mut ends = Weights::of(&weights).unwrap().ends(1 << 32);
    let ends: [u64; 3] = std::array::from_fn(|_| ends.next().unwrap());
    let view = Partition::from_ends(&ends).unwrap();
    let mut debts = [0; 3];
    let service: Vec<_> = (0..HORIZON)
        .map(|_| serve(&mut debts, view).unwrap() as u8)
        .collect();
    let word = substitution();
    assert!(agrees(&word, IMAGES.map(<[u8]>::len)));
    println!("plastic ends {ends:?}; {HORIZON} symbols; all windows of widths 1..256");
    report("service", &service);
    report("substitution", &word);
}
