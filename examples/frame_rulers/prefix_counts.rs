//! Running letter-count errors in ordered substitution words, without storing the word.
use std::array;

#[cfg(test)]
#[path = "binary_balance.rs"]
mod binary_balance;

const SCALE: i128 = 1_000_000_000_000_000;
const LETTERS: usize = 6;
type Row = [i128; LETTERS];

struct Word<'a> {
    name: &'static str,
    images: &'a [&'a [u8]],
    origin: u8,
    // The a-start plastic word is fixed by the third power, not the first.
    stride: usize,
}

const fn word(
    name: &'static str,
    images: &'static [&'static [u8]],
    origin: u8,
    stride: usize,
) -> Word<'static> {
    Word {
        name,
        images,
        origin,
        stride,
    }
}

const WORDS: &[Word<'static>] = &[
    word("golden", &[b"ab", b"a"], b'a', 1),
    word("plastic", &[b"b", b"c", b"ab"], b'a', 3),
    word("supergolden", &[b"b", b"c", b"ca"], b'c', 1),
    word("supersilver", &[b"b", b"c", b"cca"], b'c', 1),
    word("quartic", &[b"b", b"c", b"d", b"da"], b'd', 1),
    word("quintic", &[b"b", b"c", b"d", b"e", b"ea"], b'e', 1),
    word("sextic", &[b"b", b"c", b"d", b"e", b"f", b"fa"], b'f', 1),
];

fn index(letter: u8) -> usize {
    usize::from(letter - b'a')
}

// The normalized Perron vector is a convex combination of the normalized
// columns of every M^j. Enclose each component by outward integer division.
fn frequencies(w: &Word<'_>) -> Row {
    let rank = w.images.len();
    let mut columns: [Row; LETTERS] = array::from_fn(|j| array::from_fn(|i| i128::from(i == j)));
    loop {
        let mut lo = [SCALE; LETTERS];
        let mut hi = [0; LETTERS];
        for col in &columns[..rank] {
            let length: i128 = col.iter().sum();
            for i in 0..rank {
                let num = SCALE * col[i];
                lo[i] = lo[i].min(num / length);
                hi[i] = hi[i].max((num + length - 1) / length);
            }
        }
        if (0..rank).all(|i| hi[i] - lo[i] <= 4) {
            return array::from_fn(|i| if i < rank { (hi[i] + lo[i]) / 2 } else { 0 });
        }
        let prev = columns;
        for (j, image) in w.images.iter().enumerate() {
            columns[j] = array::from_fn(|i| image.iter().map(|&c| prev[index(c)][i]).sum());
        }
    }
}

#[derive(Clone, Default)]
struct Block {
    len: usize,
    counts: Row,
    lo: Row,
    hi: Row,
}

impl Block {
    fn letter(i: usize, f: &Row) -> Self {
        let counts = array::from_fn(|j| i128::from(i == j));
        let end: Row = array::from_fn(|j| counts[j] * SCALE - f[j]);
        Self {
            len: 1,
            counts,
            lo: end.map(|x| x.min(0)),
            hi: end.map(|x| x.max(0)),
        }
    }

    fn append(&mut self, b: &Self, f: &Row) {
        for (i, &freq) in f.iter().enumerate() {
            let offset = self.counts[i] * SCALE - self.len as i128 * freq;
            self.lo[i] = self.lo[i].min(offset + b.lo[i]);
            self.hi[i] = self.hi[i].max(offset + b.hi[i]);
            self.counts[i] += b.counts[i];
        }
        self.len += b.len;
    }

    fn peak(&self) -> i128 {
        (0..LETTERS)
            .map(|i| self.hi[i].max(-self.lo[i]))
            .max()
            .unwrap()
    }
}

struct Prefixes<'a> {
    word: &'a Word<'a>,
    freq: Row,
    levels: Vec<Vec<Block>>,
}

impl<'a> Prefixes<'a> {
    fn new(word: &'a Word<'a>, limit: usize) -> Self {
        Self::with_frequency(word, limit, frequencies(word))
    }

    fn with_frequency(word: &'a Word<'a>, limit: usize, freq: Row) -> Self {
        let mut level: Vec<_> = (0..word.images.len())
            .map(|i| Block::letter(i, &freq))
            .collect();
        let mut levels = Vec::new();
        while level[index(word.origin)].len < limit || !levels.len().is_multiple_of(word.stride) {
            let next = word
                .images
                .iter()
                .map(|image| {
                    let mut block = Block::default();
                    for &letter in *image {
                        block.append(&level[index(letter)], &freq);
                    }
                    block
                })
                .collect();
            levels.push(level);
            level = next;
        }
        levels.push(level);
        Self { word, freq, levels }
    }

    fn prefix(&self, mut n: usize) -> Block {
        let mut result = Block::default();
        let mut letter = self.word.origin;
        let mut depth = self.levels.len() - 1;
        let root = &self.levels[depth][index(letter)];
        assert!(n <= root.len);
        if n == root.len {
            return root.clone();
        }
        while n > 0 {
            depth -= 1;
            for &child in self.word.images[index(letter)] {
                let block = &self.levels[depth][index(child)];
                if block.len > n {
                    letter = child;
                    break;
                }
                result.append(block, &self.freq);
                n -= block.len;
                if n == 0 {
                    break;
                }
            }
        }
        result
    }
}

// One rounding, including uncertainty in the limiting frequency.
fn rounded(scaled: i128) -> String {
    let milli = (scaled.max(0) * 1000 + SCALE / 2) / SCALE;
    format!("{}.{:03}", milli / 1000, milli % 1000)
}

pub(super) fn run() {
    let horizons = [100, 1000, 10_000, 100_000, 1_000_000];
    println!("word (origin), maximum |count_i(n) − n f_i|, n ≤ {horizons:?} (letters)");
    for word in WORDS {
        let replay = Prefixes::new(word, horizons[4]);
        print!("{} ({}):", word.name, char::from(word.origin));
        for n in horizons {
            let peak = replay.prefix(n).peak();
            let error = 2 * n as i128;
            let low = rounded(peak - error);
            let high = rounded(peak + error);
            if low == high {
                print!(" {low}");
            } else {
                print!(" [{low},{high}]");
            }
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_extrema_match_every_short_prefix() {
        for w in WORDS {
            let replay = Prefixes::new(w, 257);
            let mut text = vec![w.origin];
            while text.len() < 257 {
                for _ in 0..w.stride {
                    text = text
                        .iter()
                        .flat_map(|&c| w.images[index(c)].iter().copied())
                        .collect();
                }
            }
            let (mut counts, mut lo, mut hi) = ([0; LETTERS], [0; LETTERS], [0; LETTERS]);
            assert_eq!(replay.prefix(0).peak(), 0);
            for (j, &letter) in text[..257].iter().enumerate() {
                counts[index(letter)] += 1;
                for i in 0..w.images.len() {
                    let d = counts[i] * SCALE - (j + 1) as i128 * replay.freq[i];
                    lo[i] = lo[i].min(d);
                    hi[i] = hi[i].max(d);
                }
                let block = replay.prefix(j + 1);
                assert_eq!(
                    (block.counts, block.lo, block.hi),
                    (counts, lo, hi),
                    "{} at {}",
                    w.name,
                    j + 1
                );
            }
        }
    }

    #[test]
    fn million_prefix_peaks_match_independent_counts() {
        let expected_micro = [
            618033, 1436559, 1037452, 1260738, 1933826, 3984790, 10550531,
        ];
        for (w, expected) in WORDS.iter().zip(expected_micro) {
            let peak = Prefixes::new(w, 1_000_000).prefix(1_000_000).peak();
            assert!(
                (peak - expected * (SCALE / 1_000_000)).abs() <= SCALE / 1_000_000,
                "{}",
                w.name
            );
        }
    }

    #[test]
    fn neutral_alternating_word_stays_balanced() {
        let w = word("alternating", &[b"aba", b"bab"], b'a', 1);
        assert_eq!(
            Prefixes::new(&w, 1_000_000).prefix(1_000_000).peak(),
            SCALE / 2
        );
    }
}
