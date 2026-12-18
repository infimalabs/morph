use super::*;

type Pair = (i16, i16);

fn ring(samples: &[Pair]) -> Block {
    let mut ring = Ring::default();
    for &(a, b) in samples {
        ring.push(a, b);
    }
    ring.finish()
}

fn totals(s: Block) -> (u32, u64, i64, u32) {
    (s.n, s.energy, s.lag, s.flips)
}

fn direct(samples: &[Pair]) -> (u32, u64, i64, u32) {
    let energy = samples
        .iter()
        .map(|&(a, b)| i64::from(a).pow(2) + i64::from(b).pow(2))
        .sum::<i64>();
    let lag = samples
        .windows(4)
        .map(|w| -i64::from(w[0].0) * i64::from(w[3].1))
        .sum();
    let flips = samples
        .windows(2)
        .filter(|w| i32::from(w[0].0) * i32::from(w[1].0) < 0)
        .count();
    (samples.len() as u32, energy as u64, lag, flips as u32)
}

#[test]
fn packets_every_short_cut_matches_literal_windows() {
    let pairs = [
        (i16::MIN, i16::MIN),
        (0, 7),
        (-1, -8),
        (3, i16::MIN),
        (2, 4),
        (-5, 6),
        (0, 0),
        (i16::MAX, -2),
        (-3, 1),
    ];
    for n in 0..=pairs.len() {
        for w in pairs.windows(n.max(1)).map(|s| &s[..n]) {
            let reference = ring(w);
            assert_eq!(totals(reference), direct(w));
            for i in 0..=n {
                for j in i..=n {
                    let (l, m, r) = (ring(&w[..i]), ring(&w[i..j]), ring(&w[j..]));
                    assert_eq!(l.then(m).unwrap().then(r), Some(reference));
                    assert_eq!(l.then(m.then(r).unwrap()), Some(reference));
                }
            }
        }
    }
}

#[test]
fn packets_local_totals_lose_the_alarm() {
    let tail = ring(&[(0, 0), (0, 0), (0, -1)]);
    let positive = ring(&[(1, 0)]);
    let negative = ring(&[(-1, 0)]);
    assert_eq!(totals(positive), totals(negative));
    assert_eq!(positive.then(tail).unwrap().score(), 1);
    assert_eq!(negative.then(tail).unwrap().score(), -1);
    assert_eq!(tail.then(positive).unwrap().score(), 0);
}

const INPUT: &[u8] = b"7 40 2 0\n7 41 -1 0\n7 42 -2 0\n7 43 1 -3\n7 44 0 4\n";

#[test]
fn packets_restart_needs_the_original_prefix() {
    let mut wire = Vec::new();
    for size in 1..=6 {
        wire.clear();
        send(INPUT, &mut wire, size).unwrap();
        let (w, frames) = receive(&wire[..], 7, 40, 5).unwrap();
        assert_eq!(wire.len() as u64, frames * FRAME);
        assert_eq!(totals(w), (5, 35, 10, 2));
        assert_eq!(w.score(), 12);
    }
    wire.clear();
    send(INPUT, &mut wire, 2).unwrap();
    let f = FRAME as usize;
    let (prefix, suffix) = wire.split_at(f);
    let read = |bytes: &[u8]| receive(bytes, 7, 40, 5);
    assert!(read(suffix).is_err());
    assert!(read(prefix).is_err());
    assert!(read(&[prefix, &suffix[f..]].concat()).is_err());
    assert!(read(&[prefix, prefix, suffix].concat()).is_err());
    assert!(read(&wire[..wire.len() - 1]).is_err());
    assert!(read(&[&wire[..], prefix].concat()).is_err());
    let mut changed = wire.clone();
    changed[f] ^= 1; // new epoch
    assert!(read(&changed).is_err());
    changed[f] ^= 1;
    changed[f + 8] ^= 1; // wrong tick with the right serial
    assert!(read(&changed).is_err());
    assert_eq!(read(&[prefix, suffix].concat()).unwrap().0.score(), 12);
}

#[test]
fn packets_refuse_invalid_counts_and_stamps() {
    for input in [
        "7 0 -32769 0",
        "7 0 1 1\n7 2 1 1",
        "7 0 1 1\n8 1 1 1",
        "7 18446744073709551615 1 1",
    ] {
        assert!(send(input.as_bytes(), io::sink(), 1).is_err());
    }
    let one = ring(&[(1, -1)]);
    let full = Block {
        n: u32::MAX,
        ..Block::default()
    };
    let mut wire = Vec::new();
    full.write(&mut wire, 1, 0, 0).unwrap();
    one.write(&mut wire, 1, 1, u64::from(u32::MAX)).unwrap();
    assert!(receive(&wire[..], 1, 0, u32::MAX).is_err());
    for block in [
        one,
        Block {
            energy: u64::MAX,
            ..one
        },
        Block {
            lag: i64::MIN,
            ..one
        },
    ] {
        let tick = if block == one { u64::MAX } else { 0 };
        wire.clear();
        block.write(&mut wire, 1, 0, tick).unwrap();
        assert!(receive(&wire[..], 1, tick, 1).is_err());
    }
}
