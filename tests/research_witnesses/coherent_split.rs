//! Literal four-output split amplitudes; each nonzero fork has the same scale.

const LABELS: usize = 4;
const SITES: usize = 4;
type Word = [usize; SITES];
type Join = fn(usize, usize) -> usize;
type Fork = fn(usize, usize) -> i32;

fn words() -> impl Iterator<Item = Word> {
    (0..LABELS.pow(SITES as u32))
        .map(|key| std::array::from_fn(|i| key / LABELS.pow(i as u32) % LABELS))
}

fn cyclic(a: usize, b: usize) -> usize {
    (a + b) % LABELS
}

fn bits(a: usize, b: usize) -> usize {
    a ^ b
}

fn carry(a: usize, b: usize) -> i32 {
    1 - 2 * i32::from(a + b >= LABELS)
}

fn ordered(a: usize, b: usize) -> i32 {
    1 - 2 * ((a & 1) * (b >> 1)) as i32
}

fn paths([a, b, c, d]: Word, join: Join, f: Fork) -> [i32; 5] {
    let (ab, bc, cd) = (join(a, b), join(b, c), join(c, d));
    [
        f(a, b) * f(ab, c) * f(join(ab, c), d),
        f(b, c) * f(a, bc) * f(join(a, bc), d),
        f(a, b) * f(c, d) * f(ab, cd),
        f(b, c) * f(bc, d) * f(a, join(bc, d)),
        f(c, d) * f(b, cd) * f(a, join(b, cd)),
    ]
}

fn assert_isometry(join: Join, f: Fork, width: i32) {
    let mut squared_norms = [0; LABELS];
    for a in 0..LABELS {
        for b in 0..LABELS {
            squared_norms[join(a, b)] += f(a, b).pow(2);
        }
    }
    // Different root columns have disjoint support by construction.
    assert_eq!(squared_norms, [width; LABELS]);
}

#[test]
fn coherent_split_checks_all_bracketings_and_the_support_boundary() {
    let subgroup: Fork = |a, _| i32::from(a.is_multiple_of(2));
    let broken: Fork = |a, b| if a == 1 && b == 1 { -1 } else { 1 };
    for (join, fork, width) in [
        (cyclic as Join, carry as Fork, LABELS as i32),
        (bits as Join, ordered as Fork, LABELS as i32),
        (cyclic as Join, subgroup, 2),
        (cyclic as Join, broken, LABELS as i32),
    ] {
        assert_isometry(join, fork, width);
    }
    for word in words() {
        let wraps = word.iter().sum::<usize>() / LABELS;
        assert_eq!(paths(word, cyclic, carry), [(-1_i32).pow(wraps as u32); 5]);
        let pairs = word.iter().enumerate().map(|(i, &a)| {
            word[i + 1..]
                .iter()
                .filter(|&&b| a & 1 != 0 && b >> 1 != 0)
                .count()
        });
        let crossed = (-1_i32).pow(pairs.sum::<usize>() as u32);
        assert_eq!(paths(word, bits, ordered), [crossed; 5]);
        let supported = word[..SITES - 1].iter().all(|x| x.is_multiple_of(2));
        assert_eq!(paths(word, cyclic, subgroup), [i32::from(supported); 5]);
    }
    assert_eq!(paths([1, 1, 2, 0], cyclic, broken), [-1, 1, -1, 1, 1]);
}

fn swap_projection(join: Join, fork: Fork, left: usize) -> i32 {
    words()
        .filter(|word| word.iter().copied().reduce(join) == Some(0))
        .map(|mut word| {
            let a = paths(word, join, fork)[0];
            word.swap(left, left + 1);
            let b = paths(word, join, fork)[0];
            // Four times the projected squared norm, before normalization.
            (a + b).pow(2)
        })
        .sum()
}

#[test]
fn coherent_split_word_laws_tie_but_fixed_swap_meter_separates() {
    let unsigned: Fork = |_, _| 1;
    let scale = LABELS.pow((SITES - 1) as u32) as i32;
    let word_law = |join: Join, fork: Fork| {
        words().map(move |word| {
            if word.into_iter().reduce(join) == Some(0) {
                paths(word, join, fork)[0].pow(2)
            } else {
                0
            }
        })
    };
    assert!(word_law(bits, ordered).eq(word_law(bits, unsigned)));
    assert!(word_law(cyclic, carry).eq(word_law(cyclic, unsigned)));
    for left in 0..SITES - 1 {
        assert_eq!(swap_projection(bits, unsigned, left), 4 * scale);
        assert_eq!(swap_projection(cyclic, carry, left), 4 * scale);
        assert_eq!(2 * swap_projection(bits, ordered, left), 5 * scale);
    }
}
