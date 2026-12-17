# Which parts of a ball can move continuously through dimension?

Two fractional dimensions can be combined into a whole by an exact integration rule. A stereographic chart supplies a second example in which the radial density varies continuously. A root system supplies a third in which varying the strength of a reflection changes a differential operator's effective dimension. Each construction says what an observer would measure.

## A ball you can compose

Let $\kappa_d=\pi^{d/2}/\Gamma(1+d/2)$. For integer $n\ge1$, an ordinary Euclidean ball of radius $R$ has volume $\kappa_nR^n$ and boundary area $n\kappa_nR^{n-1}$. For every real $d>0$, the radial measure $d\nu_d(r)=d\kappa_d\,r^{d-1}dr$ on the half-line gives $[0,R]$ mass $\kappa_dR^d$. Angles, distances between directions and oriented tangent planes require additional data. The coefficient extends to an entire function of complex $d$ via reciprocal Gamma. At $d=0$ its value is one, consistent with a single point. Negative and complex parameters need a separate interpretation. [Stillinger, *Axiomatic basis for spaces with noninteger dimension*](https://fhstillinger.github.io/FrankStillingerWebsite/fhspapers/fhspaper91.pdf)

**What glues two pieces together?** Give their radial coordinates $r,t$ the Euclidean rule $r^2+t^2\le1$. Integrating one block at a time gives, for any $a,b>0$,

$$
\int_0^1 \kappa_b(1-r^2)^{b/2}\,a\kappa_a r^{a-1}\,dr
=\frac{a\kappa_a\kappa_b}{2}\,B(a/2,1+b/2)
=\kappa_{a+b}.
$$

For $a=0.7$ and $b=1.8$ this integral gives $3.691528656865\ldots$, the unit-ball coefficient in dimension $2.5$. A third positive block can be grouped either way because the same positive product measure is being integrated over the same inequality. Ordinary multiplication of the two unit-ball volumes would measure a different region in which each block independently fits inside its own ball. [NIST DLMF, Euler’s beta integral](https://dlmf.nist.gov/5.12#E1)

**What fixes the normalization?** The one-dimensional unit ball $[-1,1]$ has length two. Suppose $k(d)R^d$ gives radial mass with $k$ positive and continuous, $k(1)=2$, and the same composition rule for **all positive real** block dimensions. Dividing its integral identity by the one above gives $f(a+b)=f(a)f(b)$ for $f(d)=k(d)/\kappa_d$. Since $f(1/n)^n=f(1)=1$, positivity gives $f(m/n)=1$ for positive integers $m,n$. Continuity then gives $k(d)=\kappa_d$ for every $d>0$.

Integer volumes and even every [two-dimensional step](dimension-dial.md#one-plane-two-missing-coordinates) leave room for $f(d)=1+\sin^2(\pi d)$. Two half-dimensional blocks expose the difference: $f(1/2)^2=4\ne f(1)$.

There is a probabilistic version of the same composition. Let $X,Y$ be independent squared-radius variables with Gamma shapes $a/2,b/2$ and common rate one. Then their sum has shape $(a+b)/2$, and the share $U=X/(X+Y)$ is independently distributed as $\operatorname{Beta}(a/2,b/2)$. The Jacobian of $(X+Y,U)\mapsto(X,Y)$ supplies the factor that makes the joint density separate. Write $m=a/b$ and $p=m/(1+m)$. The mean of $U$ is exactly the seed's split $p$ and its variance is $p(1-p)/(1+(a+b)/2)$. Thus the same mean allocation is compatible with several degrees of variability. Repeated composition yields Dirichlet shares for independent Gamma blocks of common rate. The Gamma model adds a distribution to the seed's deterministic shares. [Lukacs, *A characterization of the gamma distribution*](https://doi.org/10.1214/aoms/1177728549) · [Wesołowski, sum and proportion densities](https://pages.mini.pw.edu.pl/~wesolowskij/publikacje/2002WesCAA.pdf)

### When does a four-way split earn another direction?

Split twice with the same positive shares $a+b=1$. The four masses are $p=(a^2,ab,ab,b^2)$. Choose real displacements $v_i$ from their parent with $\sum p_i v_i=0$ and **fixed** $\sum p_i\|v_i\|^2=R^2>0$. Neither four masses nor a centroid chooses their shape. Give an occupied direction a price $\kappa\ge0$ and minimize $\operatorname{tr}(C^2)+\kappa d$, where $C=\sum p_i v_i v_i^{\mathsf T}$ and $d=\operatorname{rank}C$. This prices directional bias at fixed spread, not [closest-pair separation at fixed individual radii](../../math/golden/fold.md#when-do-four-daughters-pay-for-a-third-direction). Halving $R$ divides the break-even price for the third direction by sixteen here, versus four for the squared-distance objective.

**What reads that cost?** Draw a standard Gaussian vector $g$ in the occupied space. The weighted sum of the squared projections is $Q=\sum p_i(g\cdot v_i)^2$. In principal axes it is $\sum_j\lambda_j g_j^2$, with $\lambda_j$ the positive eigenvalues of $C$. Independent standard normal squares have mean one and variance two, so $\mathbb E Q=R^2$ and $\operatorname{Var} Q=2\operatorname{tr}(C^2)$. At equal eigenvalues $Q=(R^2/d)\chi_d^2$: a Gamma law of **shape $d/2$ and scale $2R^2/d$**. A unit-length probe would instead read the constant $R^2/d$ at this optimum. The Gamma law describes an instrument, not a preference built into space.

**Which ranks can attain the bound?** Four centered children span at most three directions. The positive eigenvalues sum to $R^2$, hence their squares sum to at least $R^4/d$, with equality only when all equal $R^2/d$. To attain it, put $s_i=\sqrt{p_i}$ and choose any $d=1,2,3$ orthonormal columns $U$ perpendicular to $s$ in $\mathbb R^4$. Set $v_i=R\,U_{i,:}/\sqrt{d p_i}$. The centroid vanishes since $s^{\mathsf T}U=0$, and $U^{\mathsf T}U=I$ gives $C=(R^2/d)I$. At $d=3$ the projector $UU^{\mathsf T}=I-ss^{\mathsf T}$ is forced, so

$$v_i\cdot v_j=\frac{R^2}{3}\left(\frac{\delta_{ij}}{p_i}-1\right).$$

The smallest mass must reach farthest. For repeated $2:1$ splits the squared radii in units of $R^2$ are $(5/12,7/6,7/6,8/3)$; repeated $1:1$ splits give $(1,1,1,1)$. Equal radii at this optimum require equal masses.

The three attainable scores are $R^4/d+\kappa d$. Below $\kappa=R^4/6$ rank three wins, between $R^4/6$ and $R^4/2$ rank two wins, and above $R^4/2$ rank one wins; exactly the neighboring two tie at each endpoint. Halving the child cloud's radius cuts both break-even prices by **sixteen**. A fixed price can stop a self-similar split from buying another axis; a price scaled with $R^4$ preserves the choice. This is a static comparison, not a law of motion. Without the radius constraint the cloud could simply shrink. Replay the centered configurations and price ties with `cargo test --locked --offline --example dimension_dial weighted_split`.

## What stereography preserves

The unit sphere $S^n$ is the boundary of the $(n+1)$-ball. Removing its north pole gives a chart with $n$ real coordinates. Writing $r=|x|$, the inverse stereographic chart and its round metric are

$$
F(x)=\frac{(2x,r^2-1)}{1+r^2},\qquad
F^*g=\left(\frac{2}{1+r^2}\right)^2\sum_{j=1}^n dx_j^2.
$$

The factor scales every direction at a point equally, preserving angles. Its $n$th power scales volume. In $n=2$ the area density integrates over the whole chart to $4\pi$. The intrinsic dimension is two on both sides of this chart. [Janson, *Riemannian Geometry: Some Examples*, §6](https://www2.math.uu.se/~svantejs/papers/sjN15.pdf)

The radial calculation survives for every real $d>0$. Put $A_{d-1}=d\kappa_d$ for the unit angular normalization. Then

$$
A_{d-1}\int_0^\infty \left(\frac{2}{1+r^2}\right)^d r^{d-1}\,dr
=2^{d-1}A_{d-1}B(d/2,d/2)
=A_d .
$$

The substitution $u=r^2/(1+r^2)$ turns the normalized density into $\operatorname{Beta}(d/2,d/2)$. In integer dimension, $u$ is the rescaled height $(1+F_{n+1})/2$. Radius inversion $r\mapsto1/r$ exchanges the two hemispheres by $u\mapsto1-u$. In fractional dimension this gives a precise probability law and reflection symmetry on $[0,1]$. Specifying the other angular coordinates would require a chosen space. [NIST DLMF, beta integral](https://dlmf.nist.gov/5.12#E1) · [Gamma duplication formula](https://dlmf.nist.gov/5.5#E5)

For comparison, an actual metric space can have noninteger Hausdorff dimension. Given $D\ge1$, put the metric $\delta(x,y)=|x-y|^{1/D}$ on the real line. A $\delta$-ball of radius $R$ is an ordinary interval of length $2R^D$. The covering definition gives Hausdorff dimension $D$ because each diameter in the new metric is the old diameter to the $1/D$ power. Its topological dimension is still one. For $0<D<1$, take two disjoint end intervals with contraction $2^{-1/D}$ and iterate. The open set condition gives dimension $D$ for the resulting Cantor set. These examples let the choice of distance or retained pieces determine which fractional dimension is observed. [Hutchinson, *Fractals and Self-Similarity*, §§2.6, 5.3](https://maths-people.anu.edu.au/~john/Assets/Research%20Papers/fractals_self-similarity.pdf)

## A root system with a continuously adjustable dimension

The **Dunkl dimension** comes close to the proposed “switchblade root system.” Take a finite root system in $\mathbb R^N$, choose its positive roots $R_+$ and assign nonnegative reflection-invariant multiplicities $k_\alpha$. The measure with density $\prod_{\alpha\in R_+}|\langle\alpha,x\rangle|^{2k_\alpha}$ scales under dilation by $R^\mu$, where $\mu=N+2\sum_{\alpha\in R_+}k_\alpha$. Its ball mass about the origin therefore has exponent $\mu$. The Dunkl Laplacian on a radial function is $f''(r)+(\mu-1)f'(r)/r$. The root directions and the Clifford algebra have ordinary finite rank throughout. The reflection strengths change continuously. [Rösler, *Generalized Hermite Polynomials and the Heat Equation for Dunkl Operators*, §1](https://math.uni-paderborn.de/fileadmin-eim/mathematik/AG_Harmonische_Analysis/Publications_Roesler/heat_paper.pdf) · [De Bie and De Schepper, *Clifford-Gegenbauer polynomials related to the Dunkl Dirac operator*, §2](https://arxiv.org/abs/1003.1512)

At the same exponent $\mu=3$, compare a [weighted $A_2$ plane with a genuine switch to $A_3$](../../math/plastic/reflections.md#can-an-oriented-blade-travel-across-a-switch). Only the latter lets the plane tilt out of its original span.

In rank one, reflection is $x\mapsto-x$, the weight is $|x|^{2k}$, and the first-order operator is $T_kf=f'(x)+k(f(x)-f(-x))/x$ away from zero. On the even function $x^4$, $T_k^2x^4=4(\mu+2)x^2$. Choosing $k=0,1/4,1/2,1$ gives $\mu=1,1.5,2,3$. A probe at the mirror sees changing mass dimension. At any fixed point away from the mirror the density is locally smooth and positive, and sufficiently small balls there have mass asymptotically proportional to radius. This example distinguishes an observed scaling exponent from the number of axes.

**A half-strength mirror in the ordinary ball (proved).** Forget longitude and retain cylindrical radius $h\ge0$ and axial height $z$. Integrating the volume element $h\,dh\,d\theta\,dz$ over longitude leaves $2\pi h\,dh\,dz$. Reflect the meridian across $h=0$: up to a constant the density is $|h|^{2k}$ with $k=1/2$. There is **one mirror in a two-dimensional base**, so $\mu=2+2(1/2)=3$, not the $\mu=2$ of the one-dimensional base at the same strength. This recovers the ball's volume exponent, not a change of topological dimension or a lattice reflection acting on the individual dots.

On the ball of radius $R$, write $s=(4\pi R^3/(3n))^{1/3}$ for one ideal spacing. At fixed $h,z$, one full turn has length $2\pi h$: the derivative with respect to longitude **in turns**, divided by $s$, gives room $2\pi h/s$. Thus a turn shorter than one spacing is precisely the tube $h<a=s/(2\pi)$. Its fraction of the ball's volume is $1-(1-a^2/R^2)^{3/2}$, by integrating $4\pi h\sqrt{R^2-h^2}\,dh$ from $0$ to $a$. Multiplying by $n$ predicts the count for uniform density; the leading term is $\frac{3}{8\pi^2}(4\pi/3)^{2/3}n^{1/3}\simeq0.0987n^{1/3}$. This is not an exact discrete count or a nearest-neighbour distance test.

**Measured on the heptagon two-clock cover.** The [ball longitude replay](../../../src/experimental/bend.rs) counts the sites inside that tube. At 1,024 and 32,768 it also checks every longitude column against the circumference, correcting the finite difference's chord to arc length.

| Dots | Count from uniform volume | Sites with less than one spacing around |
|---:|---:|---:|
| 1,024 | 0.995 | 1 |
| 4,096 | 1.580 | 2 |
| 16,384 | 2.508 | 3 |
| 32,768 | 3.159 | 3 |
| 131,072 | 5.015 | 6 |

Replay: `cargo test --release --features experimental --lib ball_longitude_room`.

**Two mirrors and the split between them (proved).** Give the disk the density $|x|^{2a}|y|^{2b}$ with $a,b\ge0$. In polar coordinates it is $r^{2a+2b}\,|\cos\theta|^{2a}|\sin\theta|^{2b}$, a function of radius times a function of angle. So radius and angle are independent, a centred disk of radius $r$ holds $r^{\mu}$ of the unit disk's mass with $\mu=2+2a+2b$, and $t=\cos^2\theta=x^2/(x^2+y^2)$ has density proportional to $t^{a-1/2}(1-t)^{b-1/2}$: it is $\mathrm{Beta}(a+\tfrac12,b+\tfrac12)$, with mean $(a+\tfrac12)/(1+a+b)$. Moving strength from one mirror to the other at a fixed sum therefore changes no centred mass and moves the mean split in a straight line. The centred masses cannot tell the settings apart and the split can.

This is the same law as the [shadow of a ball of real dimension](../../math/bend-motions.md#can-a-ball-have-a-real-dimension), read on different blocks. Group the axes of a uniform point of a sphere into blocks: the blocks' squared lengths are independent chi-squares over their sum, so they are Dirichlet with half the block sizes as parameters. Keep three axes singly and forget $d-1$ more, and the squared radius is $\mathrm{Beta}(3/2,(d-1)/2)$, the shadow's law. Keep instead the lengths $x,y$ of two blocks of sizes $1+2a$ and $1+2b$ and forget two axes, which leaves a uniform ball of dimension $\mu$: the two lengths have the density above. The shadow moves size into the forgotten block; the mirrors move it between the kept ones. For whole block sizes this is a count of axes, and at $a+b=\tfrac12$ the two ends are the ordinary ball with the turn about one axis forgotten, the half-strength mirror above, taken either way round. For real sizes it continues the parameters, as the shadow does.

**Measure both coordinates of the same fold.** For the fold about one axis,
the two block lengths are nonnegative. Independent fair reflections restore
the full mirror disk without changing centred mass or the squared angular
reading. With $(a,b)=(\tfrac12,0)$, $x$ is the perpendicular block: its
mean split is $2/3$. With the blocks exchanged, $x$ is axial and the mean
is $1/3$. The [two-mirror replay](../../../src/experimental/bend.rs)
reads both folds from the same generated ball at 4,096 and 65,536 dots
and compares their shared centred masses with $r^3$.

Between the ends, and at $a+b=\tfrac14$ where $\mu=2.5$, [`MirrorDisk`](../../../src/experimental/bend/mirrors.rs) places the golden cover's two shares. Choose **To → two-mirror disk** in the Lab and move **Progress**: the centred mass stays fixed while the strength moves between axes. The radius follows the law up to the rounding of one power. The angle is read from a table of 8,192 steps to the quarter turn and is **proved** in the call's text to lie within two steps, $\pi/8192$, of the law's angle, apart from rounding. These readings test that placement, not the law.

When either strength is exactly $\tfrac12$, the angular integral needs no table. For $b=\tfrac12$ the share below $\theta$ is $\sin^{2a+1}\theta$; for $a=\tfrac12$ the share above it is $\cos^{2b+1}\theta$. The placement inverts these powers up to floating-point rounding. Neither half-strength line is on the Lab slider, whose sum is only $\tfrac14$.

**At dimension 2.5 the two constructions disagree.** At half radius the
two-mirror disk admits $2^{-5/2}\approx0.177$, regardless of how the total
mirror strength is split. The projected frame instead gives
$I_{1/4}(3/2,3/4)\approx0.091$. Its density is finite and positive at the
centre, so centred mass grows as the cube of the radius there. The
two-mirror disk uses 2.5 as the exponent of centred mass itself.

The replay compares generated readings at ¼, ½ and ¾ of the radius with
each construction's own law. It also compares equal-total mirror settings
against their different predicted mean splits. These are finite placement
checks, not proofs of the laws.

```sh
cargo test --locked --offline --release --features experimental --lib two_mirrors_keep -- --ignored --nocapture
```

For an oriented orthonormal frame in a real Clifford algebra of signature $(p,q)$, the pseudoscalar is $I=e_1\cdots e_N$ with $N=p+q$ and $I^2=(-1)^{N(N-1)/2+q}$. It records orientation and has integer top grade. Conformal geometric algebra for Euclidean $\mathbb R^n$ uses signature $(n+1,1)$ and represents points by null rays. The two added directions encode the conformal model. If the active subspace itself changes, an oriented nested frame permits the exact update $I_{j+1}=I_j\wedge e_{j+1}$. A weighted sum of adjacent blades can interpolate continuously inside a common ambient algebra, with both grades present between endpoints. A fractional radial exponent, a change of active frame, and a superposition of grades therefore have distinct measurable consequences. [Hestenes, Li and Rockwood, *A Unified Algebraic Framework for Classical Geometry*](https://davidhestenes.net/geocalc/html/UAFCG.html)

### When does a new direction appear?

**The signed volume passes smoothly through zero even when the unit orientation flips.** Take five successive displacements in an oriented orthonormal frame:
$$ (v_1,\ldots,v_5)=(e_1,\ 2e_1,\ e_1+e_2,\ e_2,\ e_1+e_2+h e_3). $$
Steps 1 and 3 span unit area. Adding step 5 gives signed volume $h$. At $h=0$ the area survives but there is no third direction.

For any finite history, keep an orthonormal label $f_j$ for each step in a separate space. Expand $\bigwedge_{j=1}^s(f_j+v_j)$. This blade always has grade $s$. The terms using $k$ displacement factors carry the signed $k$-minors up to the ordering signs. They vary continuously; the largest $k$ present is the rank.

**Squared volumes recover the timing, not the sign.** Encode the history by $F=\sum_{j=1}^s a^j e^{ij\theta}v_j$. Averaging $FF^*$ over a full turn of $\theta$ cancels the cross terms, leaving $K(a)=\sum_j a^{2j}v_jv_j^\mathsf T$. By [Cauchy–Binet](../phase/nested-centres.md#where-the-two-plastic-steps-balance),
$$[z^k]\det(I+zK(a))=\sum_{j_1<\cdots<j_k}a^{2(j_1+\cdots+j_k)}
\|v_{j_1}\wedge\cdots\wedge v_{j_k}\|^2.$$
If step $b_i$ first raises the rank to $i$, every independent tuple has $j_i\ge b_i$. Thus only $(b_1,\ldots,b_k)$ gives the lowest power. Starting with $1$ at $k=0$, successive exponent differences give twice the entry times. By base times height, successive leading coefficient ratios give the squared heights above the preceding spans.

Here the leading terms are $a^2,a^8,h^2a^{18}$ for $h\ne0$. They recover steps $1,3,5$ and heights $1,1,|h|$. Reflecting $h$ to $-h$ preserves every squared volume. At $h=0$ the third polynomial vanishes identically. For a fixed history the rank of $K(a)$ is the same at every $a>0$: the timing is in the powers near zero, not a jump as the radius changes.

## Where π enters at the real place

For the rational numbers, the places are the real place, with completion $\mathbb R$, and the finite places with completions $\mathbb Q_p$, one per prime. The adèles collect those coordinates in a restricted product, requiring integral $p$-adic coordinates at all but finitely many primes. Tate uses Fourier analysis on this space to obtain a global functional equation. For $\mathbb Q$ the standard factors can be computed directly. [Tate, *Fourier Analysis in Number Fields and Hecke's Zeta-Functions*, chs. II–IV](https://sites.math.rutgers.edu/~alexk/2023S572/Tate1950.pdf)

* At a finite prime $p$, use the test function $\mathbf1_{\mathbb Z_p}$ and multiplicative measure giving $\mathbb Z_p^\times$ mass one. The admitted nonzero shells $p^j\mathbb Z_p^\times$ have measure one and norm $p^{-j}$ for $j\ge0$. Their integral is $\sum_{j\ge0}p^{-js}=(1-p^{-s})^{-1}$ for $\Re s>0$.
* At the real place, use the Fourier convention $e^{-2\pi ixy}$, the self-dual Gaussian $e^{-\pi x^2}$, and multiplicative measure $dx/|x|$. Its integral is $2\int_0^\infty e^{-\pi x^2}x^{s-1}dx=\pi^{-s/2}\Gamma(s/2)=\Gamma_{\mathbb R}(s)$ for $\Re s>0$. Replacing the Gaussian by $e^{-\lambda x^2}$ for $\lambda>0$ replaces $\pi$ by $\lambda$ in the integral. Fourier self-duality selects $\lambda=\pi$ in this convention.

The global product converges absolutely for $\Re s>1$ and equals $\Lambda(s)=\Gamma_{\mathbb R}(s)\zeta(s)$. Poisson summation gives the meromorphic symmetry $\Lambda(s)=\Lambda(1-s)$. Multiplication by $s(s-1)/2$ removes the poles at zero and one and gives Riemann's entire $\xi(s)$. A direct bridge to the ball follows by applying the Gamma recurrence to the two normalizations,

$$
A_{s-1}\Gamma_{\mathbb R}(s)=2,\qquad
\Lambda(s)=\frac{2\zeta(s)}{s\kappa_s},\qquad
\xi(s)=\frac{(s-1)\zeta(s)}{\kappa_s}.
$$

At singular arguments these are continued identities and the last expression is evaluated by its limit. In positive real dimension the first equality says the angular density gives the whole radial Gaussian mass one. In the zeta integral the same letter $s$ is a Mellin exponent on a single real coordinate. A shared normalization explains the appearance of $\pi$ in both constructions. [Tate, local and global factors](https://sites.math.rutgers.edu/~alexk/2023S572/Tate1950.pdf)

**A product equal to one for the actual morphic scales.** The number-field product formula says $\prod_v|x|_v=1$ for nonzero field elements, with appropriately normalized absolute values. A real embedding contributes the ordinary absolute value and a complex-conjugate pair contributes one squared modulus. Golden and plastic are algebraic units because their minimal polynomials are monic with constant term $-1$. Their absolute values at every finite place are one. At infinity the equalities reduce to $\phi\,|-1/\phi|=1$ and $\rho\,|\beta|^2=1$, where $\beta$ is a nonreal plastic root. The complex pair provides exactly the contraction needed to balance the real plastic expansion. The product formula explains this invariant for every algebraic unit, independently of the two defining morphic identities. [Tate, product formula and valuations](https://sites.math.rutgers.edu/~alexk/2023S572/Tate1950.pdf)

The equality $\rho|\beta|^2=1$ balances length against conjugate-plane **area**. It does not assert conservation of energy or an exchange of modes.

## One triangular lattice seen at every prime

The [rank-twelve triangular tail](../../math/ladder/star.md#when-does-a-fractional-projection-still-fit-the-full-lattice) gives one count with both a real Gamma factor and finite-prime factors. Use half the squared length $N=x^2+xy+y^2$ of $(x,y,-x-y)$, and let $a(q)=\sum_{x,y\in\mathbb Z}q^N$. For $\omega=e^{2\pi i/3}$ this $N$ is exactly the field norm of $x-y\omega$ in $\mathbb Z[\omega]$. This ring is norm-Euclidean: rounding both lattice coordinates of a quotient leaves errors of magnitude at most $1/2$ and a remainder ratio of norm at most $3/4$. Every nonzero ideal is therefore principal, and its generators differ by the six units. The number of vectors on shell $n>0$ is **six times the number of ideals of norm $n$**.

Factor $X^2+X+1$ modulo a rational prime $p$. Away from 3 its roots are precisely the nontrivial cube roots of unity: for $p\equiv1\bmod3$ it splits into two distinct linear factors, and for $p\equiv2\bmod3$ it stays irreducible. At 3 the root is repeated and $3$ is a unit times $(1-\omega)^2$. Unique ideal factorization gives these local counts; multiply them across distinct primes, then multiply by six **once**.

| Prime in a proposed norm | Choices at exponent $e$ | Series in $z=p^{-s}$ |
|---|---:|---|
| Split | $e+1$ ways to distribute $e$ between the two primes | $(1-z)^{-2}$ |
| Inert | one if $e$ is even, none if odd | $(1-z^2)^{-1}$ |
| Ramified ($p=3$) | one | $(1-z)^{-1}$ |

Thus shell 7 has twelve vectors, but shell 14 has none: the split prime 7 cannot compensate for one inert factor of 2. Shell 4 has six, shell 21 has twelve, and shell 49 has eighteen. This is not the index-two gluing rule: that rule tests *a pair of projected coordinates*; here the input is *one proposed squared length divided by two*.

Let $\chi_{-3}(d)$ be $0,1,-1$ on residues $0,1,2$ modulo 3. The table gives the Euler product $\zeta(s)L(s,\chi_{-3})$, equivalently an ideal count $\sum_{d\mid n}\chi_{-3}(d)$ at $n$. For $\Re s>1$ this converges absolutely (the counts are bounded by the divisor count). Subtract the zero vector and integrate the same lattice sum on the real side. Since $\int_0^\infty e^{-nt}t^{s-1}dt=n^{-s}\Gamma(s)$, termwise integration gives

$$\int_0^\infty \big[a(e^{-t})-1\big]t^{s-1}\,dt=6\Gamma(s)\zeta(s)L(s,\chi_{-3}).$$

Replacing $e^{-t}$ by $e^{-\pi t}$ multiplies the right side by $\pi^{-s}$ without changing a single shell. This is the classical Mellin transform of the triangular theta series: the real measurement sets the Gaussian normalization, while the finite primes determine which norms occur and how many times. Neither side chooses a spatial rank or an evolution law. The [integer replay](../../../examples/pump_entry/salem.rs) compares the divisor counts with direct enumeration at every norm from 1 through 49; no numerical evaluation of a continued zeta function is used.
