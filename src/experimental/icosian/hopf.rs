//! Rational chart fixtures, not a pair of Galois-linked icosian embeddings.
use super::{Golden, hamilton};

mod reflections;
mod transport;

type Q = [i128; 4];
const ZERO: Q = [0; 4];
const ONE: Q = [1, 0, 0, 0];
fn mul(p: Q, q: Q) -> Q {
    let lift = |x: Q| x.map(|v| Golden([v, 0]));
    hamilton(lift(p), lift(q)).map(|v| v.0[0])
}
fn bar([a, b, c, d]: Q) -> Q {
    [a, -b, -c, -d]
}
fn norm(p: Q) -> i128 {
    p.into_iter().map(|v| v * v).sum()
}

// p and q have one common positive denominator. Tap outputs are numerators
// over its square; charts use a separate denominator, or None at infinity.
fn tap(p: Q, q: Q) -> (Q, i128) {
    (mul(p, bar(q)).map(|x| 2 * x), norm(p) - norm(q))
}
fn chart(p: Q, q: Q) -> Option<(Q, i128)> {
    (q != ZERO).then(|| (mul(p, bar(q)), norm(q)))
}

#[test]
fn hopf_relative_tap_and_center_swap() {
    // (3i,4j)/5: unequal shares and noncommuting coordinates.
    let p = [0, 3, 0, 0];
    let q = [0, 0, 4, 0];
    assert_ne!(mul(p, q), mul(q, p));
    let (w, h) = tap(p, q);
    assert_eq!((w, h), ([0, 0, 0, -24], -7));
    assert_eq!(norm(w) + h * h, 25 * 25);
    assert_eq!(tap(q, p), (bar(w), -h));
    let (r, a) = chart(p, q).unwrap();
    let (s, b) = chart(q, p).unwrap();
    assert_eq!(mul(r, s), ONE.map(|x| x * a * b));
    assert_eq!(mul(s, r), ONE.map(|x| x * a * b));
    assert_eq!(chart(ZERO, ONE), Some((ZERO, 1)));
    assert_eq!(chart(ONE, ZERO), None);
    for u in [ONE, [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, -1]] {
        assert_eq!(tap(ZERO, u), (ZERO, -1));
        assert_eq!(tap(u, ZERO), (ZERO, 1));
    }
}

#[test]
fn hopf_rotation_restart_can_leave_four_frames() {
    let i = [0, 1, 0, 0];
    let j = [0, 0, 1, 0];
    let k = [0, 0, 0, 1];
    let centers = [ONE, i, j, k];
    let readings = |p, q| [mul(p, bar(q)), mul(bar(q), p)];
    // Compare the action on three arrows, not the lift signs.
    let rotation = |p| [i, j, k].map(|x| mul(mul(p, x), bar(p)));
    let next = centers.map(|u| {
        for p in centers {
            for q in centers {
                assert_eq!(
                    readings(mul(p, u), mul(q, u)).map(rotation),
                    readings(p, q).map(rotation)
                );
            }
        }

        // First center alone turns by (1+i+j+k)/2. Keep its numerator.
        let first = mul(u, [1; 4]);
        let axes = [i, j].map(|neighbor| {
            let [world, local] = readings(mul(neighbor, u), first).map(|[a, b, c, d]| {
                assert_eq!(a.abs(), 1);
                [0, a * b, a * c, a * d]
            });
            assert_eq!(mul(first, local), mul(world, first));
            local
        });
        let [a, b] = axes;
        assert_ne!(mul(a, b), mul(b, a));
        // The same factor of four on every matrix clears the denominator.
        rotation(readings(first, mul(i, u))[0])
    });
    for (index, reading) in next.iter().enumerate() {
        assert!(!next[..index].contains(reading));
    }
}

#[test]
fn hopf_relative_tap_forgets_a_common_right_turn_only() {
    let p = [0, 3, 0, 0];
    let q = [0, 0, 4, 0];
    // Unit right action (3+4i)/5, retaining numerators over 25.
    let u = [3, 4, 0, 0];
    let p1 = mul(p, u);
    let q1 = mul(q, u);
    let (w, h) = tap(p, q);
    let same = (w.map(|x| 25 * x), 25 * h);
    assert_eq!(norm(p1) + norm(q1), 25 * 25);
    assert_eq!(tap(p1, q1), same);
    let q_unturned = q.map(|v| 5 * v);
    assert_eq!(norm(q_unturned), norm(q1));
    assert_ne!(tap(p1, q_unturned), same);
    // Recover the relative turn from q and q1, and check the SAME turn on p.
    let turn = mul(bar(q), q1);
    assert_eq!(turn, u.map(|v| norm(q) * v));
    assert_eq!(mul(p, turn), p1.map(|v| norm(q) * v));
}

#[test]
fn hopf_predicting_prescribed_center_turns() {
    let i = [0, 1, 0, 0];
    let j = [0, 0, 1, 0];
    // Two states over denominator five, differing by a common right j.
    let p = [3, 0, 0, 0];
    let q = [4, 0, 0, 0];
    let pj = mul(p, j);
    let qj = mul(q, j);
    assert_eq!(tap(p, q), tap(pj, qj));
    // Same command on both states: turn the first center on the right by i.
    assert_eq!(tap(mul(p, i), q), ([0, 24, 0, 0], -7));
    assert_eq!(tap(mul(pj, i), qj), ([0, -24, 0, 0], -7));

    // Finite two-start decoder: a common right turn preserves the reading;
    // the first-center-only turn above has no next label on this fiber.
    let starts = [(p, q), (pj, qj)];
    let label = tap(p, q);
    let both = starts.map(|(x, y)| (tap(x, y), tap(mul(x, i), mul(y, i))));
    let decoder = crate::experimental::evidence::witnessed_decoder(both).unwrap();
    assert_eq!(decoder[&label], (0, label));
    let first_only = starts.map(|(x, y)| (tap(x, y), tap(mul(x, i), y)));
    assert_eq!(
        crate::experimental::evidence::witnessed_decoder(first_only),
        Err((0, 1))
    );

    // Non-real relative orientation checks multiplication order for left actions.
    let p = mul(p, i);
    let q = mul(q, j);
    let (w, h) = tap(p, q);
    for u in [ONE, i, j] {
        let (p, q) = (mul(p, u), mul(q, u));
        for sign in [-1, 1] {
            let b = i.map(|x| sign * x);
            assert_eq!(tap(mul(p, i), mul(q, b)), (w.map(|x| sign * x), h));
        }
        assert_eq!(tap(mul(i, p), mul(j, q)), (mul(mul(i, w), bar(j)), h));
    }
    for (p, q) in [(ONE, ZERO), (ZERO, ONE)] {
        assert_eq!(tap(mul(p, i), mul(q, j)), tap(p, q));
    }
}

#[test]
fn hopf_forecast_and_shared_turn() {
    let i = [0, 1, 0, 0];
    let j = [0, 0, 1, 0];
    let k = [0, 0, 0, 1];
    // Equal centers start at u/sqrt(2). Both factors have the same
    // denominator, so the total squared length clears every tap exactly.
    let history = |a: Q, b: Q, u: Q, right: bool| -> [Q; 5] {
        let step = |x, turn| if right { mul(x, turn) } else { mul(turn, x) };
        let (mut p, mut q) = (u, u);
        core::array::from_fn(|_| {
            let (w, h) = tap(p, q);
            assert_eq!(h, 0);
            let scale = norm(p) + norm(q);
            (p, q) = (step(p, a), step(q, b));
            w.map(|x| {
                assert_eq!(x % scale, 0);
                x / scale
            })
        })
    };
    let plus = ([0, 1, 0, 1], [1, 0, 1, 0], 1);
    let minus = ([1, 0, -1, 0], [0, -1, 0, 1], -1);
    for (a, b, sign) in [plus, minus] {
        let w = history(a, b, ONE, true);
        assert_eq!(w[..4], [ONE, i, j, k.map(|x| sign * x)]);
        assert_eq!(history(b, a, ONE, true), w.map(bar));
        // r2 = ±r0 forces r3 = ±r1 under the same conjugation.
        let r1 = mul(w[2], bar(w[1]));
        assert_eq!(w[4], mul(r1.map(|x| sign * x), w[3]));
        assert_eq!(history(a, b, i, false), w);
        let kicked = history(a, b, i, true);
        assert_eq!(kicked[..2], w[..2]);
        assert_eq!(kicked[2], bar(j));
    }
    let line = history(i, ONE, ONE, true);
    assert_eq!(history(i, ONE, i, true), line);
    assert_ne!(history(i, ONE, j, true)[1], line[1]);
    for u in [i, j] {
        assert_eq!(history(i, bar(i), u, true), history(i, bar(i), ONE, false));
    }
}

// A ratio is a quaternion numerator over a positive scalar denominator.
type Ratio = (Q, i128);

fn then((p, a): Ratio, (q, b): Ratio) -> Ratio {
    (mul(p, q), a * b)
}

fn same((p, a): Ratio, (q, b): Ratio) -> bool {
    p.map(|x| x * b) == q.map(|x| x * a)
}

#[test]
fn hopf_center_tree_recovers_labeled_quaternions_and_orders_loops() {
    let [p, q, r] = [[0, 2, 0, 0], [3, 0, 0, 0], [0, 0, 6, 0]]; // over 7
    assert_eq!([p, q, r].map(norm), [4, 9, 36]);
    let pq = chart(p, q).unwrap();
    let qr = chart(q, r).unwrap();
    let rp = chart(r, p).unwrap();
    let qp = chart(q, p).unwrap();
    let rq = chart(r, q).unwrap();
    assert!(same(then(pq, qp), (ONE, 1)));
    assert!(same(then(qp, pq), (ONE, 1)));
    assert!(same(then(pq, qr), chart(p, r).unwrap()));
    assert!(!same(then(qr, pq), chart(p, r).unwrap()));

    // Fix q to its positive real representative; a tree suffices.
    assert!(same(then(pq, (q, 7)), (p, 7)));
    assert!(same(then(rq, (q, 7)), (r, 7)));
    let common = [0, 1, 0, 0];
    assert_eq!(tap(mul(p, common), mul(q, common)), tap(p, q));
    assert_eq!(tap(mul(q, common), mul(r, common)), tap(q, r));
    assert_eq!(tap(mul(r, common), mul(p, common)), tap(r, p));

    let closes = |[pq, qr, rp]: [Ratio; 3]| same(then(then(pq, qr), rp), (ONE, 1));
    let negate = |(p, d): Ratio| (p.map(|x| -x), d);
    assert!(closes([pq, qr, rp]));
    // Negate one measured quaternion without changing its magnitude.
    let observed = [pq, qr, negate(rp)];
    assert!(!closes(observed));
    for edge in 0..3 {
        let mut candidate = observed;
        candidate[edge] = negate(candidate[edge]);
        assert!(closes(candidate));
    }
}

#[test]
fn hopf_center_tree_loses_a_gauge_between_disconnected_live_components() {
    let [p, q, r] = [[0, 2, 0, 0], [3, 0, 0, 0], [0, 0, 6, 0]];
    let turn = [0, 1, 0, 0];
    let turned = mul(r, turn);
    assert_ne!(turned, r);
    assert_eq!([p, q, r].map(norm), [p, q, turned].map(norm));
    // Only the (p,q) edge is read; holding its nonzero p fixed rules out a
    // global right turn. A bridging edge resolves the isolated r.
    let edges = |[p, q, _]: [Q; 3]| [tap(p, q)];
    assert_eq!(edges([p, q, r]), edges([p, q, turned]));
    assert_ne!(chart(p, r), chart(p, turned));

    let [p, q, r] = [[0, 3, 0, 0], ZERO, [0, 0, 4, 0]]; // over 5
    let turned = mul(r, turn);
    let chain = |[p, q, r]: [Q; 3]| [tap(p, q), tap(q, r)];
    assert_eq!([p, q, r].map(norm), [p, q, turned].map(norm));
    assert_eq!(chain([p, q, r]), [(ZERO, 9), (ZERO, -16)]);
    assert_eq!(chain([p, q, r]), chain([p, q, turned]));
    assert_eq!(chart(p, q), None);
    assert_eq!(chart(q, r), Some((ZERO, 16)));
    // The zero quotient cannot be inverted or used to continue the path.
    assert_ne!(chart(r, p), chart(turned, p));
    assert!(same(then(chart(r, p).unwrap(), (p, 5)), (r, 5)));
    assert!(same(then(chart(turned, p).unwrap(), (p, 5)), (turned, 5),));
}

#[test]
fn hopf_both_orders_need_a_transverse_center_to_predict_every_turn() {
    let i = [0, 1, 0, 0];
    let j = [0, 0, 1, 0];
    let k = mul(i, j);
    let both = |x, y| (mul(x, bar(y)), mul(bar(y), x));
    // Common denominator 7. Left multiplication by k makes the two orders
    // distinct without changing the axes of the second readings.
    let p = mul(k, i).map(|n| 2 * n);
    let q = k.map(|n| 3 * n);
    let shifted = |x| mul(x, i);
    let (w, v) = both(p, q);
    assert_ne!(w, v);
    assert_eq!(both(shifted(p), shifted(q)), (w, v));
    let forecast = |x, y, a| mul(mul(x, a), bar(y));
    assert_eq!(forecast(p, q, i), forecast(shifted(p), shifted(q), i));
    assert_ne!(forecast(p, q, k), forecast(shifted(p), shifted(q), k));

    // Repeating the same axis leaves the collision. A transverse one resolves
    // it and predicts k on the original edge via v_pq v_rq = 108 k.
    let parallel = p.map(|n| 3 * n);
    assert_eq!(both(parallel, q), both(shifted(parallel), shifted(q)));
    let r = mul(k, j).map(|n| 6 * n);
    let (wr, vr) = both(r, q);
    assert_eq!(both(shifted(r), shifted(q)), (wr, bar(vr)));
    assert_ne!(vr, bar(vr));
    assert_eq!(mul(v, vr), k.map(|n| 108 * n));
    assert_eq!(mul(mul(w, w), wr), forecast(p, q, k).map(|n| 108 * n));
    assert_ne!(mul(mul(w, wr), w), mul(mul(w, w), wr));
}
