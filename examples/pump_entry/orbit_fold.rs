//! Four staggered beams, folded twice by the same relative-clock rule.
use super::{Root, apply, cartan, coxeter_element, product, root_system, witting_ray};

const PERIOD: i32 = 30;

fn advance(c: &[Vec<i128>], mut r: Root, by: i32) -> Root {
    for _ in 0..by.rem_euclid(PERIOD) {
        r = apply(c, &r);
    }
    r
}

/// Compare two supplied, marked roots. No event counter or common launch is read.
fn offset(c: &[Vec<i128>], mut r: Root, other: Root) -> Option<i32> {
    (0..PERIOD).find(|_| {
        if r == other {
            true
        } else {
            r = apply(c, &r);
            false
        }
    })
}

#[derive(Debug)]
struct Pair {
    anchor: usize,
    gap: i32, // second relative to first, irrespective of the chosen anchor
}

impl Pair {
    fn fold(c: &[Vec<i128>], [a, b]: [Root; 2]) -> Option<Self> {
        Some(Self {
            anchor: 0,
            gap: offset(c, a, b)?,
        })
    }

    fn distance(&self, to: usize) -> i32 {
        (to as i32 - self.anchor as i32) * self.gap
    }

    // Return the motion of the representative, the only event the parent needs.
    fn moved(&mut self, slot: usize, by: i32) -> i32 {
        let change = if slot == 0 { -by } else { by };
        self.gap = (self.gap + change).rem_euclid(PERIOD);
        if slot == self.anchor { by } else { 0 }
    }

    fn rebase(&mut self, to: usize) -> i32 {
        let by = self.distance(to);
        self.anchor = to;
        by
    }
}

struct Fold {
    root: Root,
    top: Pair,
    children: [Pair; 2],
}

impl Fold {
    fn from_reads(c: &[Vec<i128>], reads: [[Root; 2]; 2]) -> Option<Self> {
        let [a, b] = reads;
        Some(Self {
            root: a[0],
            top: Pair::fold(c, [a[0], b[0]])?,
            children: [Pair::fold(c, a)?, Pair::fold(c, b)?],
        })
    }

    fn leaf(&self, c: &[Vec<i128>], g: usize, i: usize) -> Root {
        advance(
            c,
            self.root,
            self.top.distance(g) + self.children[g].distance(i),
        )
    }

    fn move_group(&mut self, c: &[Vec<i128>], g: usize, by: i32) {
        self.root = advance(c, self.root, self.top.moved(g, by));
    }
}

#[test]
fn staggered_orbit_folds_rebase_and_reopen_without_a_shared_epoch() {
    let g = cartan(8);
    let c = coxeter_element(&g);
    let c5 = (1..5).fold(c.clone(), |m, _| product(&m, &c));
    let seed = [1, 0, 0, 0, 0, 0, 0, 0];
    // Fork b into two initially equal leaves. Only marked reads reach the encoder.
    let b = advance(&c, seed, 11);
    let mut literal = [[advance(&c, seed, -4), advance(&c, seed, 9)], [b, b]];
    let mut fold = Fold::from_reads(&c, literal).unwrap();
    let other = root_system(&g)
        .into_iter()
        .find(|&r| offset(&c, seed, r).is_none())
        .unwrap();
    assert!(Fold::from_reads(&c, [literal[0], [other, other]]).is_none());

    let check = |fold: &Fold, literal: &[[Root; 2]; 2]| {
        for (g, group) in literal.iter().enumerate() {
            for (i, r) in group.iter().enumerate() {
                assert_eq!(fold.leaf(&c, g, i), *r);
            }
        }
    };
    check(&fold, &literal);
    let mut updates = [[0; 2]; 2];
    for (g, i, by) in [
        (1, 1, -3),
        (1, 1, 7),
        (0, 1, 5),
        (1, 0, 2),
        (0, 0, -9),
        (1, 1, 31),
    ] {
        literal[g][i] = advance(&c, literal[g][i], by);
        updates[g][i] += 1;
        let motion = fold.children[g].moved(i, by);
        fold.move_group(&c, g, motion);
        check(&fold, &literal);
        // Re-anchor both levels at the leaf just read; rebasing emits no physical tick.
        let motion = fold.children[g].rebase(i);
        fold.move_group(&c, g, motion);
        fold.root = advance(&c, fold.root, fold.top.rebase(g));
        check(&fold, &literal);
    }
    println!(
        "leaf events {updates:?}; one root {:?}, top {:?}, children {:?}",
        fold.root, fold.top, fold.children
    );

    // Change the promise on one fork: retain only its ray relative to the root.
    let r = fold.leaf(&c, 0, 0);
    let ray_read = witting_ray(&c5, &r);
    let residue = (0..5)
        .find(|&d| witting_ray(&c5, &advance(&c, fold.root, d)) == ray_read)
        .unwrap();
    let candidates: [Root; 6] =
        std::array::from_fn(|k| advance(&c, fold.root, residue + 5 * k as i32));
    assert!(candidates.iter().all(|v| witting_ray(&c5, v) == ray_read));
    assert!(candidates.contains(&r) && candidates.contains(&r.map(|x| -x)));
    let height = |v: &Root| v.iter().sum::<i128>();
    let signed = candidates
        .iter()
        .map(height)
        .all(|h| h == height(&candidates[0]));
    assert!(
        !signed,
        "a ray alone cannot answer the requested signed height"
    );
    // A marked reopen is an additional read, not the first representative in the ray.
    let marked = literal[0][0];
    let phase = candidates.iter().position(|v| *v == marked).unwrap();
    assert_eq!(
        height(&advance(&c, fold.root, residue + 5 * phase as i32)),
        height(&marked)
    );
    println!(
        "ray offset {residue} mod 5; six possible marked phases, signed read withheld until reopen"
    );
}
