//! Finite turn prefixes: distinguish a fitted delay from an ordered
//! return-word forecast. The machine turns themselves repeat. See viz/docs/words.md.
use super::*;
use morph::turn;

/// Letters each test reads.
const LETTERS: usize = 10_000;

/// Derived letters that must agree with a feed before the return reader
/// trusts that the feed repeats itself.
const EVIDENCE: usize = 64;

/// The one-turn feed of `count` letters. Dots 0 and 1 make the cut, so
/// letter k reads dot k + 2: 0 where it lies on the longer arc
/// `[0, position(1))`, 1 on the shorter one. No later dot lies on a cut,
/// since `position` is a whole-number permutation of the circle.
fn cut(position: impl Fn(u64) -> u64, count: usize) -> Vec<u32> {
    let first = position(1);
    (2..count as u64 + 2)
        .map(|k| u32::from(position(k) >= first))
        .collect()
}

fn golden(count: usize) -> Vec<u32> {
    cut(turn::golden, count)
}

/// Plastic's turn by `1 / rho` alone.
fn plastic(count: usize) -> Vec<u32> {
    cut(|k| turn::plastic(k).0, count)
}

struct Derived {
    pieces: Vec<Vec<u32>>,
    names: Vec<u32>,
}

// Prefix zero cuts at every boundary, so even the original alphabet gets
// its names in first-appearance order. Later cuts omit the unfinished tail.
fn cuts(feed: &[u32], include_letters: bool) -> impl Iterator<Item = (usize, Derived)> {
    let mut starts: Vec<_> = (0..=feed.len()).collect();
    let mut prefixes = usize::from(!include_letters)..=feed.len();
    std::iter::from_fn(move || {
        for k in prefixes.by_ref() {
            if k > 0 {
                // A start lost only because the prefix no longer fits
                // cannot introduce a new return word.
                if starts.last() == Some(&(feed.len() - k + 1)) {
                    starts.pop();
                }
                let before = starts.len();
                starts.retain(|&i| feed[i + k - 1] == feed[k - 1]);
                if starts.len() <= EVIDENCE {
                    return None;
                }
                if k > 1 && starts.len() == before {
                    continue;
                }
            }
            let mut pieces: Vec<Vec<u32>> = Vec::new();
            let names = starts
                .windows(2)
                .map(|pair| {
                    let piece = &feed[pair[0]..pair[1]];
                    pieces.iter().position(|p| p == piece).unwrap_or_else(|| {
                        pieces.push(piece.to_vec());
                        pieces.len() - 1
                    }) as u32
                })
                .collect();
            return Some((k, Derived { pieces, names }));
        }
        None
    })
}

/// A feed read as `theta(y)` where `y = sigma(y)`: `theta` names the
/// return words to the feed's first `outer` letters (0: the letters
/// themselves) and `sigma` the return words to the first `inner` names of
/// `y`. Both maps are read off the letters; nothing is told.
struct Similar {
    outer: usize,
    inner: usize,
    theta: Vec<Vec<u32>>,
    y: Vec<u32>,
    sigma: Vec<Vec<u32>>,
}

impl Similar {
    fn find(feed: &[u32]) -> Option<Self> {
        cuts(feed, true).find_map(|(outer, level)| {
            let y = level.names;
            let (inner, d) = cuts(&y, false)
                .find(|(_, d)| d.pieces.iter().any(|p| p.len() > 1) && y.starts_with(&d.names))?;
            Some(Self {
                outer,
                inner,
                theta: level.pieces,
                y,
                sigma: d.pieces,
            })
        })
    }

    /// `sigma(y)`, as far as `sigma` names the letters of `y`.
    fn grown(&self) -> Vec<u32> {
        let next = (self.y.iter()).map_while(|&name| self.sigma.get(name as usize));
        next.flatten().copied().collect()
    }

    /// `theta(sigma(y))`, as far as `theta` names the letters of `sigma(y)`.
    fn rebuilt(&self) -> Vec<u32> {
        let next = self.grown();
        let rebuilt = (next.iter()).map_while(|&name| self.theta.get(name as usize));
        rebuilt.flatten().copied().collect()
    }
}

// Learn only at prefix lengths 64, 128, ... . Once accepted, keep
// expanding without consulting later letters. Return the forecast start
// and all misses; a forgetting reader starts afresh after its first miss.
fn online(feed: &[u32]) -> Option<(usize, Vec<usize>)> {
    let mut n = EVIDENCE;
    while n < feed.len() {
        if let Some(mut model) = Similar::find(&feed[..n]) {
            let mut predicted = model.rebuilt();
            if predicted.len() > n && predicted.starts_with(&feed[..n]) {
                while predicted.len() < feed.len() {
                    model.y = model.grown();
                    let next = model.rebuilt();
                    assert!(next.len() > predicted.len() && next.starts_with(&predicted));
                    predicted = next;
                }
                let misses = (n..feed.len())
                    .filter(|&i| predicted[i] != feed[i])
                    .collect();
                return Some((n, misses));
            }
        }
        n *= 2;
    }
    None
}

fn common(a: &[u32], b: &[u32]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

#[test]
fn golden_prefix_excludes_short_rules_but_admits_a_long_delay() {
    let letters = golden(10_945);
    let feed = &letters[..LETTERS];
    let q = 4_181;
    assert_eq!(common(&letters, &letters[q..]) + q, 10_944);

    // Every start repeats one of these rotations. The longest common
    // prefix of distinct rotations occurs between sorted neighbors.
    let mut rotations: Vec<_> = feed.windows(q).take(q).collect();
    rotations.sort_unstable();
    let longest = rotations.windows(2).map(|p| common(p[0], p[1])).max();
    // No duplicate (hence no shorter delay); one branching window
    // refutes every shorter context too, by taking its suffix.
    assert_eq!(longest, Some(4_179));
}

#[test]
fn adjacent_shift_mismatches_need_not_break_two_forecasts() {
    let feed = golden(LETTERS);
    let mismatches = feed[8..].iter().zip(&feed).filter(|(a, b)| a != b).count();
    assert_eq!(mismatches, 1_113);

    // Catch the first such pair with a standing delay-eight forecast.
    let mut stream = Stream::new(&Settings::default(), &[1.0], 1).unwrap();
    for (t, &letter) in feed.iter().enumerate() {
        let delay = stream
            .pending
            .filter(|&(law, _)| stream.laws[law] == [-1, 0, 0, 0, 0, 0, 0, 0, 1]);
        stream.push(i64::from(letter));
        if let Some((_, issued)) = delay
            && issued != i64::from(letter)
            && t + 1 < feed.len()
            && feed[t + 1] != feed[t - 7]
        {
            assert_eq!(issued, i64::from(feed[t - 8]));
            assert_eq!(stream.pending, None, "unexpected forecast at {}", t + 1);
            return;
        }
    }
    panic!("no standing delay-eight forecast at an adjacent mismatch pair");
}

#[test]
fn golden_return_words_forecast_the_feed() {
    let truth = golden(2 * LETTERS);
    let seen = &truth[..LETTERS];
    // The feed's first letter cuts it into return words 01 and 0, named
    // 0 and 1, and the names spell the feed again.
    let found = Similar::find(seen).unwrap();
    assert_eq!((found.outer, found.inner), (0, 1));
    assert_eq!(found.sigma, [vec![0, 1], vec![0]]);
    let predicted = found.rebuilt();
    assert!(truth.starts_with(&predicted));
    // One letter ahead per seen letter on the longer arc.
    let longer = seen.iter().filter(|&&letter| letter == 0).count();
    assert_eq!((predicted.len() - LETTERS, longer), (6_180, 6_180));
}

#[test]
fn plastic_three_letter_phases_forecast_from_return_words() {
    // Generate the reference words, not the reader's forecasts. Each
    // cubed image prolongs its own letter, so append images in order.
    let step = |&x: &u32| match x {
        1 => &[2][..],
        2 => &[3],
        3 => &[1, 2],
        _ => unreachable!(),
    };
    let images: [&[u32]; 3] = [&[1, 2], &[2, 3], &[3, 1, 2]];
    let cube = |&x: &u32| images[(x - 1) as usize];

    // The nonerasing square root in viz/docs/words.md follows from the six return
    // images alone. Check it against each fit, without fitting on the tail.
    let half: [&[u32]; 6] = [
        &[0, 1],
        &[2, 3, 4],
        &[0, 1, 3, 4],
        &[2, 4],
        &[5],
        &[0, 1, 4],
    ];
    let expand = |&i: &u32| half[i as usize];
    let [one, two, three] = [1, 2, 3].map(|start| {
        assert_eq!(step(&start)[0], start % 3 + 1);
        assert!(
            step(&start)
                .iter()
                .flat_map(step)
                .flat_map(step)
                .eq(cube(&start))
        );
        let mut truth = Vec::with_capacity(2 * LETTERS + 2);
        truth.extend_from_slice(cube(&start));
        let mut cursor = 1;
        while truth.len() < 2 * LETTERS {
            truth.extend_from_slice(cube(&truth[cursor]));
            cursor += 1;
        }
        let found = Similar::find(&truth[..LETTERS]).unwrap();
        let outer = if start == 1 { 3 } else { 2 };
        assert_eq!((found.outer, found.inner), (outer, 1));
        assert!(found.rebuilt().starts_with(&truth[..2 * LETTERS]));
        assert_eq!(found.sigma.len(), half.len());
        assert_eq!(found.theta.len(), half.len());
        for (names, image) in half.iter().zip(&found.sigma) {
            assert!(names.iter().flat_map(expand).eq(image));
        }
        let decoded = found
            .y
            .iter()
            .flat_map(expand)
            .flat_map(|&i| &found.theta[i as usize]);
        assert!(decoded.take(2 * LETTERS).eq(&truth[..2 * LETTERS]));
        assert_eq!(found.theta[0][0], start);
        found.theta
    });

    // A single source step changes the coding. Only the transition
    // from start 1 to start 2 needs to expand the return names.
    for (i, names) in half.iter().enumerate() {
        assert!(two[i].iter().flat_map(step).eq(&three[i]));
        assert!(three[i].iter().flat_map(step).eq(&one[i]));
        let decoded = names.iter().flat_map(|&j| &two[j as usize]);
        assert!(one[i].iter().flat_map(step).eq(decoded));
    }
}

#[test]
fn plastic_one_turn_feed_repeats_no_derived_feed() {
    let feed = plastic(LETTERS);
    assert!(Similar::find(&feed).is_none());
    let feeds: Vec<_> = cuts(&feed, true).map(|(_, d)| d.names).collect();
    // The most names on which two of them agree from the start.
    let mut longest = 0;
    for (i, a) in feeds.iter().enumerate() {
        for b in &feeds[i + 1..] {
            longest = longest.max(common(a, b));
        }
    }
    assert_eq!((feeds.len(), longest), (19, 11));
}

#[test]
fn golden_late_start_can_hide_the_repeat_even_without_more_flips() {
    let clean = golden(LETTERS);
    let mut flipped = clean.clone();
    let flips = [2_500, 5_000, 7_500];
    for i in flips {
        flipped[i] ^= 1;
    }
    // Keeping the substitution predicts every other letter, including
    // the one immediately after each break.
    let (first, misses) = online(&flipped).unwrap();
    assert_eq!(first, 128);
    assert_eq!(misses, flips);
    let start = misses[0] + 1;
    let late = &clean[start..];
    assert_eq!(online(&clean[..late.len()]), Some((128, vec![])));
    assert_eq!(online(late), None);
    assert_eq!(online(&flipped[start..]), None);
    check_golden_handoff(&clean, start);

    // Even the whole suffix at once fails before expansion.
    let (mut trials, mut longest) = (0, 0);
    for (_, d) in cuts(late, true) {
        for (_, c) in cuts(&d.names, false) {
            if c.pieces.iter().any(|p| p.len() > 1) {
                trials += 1;
                longest = longest.max(common(&d.names, &c.names));
            }
        }
    }
    assert_eq!((trials, longest), (21, 13));

    // A clean start can also admit a false copy.
    let (first, misses) = online(&clean[89..89 + late.len()]).unwrap();
    assert_eq!((first, misses[0]), (128, 142));
}

fn check_golden_handoff(clean: &[u32], start: usize) {
    use morph::credit::{Credit, Share};

    let late = &clean[start..];
    assert_eq!(clean[205..205 + 170], late[..170]);
    assert_eq!((clean[205 + 170], late[170]), (1, 0));

    // Infer the possible opening words from the letters, not the offset.
    // The cumulative grant at k jumps once, at golden(k).
    let g = turn::golden(1);
    let share = Share::of(g.wrapping_neg(), g).unwrap();
    let seen = 128;
    let (mut lo, mut hi) = (0, u64::MAX);
    let mut hits = 0;
    for (i, &letter) in late[..seen].iter().enumerate() {
        let k = i as u64 + 1;
        hits += u64::from(letter);
        if hits == Credit::from_bits(0).grant(k, share).0 {
            hi = hi.min(turn::golden(k) - 1);
        } else {
            lo = lo.max(turn::golden(k));
        }
    }
    assert_eq!(hi - lo + 1, 149_983_443_348_838_269);
    assert_eq!((lo, hi + 1), (turn::golden(82), turn::golden(27)));

    // Distinct cuts; none on consecutive ticks. Straddle each cut and
    // read its two letters directly, skipping the common prefix.
    assert_eq!(g % 2, 1);
    assert!(hi - lo + 1 < g.min(g.wrapping_neg()));
    let last = late.len() as u64;
    let mut cuts = 0;
    for k in seen as u64 + 1..=last {
        let cut = turn::golden(k);
        if !(lo + 1..=hi).contains(&cut) {
            continue;
        }
        if cuts == 0 {
            assert_eq!(k, 171);
        }
        assert!(k < last);
        let pair = [cut - 1, cut].map(|bits| {
            let (_, before) = Credit::from_bits(bits).grant(k - 1, share);
            let (first, after) = before.grant(1, share);
            [first, after.grant(1, share).0]
        });
        assert_eq!(pair, [[0, 1], [1, 0]], "cut at letter {k}");
        cuts += 1;
    }
    assert_eq!(cuts, 60);

    // Neighbors reproduce the entire run but split on a new share after 128.
    let a = !turn::golden(start as u64 + 1);
    let [x, y] = [a, a + 1].map(|bits| {
        let opening = Credit::from_bits(bits);
        let mut credit = opening;
        for &letter in late {
            let (bit, next) = credit.grant(1, share);
            assert_eq!(bit, u64::from(letter));
            credit = next;
        }
        opening.grant(seen as u64, share).1
    });
    let changed = Share::of(y.bits().wrapping_neg(), y.bits()).unwrap();
    assert_eq!((x.grant(1, changed).0, y.grant(1, changed).0), (0, 1));
}
