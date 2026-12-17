//! Same Wilson turns, different physical probes. All input rows are doubled.
use super::{
    Oct, Probe, add, check_shortest, dot, is_shortest, j, pairing, pullback, sublattices,
    walk_probes, walk_rows, wilson_basis, wilson_in_golay,
};
use morph::experimental::bridge::smith;
use morph::experimental::leech::shortest_golay_coordinates;
use std::collections::HashSet;

fn opposite(probe: Probe) -> Probe {
    probe.map(|block| block.map(|entry| -entry))
}

fn block(row: &[i64; 24]) -> Probe {
    std::array::from_fn(|b| std::array::from_fn(|i| row[8 * b + i]))
}

fn remove_orbit(census: &mut HashSet<[i32; 24]>, probe: Probe) -> bool {
    census.remove(&wilson_in_golay(probe)) && census.remove(&wilson_in_golay(opposite(probe)))
}

// The 24 positive eigenvalues of the row Gram are the squared singular values.
// Their reciprocal sum is e23/e24, even for 28 rows. Compute the elementary
// symmetric functions by the Newton recurrence B₀=I, k eₖ=tr(Bₖ₋₁ G),
// Bₖ=eₖ I−Bₖ₋₁ G. For a square tape e24 is also the squared lattice index,
// and B₂₃ (returned with it) is the adjugate of G.
fn check_noise<const N: usize>(
    rows: &[[i64; 24]; N],
    num: i128,
    den: i128,
) -> (i128, [[i128; N]; N]) {
    let gram = rows
        .each_ref()
        .map(|x| rows.each_ref().map(|y| pairing(x, y)));
    let mut b = [[0_i128; N]; N];
    let mut adjugate = b;
    let mut e = 1;
    for k in 1..=24 {
        let mut trace = 0;
        for (i, row) in b.iter_mut().enumerate() {
            row[i] += e;
            if k == 24 {
                adjugate[i] = *row;
            }
            let mut next = [0; N];
            for (&weight, basis) in row.iter().zip(&gram) {
                if weight != 0 {
                    for (v, g) in next.iter_mut().zip(basis) {
                        *v -= weight * g;
                    }
                }
            }
            trace -= next[i];
            *row = next;
        }
        assert_eq!(trace % k, 0);
        if k == 24 {
            assert!(trace > 0);
            assert_eq!(e * den, (trace / k) * num);
        }
        e = trace / k;
    }
    (e, adjugate)
}

#[test]
fn three_shortest_probes_change_four_reads_without_changing_the_local_gram() {
    let [p, q, r] = walk_probes();
    let gram = |probes: [Probe; 3]| {
        let rows = probes.map(|v| pullback(v, 0));
        rows.each_ref()
            .map(|x| rows.each_ref().map(|y| pairing(x, y)))
    };
    let original = gram([p, q, r]);
    let a = [2, 2, 2, 0, 2, 0, 0, 0];
    let b = [-2, 2, -2, 0, 2, 0, 0, 0];
    let c = [0, 0, 0, -2, 0, 2, 2, 2];
    let mut rows = walk_rows();
    assert_eq!(check_noise(&rows, 704, 21).0, 3969_i128.pow(2));
    for (mu, nu, cost) in [(a, b, 6128), (b, a, 7216), (b, c, 18540), (c, b, 23256)] {
        let x = [a, mu.map(|v| -v), [0; 8]];
        let y = [[0; 8], mu, nu.map(|v| -v)];
        assert_eq!(gram([p, x, y]), original);
        for (slot, old, new) in [(1, q, x), (2, r, y)] {
            check_shortest(new);
            check_shortest(std::array::from_fn(|i| {
                std::array::from_fn(|j| new[i][j] - old[i][j])
            }));
            for t in [6, 7] {
                rows[3 * t + slot] = pullback(new, t);
            }
        }
        assert_eq!(check_noise(&rows, cost, 1).0, 1);
    }
}

#[test]
fn three_shortest_probes_plus_four_reads_need_one_from_each_pair() {
    let x = [0, 0, 0, 0, 0, 2, -2, 0];
    let f = [x, [2, 0, 0, 0, -2, 0, -2, -2], x];
    check_shortest(f);
    let extra = std::array::from_fn::<_, 8, _>(|t| pullback(f, t));
    let mut rows = [[0; 24]; 28];
    rows[..24].copy_from_slice(&walk_rows());
    let mut counts = [0; 3];
    for mask in (0_u8..=255).filter(|m| m.count_ones() == 4) {
        let picked = |t: usize| mask & (1 << t) != 0;
        for (row, t) in rows[24..].iter_mut().zip((0..8).filter(|&t| picked(t))) {
            *row = extra[t];
        }
        let missed = [(0, 5), (1, 4), (2, 7), (3, 6)]
            .into_iter()
            .filter(|&(i, j)| !picked(i) && !picked(j))
            .count();
        // Only 3 and 7 can divide the new index. At each prime the old
        // opposite section already spans, so project away that section.
        for (axes, prime, lost) in [([1, 4, 5, 6], 3, missed), ([0, 2, 3, 7], 7, 0)] {
            let section: [[i64; 12]; 16] = std::array::from_fn(|i| {
                let row = &rows[if i < 12 { i } else { i + 12 }];
                std::array::from_fn(|j| row[8 * (j / 4) + axes[j % 4]])
            });
            let factors = smith(12, &section).unwrap();
            assert_eq!(factors.rank(), 12);
            for (i, d) in factors.factors().iter().enumerate() {
                let odd = d >> d.trailing_zeros();
                assert_eq!(odd, if i < 12 - lost { 1 } else { prime }, "{mask:08b}");
            }
        }
        counts[missed] += 1;
        if mask == 0b1111 {
            check_noise(&rows, 12848, 885);
        }
    }
    assert_eq!(counts, [16, 48, 6]);
}

/// The 240 roots of L, doubled: ±2eᵢ±2eⱼ, and ±1 everywhere with an odd
/// number of minus signs.
fn roots() -> Vec<Oct> {
    let mut roots = Vec::with_capacity(240);
    for i in 0..8 {
        for j in i + 1..8 {
            for (a, b) in [(2, 2), (2, -2), (-2, 2), (-2, -2)] {
                let mut v = [0; 8];
                (v[i], v[j]) = (a, b);
                roots.push(v);
            }
        }
    }
    roots.extend(
        (0_u32..256)
            .filter(|minus| minus.count_ones() % 2 == 1)
            .map(|minus| std::array::from_fn(|i| 1 - 2 * i64::from(minus >> i & 1))),
    );
    roots
}

/// All shortest vectors from Wilson's three energy patterns (4,0,0), (0,2,2)
/// and (2,1,1), in every block order. The pair and total conditions see a
/// block only modulo 2L, and B/2L, A/2L are complementary in L/2L, so two
/// blocks fix the class of the third.
fn shortest_shell() -> Vec<Probe> {
    let lattices = sublattices();
    let [l, a, b] = &lattices;
    let class = |v: &Oct| -> usize {
        l.iter()
            .enumerate()
            .map(|(i, x)| (((dot(x, v) / 4) & 1) as usize) << i)
            .sum()
    };
    let span = |basis: &[Oct; 8]| {
        let mut inside = [false; 256];
        inside[0] = true;
        for k in basis.iter().map(class) {
            for c in 0..256 {
                if inside[c] {
                    inside[c ^ k] = true;
                }
            }
        }
        (0..256).filter(|&c| inside[c]).collect::<Vec<_>>()
    };
    let (in_a, in_b) = (span(a), span(b));
    assert_eq!((in_a.len(), in_b.len()), (16, 16));
    assert!(in_a.iter().all(|c| *c == 0 || !in_b.contains(c)));
    // meet[p][q] is the one class in both p + B and q + A.
    let mut meet = vec![[0_usize; 256]; 256];
    for c in 0..256 {
        for x in &in_b {
            for y in &in_a {
                meet[c ^ x][c ^ y] = c;
            }
        }
    }
    let roots = roots();
    let mut fours: Vec<Oct> = roots
        .iter()
        .flat_map(|r| roots.iter().map(move |s| (r, s)))
        .filter(|(r, s)| dot(r, s) == 0)
        .map(|(r, s)| add(r, s))
        .collect();
    fours.sort_unstable();
    fours.dedup();
    assert_eq!(fours.len(), 2160);
    let mut by_class = [vec![Vec::new(); 256], vec![Vec::new(); 256]];
    for (list, vectors) in by_class.iter_mut().zip([&roots, &fours]) {
        for v in vectors {
            list[class(v)].push(*v);
        }
    }
    let [root_class, four_class] = &by_class;
    let mut triples: Vec<Probe> = roots
        .iter()
        .map(|r| [r.map(|v| 2 * v), [0; 8], [0; 8]])
        .collect();
    for y in fours.iter().filter(|y| in_b.contains(&class(y))) {
        triples.extend(four_class[class(y)].iter().map(|z| [[0; 8], *y, *z]));
    }
    for x in &fours {
        let cx = class(x);
        for y in &roots {
            let cy = class(y);
            if in_b.contains(&(cx ^ cy)) {
                triples.extend(root_class[meet[cy][cx ^ cy]].iter().map(|z| [*x, *y, *z]));
            }
        }
    }
    let mut shell: Vec<Probe> = triples
        .iter()
        .flat_map(|&[x, y, z]| [[x, y, z], [y, z, x], [z, x, y]])
        .collect();
    shell.sort_unstable();
    shell.dedup();
    // Distinct members at the known shell size: the list is complete.
    assert_eq!(shell.len(), 196_560);
    assert!(shell.iter().all(|v| is_shortest(&lattices, v)));
    shell
}

fn rank<const R: usize>(mut rows: [[i128; 24]; R], p: i128) -> usize {
    let mut rank = 0;
    for col in 0..24 {
        let Some(pivot) = (rank..R).find(|&r| rows[r][col] % p != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let lead = rows[rank];
        for row in &mut rows[rank + 1..] {
            let (a, b) = (lead[col], row[col]);
            for (x, y) in row.iter_mut().zip(lead) {
                *x = (a * *x - b * y) % p;
            }
        }
        rank += 1;
    }
    rank
}

#[test]
fn wilson_turns_preserve_the_fixed_repair_span() {
    let basis = wilson_basis();
    let coordinates = |v: &[i64; 24]| basis.each_ref().map(|b| pairing(v, b));
    let added = |v| std::array::from_fn::<_, 4, _>(|t| pullback(v, t));
    let old = walk_rows().each_ref().map(coordinates);
    assert_eq!([rank(old, 3), rank(old, 7)], [20, 22]);

    // Multiplication on the right, in the order I, -X, XY, -Y.
    let generators = [
        (2, [(1, -1), (0, 1), (3, -1), (2, 1)]),
        (3, [(3, -1), (2, -1), (1, 1), (0, 1)]),
    ];
    for (axis, order) in generators {
        let moved = basis
            .each_ref()
            .map(|row| pullback(block(row).map(|v| j(axis, v)), 0));
        for (n, row) in moved.iter().enumerate() {
            // Integral inner products against a unimodular basis imply
            // lattice membership, not just equality of real lengths.
            coordinates(row);
            for k in 0..n + 1 {
                assert_eq!(pairing(row, &moved[k]), pairing(&basis[n], &basis[k]));
            }
            let original = added(block(&basis[n]));
            for (actual, (index, sign)) in added(block(row)).into_iter().zip(order) {
                assert_eq!(actual, original[index].map(|x| sign * x));
            }
        }
    }

    let outer = [0, -2, 0, 0, -2, 0, 0, 0];
    for (s, three) in [(-2, 24), (2, 22)] {
        let probe = [outer, [2, -2, 0, 0, 0, s, 0, s], outer];
        for image in [probe, probe.map(|b| j(2, b)), probe.map(|b| j(3, b))] {
            check_shortest(image);
            let mut rows = [[0; 24]; 28];
            rows[..24].copy_from_slice(&old);
            rows[24..].copy_from_slice(&added(image).each_ref().map(coordinates));
            assert_eq!([rank(rows, 3), rank(rows, 7)], [three, 24]);
        }
    }
}

type WalkMoves = [[(usize, i128); 24]; 4];
type RepairFamily = std::collections::BTreeMap<Probe, (bool, usize, i128, i128)>;

fn signed_walk_moves(rows: &[[i64; 24]; 24], form: &[[i128; 24]; 24]) -> WalkMoves {
    let moves: WalkMoves = std::array::from_fn(|t| {
        std::array::from_fn(|i| {
            let moved = pullback(block(&rows[i]), t);
            let j = rows
                .iter()
                .position(|r| *r == moved || r.map(|x| -x) == moved)
                .unwrap();
            (j, if rows[j] == moved { 1 } else { -1 })
        })
    });
    let same = |i: usize, j: usize| i128::from(i == j);
    let inverse = |i: usize, j: usize| form[i][j];
    for f in [&same as &dyn Fn(usize, usize) -> i128, &inverse] {
        for s in 0..4 {
            for t in 0..4 {
                let at = |i: usize, j: usize| {
                    let ((a, x), (b, y)) = (moves[s][i], moves[t][j]);
                    x * y * f(a, b)
                };
                for i in 0..24 {
                    for j in 0..24 {
                        assert_eq!(at(i, j), if s == t { f(i, j) } else { -at(j, i) });
                    }
                }
            }
        }
    }
    moves
}

fn score_probe(
    v: Probe,
    rows: &[[i64; 24]; 24],
    form: &[[i128; 24]; 24],
    moves: &WalkMoves,
) -> ([usize; 2], i128, i128) {
    let flat = std::array::from_fn(|i| v[i / 8][i % 8]);
    let rho = rows.each_ref().map(|r| pairing(r, &flat));
    let z: [i128; 24] = std::array::from_fn(|j| {
        let sum: i128 = form[j].iter().zip(&rho).map(|(a, b)| a * b).sum();
        assert_eq!(sum % 21, 0);
        sum / 21
    });
    let images = moves.map(|m| {
        let mut w = [0; 24];
        for (i, &(j, sign)) in m.iter().enumerate() {
            w[j] = sign * z[i];
        }
        w
    });
    let ranks = [rank(images, 3), rank(images, 7)];
    let repairs = [ranks[0] == 4, ranks[1] == 2];
    // Compare full ranks with the four-coordinate repair test.
    let [a, b, c, d] = [1, 2, 4, 5].map(|i| z[i]);
    assert_eq!(
        repairs,
        [(a * d - b * c) % 3 != 0, a % 7 != 0 || c % 7 != 0]
    );
    (
        ranks,
        441 + z.iter().map(|v| v * v).sum::<i128>(),
        (0..24)
            .map(|i| z[i] * form[i].iter().zip(&z).map(|(a, b)| a * b).sum::<i128>())
            .sum::<i128>(),
    )
}

// One shortest probe m added at instants 0,1,2,3. In the old rows m = Σ yᵢ pᵢ
// with y = Γ⁻¹ρ, ρᵢ = ⟨pᵢ,m⟩, so z = 21y and K = 441Γ⁻¹ are integral. Woodbury
// gives the 28-row error 704/21 − 4k/(1+h), h = |y|², k = yᵀΓ⁻¹y, once the
// four added rows have Gram hI and Γ⁻¹-Gram kI; the instants move y by
// signed permutations, which is checked below. The missing quotient has
// order 3⁴7², so the rows repair a prime p iff their classes z mod p reach
// the full rank there.
#[test]
fn three_shortest_probes_score_every_shortest_fourth_probe() {
    let rows = walk_rows();
    let (det, adjugate) = check_noise(&rows, 704, 21);
    assert_eq!(det % 441, 0);
    let form = adjugate.map(|row| {
        row.map(|v| {
            assert_eq!(v % (det / 441), 0);
            v / (det / 441)
        })
    });
    let moves = signed_walk_moves(&rows, &form);

    let x = [0, 0, 0, 0, 0, 2, -2, 0];
    let f = [x, [2, 0, 0, 0, -2, 0, -2, -2], x];
    let outer = [1, 4, 5, 6];
    let on_outer = |v: &Oct| outer.iter().map(|&i| v[i] * v[i]).sum::<i64>();
    let mut types = [[0; 2]; 2];
    // k/(1+h) = zᵀKz / (441 (441 + z·z)); keep (zᵀKz, 441 + z·z).
    let mut best = (0, 1);
    let mut winners = Vec::new();
    let mut family = std::collections::BTreeMap::new();
    let score = |v| score_probe(v, &rows, &form, &moves);
    let shell = shortest_shell();
    let mut census: HashSet<_> = shortest_golay_coordinates().collect();
    assert_eq!(census.len(), shell.len());
    for (&v, &other) in shell.iter().zip(shell.iter().rev()).take(shell.len() / 2) {
        assert_ne!(v, other);
        assert_eq!(opposite(v), other);
        assert!(remove_orbit(&mut census, v));
        let (ranks, h, k) = score(v);
        assert_eq!(score(other), (ranks, h, k));
        let repairs = [ranks[0] == 4, ranks[1] == 2];
        types[usize::from(repairs[0])][usize::from(repairs[1])] += 2;
        for v in [v, other] {
            let [p, q, r] = v;
            if p == r
                && on_outer(&p) == 8
                && dot(&p, &p) == 8
                && on_outer(&q) == 8
                && dot(&p, &q) == 4
            {
                assert!(repairs[1]);
                family.insert(v, (repairs[0], ranks[0], k, h));
            }
            if repairs != [true, true] || k * best.1 < best.0 * h {
                continue;
            }
            if k * best.1 > best.0 * h {
                (best, winners) = ((k, h), Vec::new());
            }
            winners.push(v);
        }
    }
    assert!(census.is_empty());
    assert_eq!(types, [[3408, 80400], [1776, 110976]]);
    let (k, h) = best;
    assert_eq!(k * 2065, 9812 * 441 * h);
    assert_eq!((704 * 441 * h - 84 * k) * 885, 12848 * 9261 * h);
    assert_eq!(winners.len(), 144);
    assert!(winners.contains(&f));
    assert!(winners.iter().all(|v| v.map(|x| dot(&x, &x)) == [8, 16, 8]));

    check_winning_family(winners, &family, best);
}

fn check_winning_family(mut winners: Vec<Probe>, family: &RepairFamily, (k, h): (i128, i128)) {
    // The (x, y, x) family: every member scores the optimum; per outer root
    // x, six of eight middles repair three, and those are the winners.
    assert_eq!(family.len(), 192);
    assert!(family.values().all(|&(_, _, fk, fh)| fk * h == k * fh));
    let repaired: Vec<Probe> = family.iter().filter(|e| e.1.0).map(|e| *e.0).collect();
    winners.sort_unstable();
    assert_eq!(repaired, winners);
    let mut per_root = std::collections::BTreeMap::new();
    for (v, &(three, ..)) in family {
        per_root.entry(v[0]).or_insert([0, 0])[usize::from(three)] += 1;
    }
    assert_eq!(per_root.len(), 24);
    assert!(per_root.values().all(|&n| n == [2, 6]));
    // Equally quiet twins: the same h and k, but the second probe's four
    // ternary classes span only two of the four missing directions.
    let x = [0, -2, 0, 0, -2, 0, 0, 0];
    let [winner, loser] = [-2, 2].map(|s| [x, [2, -2, 0, 0, 0, s, 0, s], x]);
    let [minus, plus] = [winner, loser].map(|v| family[&v]);
    assert_eq!((minus.2, minus.3), (plus.2, plus.3));
    assert_eq!((minus.1, plus.1), (4, 2));

    // Missing the other sign, or spending its slot on an equally quiet probe,
    // leaves the winning representative without its required counterpart.
    let signed = [winner, opposite(winner)].map(wilson_in_golay);
    assert!(remove_orbit(&mut HashSet::from(signed), winner));
    assert!(!remove_orbit(&mut HashSet::from([signed[0]]), winner));
    let replacement = wilson_in_golay(loser);
    assert_ne!(replacement, signed[1]);
    assert!(!remove_orbit(
        &mut HashSet::from([signed[0], replacement]),
        winner
    ));
}
