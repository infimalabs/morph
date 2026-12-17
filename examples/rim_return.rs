//! Final-mark queries for three fixed integer cuts. No intermediate events.
use morph::experimental::rim::Rim;
use std::{hint::black_box, time::Instant};

fn replay(rim: Rim, mut x: u64, laps: u64) -> u64 {
    for _ in 0..laps {
        x = rim.step(x).unwrap();
    }
    x
}

fn third_turn(rim: Rim) -> Option<ThirdTurn> {
    let [first, second, size] = rim.ends();
    let shift = size - first;
    (second.checked_sub(shift) == Some(shift)).then_some(ThirdTurn {
        shift,
        short_last: size - second,
    })
}

#[derive(Clone, Copy)]
struct ThirdTurn {
    shift: u64,
    short_last: u64,
}

impl ThirdTurn {
    // x = residue + level*shift; each residue occurs at two or three levels.
    fn jump(self, x: u64, laps: u64) -> u64 {
        let s = self.shift;
        let (r, k) = if x >= 2 * s {
            (x - 2 * s, 2)
        } else if x >= s {
            (x - s, 1)
        } else {
            (x, 0)
        };
        let level = if r < self.short_last {
            (k + laps % 3) % 3
        } else {
            (k + (laps & 1)) & 1
        };
        r + level * s
    }
}

fn batch(marks: &[u64], query: impl Fn(u64) -> u64) -> (f64, u64) {
    let mut samples = [0; 5];
    let mut checksum = 0;
    for sample in &mut samples {
        let start = Instant::now();
        checksum = black_box(black_box(marks).iter().map(|&x| query(x)).sum());
        *sample = start.elapsed().as_nanos();
    }
    samples.sort_unstable();
    (samples[2] as f64 / marks.len() as f64, checksum)
}

fn main() {
    // Nearest individual endpoints on 2^24 slots would instead put the
    // second cut at 12_816_653. Preserve the one-third turn deliberately.
    let size = 1 << 24;
    let rim = Rim::from_ends([10_368_890, 12_816_652, size]).unwrap();
    let jump = third_turn(rim).unwrap();
    let rounded = Rim::from_ends([10_368_890, 12_816_653, size]).unwrap();
    assert!(third_turn(rounded).is_none());
    let marks: [u64; 8192] = std::array::from_fn(|i| (i as u64 * 2_654_435_761) % size);
    println!("8192 fixed marks, median of 5 batches, ns per final mark; no intermediate events");
    for laps in [1, 8, 127, 4097] {
        assert!(
            marks
                .iter()
                .all(|&x| jump.jump(x, laps) == replay(rim, x, laps))
        );
        let laps = black_box(laps);
        let (literal, a) = batch(&marks, |x| replay(rim, x, laps));
        let (bounded, c) = batch(&marks, |x| replay(rim, x, laps % 6));
        let (direct, b) = batch(&marks, |x| jump.jump(x, laps));
        assert_eq!(a, b);
        assert_eq!(a, c);
        println!(
            "{laps:4} laps: literal {literal:.2}, mod-six {bounded:.2}, direct {direct:.2}, checksum {a}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carried_mark_distinguishes_cut_order() {
        // Equal thirds. A cut displacement of three ranks is 1/32 of the whole.
        let carry = |mark, order: [(u64, u64); 4]| {
            order.into_iter().fold(mark, |x, (inner, outer)| {
                Rim::from_ends([32 + inner, 64 + outer, 96])
                    .unwrap()
                    .step(x)
                    .unwrap()
            })
        };
        let inner_first = [(3, 0), (3, 3), (0, 3), (0, 0)];
        let outer_first = [(0, 3), (3, 3), (3, 0), (0, 0)];
        assert_eq!((carry(69, inner_first), carry(69, outer_first)), (63, 60));
        assert_eq!((carry(48, inner_first), carry(48, outer_first)), (36, 36));
    }

    #[test]
    fn every_small_resonant_rim_including_its_cut_points() {
        for size in 3..=64 {
            for shift in 1..size {
                if 2 * shift >= size || 3 * shift <= size {
                    continue;
                }
                let rim = Rim::from_ends([size - shift, 2 * shift, size]).unwrap();
                let jump = third_turn(rim).unwrap();
                for x in 0..size {
                    let mut stepped = x;
                    for laps in 0..=12 {
                        assert_eq!(jump.jump(x, laps), stepped);
                        stepped = rim.step(stepped).unwrap();
                    }
                    assert_eq!(jump.jump(x, u64::MAX), replay(rim, x, u64::MAX % 6));
                }
            }
        }
        let rounded = Rim::from_ends([40, 49, 64]).unwrap();
        assert!(third_turn(rounded).is_none());
        assert_eq!(replay(rounded, 0, 6), 46);
        let resonant = Rim::from_ends([40, 48, 64]).unwrap();
        let (mut mark, mut travel) = (0, 0);
        for _ in 0..6 {
            let next = resonant.step(mark).unwrap();
            travel += next.abs_diff(mark);
            mark = next;
        }
        assert_eq!((mark, travel), (0, 192));
    }
}
