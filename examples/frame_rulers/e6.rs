//! Points are tripled, in row order (1, ρ, ρ²; φ, φρ, φρ²).
use super::SixRegister;

// h = (1−φ)ρ⁵, h⁻¹ = φ(ρ²−2). The product identity is the root h/3.
const INVERSE: SixRegister = SixRegister([[0; 3], [-2, 0, 1]]);

fn on_lattice(SixRegister([a, b]): SixRegister) -> bool {
    let r = a[0].rem_euclid(3);
    a.into_iter().all(|n| n.rem_euclid(3) == r)
        && b.into_iter().all(|n| n.rem_euclid(3) == (-r).rem_euclid(3))
}

// Keep the accumulator in display coordinates. Only the incoming factor
// changes scale, so every successful return is also a restart point.
fn extend(product: Option<SixRegister>, point: SixRegister) -> Result<SixRegister, &'static str> {
    if !on_lattice(point) {
        return Err("not a tripled E6 point");
    }
    let Some(product) = product else {
        return Ok(point);
    };
    let factor = point.checked_mul(INVERSE).ok_or("factor exceeds i64")?;
    product.checked_mul(factor).ok_or("product exceeds i64")
}

// Bit j permits a common change of frame by ρ^j. A projected factor
// rotates the product's mask, unless its residue absorbs the whole product.
const ALL: u16 = (1 << 13) - 1;
const IDENTITY: u16 = 1 | (1 << 4) | (1 << 5) | (1 << 7);

fn append(mask: u16, SixRegister([a, b]): SixRegister) -> Result<u16, &'static str> {
    let a = a.map(|x| x.rem_euclid(3));
    if a.iter().sum::<i64>() % 3 != 0 || b.map(|x| x.rem_euclid(3)) != a.map(|x| (3 - x) % 3) {
        return Err("not a tripled E8 projection");
    }
    // First rows of ±hρ^j modulo three, identified by the missing column.
    let j = match a {
        [0, 0, 0] => return Ok(ALL),
        [_, _, 0] => 4,
        [0, _, _] => 5,
        [_, 0, _] => 7,
        _ => return Ok(mask),
    };
    Ok(((mask >> j) | (mask << (13 - j))) & ALL)
}

const USAGE: &str = "expected one or more tripled points a,b,c,d,e,f (signed i64)";

fn parse(arg: &str) -> Result<SixRegister, &'static str> {
    let mut fields = arg.split(',');
    let mut point = SixRegister([[0; 3]; 2]);
    for n in point.0.iter_mut().flatten() {
        *n = fields.next().ok_or(USAGE)?.parse().map_err(|_| USAGE)?;
    }
    if fields.next().is_some() {
        return Err(USAGE);
    }
    Ok(point)
}

pub(super) fn input(
    mode: &str,
    args: impl ExactSizeIterator<Item = String>,
) -> Result<(), &'static str> {
    if args.len() == 0 {
        return Err(USAGE);
    }
    if mode == "--e8" {
        let mut common = ALL;
        for arg in args {
            common &= arg
                .split(':')
                .try_fold(IDENTITY, |m, x| append(m, parse(x)?))?;
        }
        if common == 0 {
            println!("no common shift");
        } else {
            println!("first common shift: {}", common.trailing_zeros());
        }
        return Ok(());
    }
    let mut product = None;
    for arg in args {
        let next = extend(product, parse(&arg)?)?;
        product = Some(next);
        let [[a, b, c], [d, e, f]] = next.0;
        println!("{a},{b},{c},{d},{e},{f}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signed_golden;

    const ONE: SixRegister = SixRegister([[1, 0, 0], [0; 3]]);
    const H: SixRegister = SixRegister([[1; 3], [-1; 3]]);

    #[test]
    fn e8_shift_masks_match_completing_the_missing_plane() {
        // Lift each glue word, including zero. Compare the compressed
        // multiplication with full products and a direct tetracode search.
        let factors: [_; 9] = std::array::from_fn(|i| {
            let (p, q) = (i as i64 / 3 - 1, i as i64 % 3 - 1);
            let a = [p, p + q, p - q];
            SixRegister([a, a.map(|x| -x)])
        });
        let mut masks = std::collections::BTreeSet::new();
        for x in factors {
            for y in factors {
                for z in factors {
                    let mask = [x, y, z].into_iter().try_fold(IDENTITY, append).unwrap();
                    masks.insert(mask);
                    let mut point = x;
                    for t in [y, z] {
                        point = point.checked_mul(t).unwrap().checked_mul(INVERSE).unwrap();
                    }
                    for j in 0..13 {
                        let SixRegister([a, b]) = point;
                        let fits = (-1..=1).any(|q| {
                            let p = a[0];
                            [p, p + q, p - q]
                                .into_iter()
                                .enumerate()
                                .all(|(i, k)| (a[i] - k) % 3 == 0 && (b[i] + k) % 3 == 0)
                        });
                        assert_eq!(mask & (1 << j) != 0, fits);
                        point = point.plastic_step().unwrap();
                    }
                }
            }
        }
        assert_eq!(masks.len(), 14);
        for &x in &masks {
            assert_ne!(x & IDENTITY, 0);
            for &y in &masks {
                if x != y && x != ALL && y != ALL {
                    assert_eq!((x & y).count_ones(), 1);
                }
            }
        }
        check_reserves(&masks);
    }

    fn check_reserves(products: &std::collections::BTreeSet<u16>) {
        let slots = |ticks: &[u8]| ticks.iter().fold(0_u16, |s, &t| s | (1 << t));
        let pooled = slots(&[0, 1, 2, 3, 4, 5, 6, 7, 9]);
        let red = slots(&[0, 2, 3, 6, 9, 11]);
        let blue = slots(&[1, 4, 5, 7, 8, 10]);
        assert_eq!(red & blue, 0);
        for &m in products {
            assert_ne!(red & m, 0);
            assert_ne!(blue & m, 0);
            for t in 0..13 {
                assert_ne!(pooled & m & !(1 << t), 0);
            }
        }

        // Any disjoint partner is contained in the complement. Check
        // every possible first reader, not only partitions of our example.
        for plan in 0..=ALL {
            if products.iter().all(|&m| m & plan != 0 && m & !plan != 0) {
                assert!(plan.count_ones() >= 6);
            }
            if products.iter().any(|&m| (m & plan).count_ones() < 2) {
                continue;
            }
            assert!(plan.count_ones() >= 9);
            if plan.count_ones() == 9 {
                // A reader requests the last slot only on its own misses.
                let last = 1 << plan.ilog2();
                let line = products
                    .iter()
                    .copied()
                    .find(|&m| m & last != 0 && m & !plan == 0)
                    .unwrap();
                for &m in products {
                    let a = m & (line ^ last) == 0;
                    let b = m & (plan ^ line) == 0;
                    assert!(!(a && b));
                    if a || b {
                        assert_ne!(m & last, 0);
                    }
                }
            }
        }

        // These two products force opposite owners of slot 9.
        let y = SixRegister([[1, -1, 0], [-1, 1, 0]]);
        let single = append(IDENTITY, y).unwrap();
        assert_eq!(single & pooled, slots(&[0, 1, 3, 9]));
        let yy = append(single, y).unwrap();
        assert_eq!(yy & pooled, slots(&[5, 9]));
        assert_eq!(yy & ((1 << 9) - 1), slots(&[5]));
    }

    // Indexed by promised shift; 0 means vacant, ALL is a real reservation.
    // On refusal return the closed set of shifts, leaving the plan untouched.
    fn reserve(plan: &mut [u16; 13], late: u16) -> Result<usize, u16> {
        let mut parent = [13; 13];
        let mut seen = late;
        let mut frontier = late;
        let mut moves = 0;
        while frontier != 0 {
            let mut next = 0;
            while frontier != 0 {
                let mut slot = frontier.trailing_zeros() as usize;
                frontier &= frontier - 1;
                if plan[slot] == 0 {
                    while parent[slot] != 13 {
                        plan[slot] = plan[parent[slot]];
                        slot = parent[slot];
                    }
                    plan[slot] = late;
                    return Ok(moves);
                }
                let mut fresh = plan[slot] & !seen;
                next |= fresh;
                seen |= fresh;
                while fresh != 0 {
                    parent[fresh.trailing_zeros() as usize] = slot;
                    fresh &= fresh - 1;
                }
            }
            frontier = next;
            moves += 1;
        }
        Err(seen)
    }

    #[test]
    fn e8_one_late_product_can_force_six_moves_but_only_two_without_repeats() {
        // Independent search: assign all products from scratch, charging
        // for each old product sent anywhere but its original slot.
        fn assign(plan: &[u16], used: u16) -> Option<usize> {
            let Some((&mask, rest)) = plan.split_last() else {
                return Some(0);
            };
            if mask == 0 {
                return assign(rest, used);
            }
            let mut choices = mask & !used;
            let mut best = None;
            while choices != 0 {
                let bit = choices & choices.wrapping_neg();
                choices ^= bit;
                if let Some(cost) = assign(rest, used | bit) {
                    let moved = rest.len() < 13 && bit != 1 << rest.len();
                    let total = cost + usize::from(moved);
                    best = Some(best.map_or(total, |n: usize| n.min(total)));
                }
            }
            best
        }

        let check = |mut plan: [u16; 13], late| {
            let mut products = [0; 14];
            products[..13].copy_from_slice(&plan);
            products[13] = late;
            let expected = assign(&products, 0);
            match reserve(&mut plan, late) {
                Ok(moves) => {
                    assert_eq!(expected, Some(moves));
                    for (t, &mask) in plan.iter().enumerate() {
                        assert!(mask == 0 || mask & (1 << t) != 0);
                    }
                    let mut after = [0; 14];
                    after[..13].copy_from_slice(&plan);
                    products.sort_unstable();
                    after.sort_unstable();
                    assert_eq!(after, products);
                    Ok(moves)
                }
                Err(closed) => {
                    assert_eq!(expected, None);
                    assert_eq!(plan, products[..13]);
                    assert_eq!(late & !closed, 0);
                    for (t, &mask) in plan.iter().enumerate() {
                        if closed & (1 << t) != 0 {
                            assert!(mask != 0 && mask & !closed == 0);
                        }
                    }
                    Err(closed)
                }
            }
        };

        // Each append subtracts phase 5. Repeating it five times adds 1.
        let x = SixRegister([[0, 1, -1], [0, -1, 1]]);
        let mut lines = [IDENTITY; 13];
        for i in 1..13 {
            lines[i] = (0..5).fold(lines[i - 1], |m, _| append(m, x).unwrap());
        }
        let zero = append(IDENTITY, SixRegister([[0; 3]; 2])).unwrap();
        let mut plan = [0; 13];
        let mut current = IDENTITY;
        for (i, (pivot, next)) in [(5, 1), (6, 2), (9, 4), (11, 6), (10, 3), (3, 12)]
            .into_iter()
            .enumerate()
        {
            for (t, mask) in plan.iter_mut().enumerate() {
                if *mask == 0 && current & (1 << t) != 0 {
                    *mask = current;
                }
            }
            current = lines[next];
            plan[pivot] = current;
            let occupied = plan.iter().filter(|&&m| m != 0).count();
            assert_eq!(occupied, [4, 7, 9, 10, 11, 12][i]);
            assert_eq!(check(plan, IDENTITY), Ok(i + 1));
        }
        assert_eq!(check(plan, zero), Ok(0));
        plan[3] = lines[3];
        assert_eq!(check(plan, IDENTITY), Err(ALL ^ (1 << 12)));

        let mut distinct = lines;
        distinct[2] = 0;
        distinct[3] = 0;
        distinct[0] = lines[6];
        distinct[6] = lines[2];
        assert_eq!(check(distinct, IDENTITY), Ok(2));
    }

    #[test]
    fn e8_pairwise_shifts_do_not_supply_one_for_the_batch() {
        let x = SixRegister([[0, 1, -1], [0, -1, 1]]);
        let a = append(IDENTITY, H).unwrap();
        let b = append(IDENTITY, x).unwrap();
        let c = append(b, x).unwrap();
        assert_eq!([a & b, a & c, b & c], [1, 1 << 7, 1 << 8]);
        assert_eq!(a & b & c, 0);
        assert!(append(ALL, ONE).is_err());
        let wide = SixRegister([[i64::MAX; 3], [i64::MIN + 1; 3]]);
        assert_eq!(wide.checked_mul(wide), None);
        assert_eq!(append(c, wide), Ok(c));
    }

    #[test]
    fn a_full_width_restart_does_not_renormalize_the_checkpoint() {
        let x = SixRegister([[i64::MAX - 1, 0, 0], [0; 3]]);
        assert_eq!(extend(None, x), Ok(x));
        assert_eq!(extend(Some(x), H), Ok(x));
        assert_eq!(extend(Some(H), x), Err("factor exceeds i64"));
        let twice = SixRegister([[2; 3], [-2; 3]]);
        assert_eq!(extend(Some(x), twice), Err("product exceeds i64"));
        assert_eq!(extend(Some(x), ONE), Err("not a tripled E6 point"));
    }

    #[test]
    fn generator_grid_keeps_counts_positive_only_at_the_original_scale() {
        let rho = ONE.plastic_step().unwrap();
        let row = [ONE, rho, rho.plastic_step().unwrap()];
        let rows = [row, row.map(|x| x.golden_step().unwrap())];
        let grid = rows.as_flattened();
        let positive = |x: SixRegister| x.0.into_iter().flatten().all(|n| n >= 0);
        for &x in grid {
            for &y in grid {
                assert!(positive(x.checked_mul(y).unwrap()));
            }
        }
        // Count output rows needing more than a signed copy on each basis.
        for shear in [0, 1] {
            let copies = |step: fn(SixRegister) -> Option<SixRegister>| {
                let mut weights = [0; 6];
                for &SixRegister(mut x) in grid {
                    for r in &mut x {
                        r[1] += shear * r[2];
                    }
                    let SixRegister(mut y) = step(SixRegister(x)).unwrap();
                    for r in &mut y {
                        r[1] -= shear * r[2];
                    }
                    for (weight, n) in weights.iter_mut().zip(y.into_iter().flatten()) {
                        *weight += n.abs();
                    }
                }
                weights.into_iter().filter(|&w| w == 1).count()
            };
            assert_eq!(copies(SixRegister::golden_step), 3);
            let plastic = if shear == 0 { 4 } else { 2 };
            assert_eq!(copies(SixRegister::plastic_step), plastic);
        }
        // In scale u the seed is 1/u, the first slot squared has coordinates u.
        let inverse = ONE.undo_plastic().unwrap();
        assert_eq!(inverse.checked_mul(rho), Some(ONE));
        assert!(positive(rho));
        assert!(!positive(inverse));
    }

    fn half_square(SixRegister([a, b]): SixRegister) -> i64 {
        let q = |(x, y): (i64, i64)| x * x - x * y + y * y;
        a.into_iter().zip(b).map(q).sum()
    }

    #[test]
    fn every_root_turns_and_composes_but_the_ordinary_square_can_leave() {
        // Half-square nine bounds each tripled coordinate by sqrt(12).
        let mut roots = [ONE; 72];
        let mut count = 0;
        for mut k in 0..7_i64.pow(6) {
            let mut x = SixRegister([[0; 3]; 2]);
            for n in x.0.iter_mut().flatten() {
                *n = k % 7 - 3;
                k /= 7;
            }
            if on_lattice(x) && half_square(x) == 9 {
                roots[count] = x;
                count += 1;
            }
        }
        assert_eq!(count, roots.len());
        assert!(!roots.contains(&H.golden_step().unwrap()));
        let square = H.checked_mul(H).unwrap();
        assert!(square.0.iter().flatten().any(|n| n % 3 != 0));
        for &x in &roots {
            assert!(roots.contains(&signed_golden(x).unwrap()));
            assert_eq!(extend(Some(H), x), Ok(x));
            for &y in &roots {
                let z = extend(Some(x), y).unwrap();
                assert!(on_lattice(z));
                // Undo the normalization using only the original clock moves.
                let mut back = z.undo_golden().unwrap();
                for _ in 0..5 {
                    back = back.plastic_step().unwrap();
                }
                let unscaled = SixRegister(back.0.map(|r| r.map(|n| -n)));
                assert_eq!(x.checked_mul(y), Some(unscaled));
            }
        }
    }

    #[test]
    fn the_lattice_and_parity_return_on_different_ticks() {
        let mut g = H;
        for a in 0..=4 {
            let mut x = g;
            for b in 0..=13 {
                assert_eq!(on_lattice(x), a % 4 == 0 && b % 13 == 0);
                x = x.plastic_step().unwrap();
            }
            g = g.golden_step().unwrap();
        }
        for b in 0..=7 {
            let mut preserves = true;
            for bits in 0..64_i64 {
                let row = |i: usize| std::array::from_fn(|j| (bits >> (3 * i + j)) & 1);
                let x = SixRegister(std::array::from_fn(row));
                let moved = (0..b).fold(x, |v, _| v.plastic_step().unwrap());
                preserves &= half_square(x) % 2 == half_square(moved) % 2;
            }
            assert_eq!(preserves, b % 7 == 0);
        }
    }
}
