use morph::partition::Partition;

// The two directories count zeros and ones at each 512-record boundary.
// Repeated ends are empty blocks for that child, not skipped records.
const WORDS: usize = 8;
const BLOCK: usize = WORDS * 64;

#[derive(Default)]
pub(super) struct Tape {
    len: usize,
    words: Vec<u64>,
}

impl Tape {
    pub(super) fn push(&mut self, child: usize) {
        if self.len.is_multiple_of(64) {
            self.words.push(0);
        }
        self.words[self.len / 64] |= (child as u64) << (self.len % 64);
        self.len += 1;
    }

    pub(super) fn seal(self) -> Index {
        let mut ends = [Vec::new(), Vec::new()];
        let mut ones = 0;
        for (b, words) in self.words.chunks(WORDS).enumerate() {
            ones += words.iter().map(|w| u64::from(w.count_ones())).sum::<u64>();
            let end = ((b + 1) * BLOCK).min(self.len) as u64;
            ends[0].push(end - ones);
            ends[1].push(ones);
        }
        Index { tape: self, ends }
    }
}

pub(super) struct Index {
    tape: Tape,
    ends: [Vec<u64>; 2],
}

impl Index {
    pub(super) fn view(&self) -> View<'_> {
        View {
            words: &self.tape.words,
            len: self.tape.len,
            blocks: self
                .ends
                .each_ref()
                .map(|e| Partition::from_ends(e).unwrap()),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct View<'a> {
    len: usize,
    words: &'a [u64],
    blocks: [Partition<'a>; 2],
}

impl View<'_> {
    pub(super) fn words(self) -> usize {
        self.words.len()
    }

    // Number of records for child among parent ranks [0,end).
    pub(super) fn rank(self, child: usize, end: usize) -> usize {
        if end == self.len {
            return self.blocks[child].total() as usize;
        }
        let word = end / 64;
        let mut ones = self.blocks[1].range(word / WORDS).unwrap().start as usize;
        for w in &self.words[word / WORDS * WORDS..word] {
            ones += w.count_ones() as usize;
        }
        ones += (self.words[word] & ((1u64 << (end % 64)) - 1)).count_ones() as usize;
        if child == 1 { ones } else { end - ones }
    }

    pub(super) fn down(self, row: usize) -> (usize, usize) {
        let child = ((self.words[row / 64] >> (row % 64)) & 1) as usize;
        (child, self.rank(child, row))
    }

    pub(super) fn up(self, child: usize, local: usize) -> Option<usize> {
        let (block, mut k) = self.blocks[child].locate(local as u64)?;
        let start = block * WORDS;
        for (i, &w) in self.words[start..self.words.len().min(start + WORDS)]
            .iter()
            .enumerate()
        {
            let mut hits = if child == 1 { w } else { !w };
            let count = u64::from(hits.count_ones());
            if k < count {
                // Any padding zeroes follow every valid target in the last word.
                for _ in 0..k {
                    hits &= hits - 1;
                }
                return Some((start + i) * 64 + hits.trailing_zeros() as usize);
            }
            k -= count;
        }
        unreachable!("partition and bits come from the same tape")
    }
}
