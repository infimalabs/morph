#[test]
fn plastic_unit_gaps_and_all_small_records() {
    let law = [1, 0, -1];
    let s = root(754877666246, D, law);
    let a = -frac(1, 2) * (n(1) + s);
    let b2 = s.inv() - a.sq();
    let b = I(frac(744, 1000).0, frac(746, 1000).1);
    assert!(b2.0 > b.sq().0 && b2.1 < b.sq().1);
    let [x, y, z, w] = [
        n(2) * (s - a),
        n(2) * b,
        n(2) * (s.sq() - a.sq() + b2),
        n(4) * a * b,
    ];
    let d1 = x.sq() + z.sq() - frac(25, 4);
    let d2 = y.sq() + w.sq() - frac(25, 4);
    assert!(d1.above(n(0)) && (d1 * d2).above((x * y + z * w).sq()));
    for p in [2, 3] {
        assert!((0..p).all(|j: i128| (j.pow(3) + j * j - 1) % p != 0));
    }
    let reps: Vec<_> = triples(2)
        .filter(|&v| {
            let val = eval(v, s);
            norm(v, law) == 1 && val.1 >= D && val.0 <= s.inv().1
        })
        .collect();
    assert_eq!(reps, [[0, 1, 1], [1, 0, 0]]);
    let mut r = 17;
    let mut cycle = Vec::new();
    for _ in 0..22 {
        cycle.push(r);
        r = r * 10 % 23;
    }
    assert_eq!(r, 17);
    assert_eq!(
        cycle.iter().copied().collect::<BTreeSet<_>>(),
        (1..23).collect()
    );
    let d = frac(1, 23) * eval([-2, 3, 9], s);
    let mut best = n(2);
    let mut records = Vec::new();
    for g in 1..512 {
        let [u, v] = [n(g) * s, n(g) * s.sq()];
        let [m, k] = [u.nearest(), v.nearest()];
        let dist = (u - n(m)).sq() + (v - n(k)).sq();
        if best.above(dist) {
            best = dist;
            let phase = n(g) * d;
            assert!((phase - n(phase.nearest())).abs().above(frac(1, 46)));
            records.push((g, (-2 * g + 3 * m + 9 * k).rem_euclid(23)));
        } else {
            assert!(dist.above(best), "unresolved comparison at {g}");
        }
    }
    assert_eq!(
        records,
        [
            (1, 10),
            (3, 18),
            (4, 19),
            (5, 6),
            (9, 2),
            (12, 20),
            (16, 16),
            (37, 15),
            (49, 12),
            (65, 5),
            (114, 17),
            (151, 9),
            (200, 21),
            (465, 1)
        ]
    );
    println!("plastic classes by exponent: {cycle:?}; small record classes: {records:?}");
}

/// A basis of a law's ring: each member's coefficients of `1`, `α` and
/// `α²` for the dealt reciprocal `α`, plastic's `s`. Its two turns are the
/// second and the third over the first.
type Basis = [Poly; 3];
const BY_POWERS: Basis = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const ROUNDER: Basis = [[-1, 3, 0], [0, 1, 0], [-1, 1, 1]];
// The two pairs of “When the edge changes the floor”, by their first
// members' norms.
const NORM_37: Basis = [[0, 3, -2], [0, -1, 1], [1, 4, -4]];
const NORM_359: Basis = [[0, 8, -9], [0, 1, -1], [-1, 13, -13]];

/// The list of docs/research/phase/flat/turns.md for `basis`, from entry
/// 0: the gap and its two whole numbers that each power of plastic's rest
/// gives there. The power `x + yρ + zρ²` is the gap `y` with the whole
/// numbers `z` and `x` by powers, and `basis` combines those three.
fn unit_gaps(basis: Basis) -> impl Iterator<Item = Poly> {
    let mut power = [1, 0, 0];
    std::iter::from_fn(move || {
        let [x, y, z] = power;
        power = [z, x + z, y];
        Some(basis.map(|[a, b, c]| a * y + b * z + c * x))
    })
}

/// What the flat page's proof reads for one deal. Each figure is a
/// rational the test holds against outward-rounded brackets.
struct Gaps {
    basis: Basis,
    /// Under the form's lesser eigenvalue and over its greater.
    form: [I; 2],
    /// Over `h`, the first reading's lean across its coefficient of the gap.
    lean: I,
    /// The norm argument's least gap, and over one across the square root
    /// of its least count: the count after the last that holds only the
    /// gaps in `below`.
    unit_from: (i128, I),
    /// Over the norm of such a gap within one spacing at such a count.
    norm: I,
    /// The entries before `nearest` whose whole numbers are the nearest to
    /// their gap's turns; from `nearest` on every entry's are.
    early: &'static [usize],
    nearest: usize,
    /// Widest first score among actual winners: gap, lower millionths.
    winner: Option<[i128; 2]>,
    /// Each wider gap and a pair beating its wrapped length.
    excluded: &'static [(i128, [i128; 2])],
    /// Each gap the norm argument leaves out, from gap 1: the entry that
    /// carries it with its nearest whole numbers, or none where the gap
    /// is farther than one spacing at every count.
    below: &'static [Option<usize>],
    /// The list's gaps that are farther than one spacing at every count.
    never: &'static [i128],
    /// The gap widest at its first appearance among the list's gaps within
    /// one spacing, its two nearest integers and its first spacing in
    /// tenths of a millionth, rounded down.
    widest: Option<[i128; 4]>,
    /// From this entry on dot 1 takes each entry's step without crossing
    /// an edge.
    start: usize,
    /// Over the lengths of the entries at `start` and after it.
    reach: [I; 2],
    /// Under dot 1's distance to each edge.
    clear: I,
    /// Over the closest pair's squared spacings from `start`'s first count
    /// on.
    kept: I,
    /// Two dots under one spacing apart, through the count beside them.
    witnesses: &'static [([i128; 2], i128)],
    /// Whether a witness is dot 0, which alone stays put when a turn is
    /// reversed.
    corner: bool,
    /// For whole steps: over `kept`'s square root, and how many units a
    /// stored step may be off its turn, as a fraction. None where nothing
    /// is claimed for them.
    stored: Option<(I, [i128; 2])>,
}

fn common_plastic_deals() -> [Gaps; 2] {
    [
        Gaps {
            basis: BY_POWERS,
            form: [frac(5373, 10000), frac(10325, 10000)],
            lean: frac(6275, 10000),
            unit_from: (2, frac(1, 2)),
            norm: frac(3324, 1000),
            early: &[5, 7],
            nearest: 8,
            winner: Some([9, 768_153]),
            excluded: &[(2, [1, 2]), (3, [0, 4]), (7, [1, 6]), (28, [8, 24])],
            below: &[Some(5), Some(7)],
            never: &[],
            widest: Some([2, 2, 1, 8_829_221]),
            start: 13,
            reach: [frac(220, 1000), frac(191, 1000)],
            clear: frac(245, 1000),
            kept: frac(820, 1000),
            witnesses: &[([1, 2], 4), ([0, 4], 6), ([1, 6], 13)],
            corner: true,
            stored: Some((frac(9056, 10000), [1, 1])),
        },
        Gaps {
            basis: ROUNDER,
            form: [frac(8093, 10000), frac(10963, 10000)],
            lean: frac(30616, 10000),
            unit_from: (2, frac(1, 2)),
            norm: frac(3162, 1000),
            early: &[5],
            nearest: 6,
            winner: Some([7, 763_580]),
            excluded: &[(2, [1, 2]), (4, [1, 4])],
            below: &[Some(6), Some(5)],
            never: &[],
            widest: Some([2, 1, 1, 9_069_991]),
            start: 11,
            reach: [frac(237, 1000), frac(206, 1000)],
            clear: frac(256, 1000),
            kept: frac(735, 1000),
            witnesses: &[([1, 2], 4), ([1, 4], 9)],
            corner: false,
            stored: Some((frac(8574, 10000), [30, 23])),
        },
    ]
}

fn norm_plastic_deals() -> [Gaps; 2] {
    [
        Gaps {
            basis: NORM_37,
            form: [frac(749, 1000), frac(9374, 10000)],
            lean: frac(41524, 10000),
            unit_from: (3, frac(1, 2)),
            norm: frac(3405, 1000),
            early: &[],
            nearest: 6,
            below: &[Some(6), Some(8)],
            never: &[3],
            widest: Some([4, -1, 6, 8_722_020]),
            winner: None,
            excluded: &[],
            start: 14,
            reach: [frac(1615, 10000), frac(1403, 10000)],
            clear: frac(164, 1000),
            kept: frac(660, 1000),
            witnesses: &[([1, 3], 8), ([1, 8], 18), ([1, 14], 19)],
            corner: false,
            stored: None,
        },
        Gaps {
            basis: NORM_359,
            form: [frac(608, 1000), frac(7564, 10000)],
            lean: frac(11606, 1000),
            unit_from: (6, frac(378, 1000)),
            norm: frac(397, 100),
            early: &[6],
            nearest: 7,
            below: &[Some(6), Some(8), None, Some(11), Some(10)],
            never: &[7, 8],
            widest: Some([6, 1, 9, 9_047_063]),
            winner: None,
            excluded: &[],
            start: 14,
            reach: [frac(1792, 10000), frac(1557, 10000)],
            clear: frac(203, 1000),
            kept: frac(707, 1000),
            witnesses: &[([1, 3], 5), ([1, 5], 15), ([1, 10], 16)],
            corner: false,
            stored: None,
        },
    ]
}

const PLASTIC_TAIL_START: usize = 20;

struct PlasticSteps {
    turns: [I; 2],
    slope: I,
    root: I,
}

impl PlasticSteps {
    fn power(&self, k: usize) -> I {
        (0..k).fold(n(1), |product, _| product * self.root)
    }

    fn lift(&self, gap: i128) -> [i128; 2] {
        self.turns.map(|turn| n(gap) * turn).map(I::nearest)
    }

    fn closest(&self, gap: i128) -> I {
        let [p, r] = self.lift(gap);
        let [u, v] = self.turns;
        n(gap + 1) * ((n(gap) * u - n(p)).sq() + (n(gap) * v - n(r)).sq())
    }

    fn place(&self, dot: i128) -> [I; 2] {
        self.turns.map(|turn| {
            let turned = n(dot) * turn;
            let whole = turned.0.div_euclid(D);
            assert!(dot == 0 || (whole * D < turned.0 && turned.1 < (whole + 1) * D));
            turned - n(whole)
        })
    }

    fn distance(&self, [i, j]: [i128; 2]) -> I {
        let [here, there] = [self.place(i), self.place(j)];
        (there[0] - here[0]).sq() + (there[1] - here[1]).sq()
    }
}

fn assert_plastic_form(deal: &Gaps, s: I, outside: I) -> PlasticSteps {
    // By powers the first reading of the page's `A` is the gap times
    // `(s − β)(s − γ) = 3s² + 2s`, plus `(1 + s)u + v`. Its other two
    // multiply to `s²u² + (1 − s)uv + v²`.
    let across = eval([0, 2, 3], s);
    let mixed = frac(1, 2) * (n(1) - s);
    let form = |a: [I; 2], b: [I; 2]| {
        s.sq() * a[0] * b[0] + mixed * (a[0] * b[1] + a[1] * b[0]) + a[1] * b[1]
    };
    let [[_, y, z], second, third] = deal.basis;
    let [first, second, third] = [deal.basis[0], second, third].map(|member| eval(member, s));
    let over = first.inv();
    let turns = [second * over, third * over];
    // The two differences in this basis are whole combinations of `u`
    // and `v` less each turn's share of the gap's own part in them.
    let [[a, b], [c, d]] = [(deal.basis[1], turns[0]), (deal.basis[2], turns[1])]
        .map(|([_, p, r], turn)| [n(p) - turn * n(y), n(r) - turn * n(z)]);
    // Undoing them, up to one sign for both columns: every figure
    // below is a square or a product of two.
    let size = (a * d - b * c).abs().inv();
    let back = [[d * size, -c * size], [-b * size, a * size]];
    let gram = [
        form(back[0], back[0]),
        form(back[0], back[1]),
        form(back[1], back[1]),
    ];
    let [least, most] = deal.form;
    for (shift, sign) in [(least, n(1)), (most, n(-1))] {
        let [along, beside] = [sign * (gram[0] - shift), sign * (gram[2] - shift)];
        assert!(along.above(n(0)) && (along * beside).above(gram[1].sq()));
    }
    // The first reading's coefficient of the gap, and its other two.
    let slope = across * over;
    let rest = [n(1) + s - slope * n(y), n(1) - slope * n(z)];
    let lean = back.map(|column| rest[0] * column[0] + rest[1] * column[1]);
    assert!((deal.lean.sq() * slope.sq()).above(lean[0].sq() + lean[1].sq()));

    // A gap from `floor` on, within one spacing at `count` dots or
    // more, is a unit above one: its length is at most `root` there.
    // Where whole steps are claimed, also exclude a nonunit within
    // 1.001 spacings, so a stored step cannot bring an unlisted gap
    // inside one spacing.
    let (floor, root) = deal.unit_from;
    let count = deal.below.len() as i128 + 2;
    assert!(floor < count && (root.sq() * n(count)).0 >= D);
    let radii = [(n(1), deal.norm), (outside, n(4))];
    for (radius, ceiling) in &radii[..1 + usize::from(deal.stored.is_some())] {
        let drift = deal.lean * *radius * root;
        let excess = (drift - n(1)).max(n(0)) * frac(1, count);
        assert!(ceiling.above(radius.sq() * (n(1) + excess) * slope * most));
        assert!((slope * (n(floor) - drift)).above(n(1)));
    }
    assert!(n(4).above(deal.norm));
    PlasticSteps {
        turns,
        slope,
        root: s,
    }
}

fn assert_plastic_unit_prefix(deal: &Gaps, steps: &PlasticSteps, small: I) -> Vec<Poly> {
    // The gaps left out, read directly. An entry with a negative gap is
    // that gap with all three signs changed. The first count that
    // holds a gap is its closest in spacings.
    let least = deal.form[0];
    let list: Vec<Poly> = unit_gaps(deal.basis)
        .map(|entry| {
            if entry[0] < 0 {
                entry.map(|part| -part)
            } else {
                entry
            }
        })
        .take(PLASTIC_TAIL_START.max(deal.start + 4))
        .collect();
    for (gap, entry) in (1..).zip(deal.below) {
        match *entry {
            Some(entry) => assert_eq!(list[entry], [gap, steps.lift(gap)[0], steps.lift(gap)[1]]),
            None => assert!(steps.closest(gap).above(n(1))),
        }
    }
    // Which entries carry the nearest whole numbers.
    let used: Vec<usize> = (0..deal.nearest)
        .filter(|&entry| {
            let [gap, p, r] = list[entry];
            gap > 0 && steps.lift(gap) == [p, r]
        })
        .collect();
    assert_eq!(used, deal.early);
    assert!((least * frac(1, 4)).above(steps.power(deal.nearest)));
    assert!(list[deal.nearest..][..3].iter().all(|entry| entry[0] > 0));

    // Which of the list's gaps are within one spacing at their first
    // count. From `start` on all are, since the bound below covers
    // `q_k + 1` and `q_k < q_{k+1}`; before it each is read, by its
    // nearest lift even when another entry repeats the gap with
    // different whole numbers. Those within stay within by a margin.
    assert!(deal.start >= deal.nearest);
    let before: BTreeSet<i128> = list[..deal.start].iter().map(|entry| entry[0]).collect();
    let far: Vec<i128> = (before.into_iter().filter(|&gap| gap > 0))
        .filter(|&gap| {
            let squared = steps.closest(gap);
            let far = squared.above(n(1));
            assert!(far || small.sq().above(squared), "gap {gap}");
            far
        })
        .collect();
    assert_eq!(far, deal.never);
    list
}

fn assert_plastic_tail(deal: &Gaps, steps: &PlasticSteps, list: &[Poly]) -> Vec<i128> {
    let (slope, s) = (steps.slope, steps.root);
    let least = deal.form[0];
    // From `start` on dot 1 takes each entry's step, and the closest
    // pair stays under one spacing.
    let [reach, next] = deal.reach;
    assert!((reach.sq() * least).above(steps.power(deal.start)));
    assert!((next.sq() * least).above(steps.power(deal.start + 1)));
    let [across_it, up_it] = steps.place(1);
    for edge in [across_it, n(1) - across_it, up_it, n(1) - up_it] {
        assert!(edge.above(deal.clear));
    }
    assert!(deal.clear.above(reach));
    let gaps: Vec<i128> = list[deal.start..].iter().map(|entry| entry[0]).collect();
    assert!(gaps[0] > 0 && gaps.windows(2).all(|pair| pair[0] < pair[1]));
    let kept = deal.kept;
    let bound =
        (s.inv() * slope.inv() + (n(1) + deal.lean * next) * steps.power(deal.start)) * least.inv();
    assert!(kept.above(bound) && n(1).above(kept));
    gaps
}

fn assert_plastic_widest(deal: &Gaps, steps: &PlasticSteps, list: &[Poly], small_squared: I) {
    let (least, slope, reach) = (deal.form[0], steps.slope, deal.reach[0]);
    // At first appearance use q_k itself, not the next gap. Its tail
    // and every earlier rival within one spacing fall strictly below
    // the widest.
    if let Some([gap, p, r, low]) = deal.widest {
        assert!(steps.lift(gap) == [p, r] && list.contains(&[gap, p, r]));
        let widest = steps.closest(gap);
        assert!(widest.above(frac(low, 10_000_000).sq()));
        assert!(frac(low + 1, 10_000_000).sq().above(widest));
        let tail =
            (slope.inv() + (n(1) + deal.lean * reach) * steps.power(deal.start)) * least.inv();
        assert!(widest.above(tail));
        for &[rival, ..] in &list[..deal.start] {
            if rival > 0 && rival != gap && !deal.never.contains(&rival) {
                assert!(widest.above(steps.closest(rival)), "gap {rival}");
            }
        }
        assert!(small_squared.above(widest) && widest.above(frac(9, 16)));
    }
}

fn assert_plastic_winner(deal: &Gaps, steps: &PlasticSteps, list: &[Poly]) {
    let (least, slope, reach) = (deal.form[0], steps.slope, deal.reach[0]);
    let turns = steps.turns;
    // Score at q+1 even though dot 1 takes the step only at q+2.
    if let Some([winner, lower]) = deal.winner {
        let won = steps.distance([1, winner + 1]);
        for j in 1..=winner + 1 {
            for i in 0..j {
                if [i, j] != [1, winner + 1] {
                    assert!(steps.distance([i, j]).above(won));
                }
            }
        }
        let end = steps.place(winner + 1);
        for axis in 0..2 {
            assert!(frac(1, 2).above((end[axis] - turns[axis]).abs()));
        }
        if deal.basis == ROUNDER {
            // Gap 8 is shorter wrapped but cut from the origin.
            assert!((n(winner + 2) * won).above(steps.closest(winner + 1)));
        }
        let best = steps.closest(winner);
        assert!(best.above(frac(lower, 1_000_000).sq()));
        assert!(frac(lower + 1, 1_000_000).sq().above(best));
        let later = (slope.inv() + (n(1) + deal.lean * reach) * steps.power(PLASTIC_TAIL_START))
            * least.inv();
        assert!(best.above(later));
        for &[gap, ..] in list {
            if gap > 0 && gap != winner && !best.above(steps.closest(gap)) {
                assert!(steps.closest(gap).above(best));
                assert!(deal.excluded.iter().any(|&(q, _)| q == gap), "gap {gap}");
            }
        }
        for &(gap, pair @ [i, j]) in deal.excluded {
            assert!(i < j && steps.closest(gap).above(best));
            // Once available, this pair beats every pair at the gap.
            assert!(steps.closest(gap).above(n(gap + 1) * steps.distance(pair)));
            if j > gap {
                assert_eq!((gap, j), (3, 4));
                assert!(steps.distance([0, 3]).above(steps.distance([1, 2])));
            }
        }
    }
}

fn assert_plastic_corner(deal: &Gaps, steps: &PlasticSteps, list: &[Poly]) {
    // Only pairs from the origin can change length on reflection.
    // For the two counts that use a corner witness, certify every
    // tie by its common gap and its two uncut shortest steps.
    if deal.corner {
        assert_eq!(deal.basis, BY_POWERS);
        for (reverse, count, gap, starts) in [
            ([true, false], 5, 1, &[1, 3][..]),
            ([false, true], 5, 3, &[0][..]),
            ([true, true], 5, 1, &[0, 1, 3][..]),
            ([true, false], 6, 4, &[1][..]),
            ([false, true], 6, 4, &[1][..]),
            ([true, true], 6, 5, &[0][..]),
        ] {
            assert!(list.iter().any(|entry| entry[0] == gap));
            let [u, v] = wrapped(steps.turns, gap);
            let best = u.sq() + v.sq();
            if gap == 1 {
                assert!((n(count) * best).above(n(1)));
            } else {
                assert!(n(1).above(n(count) * best));
            }
            for j in 1..count {
                for i in 0..j {
                    let [a, b] = [steps.place(i), steps.place(j)];
                    let [x, y] = [0, 1].map(|axis| {
                        if i == 0 && reverse[axis] {
                            n(1) - b[axis]
                        } else {
                            b[axis] - a[axis]
                        }
                    });
                    if j - i == gap && starts.contains(&i) {
                        assert!(frac(1, 2).above(x.abs().max(y.abs())));
                    } else {
                        assert!((x.sq() + y.sq()).above(best));
                    }
                }
            }
        }
    }
}

fn assert_plastic_storage(deal: &Gaps, small: I, outside: I) {
    let (kept, reach) = (deal.kept, deal.reach[0]);
    // Whole steps through 2³² dots. A gap's length and a pair's move by
    // under `2√2·2³²` units of `2⁻⁶⁴` together, and the two cuts to 53
    // bits by under `2√2·2⁻⁵³`. Times the count's square root, at most
    // `2¹⁶`, and with 3 over `2√2`, that is under what one spacing
    // leaves, and far under dot 1's room.
    if let Some((side, [units, per])) = deal.stored {
        let allowance = frac(3 * units, per << 16) + frac(3, 1 << 37);
        assert!(side.sq().above(kept) && frac(6, 100_000).above(allowance));
        assert!(n(1).above(side.max(small) + allowance));
        assert!(outside.above(n(1) + allowance));
        assert!((deal.clear - reach).above(frac(1, 1 << 30)));

        // The direct Lab square has side two. Each endpoint rounds by
        // at most 2⁻²⁵ per axis, even if it rounds onto the edge. Two
        // lengths (witness and rival), √n ≤ 2048, and 2√2 < 3.
        let drawn = allowance + frac(3 * 2048, 1 << 25);
        assert!(frac(1, 4000).above(drawn));
        assert!(n(1).above(side.max(small) + drawn));
        assert!(outside.above(n(1) + drawn));
    }
}

#[test]
fn plastics_closest_gaps_on_the_square_come_from_units() {
    let s = root(754877666246, D, [1, 0, -1]);
    let outside = frac(1001, 1000);
    let small = frac(995, 1000);
    let small_squared = frac(99, 100);
    for deal in common_plastic_deals()
        .into_iter()
        .chain(norm_plastic_deals())
    {
        let steps = assert_plastic_form(&deal, s, outside);
        let list = assert_plastic_unit_prefix(&deal, &steps, small);
        let gaps = assert_plastic_tail(&deal, &steps, &list);
        // Below that, two dots at each count from 4 that stand clear of
        // every edge or at the corner, their squared spacings under .99.
        assert_eq!(
            deal.witnesses.iter().any(|pair| pair.0[0] == 0),
            deal.corner
        );
        assert!(small.sq().above(small_squared));
        assert_plastic_widest(&deal, &steps, &list, small_squared);
        assert_plastic_winner(&deal, &steps, &list);
        let mut from = 4;
        for &([i, j], last) in deal.witnesses {
            assert!(i < j && j < from);
            assert!(small_squared.above(n(last) * steps.distance([i, j])));
            from = last + 1;
        }
        assert_eq!(from, gaps[0] + 2);
        assert_plastic_corner(&deal, &steps, &list);
        assert_plastic_storage(&deal, small, outside);
        let shown: Vec<i128> = gaps.iter().copied().take(3).collect();
        println!(
            "entries used: {:?} and from {}; dot 1 takes entry {} on, gaps {shown:?}",
            deal.early, deal.nearest, deal.start
        );
    }
}
