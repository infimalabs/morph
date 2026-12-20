# How many directions fit two overlap averages?

**At the setting $D=5/2$, the means $2/5$ for a squared overlap and $4/25$ for a signed triangle fit 33 real unit directions, but not 34.** The directions may be dependent and may live in any real ambient dimension. This is a check on two expectations, not a way to realize a fractional-dimensional angle law.

## The exact test

In each population of $N\ge3$ directions write $g_{ij}=x_i\cdot x_j$. Let $p$ be the expected average of $g_{ij}^2$ over ordered distinct pairs, and $t$ that of $g_{ij}g_{jk}g_{ki}$ over ordered distinct triples. The indices must belong to the same population; a triangle multiplies the signed readings before taking any average.

Set

$$u=\frac{1+(N-1)p}{N},\qquad v=\frac{1+3(N-1)p+(N-1)(N-2)t}{N^2}.$$

A population law exists **exactly** when $0\le p\le1$, $t\le p$, and

$$1-(2k+1)u+k(k+1)v\ge0\qquad(1\le k<N).$$

It suffices to check the lower line for which $1/(k+1)\le u\le1/k$; either adjacent line works at a shared endpoint. If a joint uncertainty set for the two means intersects both sides of the feasible region, the boundary test alone cannot decide. With only the pair mean, every size remains possible by mixing coincident and orthogonal populations.

## Why the bounds hold

The Gram matrix $G=(g_{ij})$ is positive semidefinite with unit diagonal. The eigenvalues of $G/N$ are nonnegative and sum to one. In the square trace, the $N$ diagonal terms each contribute one and the remaining terms are the ordered pair sum. In the cubic trace there are $N$ all-equal terms of one, three copies of the ordered pair sum (one for each placement of the lone index), then the ordered distinct triangle sum. Thus $u,v$ are the expectations of the second and third eigenvalue power sums. [Harremoës, §3](https://arxiv.org/abs/0904.2477), gives the joint range of Rényi entropies for a single probability vector. Here the decision concerns the convex hull in **power-sum** coordinates, after removing repeated indices.

**Lower lines.** For each $k$, minimize $\sum_i f(\lambda_i)$ on the simplex, with $f(x)=x-(2k+1)x^2+k(k+1)x^3$. Choose a minimizer with the fewest positive coordinates and vary only those coordinates; zeros need not satisfy the interior stationary equations. The positive coordinates have a common $f'$ and hence at most two values $a<b$. If there are two, the quadratic $f'$ gives $f''(a)=-f''(b)<0$. Two copies of $a$ would permit shifting mass between them with negative second derivative. So there is one $a$ and there are $m$ copies of $b$. Vary $a$ by $h$ and each $b$ by $-h/m$. For $m>1$ the second derivative is $f''(a)(1-1/m)<0$. For $m=1$, the sum along the fixed-total two-coordinate line is a quadratic (the cubics cancel); at this stationary point its second derivative is zero, so moving to an endpoint gives the same minimum with smaller support. Thus a minimum occurs at equal positive coordinates. For $r$ equal coordinates its value is $(r-k)(r-k-1)/r^2\ge0$, with equality at $r=k,k+1$.

**Upper line.** Pointwise $abc\le((a^2+b^2+c^2)/3)^{3/2}\le(a^2+b^2+c^2)/3$ for overlaps $a,b,c$ of absolute value at most one. Averaging gives $t\le p$. On the eigenvalue simplex this is $Nv-(N+1)u+1\le0$: before taking expectations the left side is $3Ne_3-(N-2)e_2$, where $e_j$ are elementary symmetric sums. For each three different coordinates $a,b,c$, the six terms $a^2b,ab^2,a^2c,ac^2,b^2c,bc^2$ sum to at least $6abc$ by AM–GM, including zeros. Summing over triples and using $e_2=\sum_{i<j}\lambda_i\lambda_j(\lambda_i+\lambda_j)+3e_3$ proves the bound. The two endpoints are the rank-one and full-rank equal spectra.

## Construct a population when the test passes

At each rank $1\le r\le N$ a real unit tight frame has normalized spectrum $1/r$ repeated $r$ times, then zeros. See [Benedetto and Fickus](https://doi.org/10.1023/A:1021323312367) for finite normalized tight frames. An explicit construction for $r<N$ takes $\lfloor r/2\rfloor$ real sine/cosine column pairs at distinct frequencies $1\le j<N/2$ in the length-$N$ Fourier basis and the constant column for odd $r$. Scale each sine or cosine by $\sqrt{2/N}$ and the constant by $1/\sqrt N$. The columns are orthonormal and the sum of their squared entries in every row is $r/N$. Multiply each row by $\sqrt{N/r}$ to obtain the unit directions. The identity matrix handles $r=N$.

Choose a **whole** frame of rank $k$ or $k+1$ at random to achieve $u$ between $1/k$ and $1/(k+1)$. Both spectra lie on the $k$th lower line, so their chord attains it and lies above every other lower line. For the upper line at the same $p$, choose $N$ coincident arrows with probability $p$, otherwise $N$ orthogonal arrows. A further random choice between these two ensembles attains every intermediate $t$. A uniform permutation makes the expectation the same for each distinct labelled pair and triple. Restricting to any $M\ge3$ labels then preserves both means. A mixture need not be realizable by a single configuration at its mean power sums; the construction also does not impose independence or a fixed rank.

## The last population at five halves

Independent isotropic unit vectors in integer dimension $d$ give $p=1/d$ and $t=1/d^2$: their second-moment matrix is $I/d$, and averaging over one vector first turns its two factors in a triangle into $g_{ij}/d$. Integer $d$ therefore imposes no population cap at these means. At the fractional setting take those two formulas as targets only. Substituting $p=2/5$, $t=4/25$ in the $k=2$ line gives slack

$$\frac{-N^2+33N+18}{25N^2}.$$

It is positive at 33, negative at 34 and decreasing in numerator thereafter. To attain 33, repeat each of three coplanar directions at mutual angles $120^\circ$ eleven times for rank two, or repeat each of three orthogonal directions eleven times for rank three. At $u=23/55$ the lower mixture has rank-two and rank-three weights $28/55,27/55$ and $v=2/11$. The target is $v=2/11+1/9075$; the upper mixture at the same $p$ gives $v=2/5+3/(5\cdot33^2)$. Mix in the upper ensemble with probability $1/1985$, then permute. All smaller sizes down to three work by restriction.

Run `cargo test --locked --offline --test research_witnesses overlap_population`. The [integer replay](../../../tests/research_witnesses/overlap_population.rs) counts ordered pairs and triangles with doubled dot products and checks the result against the spectra. Its angles have finite support; passing the moment check does not certify a full angle distribution or an infinite population. An aligned angle histogram checks information that these two averages discard.
