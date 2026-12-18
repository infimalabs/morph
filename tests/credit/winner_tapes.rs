//! Identify the opening from a fixed tape of one-unit grants and damaged reports.
use morph::credit::{Credit, Share};

#[path = "adaptive_tapes.rs"]
mod adaptive_tapes;
#[path = "identification.rs"]
mod identification;

fn cell_width(n: usize) -> u64 {
    ((1_u128 << 64) / n as u128) as u64
}

fn grid_share(n: usize, p: usize) -> Share {
    Share::of(p as u64, (n - p) as u64).unwrap()
}

struct Tape {
    cuts: Vec<usize>,
    words: Vec<Vec<bool>>,
}

impl Tape {
    fn replay(n: usize, steps: &[usize]) -> Self {
        let width = cell_width(n);
        let mut cuts = Vec::with_capacity(steps.len() + 1);
        let mut shares = Vec::with_capacity(steps.len());
        cuts.push(0);
        for &p in steps {
            cuts.push((cuts.last().unwrap() + n - p) % n);
            shares.push(grid_share(n, p));
        }
        let end_cut = *cuts.last().unwrap();
        let words = (0..n)
            .map(|x| {
                // Both edges of each high-bit cell pay alike and keep the low bits.
                let tails = [0, width - 1];
                let mut credit = tails.map(|tail| Credit::from_bits(x as u64 * width + tail));
                let word = shares
                    .iter()
                    .map(|&share| {
                        let [(first, a), (last, b)] = credit.map(|c| c.grant(1, share));
                        assert_eq!(first, last);
                        credit = [a, b];
                        first == 1
                    })
                    .collect();
                let closing = ((x + n - end_cut) % n) as u64 * width;
                assert_eq!(credit.map(Credit::bits), tails.map(|tail| closing + tail));
                word
            })
            .collect();
        Self { cuts, words }
    }

    fn crossings(&self, inside: impl Fn(usize) -> bool) -> usize {
        self.cuts
            .windows(2)
            .filter(|edge| inside(edge[0]) != inside(edge[1]))
            .count()
    }

    fn checked_minimum_distance(&self) -> usize {
        let mut minimum = usize::MAX;
        for (x, a) in self.words.iter().enumerate() {
            for (y, b) in self.words.iter().enumerate().skip(x + 1) {
                let actual = a.iter().zip(b).filter(|(l, r)| l != r).count();
                let crossings = self.crossings(|q| x < q && q <= y);
                assert_eq!(actual, crossings, "pair {x},{y}, cuts {:?}", self.cuts);
                minimum = minimum.min(crossings);
            }
        }
        minimum
    }
}

fn disagreements(word: &[bool], reply: &[Option<bool>]) -> usize {
    word.iter()
        .zip(reply)
        .filter(|&(&winner, &report)| report.is_some_and(|r| r != winner))
        .count()
}

#[test]
fn crossing_distance_predicts_ambiguous_received_words() {
    const N: usize = 4;
    const MAX: usize = 4;
    for len in 0..=MAX {
        for mut tape_id in 0..(N + 1).pow(len as u32) {
            let mut steps = [0; MAX];
            for p in &mut steps[..len] {
                *p = tape_id % (N + 1);
                tape_id /= N + 1;
            }
            let tape = Tape::replay(N, &steps[..len]);
            let distance = tape.checked_minimum_distance();
            let mut least_flips = [usize::MAX; MAX + 1];
            for mut reply_id in 0..3_usize.pow(len as u32) {
                let mut reply = [None; MAX];
                for report in &mut reply[..len] {
                    *report = [None, Some(false), Some(true)][reply_id % 3];
                    reply_id /= 3;
                }
                let reply = &reply[..len];
                let erased = reply.iter().filter(|r| r.is_none()).count();
                let mut errors: [usize; N] =
                    std::array::from_fn(|x| disagreements(&tape.words[x], reply));
                errors.sort_unstable();
                // The second closest opening is the first ambiguous explanation.
                least_flips[erased] = least_flips[erased].min(errors[1]);
            }
            let mut ambiguous_at = usize::MAX;
            for (e, &cost) in least_flips[..=len].iter().enumerate() {
                ambiguous_at = ambiguous_at.min(cost);
                for t in 0..=len {
                    assert_eq!(t < ambiguous_at, distance > 2 * t + e);
                }
            }
        }
    }
}

fn bypass_last_cut(steps: &mut Vec<usize>, n: usize) {
    let last = steps.pop().unwrap();
    let before = steps.last_mut().unwrap();
    *before = (*before + last) % n;
}

#[test]
fn coprime_cycles_attain_open_and_closed_bounds() {
    for n in [2, 4, 8, 16] {
        for p in (1..n).step_by(2) {
            for d in 1_usize..=6 {
                let closed_len = d.div_ceil(2) * n;
                let open_len = closed_len - d % 2;
                let mut steps = vec![p; closed_len];
                let closed = Tape::replay(n, &steps);
                assert_eq!(closed.cuts.last(), Some(&0));
                assert_eq!(closed.checked_minimum_distance(), 2 * d.div_ceil(2));
                assert_eq!(
                    Tape::replay(n, &steps[..open_len]).checked_minimum_distance(),
                    d,
                );
                assert_eq!(
                    Tape::replay(n, &steps[..open_len - 1]).checked_minimum_distance(),
                    d - 1,
                );
                bypass_last_cut(&mut steps, n);
                let short = Tape::replay(n, &steps);
                assert_eq!(short.cuts.last(), Some(&0));
                assert_eq!(short.checked_minimum_distance(), 2 * d.div_ceil(2) - 2);
            }
        }
    }
}

#[test]
fn singleton_visits_and_copied_reports_can_overstate_protection() {
    let tape = Tape::replay(4, &[3, 1, 3, 3, 3, 1, 3]);
    assert_eq!(tape.cuts, [0, 1, 0, 1, 2, 3, 2, 3]);
    assert_eq!(
        [0, 1, 2, 3].map(|x| tape.crossings(|q| q == x)),
        [3, 4, 4, 3],
    );
    assert_eq!(tape.checked_minimum_distance(), 1);
    let a = &tape.words[1];
    let b = &tape.words[3];
    assert_eq!(a, &[true, false, true, false, true, false, true]);
    assert_eq!(b, &[true, false, true, true, true, false, true]);

    let mut received = a.iter().copied().map(Some).collect::<Vec<_>>();
    received[3] = None;
    assert_eq!([a, b].map(|word| disagreements(word, &received)), [0, 0]);
    received[3] = Some(!a[3]);
    assert_eq!([a, b].map(|word| disagreements(word, &received)), [1, 0]);
    // Two copies of the same false report agree with the false opening too.
    let copies = [received[3]; 3];
    assert_eq!(
        [a, b].map(|word| disagreements(&[word[3]; 3], &copies)),
        [3, 0],
    );
}

#[test]
fn one_lie_on_128_cells_needs_255_reports_or_256_to_return() {
    const N: usize = 128;
    let mut steps = vec![1; N];
    steps.extend(std::iter::repeat_n(N - 1, N));
    let closed = Tape::replay(N, &steps);
    assert_eq!(closed.cuts.last(), Some(&0));
    for word in &closed.words {
        assert_eq!(word.iter().filter(|&&a| a).count(), N);
    }
    assert_eq!(closed.checked_minimum_distance(), 4);
    let open = Tape::replay(N, &steps[..255]);
    assert_ne!(open.cuts.last(), Some(&0));
    assert_eq!(open.checked_minimum_distance(), 3);
    assert_eq!(Tape::replay(N, &steps[..254]).checked_minimum_distance(), 2);
    bypass_last_cut(&mut steps, N);
    let short = Tape::replay(N, &steps);
    assert_eq!(short.cuts.last(), Some(&0));
    assert_eq!(short.checked_minimum_distance(), 2);
}
