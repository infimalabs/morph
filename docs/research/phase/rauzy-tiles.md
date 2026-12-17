# A plane tile that splits by a joining rule

On the hexagonal lattice ℤ[ω], multiplying by θ = 1 + 2ω splits the plane into a grid three times finer. Each new cell has a third of the old area, all three pieces are congruent, and the new grid is turned against the old one by 30°. The [θ-adic tower](../../math/ladder/lattice.md) is built from that step. It has a whole number of pieces because |θ|² = 3 is a whole number. The split is exact for cosets, not for hexagons: an old hexagon holds one new hexagon whole and a third of six more, since [nested lattices do not nest their cells](../../proofs/rulers.md#two-grids-on-the-hexagonal-plane).

The plastic and supergolden numbers give a self-similar split of a plane tile whose ratio is not a whole number. The tile is the classical Rauzy tile of a substitution. It splits into a shrunken, turned copy of itself and one smaller piece, and the two area shares are a joining rule:

$$1=\rho^{-1}+\rho^{-5},\qquad 1=\psi^{-1}+\psi^{-3}.$$

Neither split is new. The plastic one is the split of the classical Hokkaido tile, and both follow from the [greedy expansion of one](#the-split-is-the-greedy-expansion-of-one) in the base.

## Two substitutions

| | plastic | supergolden |
| --- | --- | --- |
| substitution | a→b, b→c, c→ab | a→ab, b→c, c→a |
| law of the incidence matrix | x³ − x − 1 | x³ − x² − 1 |
| real root λ | ρ = 1.3247179572 | ψ = 1.4655712319 |
| complex root β | −0.6623589786 + 0.5622795121i | −0.2327856159 + 0.7925519925i |
| turn per level, arg β | 139.67° | 106.37° |
| area per level, \|β\|² = 1/λ | 0.7548776662 | 0.6823278038 |

The incidence matrix M counts letter i in the image of letter j. Both matrices have determinant 1, and both laws are irreducible with one root above 1 and a complex pair inside the unit circle. Each substitution is therefore a unit Pisot irreducible substitution. Since ρ|β|² = 1, the pair has modulus ρ^(−1/2), as on the [morphic-numbers page](morphic-numbers.md#do-complex-numbers-add-new-morphic-scales). The inverses enter through the inflation 1/β. It is a root of the reversed law: x³ + x² − 1 for plastic and x³ + x − 1 for supergolden. In the family x³ + ax² + bx − 1 of [DIAL.UNIFY](../../atlas/dial.md#dialunify--one-law-two-coefficients), plastic is (a, b) = (0, −1) and supergolden is (−1, 0), and reversal gives (1, 0) and (0, 1) respectively. The modulus of plastic's inflation, √ρ = 1.1509639253, is the smallest modulus of a complex Pisot number, the bound attributed to Chamfy on the morphic-numbers page.

## The tile and its set equation

Take a periodic point u of the substitution: σ³ fixes the plastic word that starts with a, and σ fixes the supergolden one. Each prefix u₀…u_{k−1} has a count vector in ℤ³. Choose a row vector w with wM = βw, and send a count vector x to the complex number z(x) = w·x, so that z(Mx) = βz(x). The tile T is the closure of the points z(prefix), and the subtile T(i) uses only the prefixes followed by the letter i. Every prefix of σ(v) is σ(v₀…v_{j−1}) followed by a proper prefix p of σ(v_j), so its point is β·z(v₀…v_{j−1}) + z(p). In the limit this is the set equation

$$T(i)=\bigcup_{\sigma(j)=p\,i\,s}\bigl(\beta\,T(j)+z(p)\bigr).$$

The equation is Theorem 5.2.6 (Sirvent and Wang) in [Berthé, Siegel and Thuswaldner, *Substitutions, Rauzy fractals and tilings*](https://www.irif.fr/~berthe/Articles/Chapter5.pdf). Its proof also shows that the pieces on the right overlap only in sets of zero area.

**Grow a cloud without moving its old points.** For plastic let $B=T(b)$. Then $T(a)=\beta T(c)$, $T(c)=\beta B$, so $B=\beta^3B\cup(1+\beta^2 B)$. The experimental [`rauzy::Cover`](../../../src/experimental/rauzy.rs) splits a largest cell of $B$. Its mark follows its itinerary into one child; the other gets a mark with itinerary $011011\ldots$. Using the image of zero instead can place different addresses together. Each child appends one bit. Areas are stored by exponent; the shares $\rho^{-3},\rho^{-2}$ are fixed. No shell threshold or other move is needed. This chooses lineage in a fixed plane, not a Coxeter rank or a unique boundary itinerary.

**Which cell next?** With fixed shares, largest first [minimizes the sum of squared areas at every split count](../../../tests/split_priority.rs). Splitting into $L,R$ saves $2LR$. Varying shares can hide a larger gain behind a smaller one. This objective says nothing about mark spacing.

In the [planar return chart](salem/exchange.md#a-cut-the-plastic-pair-turn-does-copy), letters $(a,b,c)$ are indices $(0,1,2)$ in `pieces()` and tiles $(R_1,R_2,R_3)$ on the page. Choose $\alpha=\beta$ with positive imaginary part and the prefix of $a$ at $1$: the map on each letter is the identity ($u=1$, all offsets zero), with $1,\beta$ represented by $q_1,q_2$ in the real plane. The replay `planar_pieces_induce_both_rauzy_cover_children` compares every labelled affine map exactly, including the two return branches on $R_2$. The graph-directed set operator contracts the maximum of the three Hausdorff distances by at most $|\beta|<1$, so its nonempty compact tile triple is unique. Thus `Cover` marks $R_2$, not the whole union; the opposite root conjugates the entire picture.

**Area in two units.** In lattice units the whole tile has area one. The translates [cover the plane](salem/plastic/incidence.md), and distinct translated pieces [overlap only in zero area](salem/plastic/exterior.md). The [lift vectors in the torus chart](salem/exchange.md#a-cut-the-plastic-pair-turn-does-copy) give the lattice basis $q_1-q_3=e_1$, $q_2-q_3=e_2$, so a fundamental parallelogram has area one. In the complex chart of `Cover`, where the prefix of $a$ sits at $1$, the same lattice is spanned by $1-\beta^2$ and $\beta-\beta^2$. Their parallelogram has Euclidean area $\rho^4\operatorname{Im}\beta$, with $\operatorname{Im}\beta=\sqrt{\rho^{-1}-\rho^2/4}=0.562280$. So $T$ has Euclidean area $\rho^4\operatorname{Im}\beta=1.731594$, and $B$, which holds $\rho^{-3}$ of it, has $\rho\operatorname{Im}\beta=0.744862$. The test `closest_pair_at_every_count` takes this area of $B$ as its volume.

`cargo test --features experimental --lib rauzy::tests -- --nocapture` checks ancestry and measures the closest pair at every count from 2 through 96 against `cover::plastic` in the cube and `layered::cover_ball` in the ball. Each distance is Euclidean and divided by $(\mathrm{volume}/N)^{1/D}$ in its own dimension: this compares spacing, not coverage of the same region.

## Where the split comes from

Each letter's image has exactly one position with an empty prefix p. Those pieces together are βT(a) ∪ βT(b) ∪ βT(c) = βT. Every letter after the first in an image adds one more piece. Plastic has one such letter, the b in c→ab, and supergolden has one, the b in a→ab:

$$T_\rho=\beta T_\rho\cup\bigl(\beta T_\rho(c)+z(a)\bigr),\qquad T_\psi=\beta T_\psi\cup\bigl(\beta T_\psi(a)+z(a)\bigr).$$

To read areas from this, the subtiles must also be disjoint in area. Theorem 5.2.10 (Arnoux and Ito) in the same chapter guarantees it under the *strong coincidence condition*: for each pair of letters, some power σᵏ puts a common letter in both images after prefixes with equal letter counts. An exact search finds this at depths 13, 14 and 12 for the plastic pairs ab, ac and bc, and at 2, 1 and 2 for supergolden. Taking areas in the set equation then gives area(T(i)) = |β|² Σⱼ M_ij area(T(j)). So the area vector is the Perron–Frobenius eigenvector of M, the vector of letter frequencies. The extra piece's share of T is its subtile's share divided by λ:

- plastic: the c-subtile holds ρ − 1 = ρ⁻⁴ of the area, so the extra piece holds ρ⁻⁵ and 1 = ρ⁻¹ + ρ⁻⁵;
- supergolden: the a-subtile holds ψ − 1 = ψ⁻² of the area, so the extra piece holds ψ⁻³ and 1 = ψ⁻¹ + ψ⁻³.

## The split is the greedy expansion of one

With one extra piece, the shares are forced. Taking areas in T = βT ∪ (βT(j) + z(p)) gives area(T) = |β|² area(T) + |β|² area(T(j)). Since |β|²λ = 1, the extra piece holds 1 − λ⁻¹ of T and its subtile holds λ − 1, whatever the substitution. The eigenvector computation above only confirms that the extra letter's frequency is λ − 1.

The share 1 − λ⁻¹ is a single power λ⁻ᵏ exactly when λᵏ − λᵏ⁻¹ − 1 = 0. Equivalently, the greedy expansion of 1 in base λ is 1 0…0 1 with k digits: the first digit is ⌊λ⌋, and each later digit is the whole part of λ times the remaining fraction. The example finds .10001 for ρ and .101 for ψ, and checks each exactly: x⁵ − x⁴ − 1 is divisible by x³ − x − 1, and x³ − x² − 1 is the supergolden law itself. Golden's .11 gives the interval split 1 = φ⁻¹ + φ⁻² of the two-letter Fibonacci substitution a→ab, b→a, which is not computed here. Supergolden's substitution is the one read off its own expansion. For digits t₁t₂t₃, each letter i < 3 goes to tᵢ copies of a followed by the next letter, and the last letter goes to t₃ copies of a. The digits 101 give a→ab, b→c, c→a.

Which k leave a plane tile? A plane of contraction needs a cubic law with a complex pair. Reversing x^k − x^{k−1} − 1 gives −(x^k + x − 1). The substitution x → −x turns that into a multiple of x^k + x + 1 for odd k and of x^k − x − 1 for even k. By Selmer's theorem (Theorem 2 in [Koley and Reddy's survey of trinomials](https://arxiv.org/abs/2012.07568)), x^k − x − 1 is always irreducible. x^k + x + 1 is irreducible unless k ≡ 2 (mod 3), and then it is x² + x + 1 times 1 or an irreducible factor. So x^k − x^{k−1} − 1 is irreducible unless k ≡ 5 (mod 6). In that case it is x² − x + 1 times an irreducible factor of degree k − 2. A cubic law therefore comes only from k = 3, supergolden itself, and k = 5, plastic through the sixth-turn factor in [x⁵ − x⁴ − 1 = (x³ − x − 1)(x² − x + 1)](../../math/ladder/star.md#plastics-quintic-adds-only-a-sixth-turn). Plastic's own law in lag form, 1 = ρ⁻² + ρ⁻³ (the lengths 2 and 3 of the [counting rule](building-blocks.md)), is the expansion .011, which is not greedy.

## Which lag laws give a tile

A Rauzy tile needs a Pisot base: one root above 1 and every other root of its irreducible law inside the unit circle. The root λ_k of x^k − x^{k−1} − 1 lies above 1 and decreases as k grows, because λ^{k−1}(λ − 1) = 1 and for fixed λ > 1 the left side grows with k. At k = 5 the root is ρ. For k ≥ 6 it is below ρ, because ρ⁵(ρ − 1) = ρ · ρ⁴(ρ − 1) = ρ > 1. Siegel proved that ρ is the smallest Pisot number ([*Algebraic integers whose conjugates lie in the unit circle*](https://doi.org/10.1215/S0012-7094-44-01152-X), 1944), so no k ≥ 6 gives a Pisot base. The four laws that remain all do:

| k | greedy expansion of 1 | base | real dimensions of contraction |
| --- | --- | --- | --- |
| 2 | .11 | golden φ = 1.6180339887 | 1 |
| 3 | .101 | supergolden ψ = 1.4655712319 | 2 |
| 4 | .1001 | 1.3802775691, root of x⁴ − x³ − 1 | 3 |
| 5 | .10001 | plastic ρ = 1.3247179572 | 2 |

The k = 4 base is the second-smallest Pisot number, also identified in Siegel's paper. Each tile contracts in one dimension fewer than the degree of its irreducible law. The drop from 3 to 2 at k = 5 is the sixth-turn factor x² − x + 1: its roots lie on the unit circle, neither growing nor shrinking, and the plastic law sheds them. The example checks the classification a second way. For k = 2 to 12 it removes x² − x + 1 exactly when k ≡ 5 (mod 6), finds every root of what is left, and counts the roots above, on and below the unit circle. Exactly k = 2 to 5 have one root above. From k = 6 to 11 three roots lie above, and at k = 12 five do.

The lag laws therefore give a path of four Pisot bases from golden to plastic. The [six-step clock of HARM.READ](../../atlas/harm.md#harmread--a-reading-that-cannot-tell-a-turn-from-its-mirror-image) appears only at the last step, as the factor that x⁵ − x⁴ − 1 holds beside plastic's law. This reaches the clock's law. [Switching its discrepancy to golden](../../proofs/joining.md#what-can-rotate-with-the-six-step-clock) instead changes the feedback on one window.

Three of the four bases are also ceilings of the unweighted three-arm trees of the [star ladder](../../math/ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics). Golden is the ceiling for short arms (2, 2), supergolden for (1, 3) and plastic for (1, 2). The k = 4 base is not. It is no tree's stretch, because it has nonreal conjugates off the unit circle. It is no limit of tree stretches either, because it falls between Hoffman's first two growing limit points, plastic and supergolden ([below golden the one-node ceilings are the only tree limits](../../math/ladder/trees.md#which-ceilings-lie-below-golden)).

## The Hokkaido tile

The plastic split is classical. Akiyama and Sadahiro, [*A self-similar tiling generated by the minimal Pisot number*](https://dml.cz/handle/10338.dmlcz/120535) (1998), study the tile of base-ρ numeration. With α the complex root of x³ − x − 1, the tile H is the set of sums Σ εₖαᵏ with digits 0 and 1 in which every 1 is followed by at least four 0s. Grouping by the first digit gives H = αH ∪ (1 + α⁵H): two copies of H with disjoint interiors and area shares ρ⁻¹ and ρ⁻⁵, the [Hokkaido tile](https://mathworld.wolfram.com/HokkaidoFractal.html). The paper notes that d(1, ρ) = .10001 gives two ways to carry, 1 = .011 and 1 = .10001. These are the two [partitions of one](../identities/numbers.md#the-rule-has-an-adding-half-and-a-subtracting-half) that the ladder's [gap proof](../../math/ladder/star.md#plastics-quintic-adds-only-a-sixth-turn) finds as the only trinomial multiples of plastic's law. The paper also proves that the boundary of H has Hausdorff dimension about 1.10026. The digit rule belongs to the five-letter substitution a→ab, b→c, c→d, d→e, e→a with the reducible law x⁵ − x⁴ − 1. Ei, Ito and Rao treat the tiles of such [reducible Pisot substitutions](https://doi.org/10.5802/aif.2241).

The three-letter tile on this page shares the split but is a different set. In H both pieces are copies of H; in T_ρ the extra piece is a copy of the subtile T(c). Mercat, [*Rauzy fractal of the smallest substitution associated with the smallest Pisot number*](https://doi.org/10.1080/10586458.2018.1446063) (2020), shows that the Rauzy fractal of 1→2, 2→3, 3→12, the substitution used here, is a countable union of Hokkaido tiles together with a fractal of dimension below 2.

## One plastic dial: dust, interval, tile

Let $K_c$ be the attractor of $z\mapsto c^a z,\ z\mapsto1+c^b z$, for $0<|c|<1$. The Hokkaido dial uses $(a,b)=(1,5)$; its control uses $(2,3)$. What stays constant as the dial moves is **the sum of the two formal shares**, not area or Hausdorff dimension.

**Classical dimension theorem, applied to the two carries.** Put $q=1/\rho$. Since $q+q^5=q^2+q^3=1$, the unique similarity exponent is

$$
D=\frac{\log\rho}{\log(1/|c|)},\qquad |c|^D=q.
$$

The share sum is strictly decreasing in the exponent since both ratios lie strictly between zero and one. Covering by all depth-$n$ pieces gives $\dim_H K_c\le D$; the bound is also at most the ambient dimension. Under the open set condition (OSC), $\dim_H K_c=D$: there is a nonempty bounded open set whose two images are disjoint and contained in it. The *closed* pieces may touch. See [Moran (1946)](https://doi.org/10.1017/S0305004100022684) and [Hutchinson (1981), §5](https://doi.org/10.1512/iumj.1981.30.30055).

**Real settings (direct consequence).** For $0<c<1$, the convex hull is $[0,L]$, $L=(1-c^b)^{-1}$, since the endpoints are the two fixed points. Its images are $[0,c^aL]$ and $[1,L]$. For $c<q$ there is a strict gap: $c^a+c^b<1$. Every infinite binary address gives one point by contraction, distinct addresses separate at their first disagreement, and the resulting continuous bijection from binary sequence space is a homeomorphism. This is a Cantor set of dimension $D$. At $q$ the intervals meet at 1 and cover the hull, so by uniqueness the hull *is* the attractor, with OSC and dimension one. Its length is $\rho$ for Hokkaido and $\rho^2$ for the sister. For $q<c<1$ the hull remains invariant, but now an interval of positive length is covered twice: $D>1$ strictly overcounts.

**Complex endpoint.** At $c=\alpha$, the Hokkaido result above gives dimension two, since the tile has interior and $|\alpha|^2=q$. The sister is not thereby identified with Hokkaido. Here is a separate packing argument for its dimension. Write a cylinder map as $z\mapsto c^m z+P(c)$, where $m$ is the sum of the letter lengths and $P$ sums the monomials at the start of letters of length $b$. At fixed $m$, distinct words give distinct $P(\rho)$: reading the letters backwards, $P(\rho)/\rho^m$ is the translation of the reversed word for the maps $q^a z,\ q^b+q^b z$. These are the touching interval split at $q$, scaled by $q^b$; distinct equal-length-in-exponent cylinders have disjoint interiors. Also $0\le P(\rho)<\rho^m/(\rho-1)$. For two such words the nonzero algebraic integer $\Delta=P(\rho)-P'(\rho)$ has nonzero integer norm. Thus their complex translations are at distance at least $\sqrt{\rho-1}\,|\alpha|^m$.

Stop each address the first time its exponent reaches $n$: $n\le m<n+\max(a,b)$. A disk of radius $|\alpha|^n$ meets only a bounded number of these cylinders, independently of $n$: in each of the finitely many exponent layers their translations lie within $(1+\operatorname{diam}K_\alpha)|\alpha|^n$ of its center (the attractor contains zero), and the preceding spacing bounds how many fit there. Give each cylinder its product share $q^m$. The disk has mass at most a constant times $|\alpha|^{2n}$; intermediate radii cost only a constant factor. Hence $K_\alpha$ has positive area by the mass distribution bound. Both dials satisfy OSC there by [Schief's positive-measure criterion](https://www.ams.org/journals/proc/1994-122-01/S0002-9939-1994-1191872-1/). This application does not assert that the sister tiles by translates.

**New replay: same exponent, different separation certificates.** From $q$, go along the positive real axis to $0.760$, turn to angle $\pi/3$ at that radius, follow the ray out to $|\alpha|$, then turn to $\arg\alpha$ there. The exponent rises from one to two on the radial legs and stays constant on the arcs. The real leg beyond $q$ has proved overlap as above. On the ray the following are **sampled radii only**, $r=p/1000$ for even $p$. “Undecided” means the six tested projections did not separate the pieces, not that the pieces intersect.

| $p$ (step 2) | $(1,5)$ | $(2,3)$ |
| --- | --- | --- |
| 760–804 | strictly separated | strictly separated |
| 806–808 | strictly separated | undecided |
| 810–868 | undecided | undecided |

For each separated entry $D$ is the dimension; on undecided entries and untested complex settings the exponent alone gives only an upper bound. To reproduce each certificate, bound $2\operatorname{Re}(e^{ij\pi/3}z)$ above by $h_j$, indices modulo six. Start at $h_j=8$: the radius-$1/(1-r^b)$ disk around zero is invariant and its doubled radius is below 8 on this grid. With $s=(2,1,-1,-2,-1,1)$, update all six bounds simultaneously 64 times by

$$
h'_j=\max(r^a h_{j+a},\ s_j+r^b h_{j+b}).
$$

The two terms bound the two images. The opposite projection gives a lower bound on the second: $s_j-r^b h_{j+b+3}$. Subtract $r^a h_{j+a}$; any strictly positive gap certifies disjoint compact pieces. The replay rounds every scaled upper bound **up** to a multiple of $10^{-8}$ with integer arithmetic. At $p=806$ the largest certified lower gap is $0.04300209$ for $(1,5)$, versus $-0.01863826$ for $(2,3)$. `cargo test --example rauzy_tiles` checks all 55 pairs of verdicts and independently tests both share sums on 96 real and complex settings.

**Prior art and scope.** The [equal-ratio Mandelbrot locus studied by Solomyak](https://doi.org/10.1088/0951-7715/18/5/003) and [Calegari, Koch and Walker's proof of Bandt's conjecture](https://arxiv.org/abs/1410.8542) concern connectedness, not equality in the dimension bound for these unequal ratios. Unequal pairs already have a parameter space: [Espigulé's binary similarity atlas](https://complextrees.com/4D/publication/poster.pdf) allows two independent complex multipliers. The new comparison here is the two plastic power slices, the endpoint packing argument and their finite projection certificates, not a new general dimension theorem or a classification of the whole locus.

## How quickly does a piece forget its parent's type?

Put a mark uniformly by area in a subtile of type $i$ and use the set equation $n$ times. Which type of piece now holds the mark? One use splits $T(b)$ into $\beta T(a)$ and $\beta T(c)+1$, turns $T(a)$ into $\beta T(c)$, and turns $T(c)$ into $\beta T(b)$. The areas of $T(a),T(b),T(c)$ are in the ratio $\rho^{-2}:1:\rho^{-1}$, and a piece $\beta T(j)$ has $\rho^{-1}$ times the area of $T(j)$. So the type of the piece moves by

$$P=\begin{pmatrix}0&0&1\\ \rho^{-3}&0&\rho^{-2}\\ 0&1&0\end{pmatrix},\qquad\text{rows the parent and columns the child, in the order }a,b,c.$$

Each row sums to one because $\rho^{-3}+\rho^{-2}=1$. That is conservation of area at a split, and it is the cover's own two child areas. In general $P=\lambda^{-1}D^{-1}MD$, with $M$ as in the area equation above, so that $M_{ij}$ counts the pieces of type $j$ in $T(i)$, and $D$ the diagonal of areas. This follows the tile's subdivision. It is not the letter count of the substitution read forwards, whose shares are the areas themselves.

**Where the mark settles.** $\pi P=\pi$ for $\pi=(\rho^{-3},1,1)/(2+\rho^{-3})=(0.1770,\,0.4115,\,0.4115)$. The area vector $(0.2451,\,0.4302,\,0.3247)$ says which subtile holds a mark before any split; $\pi$ says which type of small piece holds it after many.

**Two folds remember; the third is the first to forget.** Types $a$ and $c$ have one child each. A mark from $a$ is surely in a $c$ piece after one fold and in a $b$ piece after two. A mark from $c$ is surely in a $b$ piece after one, and in an $a$ or $c$ piece after two. So for one and two folds the type of the piece still tells parent $a$ from parent $c$ with certainty. After three the rows are

| parent | in $a$ | in $b$ | in $c$ |
| --- | --- | --- | --- |
| $a$ | $\rho^{-3}$ | 0 | $\rho^{-2}$ |
| $b$ | $\rho^{-5}$ | $\rho^{-3}$ | $\rho^{-4}$ |
| $c$ | 0 | $\rho^{-2}$ | $\rho^{-3}$ |

and every two rows share a type. Measure two rows by the largest difference in the chance they give to any set of types, half the sum of the absolute differences. It is exactly $\rho^{-2}$ for $a,c$, $\rho^{-3}$ for $a,b$ and $\rho^{-5}$ for $b,c$. The worst case after three folds is $\rho^{-2}=0.5698$.

**The bound.** Let $d_n$ be the worst such distance after $n$ folds. Any two rows of $P^3$ overlap by at least $1-\rho^{-2}$. Run two marks from different parents so that they agree in type as often as their rows allow; where they still differ after $n$ folds, three more make them agree with chance at least $1-\rho^{-2}$. So $d_{n+3}\le\rho^{-2}d_n$, and $d_n$ never grows:

$$d_n\le\rho^{-2\lfloor n/3\rfloor}.$$

For any quantity $g$ read from the type of the depth-$n$ piece under the mark, the means from two parents differ by at most $(\max g-\min g)\,d_n$. The bound is not the rate. The other eigenvalues of $P$ are $\beta/\rho$ and its conjugate, of modulus $\rho^{-3/2}=0.6559$, against the bound's $\rho^{-2/3}=0.8291$ per fold. Exact values: $d_6=0.1655$, $d_{12}=0.0124$, $d_{24}=0.000088$, and $d_n\rho^{3n/2}$ stays between 1.05 and 2.36 for $n\le24$.

**What is not forgotten.** Only the type forgets. The address of the piece, the list of children taken, names every ancestor, so the parent's type can be read from the address at any depth. No area is lost either: at every depth the pieces of a parent have exactly the parent's area. What fades is how much one coarse reading can say about the parent. The fading comes from the split itself; nothing damps it and no second rule is added.

`cargo test --features experimental --lib the_type_under_an_area_mark -- --nocapture` takes a census of [`rauzy::Cover`](../../../src/experimental/rauzy.rs)'s own cells, with exact areas, through 24 folds. As sets $T(c)=\beta B$ and $T(a)=\beta^2B$, so an address lists the type of every piece around its cell. The census equals row $b$ of $P^n$ exactly at every depth, and rows $a$ and $c$ are the same census delayed by two folds and by one.

## Does each tile cover the plane once?

Yes for both. For plastic it is proved in this repository: the lattice translates [cover the plane](salem/plastic/incidence.md), and the [contact certificate](salem/plastic/exterior.md) leaves two different translated pieces only zero-area overlaps. A finite count and two cited results give plastic a second, independent route, and they are the only support here for supergolden. Two words with the same letter counts are a *balanced pair*. Cut the pair at every length where the two prefixes already have equal counts. The factors are *irreducible*, and a one-letter factor $(i,i)$ is a *coincidence*. Applying σ to both words gives a balanced pair again, which factors in turn. The balanced pair algorithm starts from the six pairs $(ij,ji)$ of two different letters and keeps the set of irreducible factors after each step. It *terminates* when that set repeats and every pair in it leads to a coincidence.

| substitution | the set repeats after | irreducible pairs in it | coincidences among them | longest pair |
| --- | --- | --- | --- | --- |
| plastic | 18 steps | 61 | 3 | 16 letters |
| supergolden | 4 steps | 9 | 3 | 5 letters |

Every pair met leads to a coincidence, for both substitutions. Theorem 5.8.8 of the same chapter says that for a unit Pisot irreducible substitution this termination holds exactly when the tiling property of Definition 5.3.15 does: the translated subtiles of the self-replicating multiple tiling overlap only in zero area. The chapter's notes cite Ito and Rao for the last step: that tiling holds exactly when the translates of $T$ by a lattice cover the plane once. The count is finite and exact. The step from it to the tiling is the cited theorem. This is no new theorem about either tile. It replaces an appeal to the general conjecture by a replay for the two tiles used here.

## How fast do the plastic seam's three readings merge?

σ³ fixes three words, one starting with each letter. Each reads the whole number $k$ as the tile point $z$ of its first $k$ letters. Two readings agree at $k$ exactly when the two prefixes have equal letter counts, because $z$ is one-to-one on count vectors when the law is irreducible. So the lengths where two readings agree are the cuts of the pair of words, and the lengths where they differ lie inside the irreducible pairs that are not coincidences.

Each pair of the three words factors into the same 61 irreducible pairs as above. The 58 that are not coincidences reproduce among themselves by an integer matrix. Its exponential growth factor $\lambda$ per $\sigma^3$ lies between $2.272782$ and $2.272783$, below the length growth factor $\rho^3\approx2.324718$. The disagreement share therefore has exponential rate $\lambda/\rho^3$ per three folds, between $2.272782/\rho^3$ and $2.272783/\rho^3$ (about $0.977659$). This describes long-run decay, with exponent $\log(\lambda/\rho^3)/\log(\rho^3)\approx-0.0268$ in the prefix length $N$; it does not bound the ratio between successive finite counts.

| words from | first agreement | share that differ, and up to which length | the same, twelve cubes later |
| --- | --- | --- | --- |
| a and b | 8 | 0.7115 up to 6,923 | 0.5428 up to 172,479,257 |
| b and c | 11 | 0.7059 up to 9,171 | 0.5387 up to 228,486,369 |
| a and c | 14 | 0.7022 up to 12,149 | 0.5347 up to 302,679,996 |

The readings do merge, and under the substitution alone: nothing is added to damp the seam. But the merge is far too slow to give a bulk at any count the library reaches. Two readings still differ at more than half of all lengths up to $10^8$, and the share halves only when the length grows by a factor of about $10^{11}$.

This is a statement about the orbit of the origin, whole numbers read through three words. It is not a statement about area. The [bound on the area of cells that touch the exterior](salem/plastic/exterior.md) samples differently and is a separate result.

## Compared with the θ-grid

| split | pieces of one level | area shares | turn per level | pieces after n levels |
| --- | --- | --- | --- | --- |
| θ on ℤ[ω] | 3 congruent cells | 1/3, 1/3, 1/3 | 30° against the hexagonal grid | 3ⁿ |
| plastic tile | βT and one βT(c) | ρ⁻¹, ρ⁻⁵ | 139.67° | 3, 4, 5, 7, 9, 12, 16, 21, … |
| supergolden tile | βT and one βT(a) | ψ⁻¹, ψ⁻³ | 106.37° | 3, 4, 6, 9, 13, 19, 28, 41, … |

The last column counts the pieces of T after n uses of the set equation, Σⱼ |σⁿ(j)|. These counts follow each number's law: pₙ₊₃ = pₙ₊₁ + pₙ for plastic and pₙ₊₃ = pₙ₊₂ + pₙ for supergolden, so they grow by λ per level instead of by 3. The pieces of one level have different shapes and sizes. A level-n piece of type j has λ⁻ⁿ times the area of T(j).

## What is measured and what is cited

`cargo run --release --locked --offline --example rauzy_tiles` measures, for each substitution:

- 200,000 prefixes of every point in the periodic orbit, three points for plastic and one for supergolden. Each prefix is checked exactly in ℤ³ as σ of a shorter prefix plus a proper prefix of one letter's image, and the projected identity z = βz(shorter) + z(p) holds to within 4 × 10⁻¹¹;
- letter shares against the eigenvector: plastic 0.245125, 0.430155, 0.324720 against 0.245122, 0.430160, 0.324718; supergolden 0.465575, 0.317670, 0.216755 against 0.465571, 0.317672, 0.216757;
- the share of points in the extra piece: 0.245120 against ρ⁻⁵ = 0.245122, and 0.317670 against ψ⁻³ = 0.317672;
- the greedy expansions .10001 and .101, each checked exactly by dividing its digit polynomial by the law;
- the strong coincidence depths above, by exact search to depth 20;
- the turn, |β|² against 1/λ, the inflation modulus, and the piece counts;
- for each lag law with k = 2 to 12, every root by simultaneous iteration, with the counts above, on and below the unit circle, and λ_k against ρ.
- the balanced pair algorithm from the six pairs (ij, ji): the step at which the set of irreducible pairs repeats, its size, its coincidences, and whether every pair reaches one;
- for plastic, bounds on the growth of the pairs that are not coincidences, and for each pair of the three periodic words the share of lengths at which their letter counts differ.

`cargo test --release --locked --offline --example rauzy_tiles` repeats these on 100,000 prefixes. It requires the expansions .10001 and .101, split exponents equal to their lengths within 10⁻⁹, shares within 10⁻³ of the eigenvector, and every coincidence to be found. It also requires Pisot bases exactly at k = 2, 3, 4 and 5, with 1, 2, 3 and 2 roots inside the circle, and λ_k < ρ for k = 6 to 12. It requires the balanced pair table above exactly. For plastic it requires the same 61 pairs from σ, from σ³ and from each pair of periodic words, the growth bounds in integer arithmetic, and the matrix's count of agreeing lengths to equal a direct count on the words through eight cubes.

Cited, not measured: the set equation's zero-area overlaps (Theorem 5.2.6) and the area-disjointness of subtiles under strong coincidence (Theorem 5.2.10). Also cited: Selmer's irreducibility theorem, Siegel's smallest and second-smallest Pisot numbers, Hoffman's limit points of graph spectral radii, the Hokkaido tile's split, carries and boundary dimension, and Mercat's decomposition. The split itself does not need the tiling property, that translates of T by a lattice cover the plane once. For plastic that property is proved in this repository, by [coverage](salem/plastic/incidence.md) and the [contact certificate](salem/plastic/exterior.md). The balanced pair count gives it a second time through two cited results: Theorem 5.8.8, and Ito and Rao's equivalence of the lattice tiling with the self-replicating one. For supergolden the count and those two results are the only support. The Pisot conjecture, that it holds for every unit Pisot irreducible substitution, is not used. Point shares stand in for area shares only through the theorems. The example estimates no area. The plastic tile's area is known exactly from its lattice tiling, [in both units](#the-tile-and-its-set-equation). The supergolden tile's area is not computed here.
