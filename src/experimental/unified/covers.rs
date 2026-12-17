//! The covers of [`crate::clocks`] for a caller's cubic
//! `x³ + a x² + b x − 1`.
//!
//! [`cubic`] and [`window_three_for`] deal as [`cover::crystal`] and
//! [`window_three`] do, by a caller's law in place of the heptagon's. Every
//! law with finite coefficients has a turn, its
//! [own root](UnifiedLaw::own_root). For a conjugate pair, reach and climb
//! are the real and imaginary parts of the upper reading minus the turn, the
//! imaginary part being the pair's half-width times the slope form
//! `[1, 2h]` at its middle `h`. Where the two other rests meet at `h` only
//! the half-width vanishes, and the climb is the slope form itself. The
//! integer norm bound of [`crate::clocks`] applies to an irreducible monic
//! *integer* law, not to arbitrary floating coefficients.
//!
//! **Same integer order, same marked readings.** Translating a generator
//! `t` by an integer changes the basis `[1,t,t²]` by an integer matrix of
//! determinant one. Inversion preserves the order too: `1/t = t² + at + b`,
//! and the reverse law gives the inverse substitution. Inversion alone can
//! exchange readings. Squaring generates a suborder of index `|1 + ab|`:
//! reduce `t⁴ = (a² − b)t² + (1 + ab)t − a` in the old basis. Equal fields
//! therefore need not have equal covers, even before choosing which root
//! reads the turn and which conjugate reads the climb.
//!
//! [`cubic`] uses the same binary readings throughout each
//! recognized family of irreducible `i32` laws. Its changes of basis are
//! integer translations of the generator or its reciprocal that remain
//! unit laws and carry the turn's root to the turn's root. **Proved**, by
//! counting roots: a translation keeps the order of three real roots, so
//! the [own root](UnifiedLaw::own_root) of the translated law is the old
//! one moved exactly when both have as many roots above them, and that
//! count is the number of sign changes along the law and its derivatives
//! at a whole number, exact when every root is real. The other two rests
//! multiply to the own root's inverse, so they share a sign and two
//! inversions return them to their order. With one real root there is
//! nothing to exchange. A move that puts the turn on another root is never
//! taken. It would exchange or rotate the three readings, and a rotation
//! keeps the cover only where it maps the law's whole numbers to
//! themselves, which a cyclic cubic does not promise: `[−14, 9]` reaches
//! `[10, 3]` through its reciprocal with the turn on another root, the
//! discriminant is `65²`, and at 4,096 dots their second dots lie 0.49 of
//! a turn apart. The heptagon's shifted and squared generators are still
//! reached, by moves that keep the turn's root. It is not a general test
//! of isomorphism.
//! If the representative's grid does not fit, the original law is tried.
//! Over whole coefficients from −40 to 40 at counts 1, 64 and 4,096 no refusal
//! is rescued: only the triple root refuses. This is not a universal grid
//! bound. [`window_three_for`] keeps addresses in the caller's own basis.
//!
//! **A law reversed.** [`UnifiedLaw::reversed`] inverts every rest. **Proved**
//! for whole coefficients with three real rests, one positive: a rest's
//! inverse `t² + a t + b` is then a whole number of the same law, and the two
//! negative rests trade which is the higher. So the reversed law has the
//! same whole numbers with reach and climb exchanged, and no product of
//! readings changes. This need not hold for fractional coefficients: at
//! `[1.5, −2.5]` more than half the reversed law's 4,096 dots share no turn
//! with a dot of the law.
//!
//! **Measured, not proved**, on the heptagon law at 79, 1,036, 4,096 and
//! 32,768 dots: fewer dots than a quarter of the strip's width lose their
//! turn, and every other has its partner's order for its height and its
//! partner's height for its order to within one over the width. That
//! exchange is not exact, because order is a rank. In the ball the two
//! differ at the centre. At 2,000, 4,096, 8,000 and 16,000 dots the law's
//! closest pair is its first two dots, between 0.36 and 0.55 spacings
//! apart, and the reversed law's closest pair is 0.09 spacings or more
//! farther apart; at 32,768 the two are within 0.02. At all five counts one
//! dot in twenty has a neighbour within 0.90 to 0.91 spacings under either
//! law. Laid together, half of 4,096 dots from each, they leave more than
//! six dots in ten with a neighbour inside 0.7 spacings. Negating one
//! coefficient alone is a different law: `[−1, −2]` and `[1, 2]` each have
//! one real rest and a conjugate pair.
//!
//! **A law that splits.** Coefficients that add to zero give the law the
//! rest 1, and `a − b = 2` gives it the rest −1. Such a law is dealt as any
//! other. **Proved** from the readings for two of them. With the rest 1
//! the turn of `[i, j]` is the whole number `i + j`, so every dot has turn
//! zero. Golden's law forward, `[0, −2]`, is `(t + 1)(t² − t − 1)`. There
//! `[i, j]` turns `i + j` golden turns and `j` whole ones and reaches
//! `−(i + j)√5`, so its turn and its height depend on `i + j` alone; the
//! rest −1 gives it only its order, and one pair takes room `√5`. The dots
//! lie on rays of one turn and one height. The lowest is half over the
//! width up, each next is `√5` over the width higher and one golden turn
//! back, and the rays share the dots evenly, within one. Their directions
//! are a golden spiral over a sphere; along a ray nothing is left to turn.
//! `[1, −1]`, whose two negative rests meet, is dealt at turn zero like any
//! other law with the rest 1. **Measured** at
//! 4,096 and 32,768 dots: 43 and 121 rays, each dot within `1e-11` of its
//! ray's turn and height.
//!
//! [`cover::crystal`]: crate::cover::crystal
//! [`window_three`]: crate::clocks::window_three

use std::vec::Vec;

use super::UnifiedLaw;
use crate::clocks::{self, Clocks};

/// How many roots of `x³ + a x² + b x − 1` lie above the whole number `at`,
/// when all three are real: the sign changes along the law and its
/// derivatives there (Budan–Fourier, with no loss for real roots).
fn above([a, b]: [i64; 2], at: i64) -> u32 {
    let (a, b, x) = (i128::from(a), i128::from(b), i128::from(at));
    let chain = [
        ((x + a) * x + b) * x - 1,
        (3 * x + 2 * a) * x + b,
        3 * x + a,
        1,
    ];
    let mut signs = chain.iter().map(|v| v.signum()).filter(|&s| s != 0);
    let mut last = signs.next().unwrap_or(1);
    signs.fold(0, |changes, sign| {
        let changed = u32::from(sign != last);
        last = sign;
        changes + changed
    })
}

/// The least recognized generator in the same direction. A norm-one
/// translate t−k must satisfy L(k)=−1, hence k²+ak+b=0 for nonzero k.
/// Apply this also between two inversions, so the upper complex conjugate
/// stays upper and two real rests of one sign keep their order. The own
/// root is the one root above unity when `a + b < 0` and the one in
/// `(0, 1)` otherwise. A translation is taken only when it carries own root
/// to own root: see the module's proof.
fn representative(law: UnifiedLaw) -> UnifiedLaw {
    let coefficients = law.coefficients();
    let start = coefficients.map(|x| x as i32);
    let [a, b] = start.map(i64::from);
    if start.map(f64::from) != coefficients || a + b == 0 || a - b == 2 {
        return law;
    }
    let real =
        super::ExactTurn::new(start[0], start[1]).is_some_and(|turn| turn.discriminant() > 0);
    // Where the own root's interval starts.
    let floor = |[a, b]: [i64; 2]| i64::from(a + b < 0);
    let key = |[a, b]: [i32; 2]| {
        (
            i64::from(a).abs() + i64::from(b).abs(),
            a.unsigned_abs(),
            a,
            core::cmp::Reverse(b),
        )
    };
    let mut best = start;
    let mut seen = Vec::new();
    let mut at = start;
    let mut next = 0;
    loop {
        for reciprocal in [false, true] {
            let [a, b] = at.map(i64::from);
            let [a, b] = if reciprocal { [-b, -a] } else { [a, b] };
            let Ok(d) = u64::try_from(a * a - 4 * b) else {
                continue;
            };
            let s = d.isqrt();
            if s * s != d {
                continue;
            }
            for s in [s as i64, -(s as i64)] {
                let k = (s - a) / 2;
                if k == 0 {
                    continue;
                }
                let moved = [a + 3 * k, k * s];
                let [x, y] = if reciprocal {
                    [-moved[1], -moved[0]]
                } else {
                    moved
                };
                let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) else {
                    continue;
                };
                // Roots above the old own root and above the new one, both
                // in the old law's coordinates.
                if real && above([a, b], floor([a, b])) != above([a, b], k + floor(moved)) {
                    continue;
                }
                let other = [x, y];
                if other != start && !seen.contains(&other) {
                    if key(other) < key(best) {
                        best = other;
                    }
                    seen.push(other);
                }
            }
        }
        let Some(&other) = seen.get(next) else { break };
        at = other;
        next += 1;
    }
    UnifiedLaw::new(f64::from(best[0]), f64::from(best[1])).unwrap()
}

/// The turn, reach and climb of a pair `[i, j]` under `law`, each as the two
/// numbers that multiply `i` and `j`.
pub(crate) fn law_forms(law: UnifiedLaw) -> Option<[[f64; 2]; 3]> {
    let [a, _] = law.coefficients();
    if law.coefficients() == [1.0, -2.0] {
        return Some(clocks::forms());
    }
    let t = law.own_root();
    let h = (-a - t) / 2.0;
    let spread = h * h - 1.0 / t;
    let half = spread.abs().sqrt();
    let less = |x: f64| [x - t, x * x - t * t];
    let [reach, climb] = if spread > 0.0 {
        [less(h + half), less(h - half)]
    } else if spread < 0.0 {
        [[h - t, h * h - half * half - t * t], [half, 2.0 * h * half]]
    } else if spread == 0.0 {
        // The pair has met at `h`: its climb without the vanished half-width.
        [less(h), [1.0, 2.0 * h]]
    } else {
        return None;
    };
    Some([[t, t * t], reach, climb])
}

/// Counted strip for a chosen `x³ + a x² + b x − 1`. Equal climbs are dealt
/// in increasing reach, starting at the origin. Reach and climb each keep
/// their exact binary grid if it fits. Otherwise their coefficients (and
/// the reach inset) round to the nearest grid unit, ties to even, with
/// the largest magnitude scaled into `[2⁶¹, 2⁶²)` or the scale at `2¹⁰²³`.
/// The dots use those same coefficients; the physical width is unchanged.
///
/// Returns `None` under these representability checks:
/// * The readings have no finite, positive cell area `A = |det(reach, climb)|`,
///   or their grid determinant is zero. In particular `[-3, 3]` has no reach.
/// * `sqrt(A * max(1, count))` times the reach scale is not in `(0, 2¹²⁷)`.
/// * The integer basis reduction needs a coordinate outside `i64` or an
///   intermediate sum or product outside `i128`.
/// * A coordinate bound on the strip reaches `2⁶¹` or is nonfinite. For
///   width `W`, grid cell area `D` in physical units, and `H` the sum of
///   the two step climbs times `count + 1`, the two bounds are
///   `(W * |climb[i]| + H * |reach[i]|) / D` on the gridded readings.
///
/// An empty count yields an empty iterator on a supported law. A whole
/// rest deals on fewer than three shares: see *A law that splits* above.
pub fn cubic(law: UnifiedLaw, count: u64) -> Option<Clocks> {
    let deal = |basis| Some(clocks::prepare(law_forms(basis)?, count, None)?.0);
    let basis = representative(law);
    if basis != law
        && let Some(cover) = deal(basis)
    {
        return Some(cover);
    }
    deal(law)
}

/// Address-preserving square window for the chosen law. Uses the same
/// readings and representability checks as [`cubic`], but admits
/// by climb rather than rank and includes the whole row at climb zero.
pub fn window_three_for(
    law: UnifiedLaw,
    size: u64,
) -> Option<impl Iterator<Item = ([i64; 2], [f64; 3])>> {
    let forms = law_forms(law)?;
    let area = if law.coefficients() == [1.0, -2.0] {
        7.0
    } else {
        clocks::room(forms)
    };
    clocks::window(forms, size, area)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cover of the law's own readings, with no change of generator.
    fn own(law: UnifiedLaw, count: u64) -> Option<Clocks> {
        Some(clocks::prepare(law_forms(law)?, count, None)?.0)
    }

    #[test]
    fn a_law_moved_to_its_representative_keeps_its_own_cover() {
        // [−14, 9] reaches [10, 3] through its reciprocal with the turn on
        // another root, and that rotation is not a symmetry of its whole
        // numbers: each keeps its own readings.
        for [a, b] in [[-14.0, 9.0], [-9.0, 14.0]] {
            let law = UnifiedLaw::new(a, b).unwrap();
            assert_eq!(representative(law), law);
            assert!(cubic(law, 4096).unwrap().eq(own(law, 4096).unwrap()));
        }
        let second = |a, b| {
            own(UnifiedLaw::new(a, b).unwrap(), 4096)
                .unwrap()
                .nth(1)
                .unwrap()[0]
        };
        let apart = (second(-14.0, 9.0) - second(10.0, 3.0)).abs();
        assert!((apart.min(1.0 - apart) - 0.486).abs() < 1e-3, "{apart}");
        // The heptagon's shifted and squared generators are still moved.
        for [a, b] in [[4.0, 3.0], [-5.0, 6.0]] {
            let heptagon = UnifiedLaw::new(1.0, -2.0).unwrap();
            assert_eq!(representative(UnifiedLaw::new(a, b).unwrap()), heptagon);
        }
        let mut moved = 0;
        for a in -300..=300 {
            for b in -300..=300 {
                let law = UnifiedLaw::new(f64::from(a), f64::from(b)).unwrap();
                let basis = representative(law);
                if basis == law {
                    continue;
                }
                assert_eq!(representative(basis), basis, "{a} {b}");
                moved += 1;
                let dealt = cubic(law, 64).unwrap();
                for (dot, kept) in dealt.zip(own(law, 64).unwrap()) {
                    let turn = (dot[0] - kept[0]).abs();
                    assert!(
                        turn.min(1.0 - turn) < 1e-8
                            && (dot[1] - kept[1]).abs() < 1e-8
                            && dot[2] == kept[2],
                        "{a} {b}: {dot:?} {kept:?}"
                    );
                }
            }
        }
        // The grid does exercise the reduction.
        assert!(moved > 2_000, "{moved}");
    }
}
