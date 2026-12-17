# How much of a growing ball is new?

Cross one mirror at a time in a tiling by triangles with angles $\pi/2,\pi/3,\pi/7$. At radius 30 the newest layer contains **905 of 5,951 chambers**. Keep going and the new layer approaches **14.986%** of the ball. This is an actual geometric interpretation of Lehmer's Salem number: it counts growth in *chamber crossings*. It does not describe matter flowing between neighboring triangles.

```sh
cargo run --offline --locked --release --example shell_growth -- 30
```

## One identity, five growth laws

Let $B_n>0$ count everything at distance at most $n$ and $a_n=B_n-B_{n-1}$ count the new arrivals. If $g_n=B_n/B_{n-1}$, then **at every step**

$$\frac{a_n}{B_n}=1-\frac{1}{g_n}.$$

If the *successive ratio* tends to $g$, the newest share tends to $1-1/g$. A constant multiplier makes the identity exact from the first step. A ball with $B_n\sim c n^d$ has $g=1$: its newest share vanishes. An exponential growth rate defined only by an $n$th root need not give a successive-ratio limit: alternating multipliers 2 and 4 give a well-defined root rate but alternate shares $1/2$ and $3/4$.

| Object and unit of distance | Layer at 30 | Ball at 30 | New / ball | Limiting share |
|---|---:|---:|---:|---:|
| Square lattice, four nearest neighbors | 120 | 1,861 | 6.448% | 0 |
| Rooted binary tree, child edges | 1,073,741,824 | 2,147,483,647 | 50.000% | 50% |
| Ordered words, letter costs 1 and 2 ticks | 1,346,269 | 3,524,577 | 38.197% | 38.197% |
| Ordered words, letter costs 2 and 3 ticks | 1,897 | 7,738 | 24.515% | 24.512% |
| Mirror triangles, side crossings | 905 | 5,951 | 15.208% | 14.986% |

The grid has $a_n=4n$ for $n>0$; the tree has $a_n=2^n$. Each word is empty or ends in one of two letters, giving the generating function $1/(1-x^i-x^j)$ for costs $(i,j)$ (the [finite packet experiment](../../recursive/clock/packet.md) uses these same words). Their dominant factors are the golden and plastic numbers. In each row `split::from_weights(interior, new)` followed by `split::shares` reads the split from the exact integer counts; an empty side is an endpoint, not finite odds. For $g>1$ the limiting interior-to-new odds are $1/(g-1)$. Only $g=\varphi$ makes these odds equal to $g$ itself, since $g^2-g=1$.

## Counting the triangles twice

**By walking.** Every reflected chamber contains one image of a fixed interior point. In the dual simple-root coordinates of the Coxeter representation start at $(1,1,1)$; all three coordinates are positive, so no wall passes through the point. The standard chambers have disjoint interiors and the group acts simply transitively on them. Reflecting in mirror $i$ negates coordinate $i$ and adds $2\cos(\pi/m_{ij})x_i$ to each other coordinate $j$. The three pair multipliers are $0,1,t$ with $t=2\cos(\pi/7)$. Tiling neighbors correspond to right multiplication by a simple reflection. The program uses left multiplication on points; inversion identifies the two labeled Cayley graphs and preserves word length.

Since $t^3=t^2+2t-1$ and this cubic has no rational root, a triple of integer coefficients in the basis $1,t,t^2$ is an exact, unique key for a coordinate. Multiplication by $t$ sends $(a,b,c)$ to $(-c,a+2c,b+c)$. No tolerance merges chambers. One step grows the maximum coefficient magnitude by at most a factor of four, so at radius 30 it is at most $4^{30}=2^{60}$, inside `i64`. Breadth-first search deduplicates each new layer and rejects the previous one: a reflection reverses orientation, so no edge stays within a layer, and a single edge cannot skip a distance. The domain limit bounds enumeration work as well as arithmetic.

**Does the half angle need a new clock?** Write $s=2\cos(\pi/7)$ for the chamber multiplier above and $t=2\cos(2\pi/7)$ for crystal's generator. The three readings of $t$ sum to $-1$; the second is $t^2-2$, so the third is $1-t-t^2=2\cos(6\pi/7)=-s$. Thus $s=t^2+t-1$ and $t=s^2-2$: fourteen sides give a different generator of the **same integer ring**, not a quadratic extension. Crystal's address $k+it+jt^2$ becomes $(k-2i+3j)+js+(i-j)s^2$. This integer change of basis is reversible. Read that address in the corresponding embeddings and its ideal turn, reach and climb do not change. Keeping the same coefficients instead changes the address: $(0,1,0)$ then reads $s$, not $t$. This is not a claim about rerunning the binary64 strip walk with newly computed roots.

The separate indexed `cover::powers` clock makes the rounding boundary visible. For $u=1/t$, the cubic gives $s=1+u$, $1/s=2-u-u^2$ and $1/s^2=4-3u-2u^2$. On the exact circle these are changes of coordinates. On the $2^{64}$ grid, let $A,B$ be the nearest **odd** step words for $u,u^2$. Carrying those words gives $-A-B,-3A-2B$ modulo $2^{64}$; rounding the two half-angle steps directly gives words **one and two grid units higher**, respectively. In particular the first carried word is even and the direct word odd: after $2^{63}$ steps one is at zero and the other at half a turn. The replay checks the ring identities and both word differences with `cargo test --example shell_growth the_half_angle`. Neither clock introduces a plastic factor or changes the Lab's cover.

**Seven steps or fourteen?** **Proved.** For the half-angle step $z=e^{i\pi/7}$, $z^7=-1$: seven steps return each line through the origin to itself but reverse every vector, and fourteen restore both. The full heptagon step $z^2$, whose trace $z^2+z^{-2}=t$ generates crystal's ring, restores the vector at seven. The sign appears above as $z^6=-z^{-1}$, hence $2\cos(6\pi/7)=-s$. It is neither an extra bit in a crystal address nor the parity of the rounded $2^{64}$ step words.

For the cover the fourteen-sided law deals when it is read at its own rests, where that sign reverses the order of the rests, and for the step-word parity among the other laws of discriminant 49, see [laws of one discriminant](../one-ring.md).

**What does the twenty-one-turn clock add?** Take $\zeta=e^{2\pi i/21}$, $u=\zeta^3$, and $x=u+u^{-1}$. The oriented clock has degree $\varphi(21)=12$. Its real traces have degree six: adjoining $\zeta$ to its trace requires the quadratic $Z^2-(\zeta+\zeta^{-1})Z+1$, and $\zeta$ is not real. Unlike the fourteen-turn clock, the real twenty-one-turn clock adds a quadratic to the real heptagon cubic. Indeed $\omega=\zeta^7$ gives $(\omega-\omega^{-1})^2=-3$; the difference $h=(u+u^2+u^4)-(u^{-1}+u^{-2}+u^{-4})$ satisfies $h^2=-7$ by $1+u+\cdots+u^6=0$. Their product gives a real square root of 21. The cubic cannot already contain a quadratic field, so $\mathbb Q(x,\sqrt{21})$ has all six real degrees.

One coordinate distinguishes the two clocks without a fit. Write $t_j=\zeta^j+\zeta^{-j}$. The conjugation over the cubic induced by $\zeta\mapsto\zeta^8$ exchanges $t_1,t_8$: it fixes $u$ and reverses $\omega$. Their sum is $-(x^2-2)$, since $1+\omega=-\omega^{-1}$; their product is $t_7+t_9=-1+(x^2-2)^2-2$. In the heptagon ring these give

$$14t_{1,8}=7(2-x^2)\ \mathbin{\pm}\ (3x^2+2x-2)\sqrt{21}.$$

The plus sign is $t_1$: it is the larger cosine, and $(3x^2+2x-2)(2+x-x^2)=7x>0$ with $0<x<2$. `cargo test --example shell_growth the_twenty_first_turn` checks the product and that both signs triple back to $x$. This is an identity of real coordinates, not a statement modulo two. The real cyclotomic field is totally real, whereas the plastic cubic $X^3-X-1$ has two nonreal roots. Rational operations on these coordinates cannot produce plastic; a placement on the labels can still have a separately specified plastic step.

**By coefficient extraction.** Write $[k]=1+x+\cdots+x^{k-1}$. For these three side generators the published spherical growth series is

$$F(x)=\sum_{n\ge0}a_nx^n=\frac{[2]^2[3][7]}{L(x)},\quad L(x)=1+x-x^3-x^4-x^5-x^6-x^7+x^9+x^{10}.$$

See [Perren, §3.3, Example 3.1](https://homeweb.unifr.ch/kellerha/pub/DissGPerren09-final.pdf). Equating coefficients in $L F=N$ yields $a_n=N_n-\sum_{j=1}^{\min(n,10)}L_j a_{n-j}$ with $N=[2]^2[3][7]$. No cyclic factor is needed here. The formula applies to every radius; the independent exact walk checks **all radii 0 through 30**, not an infinite enumeration.

### Which crossing first tells a finite rung from plastic?

Keep three labelled mirrors $a,b,c$, with $a$ and $c$ commuting. First leave both other pairs unrelated (pair orders $2,\infty,\infty$). Next impose $bcb=cbc$ (orders $2,3,\infty$). Finally give $ab$ finite order $r\ge7$ (orders $2,3,r$). These are quotients: they identify words without undoing individual walks.

Let $W(z)$ count distinct chambers by shortest word length, not all words. In Steinberg's formula for $1/W(z)$ the empty subset contributes $1$, the three single mirrors contribute $-3z/[2]$, and each finite mirror pair of order $m$ contributes $z^m/([2][m])$. The whole triple is infinite. Thus the commuting pair alone gives $W_G=[2]^2/(1-z-z^2)$. Adding the order-three pair gives $W_P=[2]^2[3]/(1-z^2-z^3)$. Their growth multipliers are golden and plastic respectively. The new term in the reciprocal starts with $z^3$, so the shell counts first differ by **one chamber at radius 3**.

For the final pair, $1/W_r=1/W_P+z^r/([2][r])$. Since all the series have constant term one, $W_P-W_r=z^r W_P W_r/([2][r])$ starts with $z^r$: the two counts agree up through radius $r-1$, and the finite rung has exactly one fewer chamber at radius $r$. The triangle group itself remains infinite. The first deficit identifies $r$ within this marked family. As $r$ increases every fixed-radius count eventually agrees with the ideal triangle; no individual trajectory is reversed by that limit.

The unreduced denominator of $W_r$ is $D_r=[r]\,(1-z^2-z^3)+z^r[2][3]$, with numerator $[2]^2[3][r]$. Multiplying by $z-1$ gives $z^{r+1}(z^3-z-1)+(z^3+z^2-1)$, precisely $(z-1)E_{r+3}$ in the [star identity](../../../math/ladder/star.md#balance-the-dual-pair-rotation-unity-salem). Cyclotomic factors can cancel, but the numerator has no positive zero. The Salem multiplier thus counts both chamber growth per crossing and stretch per full marked star lap, without identifying the two clocks. This is the planar polygon–star correspondence of [Kellerhals and Liechti, Theorem 2](https://arxiv.org/html/2008.10965v2#Thmtheorem2), not an inference from matching decimal roots. The `closing_a_mirror_pair` test compares exact chamber walks through radius 10 for both ideal triangles and for $r=7,9$.

### Which group is the plastic triangle?

**The extended modular group.** Realize the three mirrors with pair orders $2,3,\infty$ on the upper half-plane as $a:z\mapsto-\bar z$, $c:z\mapsto1/\bar z$ and $b:z\mapsto1-\bar z$. Then $a$ and $c$ commute, $bcb=cbc$, and $ab$ is the translation $z\mapsto z-1$, which never closes. They bound the triangle with angles $\pi/2$ at $i$, $\pi/3$ at $e^{i\pi/3}$ and $0$ at $\infty$. They generate $PGL_2(\mathbb Z)$, integer matrices of determinant $\pm1$ taken up to sign, which are exactly the symmetries of the Farey diagram ([Hatcher, *Topology of Numbers*, ch. 3](https://pi.math.cornell.edu/~hatcher/TN/TNbook.pdf)). The [question-mark map](../../../math/ladder/trees.md#which-rhythm-does-a-metallic-mean-encode) carries the Stern–Brocot tree of the positive fractions onto the positive surreal numbers of finite birthday, the positive dyadic rationals. The same group is the Weyl group of the rank-three hyperbolic Kac–Moody algebra with Cartan matrix $\begin{pmatrix}2&-2&0\\-2&2&-1\\0&-1&2\end{pmatrix}$: a Kronecker pair with one node attached ([Lechtenfeld and Zagier, eq. 2.1](https://arxiv.org/abs/2203.06519); [Feingold, Kleinschmidt and Nicolai, §1](https://arxiv.org/abs/0805.3018), after Feingold and Frenkel). Those authors place it in the over-extended series of ranks 3, 4, 6 and 10, attached to the real numbers, complex numbers, quaternions and octonions. The rank-ten member is $E_{10}$.

**Plastic per crossing, golden per lap.** Counted by mirror crossings, the chambers grow by plastic, the limit of the finite rungs above: the denominator of $W_P$ is $1-z^2-z^3$. One lap of all three mirrors, $acb$, has matrix $\begin{pmatrix}0&-1\\-1&1\end{pmatrix}$ and acts on the boundary line as $x\mapsto1/(x-1)$. Its trace is $1$ and its determinant $-1$, so its law is $x^2-x-1$. It is a glide reflection of the Farey diagram whose fixed points are golden and $-1/\varphi$. The derivative at golden is $-1/(\varphi-1)^2=-\varphi^2$, so near golden the lap stretches by $\varphi^2$. On the three-dimensional root space the same lap has law $(x+1)(x^2-3x+1)$, and $x^2-3x+1$ is the law of the lap applied twice. The two numbers count different things: plastic counts chambers per crossing, and golden squared is the stretch of one fixed three-mirror word. Replay `cargo test --locked --offline --example shell_growth modular` for the pair orders, the lap's trace and determinant, and the three-dimensional law.

## What do four mirrors fill?

Two mirrors at angle $\pi/m$ turn a circle: they generate the dihedral group of order $2m$. Three mirrors bound a triangle with angles $\pi/p,\pi/q,\pi/r$ and tile the sphere, the plane or the hyperbolic plane. The star $T(p-1,q-1,r-1)$ has arm lengths $p-1$, $q-1$ and $r-1$, so its arm lengths plus one are the triangle's three corner orders, and the three-arm tower is a family of planar tilings read through one variable. Four mirrors bound a tetrahedron and fill space. The shell count is the same in every dimension: tiles by the least number of mirror crossings from a base tile.

**Steinberg's formula.** Sum over the subsets $T$ of mirrors that generate a finite group:

$$\frac1{W(z)}=\sum_{T\ \text{finite}}(-1)^{\lvert T\rvert}\frac{z^{N_T}}{W_T(z)},\qquad W_T=\prod_i[d_i],\quad N_T=\sum_i(d_i-1),$$

where the $d_i$ are the degrees of the finite group ([Kellerhals and Kolpakov, §2](https://doi.org/10.4153/CJM-2012-062-3), after Steinberg). The degrees needed are $2$ for one mirror, $2,m$ for a pair of order $m$, $2,3,4$ for $A_3$, $2,4,6$ for $B_3$ and $2,6,10$ for $H_3$; commuting parts multiply. In a compact tetrahedron every three faces meet at a vertex, so every proper subset is finite and the sum has fifteen terms. The whole set is infinite.

**The control.** For every hyperbolic triangle with $p\le q\le8$ and $r\le12$, the replay finds Steinberg's $W$ exactly equal to $[2][p][q][r]/C_{T(p-1,q-1,r-1)}$, where $C$ is the star's Coxeter polynomial. On the $(2,3,r)$ row this is the rung law $E_{r+3}$ above, and its residual is Salem. At $(2,3,7)$ it is Lehmer's polynomial, with shells $1,3,5,7$. Opening the order-$r$ corner into a cusp gives $W=[2]^2[3]/(1-z^2-z^3)$, so plastic is the rate. The polynomial identity generalizes the growth-rate equality of [Kellerhals and Liechti, Theorem 2](https://arxiv.org/html/2008.10965v2#Thmtheorem2); the replay checks it on that range and does not prove it for all triangles.

**The nine tetrahedra.** Lannér's list of the compact hyperbolic Coxeter tetrahedra has four trees and five cycles (Humphreys, *Reflection Groups and Coxeter Groups*, §6.9). For each one, the replay checks three things. The denominator is anti-reciprocal and divisible by $1-z$. After every cyclotomic factor is removed, the remainder is irreducible with one real pair off the circle and every other root simple on it: a Salem polynomial. The first shells are $1$, $4$, and $6+\#\{\text{noncommuting pairs}\}$: each of the six pairs of mirrors gives one tile if it commutes and two otherwise.

| Tetrahedron | Salem factor (degree) | Growth rate |
|---|---:|---:|
| $[3,5,3]$ | 10 | 1.3509803377 |
| $[4,3,5]$ | 8 | 1.3599997117 |
| $[5,3^{1,1}]$ | 10 | 1.4484230402 |
| $[5,3,5]$ | 12 | 1.4967110756 |
| $[(3^3,4)]$ | 6 | 1.5560301913 |
| $[(3^3,5)]$ | 10 | 1.7133603607 |
| $[(3,4,3,4)]$ | 6 | 1.7816435986 |
| $[(3,4,3,5)]$ | 4 | 1.8832035059 |
| $[(3,5,3,5)]$ | 6 | 1.9635530390 |

The least is $[3,5,3]$, with Salem factor $x^{10}-x^9-x^6+x^5-x^4-x+1$. Its full series matches Kellerhals and Kolpakov's (2.8) exactly: $W=[2]^3[3]\,(x^6-2x^5+3x^4-3x^3+3x^2-2x+1)/\big((1-x)\,S(x)\big)$, with $S$ that Salem factor. Every one of the nine Salem factors is negative at $4/3$, while Lehmer's polynomial is positive there. So, exactly, every tetrahedral rate exceeds $4/3$, and $4/3$ exceeds Lehmer's $1.17628$, the least rate in the plane.

**Proved, replayed, cited.** Each statement about the nine named groups is proved here by exact integer computation: the fifteen-term sums, the cyclotomic removal, the Sturm counts of the trace polynomial, the signs at $4/3$ and the match with (2.8). Only the decimal rates come from floating-point bisection. The triangle–star identity is replayed on the stated range only. Cited and not replayed:
- the completeness of Lannér's list;
- Parry's theorem that every cocompact Coxeter group in $\mathbb H^3$ grows by a Salem number ([Parry, J. Algebra 154 (1993)](https://doi.org/10.1006/jabr.1993.1022)); Worthington lists all nine series ([Canad. Math. Bull. 41 (1998)](https://doi.org/10.4153/CMB-1998-033-5));
- that $[3,5,3]$ is least among **all** cocompact Coxeter groups in $\mathbb H^3$, not only the tetrahedra ([Kellerhals and Kolpakov, Theorem 3.1](https://doi.org/10.4153/CJM-2012-062-3));
- that Lehmer's number is least in the plane ([Hironaka, Canad. Math. Bull. 44 (2001)](https://doi.org/10.4153/CMB-2001-044-x));
- that a plane polygon with an ideal vertex grows by a Pisot number, and that closing each ideal vertex to angle $\pi/r$ gives Salem rates rising to it ([Floyd, Math. Ann. 293 (1992)](https://doi.org/10.1007/BF01444729)). The plastic cusp above and its $(2,3,r)$ rungs are one instance.

Replay: `cargo test --locked --offline --features experimental --example pump_entry tetrahedra`.

## What remains after the leading power?

For each of the three word series (including reflection words counted as *group elements*), let $r=1/g$ be the smallest positive pole of $N/D$. Its partial fraction contributes $C g^n$ where $C=-N(r)/(rD'(r))$. All three poles at $r$ are simple and strictly nearer zero than their respective other poles. Thus $a_n\sim Cg^n$, and summing the geometric leading term gives $B_n\sim Cg^{n+1}/(g-1)$. The table below subtracts this pole contribution, not a power fitted to the measured radii.

| $a_n-Cg^n$ (approximate) | $n=8$ | $n=16$ | $n=24$ | $n=30$ |
|---|---:|---:|---:|---:|
| Golden | +0.00588 | +0.000125 | +0.00000267 | +0.00000015 |
| Plastic | +0.0974 | −0.0118 | −0.0164 | −0.00243 |
| Triangle | −1.415 | −1.148 | +0.602 | +0.670 |

For golden words the remaining mode decays as $(-1/\varphi)^n$. For plastic words the remaining conjugate pair has modulus $g^{-1/2}$, by the product of the three roots of $X^3-X-1$. For the triangles, the reciprocal Salem polynomial has eight simple unit-circle roots and the real reciprocal pair. The numerator vanishes only at roots of unity; none is a root of the irreducible $L$. Partial fractions therefore leave a decaying term and eight undamped oscillatory terms. Their sum is bounded but does not tend to zero: its mean squared magnitude tends to the sum of squared amplitudes, since cross terms at distinct frequencies average to zero. The *relative* error still vanishes. These statements concern exact sequences; the program prints binary64 residuals at modest radii, not certified errors for subtracting arbitrarily large powers.

**Scope of the minimum.** [Kellerhals and Kolpakov, §3, planar proof](https://homeweb.unifr.ch/kellerha/pub/CJM-KellKolp-J0844-FINAL.pdf) prove the minimum among cocompact hyperbolic plane Coxeter groups with their polygon-side generators, following Hironaka. It is attained by this triangle; its growth factor $1.176280818\ldots$ is Lehmer's number, the smallest **known**, not the proved smallest, Salem number. Changing the generating set, metric, or class of graphs changes the question.

**When not to use the dial.** At radius one the same triangle gives $3/(1+3)=75\%$, not 15%. A ladder graph (two parallel lines joined at each index) and the square grid both have successive ratio tending to one, yet one ball grows linearly and the other quadratically. Even for exponential growth the split cannot recover shape: a tree with three children at its root and two everywhere else has layers $3\cdot 2^{n-1}$ for $n>0$, but the same limiting half-share as a binary tree. None of these counts measures physical perimeter, gross flux, or surface area in a continuous metric. The example needs a distance convention and a counter; the kernel's existing split suffices.
