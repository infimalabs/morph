# Periodic strips: transfer matrices and growth

The **pitch** $z$ is the spectral parameter in the adjacency equation $Au=zu$. The product $T(z)$ of the transfer matrices for one period of $p$ columns is the **monodromy matrix**. An eigenvalue $w$ of $T$ is a **Floquet multiplier** (Bloch multiplier): a mode satisfies $u_{j+p}=w u_j$. On the unit circle, $w=e^{i\theta}$ is a boundary phase. Varying that phase gives Hermitian matrices $A(e^{i\theta})$; each eigenvalue branch is a **band function**, and its range is a spectral band.

Which quantity does “stretch” measure?

| Question | Quantity |
|---|---|
| How much does one mode grow per period? | Multiplier modulus $\lvert w\rvert$; the log growth rate per column is $\log\lvert w\rvert/p$. |
| Which mode grows fastest? | Spectral radius $\rho(T)=\max_w\lvert w\rvert$. |
| How much expanding volume accumulates per period? | Mahler measure of the monic characteristic polynomial, $M=\prod_{\lvert w\rvert>1}\lvert w\rvert$, counting algebraic multiplicity. |
| How much can one period amplify a vector in the chosen Euclidean coordinates? | Largest singular value $\sigma_{\max}(T)=\max_{\lVert v\rVert=1}\lVert Tv\rVert$. The maximizing vector need not be an eigenvector. |

The two-row product at $z=5$ below has expanding multipliers $a=2+\sqrt3$ and $b=3+\sqrt8$: its spectral radius is $b$, but its Mahler measure is $ab$. Even when no mode grows exponentially, one step can amplify length: the shear $T=\left(\begin{smallmatrix}1&1\\0&1\end{smallmatrix}\right)$ has $\rho=M=1$, while $T^{\mathsf T}T$ has trace 3 and determinant 1, so $\sigma_{\max}=(1+\sqrt5)/2$.

## From a column to a period

**A strip.** Cut between consecutive columns of $k$ vertices. Write $H_j=H_j^{\mathsf T}$ for within-column adjacency, $B_j$ for edges from column $j$ (rows) to $j+1$ (columns), and $D_j=zI-H_j$. Condensing from a free left end gives the symmetric balances $S_1=D_1$ and $S_{j+1}=D_{j+1}-B_j^{\mathsf T}S_j^{-1}B_j$. The boundary vector now has $k$ entries; the balance generally needs the **whole matrix**, not $k$ scalar pivots. For invertible $B_j$, set $v_j=B_{j-1}^{\mathsf T}u_{j-1}$. The column equation gives the transfer
$$\binom{u_{j+1}}{v_{j+1}}=
\begin{pmatrix}B_j^{-1}D_j&-B_j^{-1}\\ B_j^{\mathsf T}&0\end{pmatrix}\binom{u_j}{v_j}.$$
For two solutions the pairing $u^{\mathsf T}\tilde v-v^{\mathsf T}\tilde u$ is unchanged by substitution: the two $D_j$ terms cancel by symmetry. Thus a step or period product $T$ is symplectic, $T^{-1}=J^{-1}T^{\mathsf T}J$ for the matrix $J$ of this pairing, and its eigenvalues come in reciprocal pairs. The transfer is integral at integral pitch for integer blocks with **unimodular** $B_j$, not arbitrary edge weights. For $k=1$, unit links give the familiar scalar Möbius step $s\mapsto D-1/s$. This is block elimination and the classical [block-tridiagonal transfer identity](https://doi.org/10.1016/j.laa.2008.06.015).

For two rows joined across each column and unit longitudinal links, put $D=\left(\begin{smallmatrix}z&-1\\-1&z\end{smallmatrix}\right)$. The step is $\left(\begin{smallmatrix}D&-I\\I&0\end{smallmatrix}\right)$. At $z=3$ the second balance is $D-D^{-1}=\frac18\left(\begin{smallmatrix}21&-9\\-9&21\end{smallmatrix}\right)$: the two-column determinant is $8\det S_2=45$. The symmetric and antisymmetric row modes see pitches $z-1,z+1$. More generally for a product of paths $B_j=I$ and every $H_j$ is the same transverse path, so its eigenbasis gives $k$ independent scalar ladders at shifted pitches. Just one diagonal intercolumn edge, $B=I+e_1e_2^{\mathsf T}$, mixes these modes: it does not commute with transverse adjacency. This rules out the **product-mode split**, not every possible change of coordinates.

Replay `cargo test --locked --offline --features experimental --example pump_entry strip_transfer`. Starting with Dirichlet data $U_0=0,U_1=I$, propagate one column for each initial basis vector, taking the last $B_n=I$. Then $B_jU_{j+1}=S_jU_j$ wherever pivots exist, so $\det(zI-A)=(\prod_j\det B_j)\det U_{n+1}$ by telescoping, and polynomial continuation covers singular pitches. The replay compares this boundary determinant with signed permutation counts on the full strips. Reciprocal pairing alone neither forces exactly one expanding pair nor puts the remaining eigenvalues on the unit circle; closing a period into a ring decides both.

**Which periodic strips stretch by a Salem number?** Close one period of $p$ columns, with unimodular links, into a ring whose last link carries a phase. Its matrix $A(w)$ is the ring's adjacency with $wB_p$ and $w^{-1}B_p^{\mathsf T}$ in the corners. For the period product $T$, the cornered case of the same identity gives
$$w^k\det\bigl(zI-A(w)\bigr)=(-1)^k\left(\prod_{j=1}^p\det B_j\right)\det(wI-T).$$
For one column the Schur complement of the lower block $wI$ in $wI-T$ gives $w^k\det(B^{-1})\det(wB-D+w^{-1}B^{\mathsf T})$. Over a period the block-tridiagonal identity contributes one $\det B_j$ per link, as for the open strip above. Unimodular means determinant **either** sign; the sign changes the identity, not its zeros.

For $w=e^{i\theta}$ the ring is Hermitian. Its bands meet the pitch at the zeros of $\det(zI-A(e^{i\theta}))$. Count these on one turn with their orders of vanishing, including tangencies, to get $N(z)$. Then $k-N(z)/2$ reciprocal pairs expand. **Exactly one pair expands** when $N(z)=2k-2$. In that case the expanding eigenvalue is real (otherwise its conjugate also expands). Its absolute value is a Salem number if its degree is at least four, and a quadratic unit otherwise: its conjugates are algebraic units, and all except itself and its inverse must lie on the circle.

**A double band root does not tell you which way anything travels.** Write $u_{p+1}=e^{i\theta}u_1$. For a simple band $A(e^{i\theta})u=zu$, differentiate and left-multiply by $u^*$: the derivatives of $u$ cancel. Only the closing link depends on phase, so
$$\frac{dz}{d\theta}=\frac{J_j}{\sum_{\ell=1}^p\|u_\ell\|^2},\qquad J_j=-2\,\mathrm{Im}(u_j^*B_j u_{j+1}).$$
The imaginary part of the column equation gives $J_j=J_{j-1}$ at real pitch; one can measure at **any cut**. Conjugation reverses the current. For a Bloch multiplier off the circle the same current must equal $|w|^2J_j$ one period later, hence is zero even on a growing mode. The slope is per radian of *period* phase. Doubling the cell doubles its mass, not its current: the slope halves, and $p\,dz/d\theta$ (per radian of phase per column) stays fixed. Compare the periodic velocity formula in [Fillman, §2](https://arxiv.org/abs/1603.01173); this finite-ring calculation does not require a transport theorem.

At a repeated pitch use the eigenvalues of $P A' P$ **on the eigenspace**, with $P$ its orthogonal projector: projecting the differentiated eigenvalue equation gives the first-order slopes. At $(\theta,z)=(\pi,-2)$ the free one-row strip has $z=2\cos\theta$ and slope zero. The diagonal two-row strip has $A(-1)=-2I$ and $A'=i(B^{\mathsf T}-B)$ there, with slopes $+1,-1$ on $(1,i),(1,-i)$ respectively. Both determinants vanish to order two in phase: one stationary edge versus two modes passing in opposite directions. The two real coordinate vectors each give zero current at the crossing; their expectations are not the branch velocities. Replay `strip_band_current`.

**What can a seam change in a spectral count?** Closing an open strip of $p\ge2$ columns adds only the corner blocks $X=wB_p$ and $X^*$ between the distinct columns $p$ and $1$. That Hermitian change has eigenvalues $\pm$ the singular values of $X$: $r=\operatorname{rank}B_p\le k$ positive and $r$ negative. Let $N(x)$ count eigenvalues with multiplicity, either all $\le x$ or all $<x$. If $E$ has $\pi$ positive and $\nu$ negative eigenvalues, then $N_A(x)-\pi\le N_{A+E}(x)\le N_A(x)+\nu$ in either convention. On the eigenvectors that $N_A(x)$ counts, orthogonal to the positive directions of $E$, the Rayleigh quotient of $A+E$ is $\le x$, or $<x$ by compactness. Courant–Fischer turns that subspace into as many eigenvalues; swap $A$ and $A+E$ for the other side. So open and ring differ by at most $r$ in a cumulative count and by $2r$ on an interval, whichever convention each end uses. Per vertex the bounds are $1/p$ and $2/p$. At $p=1$ the change sits on the diagonal block and only $\pi+\nu\le k$ holds.

Both bounds are attained, and neither follows a single mode. At $19/10$ the eight-node cycle counts one fewer than the path, because its eigenvalue 2 lies above. At 0 the cycle's double zero gives one fewer in the strict count and one more in the closed count. Take bonds $1,2,1,\dots,1$ on eight nodes and close them with a bond 2. The ring's bands $\pm|1+2e^{iq}|$ leave $(-1,1)$ empty, but the open chain keeps two end modes in $(-1/2,1/2)$. That interval count drops by $2r=2$, while the count below 0 is 4 for both. A count bound does not say whether a gap state survives, nor match an open eigenvector to a ring one. Replay `strip_seam`; it counts each spectrum exactly by Descartes' rule, which is exact because the roots are real.

At rank two, closing the three-column diagonal strip with phase $w=1$ raises the count at or below $-2$ from 0 to 2 and empties the open interval $(-2,0)$ of all four eigenvalues, attaining both bounds on the same strip.

**The band count alone does not decide whether the spectral radius is Salem.** For any integral strip above, let $r$ be the largest modulus of a transfer eigenvalue. An exact test is to take the largest positive real root of the polynomial of pairwise products $\lambda_i\lambda_j$ (allow $i=j$), then its positive square root. This is $r$: no product exceeds $r^2$ in modulus and a largest $\lambda$ occurs with its conjugate. The product polynomial is the characteristic polynomial of $T\otimes T$, so this uses integer polynomials and real root isolation. For $r>1$ take the minimal polynomial of $S=r+1/r$. The radius is Salem exactly when $S$ has degree at least two and **every other conjugate** lies in $(-2,2)$. Indeed $r$ and its inverse are algebraic integers since $r^2=\lambda\bar\lambda$ is a unit. At another embedding of $S$, the roots of $x^2-Sx+1$ are nonreal conjugates on the circle; thus the quadratic cannot split over the totally real trace field. Conversely a Salem number has just these conjugate traces. This tests the radius, which need not itself be an eigenvalue of $T$.

For a product strip, $B_j=I$ and every column carries one transverse graph with eigenvalues $\mu$, so the bands are $\mu+2\cos\theta$. One pair expands exactly when a single $\mu$, counted with multiplicity, has $\lvert z-\mu\rvert>2$. The stretch is then Salem exactly when that $\mu$ is irrational: its conjugates are real with $\lvert z-\mu'\rvert<2$, so the conjugates of the root turn off the real line and the degree doubles. The four-node transverse path has $\mu=\pm\varphi,\pm\varphi^{-1}$. At $z=1$ only the mode at pitch $1+\varphi$ expands, and the law is $\Phi_{10}(x)\,(x^4-3x^3+3x^2-3x+1)$, with stretch $2.15372$.

At $z=2$ on that same connected path **two** modes expand. The largest trace is $2+\varphi$, whose conjugate $2-\varphi^{-1}$ lies in $(-2,2)$. The radius is again Salem, now with law $x^4-5x^3+7x^2-5x+1$; the other expanding mode has its own quartic factor.

Two rows with the diagonal $B=I+e_1e_2^{\mathsf T}$ in every step have bands $2\cos\theta\pm2\lvert\cos(\theta/2)\rvert$, covering $[-9/4,4]$. Their transfer law is $x^2t(x+1/x)$ with $t(s)=s^2-(2z+1)s+z^2-2$, of discriminant $4z+9$. At $z=-2,-1,0$ both traces are in $[-2,2]$, so $r=1$. At $z=4$ the traces are 2 and 7, so $r=\varphi^4$ is quadratic. At $z=1,2,3$ the signs $t(-2)>0>t(2)$ and the nonsquare discriminant give one expanding pair and a quartic Salem radius. At $z\ge5$ both traces exceed 2: $t(2)=z(z-4)>0$ and the vertex is above 2. If the larger trace is integral the radius is quadratic; otherwise its conjugate also exceeds 2. Neither gives a Salem radius.

At $z=-n$, $n\ge3$, both transfer traces are nonreal. To get the **modulus** of the multipliers instead, take the two roots
$$S,A=\frac{n-2\ \pm\sqrt{n(n+4)}}2.$$
Here $S>2$ and $-2<A<2$ since $n+1<\sqrt{n(n+4)}<n+2$. Let $r+1/r=S$ with $r>1$, and $u+1/u=A$ with $|u|=1$. The four products $r^{\pm1}u^{\pm1}$ have reciprocal-pair traces with sum $SA=1-2n$ and product $S^2+A^2-4=n^2-2$. These are exactly the coefficients of $t$, so the two expanding multipliers both have modulus $r$. The square root is irrational by the same bounds, so $A$ is the other conjugate of $S$ and $r$ is quartic Salem. For example $z=-3$ gives $S=(1+\sqrt{21})/2$ and radius law $x^4-x^3-3x^2-x+1$, **not** the transfer law.

Thus this strip has a Salem **spectral radius** exactly at the integer pitches $z\le-3$ and $z=1,2,3$; only the latter three have a single expanding pair. The `strip_transfer` replay checks the signed ring identity, both quartic laws at $-3$, the diagonal classification through pitches $-8$ to $10$, and the four-row product at 1 and 2.

**Read the gains without tracking individual bands.** Keep the pitch fixed and vary the modulus of the boundary twist, $w=e^{s+i\theta}$. If $g_j\ge0$ is the log gain of reciprocal pair $j$ **per period**, the phase average is
$$L(s)=\frac{1}{2\pi}\int_0^{2\pi}\log|\det(zI-A(w))|\,d\theta
=\sum_{j=1}^k\max(|s|,g_j).$$
This is [Molinari's transfer sum rule, §5](https://pcteserver.mi.infn.it/~molinari/PUBBLICAZIONI/lyapunov_rev.pdf) for unimodular links. In the ring identity each factor $w-\lambda$ contributes $\max(s,\log|\lambda|)$ by Jensen's formula; subtract $ks$ for the factor $w^k$ and group reciprocal roots. Divide the gains by the period length for rates per column. $L(0)$ is the log **product** of the expanding magnitudes. For $s>0$ away from a corner the slope counts gains **below** $s$; each jump counts a gain with multiplicity, and the last corner locates the spectral radius on the log scale. The right slope at zero counts neutral pairs. Phases, direction of travel, and singular values are not measured.

For the two-row product at pitch 5, the traces 4 and 6 give distinct gains $\log(2+\sqrt3)$ and $\log(3+\sqrt8)$: slopes 0, 1, 2. For the diagonal strip at $-3$ both gains are $\log r$ from the quartic above: the slope jumps directly from 0 to 2. Equal radial growth does not imply equal multipliers.

A finite phase grid is an approximation. If every log modulus is at distance at least $d>0$ from $s$, the absolute error on $m$ equally spaced phases is at most $-(2k/m)\log(1-e^{-md})$ in exact arithmetic: multiplying the $m$ samples of each linear factor leaves a relative factor $|1-\eta|$ with $|\eta|\le e^{-md}$ after removing its dominant power. On a corner the logarithmic singularity is integrable, but an exact grid hit gives $\log 0$, not a finite sample. For example, the two-row product at pitch 3 hits a zero at $w=1$. Do not clip it to a noise floor or infer multiplicity from unresolved corners.

**How many signed ring readings recover the whole transfer law?** Keep the pitch $z$ fixed. For width $k$, the monic reciprocal polynomial $P(w)=\det(wI-T)$ has the form $w^kQ(w+w^{-1})$ with $Q$ monic of degree $k$: pair the terms of $w^{-k}P(w)$ and use the recurrence for $w^j+w^{-j}$ in $w+w^{-1}$. At each unit twist $w=e^{i\theta}$, the signed ring identity above gives
$$Q(s)=(-1)^k\Bigl(\prod_j\det B_j\Bigr)\det(zI-A(e^{i\theta})),\qquad s=2\cos\theta.$$
Keep the determinant's sign, including a zero reading. After subtracting $s^k$, the unknown polynomial has degree at most $k-1$: its values at $k$ distinct $s$ determine it by interpolation. Then each root $s_*$ of $Q$ yields the two multipliers solving $w^2-s_*w+1=0$, with multiplicity. This recovers phases and radii as a multiset, not eigenvectors or Jordan blocks. Opposite angles are the **same** sample: they have the same cosine and conjugate Hermitian ring pencils with identical real determinants. Unlike the radial log average, no phase integration is needed.

For an exact replay, `strip_ring` interpolates at $s=0,1$ for a two-row swapping link ($\det B=-1$), and at $s=-1,0,1$ for a three-row link with one diagonal edge ($\det B=1$). The readings come from the ring matrices; both recovered laws are checked against the independently propagated transfer matrices. One cosine can genuinely fail at width two: take $z=0$, $B=I$ and integer transverse blocks $H_1=I$ and $H_2=\left(\begin{smallmatrix}1&1\\1&2\end{smallmatrix}\right)$. Here $Q(s)=\det(-H-sI)$, giving $(s+1)^2$ and $s^2+3s+1$. At $w=\pm i$ both readings are 1. The first has radius one; the second has a trace root strictly between $-3$ and $-2$ and hence radius greater than one. This is a counterexample for integer pencils, not a claim that every restricted graph family needs $k$ samples.

## Can a ring carry a current without changing the pitch?

Join four identical stars by their hubs in a square with links of weight $g>0$. Give the hubs amplitudes $(1,i,-1,-i)$ or their conjugates. At each hub the two neighbors cancel. The arms see exactly the isolated star's pitch. Both waves give zero mean, the same intensity at every site and the same first hub reading. Yet the [signed current](#from-a-column-to-a-period) $-2g\,\mathrm{Im}(\bar a_j a_{j+1})$ is $-2g$ or $+2g$ on every link. Read two adjacent hubs in the same phase frame to tell which. This is adjacency current, not the speed of a reflection lap.

For $N\ge3$ copies of $T(1,2,c)$, $a_j=e^{ij\theta}$ closes at $\theta=2\pi k/N$. Subtract the three arms' first-site amplitudes per unit hub from the pitch $\mu$ to get the [hub balance](../../research/phase/salem/ladders.md#what-if-the-stars-share-one-hub) $B_c$. Thus for rank $n=c+4$,
$$B_c(\mu)=2g\cos\theta,\qquad \mu>2\ \text{exists exactly when}\quad 2g\cos\theta>B_c(2)=\frac{9-n}{6(n-3)}.$$
The [triangle](../../research/phase/salem/ladders.md#can-three-centers-keep-just-one-localized-upper-mode) has gains $2g,-g,-g$. The square has $2g,0,-2g,0$.

The quarter turns close precisely when $4\mid N$. They keep $\mu=2$ at rank nine. Above it they keep the isolated pitch $\mu=\sqrt\lambda+1/\sqrt\lambda$ for the star's Salem stretch $\lambda$. As the arm grows, $\lambda$ approaches plastic $\rho$. On [infinite arms](../../research/phase/salem/ladders.md#can-two-centers-communicate-at-the-plastic-limit) the phase turns around the ring while the squared amplitude falls by $1/\rho$ per step out each ray. At rank nine the branch slope in the periodic guide is $-2g/B'_5(2)=-3g/5$ at $\theta=\pi/2$, not zero despite the cancellation.

**Change one link.** Let $g_j>0$ join $j$ to $j+1$. To keep the isolated pitch with a nonzero hub pattern, require $g_{j-1}a_{j-1}+g_j a_{j+1}=0$. On an odd ring, stepping by two comes back with the opposite sign. On $N=2r$ hubs each parity goes round separately. Write $P,Q$ for the products of even and odd links. The round trips multiply the two starting values by $(-1)^rP/Q$ and $(-1)^rQ/P$. Both values must therefore vanish when multiplied by
$$D=P-(-1)^rQ.$$
So over the reals or complex numbers the two free amplitudes survive exactly when $4\mid N$ and $P=Q$. Changing one link breaks both; scaling its neighbor by the same factor restores both, though the amplitudes can change.

**What survives modulo $M$?** With invertible links put $d=\gcd(D,M)$. Each starting value can be any multiple of $M/d$, giving $d^2$ patterns on the even ring. At rank nine these specify full profiles at 2 when 6 is invertible, since the path determinants are $2,3,6$. For two patterns $x,y$, the current uses the signed area $x_0y_1-x_1y_0$. Every area vanishes exactly when $M\mid(M/d)^2$: use the two coordinate axes scaled by $M/d$ to attain that square. On a square modulo 25, links $(6,1,1,1)$ leave 25 patterns but no area. Changing to $(6,6,1,1)$ restores all 625 patterns and a unit area.

**Which way, with two real probes?** Take simultaneous readings now and again after $\Delta$. Keep the two readings at each hub together as a row, $u$ then $v$ in ring order. Use one steady tone, a common clock and calibrated polarities. With the convention $\Re(a_j e^{-i\omega t})$,
$$A=\det(u,v)=\sin(\omega\Delta)\,\mathrm{Im}(\bar a_0a_1).$$
The unknown start phase rotates both amplitudes together and drops out. For $0<\omega\Delta<\pi$ the current has sign **opposite** to $A$. At half a period each snapshot just negates the last. Start both waves on the square at $(1,0,-1,0)$: the entire tapes agree. Change the delay, not the tape length. This test does not separate mixed tones.

Given only $0<L\le\omega\le H$, wait $\Delta=\pi/(L+H)$, a quarter period at the band midpoint. Among delays before the first half turn this maximizes the worst area factor: the minimum sine is at an endpoint, and the smaller of $L\Delta$ and $\pi-H\Delta$ is largest when they agree.

**When to withhold the sign.** With that timing, exact zero area means zero current. With independent errors of at most $\epsilon>0$ per number, report *undecided*, not *stopped*, unless
$$|A|>\epsilon\max(\|u+v\|_1,\|u-v\|_1).$$
This cutoff is sharp. To reach zero area some $su+tv$ with $|s|+|t|=1$ must fit inside $[-\epsilon,\epsilon]^2$. Its determinant with $\operatorname{sgn}(s)v-\operatorname{sgn}(t)u$ is $A$ (choose either sign at zero), giving the bound. Conversely, for $A\ne0$ move both rows onto the line through the longer diagonal $w=u\pm v$. Each needs only $|A|/\|w\|_1$ per entry: move along a square corner direction whose determinant with $w$ has magnitude $\|w\|_1$. Thus $(2,0),(0,2)$ decide below one unit of error, but at one both could be $(1,1)$.

### When is half the third snapshot enough?

Suppose two successive snapshots of the two hubs are $P=(1,0)$ and $V=(2,3)$. You know the direction. How much current? If the tone is unknown, *any* step angle $0<\alpha=\omega\Delta<\pi$ fits those numbers. The two amplitudes in the starting frame are the entries of $P+i(V-P\cos\alpha)/\sin\alpha$. The current is $-6g/\sin\alpha$.

**Read just the second hub next.** At equal intervals the next pair is $W=sV-P$ with $s=2\cos\alpha$. The second hub gives $3s$; the first must give $2s-1$. Now divide $-2gA$ by $\sqrt{1-s^2/4}$, where $A=\det(P,V)$. This uses a steady tone with unknown amplitudes. If you already know the angle, skip the third reading.

In general ask at the larger $|V_j|$. With the first two snapshots exact, an error $e$ in $W_j$ changes the fitted $s$ by $e/V_j$ and the other prediction by exactly $eV_{1-j}/V_j$, at most $|e|$. The bound is attained at a tie. It protects one prediction, **not** the current near a half turn. If $V=0$, even both readings tell you nothing about $s$; you already know $W=-P$.

**What does the other reading buy?** A check. Even if the common setting changes at each step, including from 2 to 3, $\det(V,W)=\det(P,V)$. At 2 the differences are constant if you stay there; at 3 the two roots are reciprocal and real. The area survives the switch, not the steady-tone interpretation. Over the reals with $V\ne0$, equal areas say exactly that $W+P$ is a multiple of $V$. Try 2 at the first hub and 3 at the second. You read 9 and predict 5. The other hub actually reads 3.

**Modulo six even that check misses the switch.** The pair $(3,9)$ fits a common 5. Yet if a common setting is promised, neither hub alone recovers the pair: one sees $s$ modulo 3, the other modulo 2. Export their sum instead. Its coefficient 5 is invertible.

More generally, if the instrument can mix before charging, one linear reading $\ell(W)$ fixes the pair modulo $M$ exactly when
$$\gcd(\ell(V),M)=d=\gcd(V_0,V_1,M).$$
As $s$ varies, the pair takes $M/d$ values and the reading takes $M/\gcd(\ell(V),M)$, so equal counts mean no collision between distinct pairs. Bézout gives weights with $\ell(V)=d\bmod M$. If $d>1$, the pair is still recoverable but the setting is not.

If the readings arrive separately, keep the [possible settings](../../../src/experimental/rank/residues.rs).
Here `Residues::all(6).unwrap().observe(2, 4)` leaves 2 and 5.
`affine(4, 0)` returns only 2, so the fourth reading cannot distinguish
them. But `affine(3, 0)` returns $\{0,3\}$; a report of 3 leaves 5.
If you save just the fourth prediction, you lose the link between
each possible setting and its later reply.

For $r$ remaining settings write $x_j=x_0+(M/r)j$, $0\le j<r$.
Two reports $ax_j+b$ agree modulo $M$ exactly when $r$ divides
$a(j-j')$, or equivalently when $j-j'$ is a multiple of
$r/\gcd(a,r)$. There are $r/\gcd(a,r)$ attainable reports and precisely
$\gcd(a,r)$ settings behind each. This includes $a=0$ (all settings
agree) and $r=1$ (there is no ambiguity left). Skip a reading if $r$
divides $a$, unless you want to test the model. The
[held tip](growth.md#how-many-centers-can-one-held-tip-hide)
uses the same rule to skip a mirror.

Replay `cargo test --locked --offline --features experimental --example pump_entry coupled_plastic_hubs` for the triangle threshold, opposite currents, link repair and the probe choices.
