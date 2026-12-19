//! Check held differences, native committed grants and formal wrap weights independently.
use morph::credit::{Credit, Share};

type Table<const N: usize> = [[[i32; N]; N]; N];

const UNIT: u64 = 1;
const LOW_BIT: u64 = 1;
const HALF_GRID: usize = 2;
const QUARTER_GRID: usize = 4;
const EIGHTH_GRID: usize = 8;
const SIXTEENTH_GRID: usize = 16;

fn width<const N: usize>() -> u32 {
    assert!(N.is_power_of_two() && N >= 2);
    N.trailing_zeros()
}

fn credit<const N: usize>(b: usize, dust: u64) -> Credit {
    Credit::from_bits(((b as u64) << (u64::BITS - width::<N>())) | dust)
}

fn threshold<const N: usize>(h: usize) -> Share {
    Share::of((N - h) as u64, h as u64).unwrap()
}

fn tables<const N: usize>(dust: u64) -> (Table<N>, Table<N>) {
    let offers = std::array::from_fn::<_, N, _>(threshold::<N>);
    let mut held = [[[0; N]; N]; N];
    let mut stepped = held;
    for (b, (fixed, tape)) in held.iter_mut().zip(&mut stepped).enumerate() {
        let opening = credit::<N>(b, dust);
        let wins = offers.map(|a| opening.grant(UNIT, a).0 as i32);
        assert_eq!(opening.grant(UNIT, threshold::<N>(N)), (0, opening));
        for (h, &a) in offers.iter().enumerate() {
            let (first, after) = opening.grant(UNIT, a);
            assert_eq!(first, u64::from(b >= h));
            assert_eq!(after, credit::<N>((b + N - h) % N, dust));
            for (k, &c) in offers.iter().enumerate() {
                let (second, end) = after.grant(UNIT, c);
                fixed[h][k] = wins[h] * wins[k];
                tape[h][k] = (first * second) as i32;
                assert_eq!(end, credit::<N>((b + 2 * N - h - k) % N, dust));
            }
        }
    }
    (held, stepped)
}

fn differences<const N: usize>(dust: u64) {
    let (held, stepped) = tables::<N>(dust);
    let mut diagonal = held;
    let mut truncated = stepped;
    for (b, (d, t)) in diagonal.iter_mut().zip(&mut truncated).enumerate() {
        let at = |h, k| {
            held[b]
                .get(h)
                .and_then(|r: &[i32; N]| r.get(k))
                .copied()
                .unwrap_or(0)
        };
        for (h, (d_row, t_row)) in d.iter_mut().zip(t).enumerate() {
            for (k, (d, t)) in d_row.iter_mut().zip(t_row).enumerate() {
                *d = at(h, k) - at(h + 1, k) - at(h, k + 1) + at(h + 1, k + 1);
                *t = stepped[b][h][k] - b.checked_sub(1).map_or(0, |p| stepped[p][h][k]);
                assert_eq!(*d, i32::from(b == h && b == k));
                assert_eq!(*t, i32::from(b == h + k));
            }
        }
    }
    // Invert the native differences without assuming either support.
    for (b, (original, advanced)) in held.iter().zip(&stepped).enumerate() {
        for (h, (h_row, k_row)) in original.iter().zip(advanced).enumerate() {
            for (k, (&fixed, &moved)) in h_row.iter().zip(k_row).enumerate() {
                assert_eq!(
                    fixed,
                    diagonal[b][h..].iter().flat_map(|r| &r[k..]).sum::<i32>()
                );
                assert_eq!(
                    moved,
                    truncated[..=b].iter().map(|slice| slice[h][k]).sum::<i32>()
                );
            }
        }
    }
    // Every flattening has an identity minor. On the held tensor take paired
    // equal indices; on the multiplication tensor take a zero input or
    // output/input pairs with the other input zero.
    for (b, (d, t)) in diagonal.iter().zip(&truncated).enumerate() {
        for k in 0..N {
            let identity = i32::from(b == k);
            assert_eq!(
                (d[k][k], diagonal[k][b][k], diagonal[k][k][b]),
                (identity, identity, identity)
            );
            assert_eq!((t[0][k], t[k][0]), (identity, identity));
        }
    }
    // The h=1 slice, normalized by the identity slice h=0, is nilpotent.
    let mut x = [0; N];
    x[0] = 1;
    for power in 1..=N {
        x = std::array::from_fn(|b| truncated[b][1].iter().zip(x).map(|(t, a)| t * a).sum());
        assert_eq!(x, std::array::from_fn(|b| i32::from(b == power)));
    }
}

#[test]
fn carry_tensor_finite_differences_match_native_grants() {
    differences::<HALF_GRID>(0);
    differences::<QUARTER_GRID>(0);
    differences::<EIGHTH_GRID>(LOW_BIT);
    differences::<SIXTEENTH_GRID>(u64::MAX >> width::<SIXTEENTH_GRID>());
    let pair = [threshold::<QUARTER_GRID>(1), threshold::<QUARTER_GRID>(3)];
    let opening = credit::<QUARTER_GRID>(2, 7);
    let replay = |order: [usize; 2]| {
        let (a, next) = opening.grant(UNIT, pair[order[0]]);
        let (b, end) = next.grant(UNIT, pair[order[1]]);
        ([a, b], end)
    };
    assert_eq!(replay([0, 1]), ([1, 0], opening));
    assert_eq!(replay([1, 0]), ([0, 1], opening));
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Wrap {
    residue: usize,
    exponent: usize,
}

fn carry<const N: usize>(left: Wrap, right: Wrap) -> Wrap {
    let mut c = 0;
    let mut residue = 0;
    for i in 0..width::<N>() {
        let sum = (left.residue >> i & 1) + (right.residue >> i & 1) + c;
        residue |= (sum & 1) << i;
        c = sum >> 1;
    }
    Wrap {
        residue,
        exponent: left.exponent + right.exponent + c,
    }
}

fn wrap_family<const N: usize>() {
    let mut max_exponent = 0;
    for code in 0..N.pow(4) {
        let h = [1, N, N * N, N.pow(3)].map(|place| code / place % N);
        let total = h.iter().sum::<usize>();
        let factors = h.map(|residue| Wrap {
            residue,
            exponent: 0,
        });
        let by_digits = factors.into_iter().fold(Wrap::default(), carry::<N>);
        let [a, b, c, d] = factors;
        assert_eq!(by_digits, carry::<N>(carry::<N>(a, b), carry::<N>(c, d)));
        assert_eq!(
            by_digits,
            Wrap {
                residue: total % N,
                exponent: total / N
            }
        );
        max_exponent = max_exponent.max(by_digits.exponent);
        for b in 0..N {
            let (mut word, mut deficits) = (credit::<N>(b, LOW_BIT), 0);
            for cut in h {
                let (win, next) = word.grant(UNIT, threshold::<N>(cut));
                deficits += (UNIT - win) as usize;
                word = next;
            }
            let c = (word.bits() >> (u64::BITS - width::<N>())) as usize;
            assert_eq!(word, credit::<N>(c, LOW_BIT));
            assert_eq!(by_digits.residue, (b + N - c) % N);
            assert_eq!(deficits, by_digits.exponent + usize::from(c > b));
        }
    }
    assert!(max_exponent >= 2);
}

#[test]
fn carry_tensor_contracts_two_state_carries_through_multiple_wraps() {
    wrap_family::<HALF_GRID>();
    wrap_family::<QUARTER_GRID>();
    wrap_family::<EIGHTH_GRID>();
    let one = Wrap {
        residue: 1,
        exponent: 0,
    };
    let independent = one.residue ^ one.residue;
    assert_eq!(independent, 0);
    assert_eq!(
        carry::<QUARTER_GRID>(one, one),
        Wrap {
            residue: 2,
            exponent: 0
        }
    );
    assert_eq!(
        carry::<HALF_GRID>(one, one),
        Wrap {
            residue: 0,
            exponent: 1
        }
    );
}

fn cyclic_mod2<const N: usize>(a: u64, b: u64) -> u64 {
    let mut out = 0;
    for i in 0..N {
        for j in 0..N {
            let term = (a >> i & 1) & (b >> j & 1);
            out ^= term << ((i + j) % N);
        }
    }
    out
}

fn substitution<const N: usize>() {
    // Column i is the expanded (1+x)^i in the cyclic ring, not its
    // expected truncated multiplication table.
    const ONE_PLUS_X: u64 = 0b11;
    let mut columns = [1; N];
    for i in 1..N {
        columns[i] = cyclic_mod2::<N>(columns[i - 1], ONE_PLUS_X);
        assert_eq!(columns[i] >> i, 1); // triangular and unit diagonal
    }
    assert_eq!(cyclic_mod2::<N>(columns[N - 1], ONE_PLUS_X), 0);
    for (i, &a) in columns.iter().enumerate() {
        for (j, &b) in columns.iter().enumerate() {
            assert_eq!(
                cyclic_mod2::<N>(a, b),
                columns.get(i + j).copied().unwrap_or(0)
            );
        }
    }
}

#[test]
fn carry_tensor_dyadic_cyclic_law_becomes_truncated_mod_two() {
    substitution::<HALF_GRID>();
    substitution::<QUARTER_GRID>();
    substitution::<EIGHTH_GRID>();
    substitution::<SIXTEENTH_GRID>();
}
