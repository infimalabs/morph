//! Phase-aware checkpoints for 0012. Only the packed colors survive setup.
use super::{Matrix, Start, aligned, apply, collisions, inverse, kernel, powers, read, tick};
use std::array::from_fn;
use std::collections::{BTreeSet, BinaryHeap};

const TAPS: [usize; 4] = [0, 0, 1, 2];
const SHAPES: usize = 552 * 49 + 24 * 5 + 3;
// Five self-edges need the gain, a five-shape chain needs only its square class.
const LOOPS: [usize; 5] = [1984, 9031, 19861, 21828, 22590];
const CHAIN: [usize; 5] = [4476, 7379, 10227, 13340, 25947];
const SLOTS: usize = SHAPES + 21 * LOOPS.len() + CHAIN.len();

fn slot((x, phase): Start) -> usize {
    let [a, b, d, e, c, f] = aligned(x);
    let ratio = |s, t| s * inverse(t) % 23;
    // Number the first block by its moving slope or, when fixed, its direction.
    let (row, p) = if e != 0 {
        (23 * ratio(a, e) + ratio(d, e), e)
    } else if (b + d) % 23 != 0 {
        (529 + ratio(b, b + d), (b + d) % 23)
    } else if b != 0 {
        (552 + ratio(a, b), b)
    } else if a != 0 {
        (575, a)
    } else {
        return SHAPES - 3 + usize::from(f == 0) + usize::from(f == 0 && c == 0);
    };
    let q = if f == 0 { c } else { f };
    let nonsquare = |v: i64| usize::from(v.pow(11) % 23 == 22);
    let parity = (phase + nonsquare(p * q % 23)) % 2;
    // When the first block is fixed, alignment has already zeroed c if f varies.
    let row = row as usize;
    let key = if row < 552 {
        let col = if f == 0 { 23 } else { ratio(c, f) as usize };
        49 * row + if q == 0 { 0 } else { 1 + 2 * col + parity }
    } else {
        let col = if q == 0 {
            0
        } else {
            1 + 2 * usize::from(f == 0) + parity
        };
        552 * 49 + 5 * (row - 552) + col
    };
    let gain = p * p * q % 23;
    if let Some(i) = LOOPS.iter().position(|&k| key == k)
        && gain > 1
    {
        SHAPES + 21 * i + gain as usize - 2
    } else if let Some(i) = CHAIN.iter().position(|&k| key == k)
        && nonsquare(gain) != 0
    {
        SHAPES + 21 * LOOPS.len() + i
    } else {
        key
    }
}

// One representative per common gain, with last nonzero free coordinate one.
fn ties(p: &[Matrix], mut visit: impl FnMut(Start, Start)) {
    for i in 0..4 {
        let rows: Matrix = from_fn(|t| p[t][TAPS[(i + t) % 4]]);
        assert!(kernel(rows).is_empty());
        for j in i + 1..4 {
            let basis = collisions::<8>(p, &TAPS, i, j);
            assert_eq!(basis.len(), 4);
            for (k, &v) in basis.iter().enumerate() {
                for mut n in 0..23i64.pow(k as u32) {
                    let mut pair = v;
                    for w in &basis[..k] {
                        pair = from_fn(|h| (pair[h] + n % 23 * w[h]) % 23);
                        n /= 23;
                    }
                    visit(
                        (pair[..6].try_into().unwrap(), i),
                        (pair[6..].try_into().unwrap(), j),
                    );
                }
            }
        }
    }
}

fn scaled((x, phase): Start, g: i64) -> Start {
    (x.map(|v| v * g % 23), phase)
}

fn writer(p: &[Matrix]) -> impl Fn(Start) -> u8 {
    let mut edges = BTreeSet::new();
    let mut marked = vec![Vec::new(); SLOTS];
    ties(p, |x, y| {
        let nine = read::<9>(x.0, x.1, &TAPS)[8] == read::<9>(y.0, y.1, &TAPS)[8];
        let split = |k| k >= SHAPES || LOOPS.contains(&k) || CHAIN.contains(&k);
        let gains = if split(slot(x)) || split(slot(y)) {
            22
        } else {
            1
        };
        for g in 1..=gains {
            let a = slot(scaled(x, g));
            let b = slot(scaled(y, g));
            let edge = (a.min(b), a.max(b));
            edges.insert(edge);
            if nine {
                // The two B–C edges of shifted_windows give up the low bit.
                let xor = if matches!(edge, (13302, 21831) | (2145, 14206)) {
                    2
                } else {
                    3
                };
                marked[a].push((b, xor));
                marked[b].push((a, xor));
            }
        }
    });

    // Contract prescribed XORs. A remaining edge forbids just one root color
    // as soon as its other end is known.
    let mut root = vec![SLOTS; SLOTS];
    let mut delta = vec![0u8; SLOTS];
    let mut graph = Vec::new();
    let mut stack = Vec::new();
    for start in 0..SLOTS {
        if root[start] != SLOTS {
            continue;
        }
        root[start] = graph.len();
        graph.push(Vec::new());
        stack.push(start);
        while let Some(a) = stack.pop() {
            for &(b, xor) in &marked[a] {
                if root[b] == SLOTS {
                    root[b] = root[a];
                    delta[b] = delta[a] ^ xor;
                    stack.push(b);
                }
                assert_eq!(delta[b] ^ delta[a], xor);
            }
        }
    }
    let mut color = vec![4u8; graph.len()];
    let cycle = |k| LOOPS.contains(&k) || (SHAPES..SHAPES + 105).contains(&k);
    for (a, b) in edges {
        for (x, y) in [(a, b), (b, a)] {
            if cycle(x) && !cycle(y) {
                color[root[y]] = 3 ^ delta[y];
            }
            if root[x] != root[y] {
                graph[root[x]].push((root[y], delta[x] ^ delta[y]));
            }
        }
    }
    // Most forbidden colors first. This is a construction for this graph only.
    let mut queue = BinaryHeap::new();
    let mut blocked = vec![0u8; graph.len()];
    for (i, neighbors) in graph.iter().enumerate() {
        for &(j, d) in neighbors {
            if color[j] < 4 {
                blocked[i] |= 1 << (color[j] ^ d);
            }
        }
        queue.push((blocked[i].count_ones(), neighbors.len(), i));
    }
    while let Some((_, _, i)) = queue.pop() {
        if color[i] < 4 {
            continue;
        }
        let c = blocked[i].trailing_ones() as u8;
        assert!(c < 4);
        color[i] = c;
        for &(j, d) in &graph[i] {
            let bit = 1 << (c ^ d);
            if color[j] == 4 && blocked[j] & bit == 0 {
                blocked[j] |= bit;
                queue.push((blocked[j].count_ones(), graph[j].len(), j));
            }
        }
    }
    let mut table = vec![0u8; SLOTS.div_ceil(4)];
    for i in 0..SLOTS {
        table[i / 4] |= (color[root[i]] ^ delta[i]) << (2 * (i % 4));
    }
    move |start| {
        let i = slot(start);
        (table[i / 4] >> (2 * (i % 4))) & 3
    }
}

#[test]
fn marked_erasure() {
    let p = powers();
    let save = writer(&p);
    let mut exposed = BTreeSet::new();
    ties(&p, |x, y| {
        let a = read::<10>(x.0, x.1, &TAPS);
        let b = read::<10>(y.0, y.1, &TAPS);
        assert_eq!(a[..8], b[..8]);
        for g in 1..23 {
            let [u, v] = [x, y].map(|s| {
                let (state, phase) = scaled(s, g);
                let code = save((state, phase));
                assert_eq!(code, save((tick(state), phase + 1)));
                code
            });
            assert_ne!(u, v);
            if a[8] == b[8] && u ^ v != 3 {
                assert_eq!(u ^ v, 2);
                assert_ne!(a[9], b[9]);
                exposed.insert(from_fn::<_, 9, _>(|t| a[t] * g % 23));
            }
        }
    });
    assert_eq!(exposed.len(), 44);
}

#[test]
fn shifted_windows() {
    let p = powers();
    let mut windows = BTreeSet::new();
    for trio in [
        [
            ([2, 10, 3, 22, 2, 7], 2),
            ([20, 5, 10, 11, 8, 15], 3),
            ([10, 11, 8, 19, 2, 5], 0),
        ],
        [
            ([17, 4, 16, 9, 1, 1], 3),
            ([13, 16, 18, 5, 17, 0], 2),
            ([16, 0, 16, 22, 12, 12], 1),
        ],
    ] {
        for g in 1..23 {
            let [a, b, c] = trio.map(|s| {
                let (x, i) = scaled(s, g);
                let old = apply(&p[505], x);
                assert_eq!(tick(old), x);
                read::<10>(old, i + 3, &TAPS)
            });
            assert_eq!(a[1..], b[1..]);
            assert_eq!(b[..9], c[..9]);
            assert_ne!(a[0], b[0]);
            assert_ne!(b[9], c[9]);
            assert!(windows.insert(from_fn::<_, 9, _>(|i| b[i])));
            assert!(windows.insert(from_fn(|i| b[i + 1])));
        }
    }
    assert_eq!(windows.len(), 88);
}

#[test]
fn eight_words_cannot_have_four_nonzero_starts() {
    let p = powers();
    // Equate the phase-zero tape in turn to each other tape.
    let rows: [[i64; 24]; 24] = from_fn(|i| {
        let (phase, t) = (1 + i / 8, i % 8);
        from_fn(|j| match j / 6 {
            0 => p[t][TAPS[t % 4]][j],
            k if k == phase => -p[t][TAPS[(phase + t) % 4]][j % 6],
            _ => 0,
        })
    });
    assert!(kernel(rows).is_empty());
}
