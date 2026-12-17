use super::algebra::{drive, step};
use morph::experimental::joining::{salem_clock_residual, salem_clock_split};

#[cfg(test)]
#[path = "chronology.rs"]
mod chronology;

const SHARED: [i128; 4] = [1, -1, -1, -1];
const PLASTIC_PARENT: [i128; 5] = [1, 0, -2, -2, 0];
const GOLDEN_PARENT: [i128; 7] = [1, -1, -1, 0, 0, -1, -1];
const ALTERNATING: [i128; 1] = [1];
const GOLDEN_PRIVATE: [i128; 3] = [1, 0, 0];

const THREE: [i128; 5] = [-1, 1, 1, 1, 2];
const NINE: [i128; 7] = [-2, 1, 1, 5, 1, 1, 7];
const NINE_MIDDLE_PEAK: [i128; 8] = [-4, 2, 5, 1, 5, 5, 5, 3];
const NINE_LOW_PEAK: [i128; 12] = [1, -2, 0, 1, -3, 0, 4, 3, 4, 4, 4, 4];
const NONCONSTANT: [i128; 5] = [1, -1, 0, 1, -1];

// Read the highest coefficient at the terminal phase, then coast for D−1 ticks.
fn samples<const D: usize>(mut state: [i128; D], parent: &[i128; D]) -> [i64; D] {
    std::array::from_fn(|i| {
        if i != 0 {
            state = step(state, parent);
        }
        i64::try_from(state[D - 1]).unwrap()
    })
}

fn residues([a, b, c, d]: [i128; 4]) -> (i128, i128) {
    ((a - b + 4 * c - d).rem_euclid(9), (b + c).rem_euclid(3))
}

fn peak(word: &[i128]) -> i128 {
    word.iter().map(|u| u.abs()).max().unwrap()
}

fn check_eleven_tick_bound(target: [i128; 7]) {
    let read = |state: [i128; 7]| {
        state
            .into_iter()
            .zip([4, 2, 1, 1, 0, 1, 0])
            .map(|(value, weight)| value * weight)
            .sum::<i128>()
    };
    let mut power = [1, 0, 0, 0, 0, 0, 0];
    let mut weights = [0; 11];
    weights[0] = read(power);
    for weight in &mut weights[1..] {
        power = step(power, &GOLDEN_PARENT);
        *weight = read(power);
    }
    assert_eq!(weights, [4, 2, 1, 1, 0, 1, 0, 0, 0, 0, 0]);
    let cap = 4 * weights.into_iter().map(i128::abs).sum::<i128>();
    let needed = read(target);
    assert_eq!((cap, needed), (36, 37));
    println!("11 ticks at peak 4: dual reading at most {cap}; +9 needs {needed}");
}

pub(super) fn print() {
    let [(plastic_three, _), nine, middle_peak, low_peak, _] = [
        ("+3", &THREE[..], [3, 0, 0, 0], [1, 2, 1], [3, 3]),
        ("+9", &NINE[..], [9, 0, 0, 0], [0; 3], [0; 2]),
        ("+9 middle peak", &NINE_MIDDLE_PEAK[..], [9, 0, 0, 0], [0; 3], [0; 2]),
        ("+9 low peak", &NINE_LOW_PEAK[..], [9, 0, 0, 0], [0; 3], [0; 2]),
        ("nonconstant", &NONCONSTANT[..], [-2, 2, 1, 0], [0; 3], [0; 2]),
    ]
    .map(|(name, word, shared, golden_private, phase)| {
        let plastic = drive(word.iter().copied(), &PLASTIC_PARENT);
        let golden = drive(word.iter().copied(), &GOLDEN_PARENT);
        for state in [&plastic[..], &golden[..]] {
            assert_eq!(drive(state.iter().rev().copied(), &SHARED), shared);
        }
        assert_eq!(drive(plastic.into_iter().rev(), &ALTERNATING), [0]);
        assert_eq!(
            drive(golden.into_iter().rev(), &GOLDEN_PRIVATE),
            golden_private
        );

        let plastic_read = salem_clock_residual(samples(plastic, &PLASTIC_PARENT));
        let golden_read = salem_clock_split(samples(golden, &GOLDEN_PARENT));
        assert_eq!(plastic_read, 0);
        assert_eq!(golden_read, (0, phase));
        let (mod9, mod3) = residues(shared);
        assert_eq!(mod9 % 3, 0);
        assert_eq!((mod9, mod3) == (0, 0), golden_private == [0; 3]);

        println!(
            "{name}: {} ticks, peak {}; shared {shared:?}, plastic residual {plastic_read}, golden split {golden_read:?}",
            word.len(),
            peak(word),
        );
        (plastic, golden)
    });
    // The shortest words end in reduced representatives of full degree.
    assert_ne!(plastic_three[4], 0);
    assert_ne!(nine.1[6], 0);
    assert_eq!([middle_peak, low_peak], [nine; 2]);
    assert_eq!(peak(&THREE), 2);
    assert_eq!(
        [peak(&NINE), peak(&NINE_MIDDLE_PEAK), peak(&NINE_LOW_PEAK)],
        [7, 5, 4]
    );
    check_eleven_tick_bound(nine.1);
    let (mod9, mod3) = residues([1, 0, 0, 0]);
    assert_eq!((mod9, mod3), (1, 0));
    println!(
        "+1: no clean write at either port (plastic mod 3: {}; golden mod 9 and 3: ({mod9}, {mod3}))",
        mod9 % 3,
    );
}

#[test]
fn native_writes_distinguish_shared_payload_from_private_leakage() {
    print();
}

#[test]
fn native_relay_terminal_reads_need_an_independent_tick_mark() {
    use super::algebra::back;

    #[derive(Clone, Copy)]
    enum Event<const D: usize> {
        Tick,
        Write([i128; D]),
    }
    use Event::{Tick, Write};

    fn compare<const D: usize>(
        tick: impl Fn([i128; D]) -> [i128; D],
        back: impl Fn([i128; D]) -> [i128; D],
        at_turn: [i128; D],
        write: [i128; D],
    ) {
        let initial = back(at_turn);
        let middle: [i128; D] = std::array::from_fn(|j| 7 - 3 * j as i128);
        let run = |events: &[Event<D>]| {
            let mut state = initial;
            let mut mark = 0;
            for &event in events {
                match event {
                    Tick => {
                        state = tick(state);
                        mark += 1;
                    }
                    Write(delta) => {
                        state = std::array::from_fn(|j| state[j] + delta[j]);
                    }
                }
            }
            // The same static middle is added at turnaround and removed by
            // the reverse transport. The clock reads events, not state.
            let terminal: [i128; D] = std::array::from_fn(|j| state[j] + middle[j]);
            let returned = back(std::array::from_fn(|j| terminal[j] - middle[j]));
            (terminal, returned, mark)
        };
        let (_, no_write, nominal_mark) = run(&[Tick]);
        let (edited, edited_return, edit_mark) = run(&[Tick, Write(write)]);
        let (late, late_return, late_mark) = run(&[Tick, Tick]);
        assert_eq!(no_write, initial);
        assert_eq!(
            std::array::from_fn(|j| edited_return[j] - no_write[j]),
            back(write)
        );
        assert_ne!(edited_return, no_write);
        assert_eq!((late, late_return), (edited, edited_return));
        assert_eq!((nominal_mark, edit_mark, late_mark), (1, 1, 2));
        assert_eq!(back(late_return), initial); // use the actual tick count
    }

    fn native<const D: usize>(parent: &[i128; D]) {
        let write = drive(NINE, parent);
        let tick = |x| step(x, parent);
        let x_write = tick(write);
        let x3_write = tick(tick(x_write));
        let at_turn = std::array::from_fn(|j| x3_write[j] - x_write[j] - 2 * write[j]);
        assert_eq!(drive(at_turn.into_iter().rev(), &SHARED), [-18, -9, 0, 9]);
        compare(tick, |x| back(x, parent), at_turn, write);
    }

    native(&PLASTIC_PARENT);
    native(&GOLDEN_PARENT);

    // An ordinary cyclic shift also confuses a write with an extra tick
    // under the same two read choices: full endpoint, then endpoint + mark.
    let shift = |[a, b, c]: [i128; 3]| [c, a, b];
    let unshift = |[a, b, c]: [i128; 3]| [b, c, a];
    compare(shift, unshift, [0, 9, 0], [0, -9, 9]);
}

#[test]
fn two_taps_lift_the_plastic_endpoint() {
    // X = r + H5(a + bx), ascending power order on these bounded fixtures.
    let lift = |r: [i128; 5], a: i128, b: i128| {
        let mut x = [0; 7];
        x[..5].copy_from_slice(&r);
        for (i, c) in PLASTIC_PARENT.into_iter().chain([1]).enumerate() {
            x[i] += a * c;
            x[i + 1] += b * c;
        }
        x
    };
    let almost = [-2, 2, 3, -3, -1, 4, 3, 4, 4, 4, 4];
    let gold = drive(almost, &GOLDEN_PARENT);
    let plastic = drive(almost, &PLASTIC_PARENT);
    let clean = drive(NINE, &GOLDEN_PARENT);
    assert_eq!(peak(&almost), 4);
    assert_eq!(plastic, drive(NINE, &PLASTIC_PARENT));
    assert_eq!(
        std::array::from_fn(|i| gold[i] - clean[i]),
        lift([0; 5], -1, 0)
    );
    let dirty_tape = samples(gold, &GOLDEN_PARENT);
    let clean_tape = samples(clean, &GOLDEN_PARENT);
    assert_eq!(dirty_tape[0], clean_tape[0]);
    assert_eq!(dirty_tape[1], clean_tape[1] - 1);
    assert_eq!(salem_clock_split(dirty_tape), (0, [3, -3]));

    let basis = (0..7).map(|j| std::array::from_fn(|i| i128::from(i == j)));
    for x in basis.chain([gold]) {
        let r = drive(x.into_iter().rev(), &PLASTIC_PARENT);
        let mut next = step(x, &GOLDEN_PARENT);
        let b = x[6];
        let a = next[6] - b;
        assert_eq!(lift(r, a, b), x);
        // Adding the same signed input at the low coefficient changes r,
        // not the carry t coming from the departing highest plastic word.
        let mut r_next = step(r, &PLASTIC_PARENT);
        r_next[0] -= 2;
        next[0] -= 2;
        assert_eq!(lift(r_next, r[4] - b, a + b), next);
    }
}

#[cfg(test)]
fn residue<const D: usize>(state: &[i128; D], base: i128, modulus: i128) -> i128 {
    state
        .iter()
        .rev()
        .fold(0, |s, &c| (base * s + c).rem_euclid(modulus))
}

#[test]
fn binary_checksum_from_endpoint() {
    // Inputs are chronological bits; drive returns coefficients lowest power first.
    fn endpoint<const D: usize>(word: &str, law: &[i128; D], modulus: i128) -> [i128; D] {
        let bits = word.bytes().map(|b| i128::from(b - b'0'));
        let state = drive(bits.clone(), law);
        let direct = bits.fold(0, |s, bit| (2 * s + bit) % modulus);
        assert_eq!(
            residue(&state, 2, modulus),
            direct,
            "{word} modulo {modulus}"
        );
        state
    }

    for (left, right, difference, same_state) in [
        ("10001", "01110", 3, [true, false, false]),
        ("10000001", "01100110", 27, [true, true, true]),
        ("100001110", "011100001", 45, [true, true, false]),
        // Both read 1 modulo 3, but x² and 1 are distinct quartic states.
        ("100", "001", 3, [false, false, false]),
    ] {
        let [a, b] = [left, right].map(|s| i128::from_str_radix(s, 2).unwrap());
        assert_eq!(a - b, difference);
        assert_eq!(
            [
                endpoint(left, &SHARED, 3) == endpoint(right, &SHARED, 3),
                endpoint(left, &PLASTIC_PARENT, 9) == endpoint(right, &PLASTIC_PARENT, 9),
                endpoint(left, &GOLDEN_PARENT, 27) == endpoint(right, &GOLDEN_PARENT, 27),
            ],
            same_state,
            "{left} versus {right}",
        );
    }
}

#[test]
fn reverse_checksum_from_endpoint() {
    // For length < D no reduction occurred. Otherwise reverse the D stored
    // coefficients, then shift n−D more times to restore the message's phase.
    fn mirror<const D: usize>(state: &[i128; D], n: usize, law: &[i128; D]) -> [i128; D] {
        let used = n.min(D);
        drive(
            state[..used]
                .iter()
                .copied()
                .chain(std::iter::repeat_n(0, n - used)),
            law,
        )
    }

    fn check<const D: usize>(word: &str, law: &[i128; D], m: i128, order: usize) -> (i128, i128) {
        let bits = word.bytes().map(|b| i128::from(b - b'0'));
        let n = word.len();
        let state = drive(bits.clone(), law);
        let backward = mirror(&state, n, law);
        assert_eq!(backward, drive(bits.clone().rev(), law));
        assert_eq!(mirror(&backward, n, law), state);

        // Independent baseline: update both checksums while each bit is present.
        let (mut f, mut b, mut weight) = (0, 0, 1);
        for bit in bits {
            f = (2 * f + bit) % m;
            b = (b + weight * bit) % m;
            weight = 2 * weight % m;
        }
        let reflected = if n == 0 {
            0
        } else {
            let phase = (n - 1) % order;
            let scale = (0..phase).fold(1, |s, _| 2 * s % m);
            scale * residue(&state, (m + 1) / 2, m) % m
        };
        assert_eq!((residue(&state, 2, m), reflected), (f, b));
        (f, b)
    }

    // Padding 1 on the left leaves its endpoint fixed. Its reverse reads 2^k.
    fn check_phase<const D: usize>(law: &[i128; D], m: i128, order: usize) {
        let one = drive([1], law);
        let mut power = 1;
        for k in 1..=order {
            power = 2 * power % m;
            assert_eq!(power == 1, k == order);
            assert_eq!(residue(&mirror(&one, k + 1, law), 2, m), power);
        }
        for word in ["", "1", "01", "01101", "10110000011100"] {
            check(word, law, m, order);
        }
    }
    check_phase(&SHARED, 3, 2);
    check_phase(&PLASTIC_PARENT, 9, 6);
    check_phase(&GOLDEN_PARENT, 27, 18);
    assert_eq!(check("00001", &GOLDEN_PARENT, 27, 18), (1, 16));
    assert_eq!(check("11100", &GOLDEN_PARENT, 27, 18), (1, 7));

    let words = ["1000000110000001", "0110011010000001"];
    assert_eq!(words.map(|w| w.bytes().eq(w.bytes().rev())), [true, false]);
    let [a, b] = words.map(|w| drive(w.bytes().map(|c| i128::from(c - b'0')), &GOLDEN_PARENT));
    assert_eq!(a, b);
    assert_eq!(mirror(&b, words[1].len(), &GOLDEN_PARENT), b);
}
