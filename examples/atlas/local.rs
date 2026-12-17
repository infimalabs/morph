//! Checks for the local mechanisms: nested addresses, the joining rules and
//! their dormant state, the rim exchange, refinement and moving boundaries.

use morph::{
    LogScale,
    experimental::{
        bridge::smith,
        frame::SixRegister,
        joining::{long_next, long_prev, park, restore, short_next, short_prev, tap::Direction},
        rim::Rim,
    },
    partition::Partition,
    polynomial::{FactorOrder, factor_order},
    ring::Plastic,
    turn,
};

use crate::{
    Card,
    ga::{Alg, Mv, add, close, det, euclid, grade, line, near, point, times, translator},
    geometric_mean, poly_mul, station_factor, station_scale,
};

#[path = "local_joint.rs"]
mod joint;

pub const CARDS: &[Card] = &[
    Card {
        id: "LOCAL.NEST",
        arrow: "shift; keeps; multi-scale",
        witness: nest,
    },
    Card {
        id: "LOCAL.JOIN",
        arrow: "step; keeps",
        witness: join,
    },
    Card {
        id: "LOCAL.PARK",
        arrow: "step; keeps; aligns",
        witness: park_card,
    },
    Card {
        id: "LOCAL.TAPS",
        arrow: "reading; forgets",
        witness: taps,
    },
    Card {
        id: "LOCAL.REWRITE",
        arrow: "step; keeps; multi-scale",
        witness: rewrite,
    },
    Card {
        id: "LOCAL.RIM",
        arrow: "step; keeps",
        witness: rim,
    },
    Card {
        id: "LOCAL.LIFT",
        arrow: "step; keeps; multi-scale",
        witness: lift,
    },
    Card {
        id: "LOCAL.INDEX",
        arrow: "step; keeps",
        witness: index,
    },
    Card {
        id: "LOCAL.COUNT",
        arrow: "reading; forgets",
        witness: count,
    },
    Card {
        id: "LOCAL.REFINE",
        arrow: "shift; keeps; multi-scale",
        witness: refine,
    },
    Card {
        id: "LOCAL.MOVE",
        arrow: "shift; forgets",
        witness: moving,
    },
    Card {
        id: "LOCAL.AFFINE",
        arrow: "ratio + shift; keeps",
        witness: affine,
    },
    Card {
        id: "LOCAL.REACH",
        arrow: "ratio; keeps; multi-scale",
        witness: reach,
    },
    Card {
        id: "LOCAL.DIGITS",
        arrow: "projection; forgets; multi-scale",
        witness: digits,
    },
    Card {
        id: "LOCAL.FLOW",
        arrow: "reading; forgets; aligns",
        witness: flow,
    },
];

fn zero(a: &Mv) -> bool {
    grade(a, 1e-12).is_none()
}

fn nest() -> String {
    let parent = Partition::from_ends(&[3, 5, 6]).unwrap();
    // A child view of the parent's cell 1, which holds two units from unit 3.
    let child = Partition::from_ends(&[1, 2]).unwrap();
    assert_eq!(parent.range(1), Some(3..5));
    assert_eq!(child.total(), 2);
    let inner = child.rank((1, 0)).unwrap();
    let global = parent.rank((1, inner)).unwrap();
    assert_eq!(global, 4);
    let back = parent
        .locate(global)
        .and_then(|(cell, offset)| child.locate(offset).map(|sub| (cell, sub)));
    assert_eq!(back, Some((1, (1, 0))));

    let l = line();
    let address = l.gp(&translator(&l, 3.0), &translator(&l, 1.0));
    assert!(close(
        &l.sandwich(&address, &point(&l, 0.0)),
        &point(&l, 4.0),
        1e-12
    ));

    // A child wider than its cell spills, and the parent refuses the address.
    let wide = Partition::from_ends(&[2, 4]).unwrap();
    assert_eq!(parent.rank((1, wide.rank((1, 1)).unwrap())), None);
    "cell 1 of ends 3, 5, 6 starts at unit 3; its child cell 1 is unit 4, and unit 4 reads back \
     as (cell 1, child cell 1, offset 0); a child of four units does not fit a two-unit cell"
        .into()
}

fn join() -> String {
    let start = [2, 1, 2, 2, 3];
    let later = long_next(start).and_then(long_next).unwrap();
    assert_eq!(later, [2, 2, 3, 5, 6]);
    assert_eq!(long_prev(later).and_then(long_prev), Some(start));
    let mut live = [3, 5, 6];
    for _ in 0..3 {
        live = short_next(live).unwrap();
    }
    assert_eq!(live, [8, 11, 14]);
    for _ in 0..3 {
        live = short_prev(live).unwrap();
    }
    assert_eq!(live, [3, 5, 6]);

    // Both steps keep whole-number volume, so each has a whole-number inverse.
    let short = [
        vec![0.0, 0.0, 1.0],
        vec![1.0, 0.0, 1.0],
        vec![0.0, 1.0, 0.0],
    ];
    let long = [
        vec![0.0, 0.0, 0.0, 0.0, 1.0],
        vec![1.0, 0.0, 0.0, 0.0, 0.0],
        vec![0.0, 1.0, 0.0, 0.0, 0.0],
        vec![0.0, 0.0, 1.0, 0.0, 0.0],
        vec![0.0, 0.0, 0.0, 1.0, 1.0],
    ];
    assert_eq!((det(&short), det(&long)), (1.0, 1.0));
    // x⁵ − x⁴ − 1 = (x³ − x − 1)(x² − x + 1): the short rule times a six-step clock.
    assert_eq!(poly_mul(&[-1, -1, 0, 1], &[1, -1, 1]), [-1, 0, 0, 0, -1, 1]);

    assert!(short_next([i64::MAX, 1, 0]).is_none());
    "the long rule takes 2, 1, 2, 2, 3 to 2, 2, 3, 5, 6 in two steps and back; the short rule \
     takes 3, 5, 6 to 8, 11, 14 in three and back; a sum past the word size is refused"
        .into()
}

fn park_card() -> String {
    let window = [2, 2, 3, 5, 6];
    let (live, parked) = park(window).unwrap();
    assert_eq!((live, parked), ([3, 5, 6], [1, 1]));
    assert_eq!(restore(live, parked), Some(window));
    // The same live values with nothing parked are a different long history.
    assert_eq!(restore(live, [0, 0]), Some([2, 3, 3, 5, 6]));

    // Parking is a whole-number change of basis: volume ±1.
    let images = [
        vec![0.0, 0.0, 0.0, -1.0, 0.0],
        vec![0.0, 0.0, 0.0, -1.0, -1.0],
        vec![1.0, 0.0, 0.0, 0.0, -1.0],
        vec![0.0, 1.0, 0.0, 1.0, 0.0],
        vec![0.0, 0.0, 1.0, 0.0, 1.0],
    ];
    assert_eq!(det(&images).abs(), 1.0);

    // Stepping the live part alone desynchronizes the pair: restoring with the
    // stale parked values is not the long step of the original window.
    let stepped = short_next(live).unwrap();
    assert_ne!(restore(stepped, parked), long_next(window));
    assert!(park([i64::MIN, 0, 0, 0, 0]).is_none());
    "the window 2, 2, 3, 5, 6 parks as live 3, 5, 6 and dormant 1, 1 and restores exactly; with \
     dormant 0, 0 the same live values restore to 2, 3, 3, 5, 6; live and dormant parts must be \
     stepped on the same tick"
        .into()
}

fn taps() -> String {
    // Next: ports run from the newest value back. Two routes, one answer.
    let before = [6, 5, 3, 3, 2];
    let near_route = Direction::Next.route(0b1_1111).unwrap();
    let far_route = Direction::Next.route(0b1_0001).unwrap();
    assert_eq!(
        (near_route.ports(), near_route.read(|i| before[i])),
        ([1, 2], Some(8))
    );
    assert_eq!(
        (far_route.ports(), far_route.read(|i| before[i])),
        ([0, 4], Some(8))
    );
    // Previous: ports run from the first later value on.
    let later = [2, 3, 3, 5, 6];
    let near_route = Direction::Previous.route(0b1_1111).unwrap();
    let far_route = Direction::Previous.route(0b1_1110).unwrap();
    assert_eq!(
        (near_route.ports(), near_route.read(|i| later[i])),
        ([2, 0], Some(1))
    );
    assert_eq!(
        (far_route.ports(), far_route.read(|i| later[i])),
        ([4, 3], Some(1))
    );

    // The two readers differ by a covector that vanishes on every history.
    let e = euclid(5);
    let difference = e.vector(&[-1.0, 0.0, 1.0, 1.0, -1.0]);
    for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
        let mut values = seed.to_vec();
        let mut window = seed;
        for _ in 0..3 {
            window = short_next(window).unwrap();
            values.push(window[2]);
        }
        let later: Vec<f64> = values[1..].iter().map(|&v| v as f64).collect();
        assert_eq!(e.dot(&difference, &e.vector(&later)), 0.0);
    }
    // One wrong port makes the routes disagree, which is the detection.
    let damaged = [2, 3, 3, 5, 7];
    assert_ne!(
        near_route.read(|i| damaged[i]),
        far_route.read(|i| damaged[i])
    );
    assert!(Direction::Previous.route(0b0_0001).is_none());
    "from later values 2, 3, 3, 5, 6 both routes read the earlier value 1, each from two ports; \
     with one port damaged they read 1 and 2; one usable port is refused"
        .into()
}

fn rewrite() -> String {
    let mut values = vec![1_i64, 1, 1];
    let mut window = [1, 1, 1];
    for _ in 0..20 {
        window = short_next(window).unwrap();
        values.push(window[2]);
    }
    assert_eq!(values[..11], [1, 1, 1, 2, 2, 3, 4, 5, 7, 9, 12]);
    assert!(
        (0..values.len() - 5).all(|n| values[n + 3] == values[n + 1] + values[n]
            && values[n + 5] == values[n + 4] + values[n])
    );
    // Two legal ways to cut the same twelve.
    assert_eq!((values[9] + values[5], values[8] + values[7]), (12, 12));

    let (plastic, golden) = (station_factor(1.0), station_factor(2.0));
    assert!(near(plastic.powi(5) - plastic.powi(4), 1.0, 1e-12));
    assert!(near(plastic.powi(3) - plastic, 1.0, 1e-12));
    assert!(near(golden.powi(2) - golden, 1.0, 1e-12));
    let [a, b, c] = [-3, -4, -5].map(|n| plastic.powi(n));
    assert!(near(a + b, plastic.recip(), 1e-12));
    assert!(near(b + c, plastic.powi(-2), 1e-12));
    assert!(near(a + b + c, 1.0, 1e-12));
    assert!(near(golden.recip() + golden.powi(-2), 1.0, 1e-12));

    // In the register (1, ρ, ρ²), multiplying by ρ is (a, b, c) → (c, a + c, b).
    let by_plastic = |v: [f64; 3]| [v[2], v[0] + v[2], v[1]];
    let mut power = [1.0, 0.0, 0.0];
    let mut powers = vec![power];
    for _ in 0..5 {
        power = by_plastic(power);
        powers.push(power);
    }
    let e = euclid(3);
    let fifth = e.vector(&powers[5]);
    let fourth_plus_one = add(&e.vector(&powers[4]), &e.vector(&powers[0]));
    assert!(close(&fifth, &fourth_plus_one, 0.0));
    assert!(zero(&e.wedge(&fifth, &fourth_plus_one)));
    rewrite_derivative_state();
    joint::joint_reads();
    "the plastic sequence 1, 1, 1, 2, 2, 3, 4, 5, 7, 9, 12 obeys both rules, so 12 cuts as 9 + 3 \
     or as 7 + 5; the two cuts are equal register vectors, not equal histories. \
     The plastic pieces with exponents −3, −4, −5 regroup as (−1, −5) or (−3, −2). \
     Value and slope require six rational coordinates, with integer image index 23; \
     their six-coordinate shift has an integer inverse. Golden paired with plastic has value \
     index 1; paired with supersilver it has index 4, or 16 with the golden slope remainder."
        .into()
}

fn rewrite_derivative_state() {
    let law = [1_i128, 0, -1, -1]; // inverse plastic
    let square = [1, 0, -2, -2, 1, 2, 1];
    assert_eq!(
        factor_order(&law, &law),
        Ok(FactorOrder::Finite {
            order: 1,
            cofactor: vec![1],
        })
    );
    assert_eq!(
        factor_order(&square, &law),
        Ok(FactorOrder::Finite {
            order: 2,
            cofactor: vec![1],
        })
    );

    // Columns are the exact value/slope images of 1,z,...,z⁵ in the ρ basis.
    let t = Plastic([-1, 0, 1]);
    let mut powers = [Plastic([1, 0, 0]); 6];
    for k in 1..powers.len() {
        powers[k] = powers[k - 1].checked_mul(t).unwrap();
    }
    let columns: [[i128; 6]; 6] = std::array::from_fn(|k| {
        let [a, b, c] = powers[k].0;
        let [d, e, f] = if k == 0 {
            [0; 3]
        } else {
            powers[k - 1].0.map(|n| n * k as i128)
        };
        [a, b, c, d, e, f]
    });
    let value = columns.map(|[a, b, c, ..]| [a, b, c]);
    assert_eq!(smith(3, &value).unwrap().rank(), 3);
    let jet = smith(6, &columns).unwrap(); // Transposition preserves the Smith factors.
    assert_eq!(jet.rank(), 6);
    assert_eq!(jet.image_index(), Some(23));
    assert_eq!(
        det(&columns.map(|col| col.map(|x| x as f64).to_vec())).abs(),
        23.0
    );

    // Multiply by z and reduce by D². The old highest word is minus the new
    // constant, so the integral reduction can be undone on all six words.
    let step = |v: [i128; 6]| {
        std::array::from_fn(|k| k.checked_sub(1).map_or(0, |j| v[j]) - v[5] * square[k])
    };
    let undo = |v: [i128; 6]| {
        std::array::from_fn(|k| {
            if k == 5 {
                -v[0]
            } else {
                v[k + 1] - v[0] * square[k + 1]
            }
        })
    };
    let basis: [[i128; 6]; 6] =
        std::array::from_fn(|i| std::array::from_fn(|j| i128::from(i == j)));
    for v in basis {
        assert_eq!(undo(step(v)), v);
        assert_eq!(step(undo(v)), v);
    }
    assert_eq!(det(&basis.map(|v| step(v).map(|x| x as f64).to_vec())), 1.0);
    let horizon = step(basis[5]);
    let residual: [i128; 7] = std::array::from_fn(|k| if k == 6 { 1 } else { -horizon[k] });
    assert_eq!(
        factor_order(&residual, &law),
        Ok(FactorOrder::Finite {
            order: 2,
            cofactor: vec![1],
        })
    );
}

fn rim() -> String {
    let small = Rim::from_ends([1, 2, 5]).unwrap();
    let images: Vec<u64> = (0..5).map(|rank| small.step(rank).unwrap()).collect();
    assert_eq!(images, [4, 3, 0, 1, 2]);
    let back = small.inverse();
    assert!((0..5).all(|rank| back.step(images[rank as usize]) == Some(rank)));
    let order = |rim: Rim, total: u64| {
        (1..=64).find(|&n| {
            (0..total).all(|rank| (0..n).fold(rank, |r, _| rim.step(r).unwrap()) == rank)
        })
    };
    assert_eq!(order(small, 5), Some(6));
    assert_eq!(order(Rim::from_ends([1, 2, 4]).unwrap(), 4), Some(4));

    // As a map of five basis vectors it keeps volume up to sign.
    let columns: Vec<Vec<f64>> = images
        .iter()
        .map(|&to| (0..5).map(|i| f64::from(u8::from(i == to))).collect())
        .collect();
    assert_eq!(det(&columns), -1.0);

    let wide = Rim::from_ends([40, 48, 64]).unwrap();
    assert_eq!(wide.step(15), Some(39));
    assert_eq!(wide.inverse().step(39), Some(15));
    assert_eq!(small.step(5), None);
    assert!(Rim::from_ends([3, 2, 5]).is_none());
    "ends 1, 2, 5 exchange five units as 4, 3, 0, 1, 2, which is two cycles and returns after \
     six steps; the reversed rim undoes one step exactly; out-of-order ends are refused"
        .into()
}

fn lift() -> String {
    // Keeping the pair returns; keeping the sum alone does not.
    assert_eq!(short_next([7, 2, 0]), Some([2, 0, 9]));
    assert_eq!(short_prev([2, 0, 9]), Some([7, 2, 0]));
    assert_eq!(short_next([6, 3, 0]).map(|w| w[2]), Some(9));

    // A whole-number average and difference that returns the pair exactly.
    let forward = |a: i64, b: i64| {
        let difference = a - b;
        (b + difference.div_euclid(2), difference)
    };
    let backward = |average: i64, difference: i64| {
        let b = average - difference.div_euclid(2);
        (difference + b, b)
    };
    assert_eq!(forward(7, 2), (4, 5));
    assert_eq!(backward(4, 5), (7, 2));
    for a in -8..8 {
        for b in -8..8 {
            let (average, difference) = forward(a, b);
            assert_eq!(backward(average, difference), (a, b));
        }
    }
    // Each lifting step is a shear: volume one.
    assert_eq!(det(&[vec![1.0, 0.0], vec![-1.0, 1.0]]), 1.0);
    assert_eq!(det(&[vec![1.0, 0.5], vec![0.0, 1.0]]), 1.0);
    // The sum alone has a fiber of ten pairs of nonnegative numbers.
    let fiber = (0..=9).filter(|a| (0..=9).any(|b| a + b == 9)).count();
    assert_eq!(fiber, 10);
    "the pair (7, 2) becomes average 4 and difference 5 and returns exactly; the sum 9 alone is \
     shared by (7, 2), (6, 3) and eight other pairs"
        .into()
}

fn index() -> String {
    let view = Partition::from_ends(&[3, 5, 6]).unwrap();
    let selector = [0_usize, 1, 0, 2, 1, 0];
    let mut seen = [0_u64; 3];
    let places: Vec<u64> = selector
        .iter()
        .map(|&class| {
            let place = view.rank((class, seen[class])).unwrap();
            seen[class] += 1;
            place
        })
        .collect();
    assert_eq!(places, [0, 3, 1, 5, 4, 2]);
    // The way back: the cell is the class, the offset is its occurrence.
    for (original, &place) in places.iter().enumerate() {
        let (class, nth) = view.locate(place).unwrap();
        let found = selector
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == class)
            .nth(nth as usize)
            .unwrap()
            .0;
        assert_eq!(found, original);
    }
    let columns: Vec<Vec<f64>> = places
        .iter()
        .map(|&to| (0..6).map(|i| f64::from(u8::from(i == to))).collect())
        .collect();
    assert_eq!(det(&columns).abs(), 1.0);
    // Without the selector, 6!/(3!·2!·1!) weaves share the same grouped output.
    let weaves = (1..=6).product::<u64>() / (6 * 2);
    assert_eq!(weaves, 60);
    "the weave 0, 1, 0, 2, 1, 0 sends six items to places 0, 3, 1, 5, 4, 2 and returns them; \
     without the weave, sixty orders give the same grouped result"
        .into()
}

fn count() -> String {
    fn words(length: i64, parts: &[i64]) -> i64 {
        match length {
            0 => 1,
            l if l < 0 => 0,
            l => parts.iter().map(|part| words(l - part, parts)).sum(),
        }
    }
    // Ways to fill a length with pieces of 2 and 3, read off the short rule.
    let mut window = [1, 0, 1];
    let mut ladder = window.to_vec();
    for _ in 3..=15 {
        window = short_next(window).unwrap();
        ladder.push(window[2]);
    }
    assert_eq!(ladder[..11], [1, 0, 1, 1, 1, 2, 2, 3, 4, 5, 7]);
    assert!((0..=15).all(|n| words(n, &[2, 3]) == ladder[n as usize]));
    // Length 12 in 5 pieces forces three 2s and two 3s; their orders number 10.
    let (length, pieces) = (12, 5);
    let (twos, threes) = (3 * pieces - length, length - 2 * pieces);
    assert_eq!((twos, threes, 2 * twos + 3 * threes), (3, 2, 12));
    fn exact(length: i64, pieces: i64) -> i64 {
        match (length, pieces) {
            (0, 0) => 1,
            (l, p) if l <= 0 || p <= 0 => 0,
            (l, p) => exact(l - 2, p - 1) + exact(l - 3, p - 1),
        }
    }
    assert_eq!(exact(12, 5), 10);
    assert_eq!(exact(12, 7), 0);
    let e = euclid(2);
    let counts = e.vector(&[twos as f64, threes as f64]);
    assert_eq!(e.dot(&counts, &e.vector(&[2.0, 3.0])), 12.0);
    assert_eq!(e.dot(&counts, &e.vector(&[1.0, 1.0])), 5.0);
    "the number of ways to fill lengths 0 to 10 with pieces of 2 and 3 is 1, 0, 1, 1, 1, 2, 2, \
     3, 4, 5, 7; length 12 in 5 pieces forces three 2s and two 3s but leaves 10 orders; 7 pieces \
     cannot make 12"
        .into()
}

fn refine() -> String {
    let coarse = Partition::from_ends(&[3, 6]).unwrap();
    let fine = Partition::from_ends(&[3, 5, 6]).unwrap();
    let finer = Partition::from_ends(&[1, 3, 5, 6]).unwrap();
    // The parent of a cell is found from the cell's first unit alone.
    for rank in 0..6 {
        let cell = finer.locate(rank).unwrap().0;
        let first = finer.range(cell).unwrap().start;
        assert_eq!(fine.locate(first).unwrap().0, fine.locate(rank).unwrap().0);
        assert_eq!(
            coarse.locate(first).unwrap().0,
            coarse.locate(rank).unwrap().0
        );
    }
    // Ends 2, 4, 6 are not a refinement of 3, 6: one cell straddles the old end.
    let other = Partition::from_ends(&[2, 4, 6]).unwrap();
    assert_eq!(other.locate(2).unwrap().0, other.locate(3).unwrap().0);
    assert_ne!(coarse.locate(2).unwrap().0, coarse.locate(3).unwrap().0);

    // On a ladder of ratios the tie between two rungs is their geometric mean.
    let tie = geometric_mean(2.0, 4.0);
    assert!(near(tie / 2.0, 4.0 / tie, 1e-12) && near(tie * tie, 8.0, 1e-12));
    let middle = [2.0_f64, 4.0].iter().sum::<f64>() / 2.0;
    assert!(middle / 2.0 > 4.0 / middle);

    let l = line();
    let whole = translator(&l, 3.0);
    let parts = l.gp(&translator(&l, 1.0), &translator(&l, 2.0));
    assert!(close(&whole, &parts, 1e-12));
    "ends 1, 3, 5, 6 refine 3, 5, 6, which refine 3, 6: every unit keeps its coarser owner; ends \
     2, 4, 6 do not refine 3, 6; between rungs 2 and 4 of a ratio ladder the tie is at 2.828, \
     their geometric mean"
        .into()
}

fn moving() -> String {
    let old = Partition::from_ends(&[1, 2, 6]).unwrap();
    let new = Partition::from_ends(&[4, 5, 6]).unwrap();
    let owner = |view: Partition, rank| view.locate(rank).unwrap().0;
    let changed: Vec<u64> = (0..6).filter(|&r| owner(old, r) != owner(new, r)).collect();
    let travel: u64 = [1_u64, 2, 6]
        .iter()
        .zip([4_u64, 5, 6])
        .map(|(a, b)| a.abs_diff(b))
        .sum();
    // Exactly the units a boundary passed over change owner.
    assert_eq!((changed.as_slice(), travel), (&[1, 2, 3, 4][..], 6));
    // Hashed keys behave the same: only keys landing on those units move.
    for key in 0..32 {
        let rank = turn::rank(turn::golden(key), 6);
        assert_eq!(
            owner(old, rank) != owner(new, rank),
            changed.contains(&rank)
        );
    }
    // Splitting one cell moves nobody else: each new cell has one old owner.
    let split = Partition::from_ends(&[1, 2, 4, 6]).unwrap();
    let parent = [0, 1, 2, 2];
    assert!((0..6).all(|rank| parent[owner(split, rank)] == owner(old, rank)));

    // Holding an end until it is off by more than a tolerance removes wobble.
    let exact = [3.0_f64, 3.4, 3.6, 3.4];
    let moves = |ends: &[u64]| ends.windows(2).filter(|w| w[0] != w[1]).count();
    let stateless: Vec<u64> = exact.iter().map(|x| x.round() as u64).collect();
    let mut held = vec![3_u64];
    for &x in &exact[1..] {
        let last = *held.last().unwrap();
        let far = (x - last as f64).abs() > 0.75;
        held.push(if far { x.round() as u64 } else { last });
    }
    assert_eq!((moves(&stateless), moves(&held)), (2, 0));

    let l = line();
    let moved = l.sandwich(&translator(&l, 3.0), &point(&l, 1.0));
    assert!(close(&moved, &point(&l, 4.0), 1e-12));
    "moving the ends 1, 2, 6 to 4, 5, 6 is six units of boundary travel and changes the owner \
     of exactly units 1 to 4; splitting a cell changes no other owner; holding an end within a \
     tolerance turns two wobbles into none"
        .into()
}

fn affine() -> String {
    let double = LogScale::from_factor(2.0).unwrap();
    let triple = LogScale::from_factor(3.0).unwrap();
    assert_eq!(double.compose(triple), triple.compose(double));
    let scale_then_shift = double.apply(1.0).unwrap() + 3.0;
    let shift_then_scale = double.apply(1.0 + 3.0).unwrap();
    assert!(near(scale_then_shift, 5.0, 1e-12) && near(shift_then_scale, 8.0, 1e-12));
    assert_ne!((2.0 * 1.3_f64).round(), 2.0 * 1.3_f64.round());

    // The line with a point at infinity: e₁² = 1, e₊² = 1, e₋² = −1.
    let c = Alg::new(&[1.0, 1.0, -1.0]);
    let infinity = c.vector(&[0.0, 1.0, 1.0]);
    let origin = c.vector(&[0.0, -0.5, 0.5]);
    let at = |x: f64| {
        add(
            &add(&times(&c.vector(&[1.0]), x), &times(&infinity, x * x / 2.0)),
            &origin,
        )
    };
    let read = |p: &Mv| c.dot(p, &c.vector(&[1.0])) / -c.dot(p, &infinity);
    let shift = |a: f64| {
        add(
            &c.scalar(1.0),
            &times(&c.gp(&c.vector(&[1.0]), &infinity), -a / 2.0),
        )
    };
    let stretch = |s: f64| {
        let half = -s.ln() / 2.0;
        add(&c.scalar(half.cosh()), &times(&c.blade(0b110), half.sinh()))
    };
    let (t, d) = (shift(3.0), stretch(2.0));
    assert!(near(read(&c.sandwich(&c.gp(&t, &d), &at(1.0))), 5.0, 1e-12));
    assert!(near(read(&c.sandwich(&c.gp(&d, &t), &at(1.0))), 8.0, 1e-12));
    assert!(!close(&c.gp(&t, &d), &c.gp(&d, &t), 1e-9));
    "doubling then adding 3 takes 1 to 5; adding 3 then doubling takes 1 to 8; the two versors \
     do not commute, so the ordered word must be kept; two ratios alone do commute"
        .into()
}

fn reach() -> String {
    let options = [LogScale::IDENTITY, station_scale(1.0), station_scale(2.0)];
    let mut best = [0.0_f64; 5];
    let mut small_menu = Vec::new();
    for code in 0..81_usize {
        let slots = [code % 3, code / 3 % 3, code / 9 % 3, code / 27];
        let edits = slots.iter().filter(|&&slot| slot != 0).count();
        let total = slots
            .iter()
            .try_fold(LogScale::IDENTITY, |acc, &slot| acc.compose(options[slot]))
            .and_then(LogScale::factor)
            .unwrap();
        best[edits] = best[edits].max(total);
        if edits <= 2 {
            small_menu.push(total);
        }
    }
    let golden = station_factor(2.0);
    for (edits, reached) in best.iter().enumerate() {
        assert!(near(*reached, golden.powi(edits as i32), 1e-9));
    }
    small_menu.sort_by(f64::total_cmp);
    small_menu.dedup_by(|a, b| near(*a, *b, 1e-9));
    assert_eq!(small_menu.len(), 6);
    // A target above the two-edit reach certifies that a third slot must change.
    assert!(best[2] < 4.0 && 4.0 < best[3]);

    // The stack is a vector of logs; the product reads it with the all-ones
    // covector, and the edited slots span a blade whose grade counts them.
    let e = euclid(4);
    let stack = e.vector(&[golden.ln(), 0.0, golden.ln(), 0.0]);
    assert!(near(
        e.dot(&stack, &e.vector(&[1.0; 4])).exp(),
        golden * golden,
        1e-12
    ));
    assert_eq!(
        grade(&e.wedge(&e.blade(0b0001), &e.blade(0b0100)), 0.0),
        Some(2)
    );
    "four slots holding 1, 1.3247 or 1.6180 reach at most 1.618, 2.618, 4.236 and 6.854 with \
     one to four edited slots; two edits offer six distinct products; a target of 4 proves a \
     third slot must change"
        .into()
}

fn digits() -> String {
    let golden = station_scale(2.0);
    let base = golden.factor().unwrap();
    // Greedy digits with a movable threshold; decoding sums digit·base⁻ᵏ.
    let expand = |x: f64, base: f64, threshold: f64| {
        let (mut rest, mut value, mut weight) = (x, 0.0, 1.0);
        for _ in 0..40 {
            rest *= base;
            weight /= base;
            if rest >= threshold {
                rest -= 1.0;
                value += weight;
            }
        }
        (value, rest)
    };
    // Base golden: any threshold from 0.618·base to base keeps the remainder in range.
    for threshold in [1.05, 1.3, 1.55] {
        let (value, rest) = expand(0.7, base, threshold);
        assert!((0.0..=base).contains(&rest) && near(value, 0.7, 1e-7));
    }
    // Base two has no slack: a threshold off by a tenth loses the number.
    let (exact, _) = expand(0.52, 2.0, 1.0);
    let (wrong, rest) = expand(0.52, 2.0, 1.1);
    assert!(near(exact, 0.52, 1e-9) && (wrong - 0.52).abs() > 0.01 && rest > 1.0);

    // The reader (1/φ, 1) of a golden pair is multiplied by φ at each step.
    let e = euclid(2);
    let reader = e.vector(&[1.0 / base, 1.0]);
    let before = SixRegister([[5, 0, 0], [3, 0, 0]]);
    let after = before.golden_step().unwrap();
    let read = |r: SixRegister| e.dot(&reader, &e.vector(&[r.0[0][0] as f64, r.0[1][0] as f64]));
    assert!(near(golden.apply(read(before)).unwrap(), read(after), 1e-9));
    "in base 1.618 the digit decision may be off anywhere in a band and 0.7 is still recovered; \
     in base 2 a threshold off by a tenth loses 0.52 for good; the overlap is the tolerance"
        .into()
}

fn flow() -> String {
    let e = euclid(4);
    let edge = |from: usize, to: usize| {
        let mut ends = [0.0; 4];
        (ends[from], ends[to]) = (-1.0, 1.0);
        e.vector(&ends)
    };
    let cycle = [edge(0, 1), edge(1, 2), edge(2, 0)];
    let sum = cycle.iter().fold(e.scalar(0.0), |acc, v| add(&acc, v));
    assert!(zero(&sum) && zero(&e.wedge_all(&cycle)));
    let tree = [edge(0, 1), edge(1, 2), edge(2, 3)];
    assert_eq!(grade(&e.wedge_all(&tree), 1e-12), Some(3));

    // Gains around a closed loop must multiply to one.
    let gain = |factor: f64| LogScale::from_factor(factor).unwrap();
    let around = |last: f64| {
        gain(2.0)
            .compose(gain(3.0))
            .and_then(|two| two.compose(gain(last)))
            .unwrap()
            .ln()
    };
    assert!(around(1.0 / 6.0).abs() < 1e-12);
    assert!(near(around(1.0 / 5.0), (6.0_f64 / 5.0).ln(), 1e-12));
    // Every level shifted by the same amount gives the same gains.
    let levels = [0.0, 2.0_f64.ln(), 6.0_f64.ln()];
    assert!(near(
        (levels[1] + 1.0) - (levels[0] + 1.0),
        levels[1] - levels[0],
        1e-12
    ));
    "three edges round a triangle sum to zero, so a flow round it changes no account; gains 2, \
     3 and 1/6 close the loop and gains 2, 3 and 1/5 conflict by a factor 1.2; a common shift \
     of every level is not observable"
        .into()
}
