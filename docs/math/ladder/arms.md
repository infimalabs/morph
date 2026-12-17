# How does a tree's stretch law depend on its arm lengths?

**Only through exponents.** The law of a finite tree is one determinant on its leaves and branch points. The path lengths between those nodes appear as powers of one variable and nowhere else. So an arm can grow without the determinant growing. A leaf sent to infinity drops out of it and leaves one factor $1/(1-x)$ in the law. A ceiling is the same tree with leaves at infinity: the same stretch, from a rescaled law.

Throughout, a tree has $n$ nodes, adjacency matrix $A$ and degree matrix $D$, and $d(i,j)$ counts the edges between two nodes. Its stretch law $P$ is the Coxeter polynomial, which for a tree is the adjacency law lifted by $\mu=u+1/u$ (A'Campo): $P(u^2)=u^n\chi_A(u+1/u)=\det((1+u^2)I-uA)$. Write $x=u^2$.

## What inverts the matrix of distances?

**The matrix $Q=I-uA+u^2(D-I)$, up to one factor.** With $E=(u^{d(i,j)})$,

$$E\,Q=(1-u^2)\,I.$$

This is [Bapat, Lal and Pati's](https://www.isid.ac.in/~rbb/distfinal.pdf) inverse of the exponential distance matrix of a tree. Proof: the entry at $(i,j)$ is $u^{d(i,j)}\bigl(1+u^2(\deg j-1)\bigr)-u\sum_{k\sim j}u^{d(i,k)}$. For $i\ne j$ one neighbor of $j$ lies toward $i$, at distance $d(i,j)-1$, and the other $\deg j-1$ lie one step beyond. The sum is then $u^{d(i,j)-1}+(\deg j-1)u^{d(i,j)+1}$ and the entry vanishes. For $i=j$ every neighbor is at distance 1 and the entry is $1+u^2(\deg j-1)-u^2\deg j=1-u^2$. The proof uses only that paths in a tree are unique.

$Q$ is the matrix of [Bass's determinant](../identities/trees.md#tell-a-finite-tree-from-its-class-matrix), and $\det Q=1-u^2$ on every finite tree.

## Which nodes does the law see?

**Leaves and branch points, each with charge $\deg-2$.** The lifted law differs from $Q$ by a diagonal: $(1+u^2)I-uA=Q-u^2C$ with $C=D-2I$. So

$$P(x)=\det Q\,\det\bigl(I-u^2Q^{-1}C\bigr)=(1-x)\det\Bigl(I-\frac{x}{1-x}\,E\,C\Bigr).$$

A node of degree two has charge 0, so its column of $EC$ vanishes and the determinant is the one on the set $S$ of other nodes:

$$P(x)=(1-x)\det\Bigl(I_S-\frac{x}{1-x}\,E_SC_S\Bigr).$$

A leaf carries $-1$ and a node of degree $k\ge3$ carries $k-2$. The charges sum to $2(n-1)-2n=-2$ on every tree. Nodes of degree two enter only through the distances they lengthen, as exponents of $u$.

**At length zero the endpoints merge.** Their distances to every other point coincide, hence their columns of $E$ coincide. Expand $\det(I-tEC)$ in principal minors of $E$, each weighted by the product of its chosen charges and $(-t)$ to the size of the minor. A minor containing both endpoints vanishes. The terms choosing just one have identical minors and add with charge $c_i+c_j$. This is exactly the contracted tree: its merged degree is $d_i+d_j-2$, including degree zero when a single edge contracts to a point.

[`star::LengthLaw::from_edges`](../../../src/experimental/star/lengths.rs) takes whole edge lengths (zero allowed) or `Length::Infinite`. Its coefficients are in ascending $x$, and `infinite_factors` is the exponent of the **separate** denominator $(1-x)$. No intermediate degree-two vertices need to be stored. At a junction use the library's `Reading` pivot: in the lifted determinant the diagonal is $1+x$ and each edge contributes $x$ times the reciprocal child pivot. If $N,D$ are a subtree's determinant and its root-deleted minor, inserting $k$ degree-two nodes gives $N_k=N+(x+\cdots+x^k)(N-D)$ and $D_k=N_{k-1}$. This follows from the path recurrence $N_{k+1}=(1+x)N_k-xN_{k-1}$ with $N_{-1}=D$. At fixed $0<x<1$, multiplying the pair by $1-x$ gives the limit $(N-xD,N-xD)$, even on an internal edge. On this branch $y=x+2+1/x$ and the two roots of $L^2-yL+y$ are $1+x$ and $1+1/x$; the growing-arm limit uses the former, not a choice at $x=1$. Replay `cargo test --features experimental --lib length_law`.

A path has two leaves at distance $n-1$ and no other charge. With $t=x/(1-x)$ its law is $(1-x)\bigl((1+t)^2-t^2x^{n-1}\bigr)=(1-x^{n+1})/(1-x)$.

Replay `cargo test --locked --offline --features experimental --lib leaves_and_branch_points`. On each of the 95 trees through nine nodes it checks three identities as polynomials in $u$: $EQ=(1-u^2)I$ entry by entry; $\det((1+u^2)I-uA)$ against [`Cartan::coxeter_law`](../../../src/experimental/cartan.rs) at $u^2$; and the reduced determinant cleared of its denominators, $\det((1-u^2)I_S-u^2E_SC_S)=(1-u^2)^{\lvert S\rvert-1}P(u^2)$.

### Which lengths does a clock count?

Let $q_i=\deg(i)-2$ on the charged sites $S$. A tour $(i_1,\ldots,i_k,i_{k+1}=i_1)$ has $k\ge1$ ordered stops, repetitions allowed, and total distance $2h=\sum_j d(i_j,i_{j+1})$. That distance is even: each edge separates the tree into two parts, and the tour crosses that cut equally often in each direction. The signed sum is

$$-\log P(x)=-\log(1-x)+\sum_{k\ge1}\frac1k\left(\frac{x}{1-x}\right)^k
 \sum_{i_1,\ldots,i_k\in S} x^h\prod_{j=1}^k q_{i_j}.$$

Indeed $-\log\det(I-B)=\sum_{k\ge1}\operatorname{tr}(B^k)/k$ formally for $B=xE_SC_S/(1-x)$: differentiate in a scalar multiplier of $B$, expand the inverse geometrically, then integrate from zero to one coefficient by coefficient. Matrix multiplication gives the ordered tours, including a stop that returns to itself at distance zero. Only $k\le m$ enters the coefficient of $x^m$. A tour contributes $\prod q_{i_j}\binom{m-h-1}{k-1}/k$ when $m\ge k+h$, otherwise zero. These are signed coefficients, not numbers of ordinary walks.

**After grouping by power, the radius of absolute convergence is exactly the reciprocal stretch.** Write $P(x)=\prod_j(1-\lambda_j x)$. Then $m[x^m](-\log P)=\sum_j\lambda_j^m$. The lift $u+1/u=\mu$ takes $|\mu|\le2$ to unit-modulus roots; for $|\mu|>2$ it gives reciprocal positive $x=u^2$. Thus on a tree with stretch $\Lambda>1$, the leading $\lambda$ is positive and all smaller moduli are strictly smaller. The coefficient grows as $s\Lambda^m/m$, where $s$ is the multiplicity of $\Lambda$. Absolute convergence holds precisely for $|x|<1/\Lambda$; the positive boundary diverges, while a nonpositive-real-axis restriction is not needed: at any other point on the boundary the leading harmonic series converges conditionally by oscillation. This is **not** a claim of absolute convergence after replacing the charge products by absolute values or before grouping by power.

**One extra edge has two opposite effects.** Subdivide an arm ending in a leaf (negative charge): this is isomorphic to adding one leaf at its tip and strictly raises the adjacency radius by Perron monotonicity. Subdivide a path between two positive charges with only degree-two nodes inside: [Hoffman and Smith's subdivision theorem](https://arxiv.org/html/1212.1607v1#S0.Thmtheorem1) strictly lowers the radius except on the affine double fork (two trivalent ends with two leaves each), where it stays two. For radii above two the stretch increases strictly with radius; below or at two there is no growing stretch. These statements are for integer subdivisions, not derivatives with respect to real lengths.

**The clock forgets the arrangement.** The first collision is at eight vertices: a hub with arms $(1,1,1,1,3)$ and two adjacent degree-four hubs each bearing three leaves. Both have matching counts $1,7,9$ and no three disjoint edges, hence the same adjacency law $\mu^8-7\mu^6+9\mu^4$, the same lifted law and the same signed tour sums at every power. Their degree sequences differ. `cargo test --test charged_tours` reconstructs the lifted law from tours for every unlabeled tree through eight vertices, compares it with independent matching counts, excludes earlier collisions, and checks opposite subdivision directions using integer Perron bounds.

## What is the law of one hub?

**The arm laws times one sum over the arms.** Let a hub have $d$ arms, arm $i$ a path of $a_i$ further nodes. Leaf $i$ is at distance $a_i$ from the hub and $a_i+a_j$ from leaf $j$. With $w_i=u^{a_i}$ the leaf block of $E$ is therefore $ww^T+\operatorname{diag}(1-w_i^2)$, a diagonal plus rank one, and the determinant lemma gives

$$P(x)=\prod_i[a_i+1]\;F(x),\qquad F(x)=1-(d-1)x+x(1-x)\sum_i\frac{x^{a_i}}{1-x^{a_i+1}},$$

with $[k]=1+x+\dots+x^{k-1}$, the law of a path of $k-1$ nodes. Each arm enters through $x^{a_i}$ alone.

For three finite arms this is the [Coxeter law of $T(a,b,c)$](star.md#the-law). On $0<x<1$ an arm's term falls to 0 as the arm grows, so a leaf at infinity drops out of the sum. Its bracket does not drop out: $[a_i+1]$ tends to $1/(1-x)$. The *reduced law* in the table leaves that factor out. It is the determinant with the leaf's row and column deleted and the hub's charge kept, and it is not the limit of the law; [the factor between them](#what-does-a-leaf-at-infinity-leave-behind) is derived below. Reduced laws are reversed, because their root in $0<x<1$ is the reciprocal of the stretch. A finite tree's law reads the same both ways.

| Arms | What remains | Reduced law |
| --- | --- | --- |
| $(a,b,c)$ | hub and three leaves | $C_{a,b,c}$, the Coxeter rung |
| $(a,b,\infty)$ | hub and two leaves | $[a+1][b+1]F=\tilde P_{a,b}$, the short-arm law: $(1-x)^2\tilde P_{a,b}=1-2x+x^{a+2}+x^{b+2}-x^{a+b+2}$ |
| $(a,\infty,\infty)$ | hub and one leaf | $[a+1]F=\tilde M_{a+1}$, the $k$-nacci law: $(1-x)\tilde M_{a+1}=1-2x+x^{a+2}$ |
| $d$ arms, all infinite | the hub | $F=1-(d-1)x$, so the stretch is $d-1$ |

Arms $(1,2,\infty)$ give $1-x^2-x^3$, plastic's law reversed. Take the limit at a fixed $0<u<1$, where the entries $u^{d(i,j)}$ decay; at $u=1$ they do not.

Replay `cargo test --locked --offline --features experimental --lib leaf_at_infinity`. The determinant on the remaining nodes equals [`Star::short_law`](../../../src/experimental/star.rs) and `Star::ceiling_law`, reversed, for six pairs of short arms, and $1-(d-1)x$ for $d=3,\dots,8$.

## What does a leaf at infinity leave behind?

**One factor $1/(1-x)$ in the law, and no change in its zeros.** Fix $0<x<1$ and let every distance from a leaf $\ell$ to the other nodes of $S$ grow. In $I_S-\frac{x}{1-x}E_SC_S$ the leaf's diagonal entry is $1+\frac{x}{1-x}=\frac1{1-x}$ at every distance, because $E_{\ell\ell}=1$ and its charge is $-1$. Every other entry of its row and column carries $u^{d(\ell,j)}$ and tends to 0. So the determinant tends to $1/(1-x)$ times the determinant without the leaf. For $m$ leaves receding from the rest of $S$ and from one another,

$$\lim P(x)=\frac{P_\infty(x)}{(1-x)^m},\qquad P_\infty(x)=(1-x)\det\Bigl(I_{S'}-\frac{x}{1-x}E_{S'}C_{S'}\Bigr),$$

where $S'$ is $S$ without those leaves and every charge that stays is unchanged. $P_\infty$ is the reduced law. It is the limit of $(1-x)^mP$, not of $P$. The factor is finite and positive on $0<x<1$, so the limit and $P_\infty$ have the same zeros there, with the same orders. The stretch and the threshold can be read from either; only the values differ.

Clearing denominators moves the factor out of the matrix: $P=(1-x)^{1-\lvert S\rvert}\det\bigl((1-x)I_S-xE_SC_S\bigr)$. In this matrix the leaf's diagonal entry is 1, so the cleared determinant tends to the cleared determinant on $S'$ with no factor. The power in front still counts the $m$ leaves that left.

For arms $(a,b,c)$, keep $a,b$ fixed and lengthen $c$. The [finite Coxeter polynomial](star.md#the-law) satisfies $(1-x)C_{a,b,c}=\tilde P_{a,b}-x^{c+2}P_{a,b}$. So $(1-x)C_{a,b,c}$ agrees with the reduced polynomial below $x^{c+2}$, and $C_{a,b,c}$ begins as the series $\tilde P_{a,b}/(1-x)$. For $(1,2,c)$ the reduced polynomial is $1-x^2-x^3$ and the finite polynomials begin $1+x-x^3-x^4-\cdots$; at $c=6$ the polynomial is Lehmer's. At $x=1/2$, $C_{1,2,c}(1/2)=5/4+11/2^{c+4}$, tending to $5/4$. The reduced value is $5/8$ because the factor $1-x$ is $1/2$. Neither evaluation estimates the spectral radius; in this reciprocal convention the stretch comes from a zero.

The same replay checks this for $c=2,\dots,12$. The cleared determinant on the hub and three leaves agrees with the one on the hub and two leaves below $u^{2c+4}$. The rung and $(1-x)$ times the rung begin as the two series above, and the value at $1/2$ is exact. For two and three receding leaves, $(1-x)^2C_{1,c,c}$ and $(1-x)^3C_{c,c,c}$ begin as the reduced laws $1-x-x^2$ and $1-2x$.

## What does a real arm length mean?

**A value of the same formula. It is not a tree.** For real arms $a_i>0$ put $x=e^{-2s}$ with $s>0$. Then $F=e^{-s}\varphi(s)$ with

$$\varphi(s)=2\cosh s-\sum_i\frac{\sinh a_is}{\sinh(a_i+1)s},$$

and the stretch is $e^{2s}$ at a zero of $\varphi$. Each ratio falls as $s$ grows and rises with its arm. Its logarithmic derivative in $s$ is $a\coth as-(a+1)\coth(a+1)s<0$, because $k\coth ks$ increases with $k$; in $a$ it is $s(\coth as-\coth(a+1)s)>0$. So $\varphi$ increases strictly in $s$ and decreases strictly in every arm. It tends to $\sum_i1/(a_i+1)-(d-2)$ as $s\to0$ and grows without bound as $s\to\infty$. Therefore:

- A hub has exactly one stretch when $\sum_i1/(a_i+1)<d-2$ and none otherwise. This is the [classical Coxeter test](star.md#the-determinant), now for real arms.
- The stretch is analytic and strictly increasing in each arm. It tends to 1 at the threshold, and to the value with that arm at infinity as the arm grows; an infinite arm's ratio is $e^{-s}$.

For arms $(1,2,c)$ the threshold is $1/2+1/3+1/(c+1)=1$, at $c=5$. There is no stretch for $c\le5$, and above it the stretch rises from 1 toward plastic, passing Lehmer's number at $c=6$.

At an integer arm this is the law of a tree. At any other arm no operator is exhibited: the zero is a value of the interpolated determinant on $0<u<1$, not a tree with that stretch. The determinant on $S$ accepts real distances in the same way, but the count and monotonicity of its zeros are proved here for one hub only.

<a id="where-do-a-hubs-bulk-and-skin-sit"></a>

## What changes when one more arm tends to infinity?

**Fix the number of infinite arms to compare stretches within a family.** With three arms and $m=0,1,2,3$ infinite arms, the families are the finite trees, the short-arm laws, the $k$-nacci laws and the single law $1-2x$. To pass from $m$ to $m+1$, fix the other two arms and let one finite arm tend to infinity. By [the section above](#what-does-a-real-arm-length-mean), the stretch increases to that of the resulting tree with one more infinite arm.

For each fixed number of infinite arms, the least stretch occurs at the shortest arms past the threshold $\sum_i1/(a_i+1)<1$, where an infinite arm contributes $0$:

| Arms at infinity | Shortest arms | Triangle | Least stretch |
|---|---|---|---|
| 0 | $(1,2,6)$ | $(2,3,7)$ | Lehmer's number, $1.17628$ |
| 1 | $(1,2,\infty)$ | $(2,3,\infty)$ | plastic, $1.32472$ |
| 2 | $(1,\infty,\infty)$ | $(2,\infty,\infty)$ | golden, $1.61803$ |
| 3 | $(\infty,\infty,\infty)$ | $(\infty,\infty,\infty)$ | $2$ |

*Proof.* The stretch rises in each arm, so a minimum occurs at arms with no admissible shorter tuple. With two infinite arms every remaining finite arm stretches and $(1)$ is shortest. With one infinite arm only $(1,1)$ lies on the threshold, so $(1,2)$ lies below every other admissible pair. With no infinite arms three stars have no admissible shorter tuple: $(1,2,6)$, $(1,3,4)$ and $(2,2,3)$. Each law has one root above 1 and is positive beyond it, so its sign at a rational says on which side the stretch lies. At $6/5$ Lehmer's polynomial is positive and the other two laws are negative. The rationals $6/5$, $27/20$ and $17/10$ separate the four quoted minima. $\blacksquare$

So the rungs $(1,2,c)$ rise to plastic. Plastic is the member $b=2$ of the family $(1,b,\infty)$, which rises to golden. Golden is the member $a=1$ of $(a,\infty,\infty)$, which rises to 2. Classically plastic is the least Pisot number and golden the least limit of Pisot numbers. Here both are read off one hub.

A hub with arms $a_i$ belongs to the [triangle](star.md#the-determinant) with angles $\pi/(a_i+1)$; each infinite arm gives a corner at infinity. The law at unity is the squared volume of the root cell,

$$P(1)=\prod_i(a_i+1)\Bigl(\sum_i\frac1{a_i+1}-(d-2)\Bigr),$$

which for three arms is $pqs/\pi$ times the triangle's angle excess. It is a smooth function of real arms: positive where the rung turns, zero where it locks, negative where it grows. For each fixed number of infinite arms, among the stars that stretch, the least area and least stretch occur at the same arm lengths: the areas are $\pi/42$, $\pi/6$, $\pi/2$ and $\pi$.

When $m$ finite arms all tend to infinity, their polynomials tend pointwise to the [reduced polynomial divided by $(1-x)^m$](#what-does-a-leaf-at-infinity-leave-behind) for $0<x<1$. In the reverse direction, hold the other two arms fixed: shortening the second arm in $(1,\infty,\infty)$ from infinity to 2 lowers the stretch from golden to plastic.

What this does not say:

- **It is not two growth rates at once.** Each stretch is the rate per lap of a different arm configuration.
- **It places no dots.** Covers and the way their points split are a separate matter.
- **It is proved for one hub.** Lengthening a path between branch points can lower the stretch, as [the subdivision comparison above](#which-lengths-does-a-clock-count) shows. This is not the operation of lengthening an arm ending in a leaf.
- **It does not give plastic a handedness.** Plastic's law has a spiral pair of roots and golden's roots are real; [the fold](../pump/unified.md#what-does-a-fold-do-to-the-label-of-a-pair) compares the two as one sign.

Replay `cargo test --locked --offline --features experimental --lib bulk_on_plastic`. It checks the four laws, the separating rationals, the other shortest stars and every arm one step longer with the same number of infinite arms. It also checks that length 20 approaches the next family closely enough for the stated rational bounds, and that $P(1)$ equals `Star::determinant` for whole arms through 7.
