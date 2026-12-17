#[path = "disturbance.rs"]
mod disturbance;

use morph::experimental::joining::port;

type History = [i64; 4]; // previous surface/bulk, then current surface/bulk

fn tick(w: History, gain: i64) -> History {
    port::next(w, (-gain).checked_mul(w[2]).unwrap()).unwrap()
}

#[test]
fn periodic_switches_generate_a_modular_plane() {
    let d: History = [0, 0, 1, 0];
    let e = tick(d, 1);
    assert_eq!(e, [1, 0, 1, 1]);
    let basis = [d, e, [0, 1, 1, 0], [0, 0, 0, 1]];
    let upper = |w| tick(run(w, 2, 4), 1);
    let lower = |w| tick(upper(run(w, 1, 7)), 1);
    // V^-1 = T1 T2 T1^-2; six forward T1 ticks implement T1^-2.
    let lower_inverse = |w| tick(tick(run(w, 1, 6), 2), 1);
    let coords = |[p, q, s, b]: History| [s - p - q, p, q, b - p];
    for (i, v) in basis.into_iter().enumerate() {
        let unit = std::array::from_fn(|j| i64::from(i == j));
        assert_eq!(coords(v), unit);
        let [a, b, c, f] = unit;
        assert_eq!(coords(upper(v)), [a + b, b, c, f]);
        assert_eq!(coords(lower(v)), [a, b - a, c, f]);
        assert_eq!(coords(upper(lower_inverse(v))), [2 * a + b, a + b, c, f]);
        let mut state = v;
        for t in 1..=6 {
            state = upper(lower(state));
            if i < 2 {
                assert_eq!(state == v, t == 6);
            } else {
                assert_eq!(state, v);
            }
        }
    }
    assert_eq!(coords((0..9).fold(e, |w, _| upper(w))), [9, 1, 0, 0]);
}

fn run(w: History, gain: i64, steps: usize) -> History {
    (0..steps).fold(w, |w, _| tick(w, gain))
}

#[test]
fn switched_port_has_120_binary_actions() {
    use std::collections::BTreeSet;
    // First history slot is the most significant bit; tick the actual port
    // before reducing the signed result.
    let bits = |v: u8| -> History { std::array::from_fn(|i| i64::from((v >> (3 - i)) & 1)) };
    let pack = |v: History| v.into_iter().fold(0u8, |x, b| 2 * x + (b & 1) as u8);
    let q = |v| {
        let [a, b, c, d] = bits(v);
        (a * c + b * d + a + c) & 1
    };
    let labels = [1, 4, 7, 13, 15];
    assert_eq!((1..16).filter(|&x| q(x) == 0).collect::<Vec<_>>(), labels);
    let id: [u8; 16] = std::array::from_fn(|i| i as u8);
    let gens = [1, 2].map(|g| id.map(|v| pack(tick(bits(v), g))));
    for (p, images) in gens.iter().zip([[7, 1, 13, 4, 15], [7, 1, 15, 4, 13]]) {
        assert_eq!(labels.map(|i| p[usize::from(i)]), images);
        assert!(id.iter().all(|&v| q(v) == q(p[usize::from(v)])));
    }
    let mut actions = BTreeSet::from([id]);
    let mut pending = vec![id];
    while let Some(p) = pending.pop() {
        for g in &gens {
            let next = p.map(|v| g[usize::from(v)]);
            if actions.insert(next) {
                pending.push(next);
            }
        }
    }
    let restricted: BTreeSet<_> = actions
        .iter()
        .map(|p| labels.map(|i| p[usize::from(i)]))
        .collect();
    assert_eq!((actions.len(), restricted.len()), (120, 120));
    // A shear on the other port preserves the polar form but not Q.
    let shear = |v| {
        let [a, b, c, d] = bits(v);
        pack([a, b, c, d ^ b])
    };
    let polar = |u, v| q(u ^ v) ^ q(u) ^ q(v);
    for u in id {
        for v in id {
            assert_eq!(polar(u, v), polar(shear(u), shear(v)));
        }
    }
    assert_eq!((q(4), q(shear(4))), (0, 1));
}

fn energy(w: History, gain: i64) -> i128 {
    let (offset, slope) = port::energy_line(w).unwrap();
    offset + i128::from(gain) * slope
}

fn park(mut w: History) -> ([i64; 4], History) {
    let readings = std::array::from_fn(|_| {
        let surface = w[2];
        w = tick(w, 1);
        surface
    });
    (readings, run(w, 1, 4))
}

pub(super) fn print() {
    let impulse = port::next([0; 4], 1).unwrap();
    let mut w = impulse;
    let contact: [i64; 3] = std::array::from_fn(|_| {
        let surface = w[2];
        w = tick(w, 0);
        surface
    });
    let (mut prev, mut now) = (0, 1);
    let cut: [i64; 3] = std::array::from_fn(|_| {
        let surface = now;
        (prev, now) = (now, 2 * now - prev);
        surface
    });
    assert_eq!((contact, cut), ([1, 2, 4], [1, 2, 3]));
    let (readings, restored) = park(w);
    assert_eq!(Some(w), port::from_parked_surface(readings));
    assert_eq!(restored, w);
    let resumed = tick(restored, 0);
    assert_eq!(resumed, tick(w, 0));
    println!("surface impulse: contact {contact:?}, disconnected {cut:?}");
    println!(
        "eight-tick pause: four surface reads {readings:?} decode {w:?}; restored {restored:?}"
    );
    println!("next growth tick {resumed:?} (same forecast, eight clock ticks later)");
    let site = run(w, 2, 4);
    let switched = tick(site, 1);
    assert_eq!(switched, [w[0], w[1], w[2] + w[0], w[3]]);
    println!("four ticks at gain 2 then one at 1: {w:?} -> {switched:?}; repeat to accumulate");
    let work_in = energy(site, 1) - energy(site, 2);
    let work_out = energy(switched, 2) - energy(switched, 1);
    assert_eq!(energy(switched, 2) - energy(w, 2), work_in + work_out);
    println!(
        "gain work, 2→1 then 1→2: {work_in:+} {work_out:+}; H₂ {} -> {}",
        energy(w, 2),
        energy(switched, 2)
    );
    disturbance::print();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quartic_echo_decode_and_switched_word_on_every_basis_state() {
        for j in 0..4 {
            let w: History = std::array::from_fn(|i| i64::from(i == j));
            let [a, b, c, d, e] = std::array::from_fn(|k| run(w, 0, k));
            assert_eq!(e, std::array::from_fn(|i| d[i] + c[i] + b[i] - a[i]));
            assert_eq!(run(w, 1, 4), w.map(|v| -v));
            let (reads, restored) = park(w);
            assert_eq!(port::from_parked_surface(reads), Some(w));
            assert_eq!(restored, w);
            assert_eq!(run(w, 2, 5), w);
            assert_eq!(tick(run(w, 2, 4), 1), [w[0], w[1], w[0] + w[2], w[3]]);
        }
        let (quiet, _) = park([0; 4]);
        let (active, _) = park([-1, 1, 0, -1]);
        assert_eq!(active[..3], quiet[..3]);
        assert_ne!(active[3], quiet[3]);
    }

    #[test]
    fn switched_shear_prices_both_boundaries_in_the_same_metric() {
        for (p, b, s, v) in [(1, 0, -3, 0), (0, 1, 4, -2), (-2, 3, 5, 1)] {
            let start = [p, b, s, v];
            let mut w = start;
            let mut total = 0;
            for j in 0..9 {
                assert_eq!(w, [p, b, s + j * p, v]);
                if start == [1, 0, -3, 0] {
                    assert_eq!(energy(w, 2), i128::from(1 + (j - 3).pow(2)));
                }
                let held = energy(w, 2);
                for _ in 0..4 {
                    w = tick(w, 2);
                    assert_eq!(energy(w, 2), held);
                }
                let work_in = -i128::from(w[0]) * i128::from(w[2]);
                assert_eq!(energy(w, 1) - held, work_in);
                let parked = energy(w, 1);
                w = tick(w, 1);
                assert_eq!(energy(w, 1), parked);
                let work_out = i128::from(w[0]) * i128::from(w[2]);
                assert_eq!(energy(w, 2) - parked, work_out);
                total += work_in + work_out;
                assert_eq!(energy(w, 2), energy(start, 2) + total);
            }
        }
    }

    #[test]
    fn both_boundary_gains_drift_and_outside_has_growing_states() {
        // Along eigenvector (3,1) at g=1/3 and (1,−1) at g=3.
        let (mut low, mut high) = ([0, 0, 3, 1], [0, 0, 1, -1]);
        for n in 1..=16 {
            assert_eq!(&low[2..], &[3 * n, n]);
            let signed = if n % 2 == 1 { n } else { -n };
            assert_eq!(&high[2..], &[signed, -signed]);
            let (offset, slope) = port::energy_line(low).unwrap();
            assert_eq!(3 * offset + slope, 30); // 3 H_{1/3}, constant through drift
            assert_eq!(energy(high, 3), 2);
            low = port::next(low, -low[2] / 3).unwrap();
            high = tick(high, 3);
        }
        for g in [0, 4] {
            assert!(run([0, 0, 1, 0], g, 16)[2].abs() > 100);
        }
    }

    #[test]
    fn intermediate_overflow_is_not_a_lost_history() {
        let m = i64::MAX;
        assert_eq!(port::next([m, 0, m, 0], 0), Some([m, 0, m, m]));
        assert_eq!(port::next([m, 0, m, 1], 0), None);
        assert_eq!(
            port::from_parked_surface([m, m, m, m]),
            Some([-m, m, m, -m])
        );
        assert_eq!(port::from_parked_surface([0, 0, 0, i64::MIN]), None);
    }

    #[test]
    fn energy_reads_full_width_port_states() {
        let m = i64::MAX;
        let square = i128::from(m).pow(2);
        let next = port::next([m, 0, m, 0], 0).unwrap();
        assert_eq!(port::energy_line(next), Some((0, square)));
        assert_eq!(port::energy_line([i64::MIN; 4]), Some((1 << 126, 1 << 126)));
        assert_eq!(port::energy_line([i64::MIN, i64::MIN, 0, 0]), None);
    }
}
