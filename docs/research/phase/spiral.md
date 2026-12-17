# Which step turns and stretches at once?

The heptagon has no such unit. Plastic has one. The first Salem rung has one too, but it is not the step that takes a lap of the star.

## The step and the ring

**Proved.** Write a whole number of the law as a polynomial $A(t)$ in a root $t$. Its reading at a rest $z$ is $A(z)$. Multiplying by a unit $U(t)$ permutes the whole numbers, since the inverse belongs to the ring. At $z$ this sends

$$A(z)\longmapsto U(z)A(z).$$

A real multiplier stretches one axis, reversing it if negative. On a complex plane the multiplier turns by its argument and scales lengths by its modulus. Call the step a spiral, or loxodromic, on that plane if the multiplier is nonreal and its modulus is not one. Test **the value of the unit**, not just the rest.

- The [heptagon's three rests](one-ring.md) are real. Every unit acts by three signed scales. **Cited:** Dirichlet's unit theorem for orders gives two independent units up to sign. Negating the roots gives the 14-gon's roots. The substitution $t\mapsto t^2-2$ cycles the three by doubling the angle; its three powers exhaust the field automorphisms since the image of $t$ determines one. Permuting axes is not multiplication by a unit.
- For plastic, $\rho^3=\rho+1$. The two other roots are a complex pair (discriminant $-23$), of modulus $1/\sqrt\rho$ by the product of the roots. Multiplication by $\rho$ turns and contracts that plane.
- For $t^4=t+1$, the real roots lie in $(1,1.23)$ and $(-0.73,0)$ by substitution and the single turning point. Call them $t$ and $b$. The complex pair has squared modulus $1/|tb|>1$. This time the plane turns and expands. The law is irreducible modulo two: no root and no factor $x^2+x+1$. Both laws have unit constant term, so their roots are units.

## One arm growing

**Cited** from [the star](../../math/ladder/trees.md) and [its growth](../../math/ladder/growth.md). The three arm lengths are $1,2,n-4$. At rank eight the lap has no root off the circle. At nine the root 1 is double. At ten the stretch is Lehmer's number. From ten on, the stretch is a Salem number: it and its reciprocal are real, the other conjugates on the circle. The lap thus stretches and turns in **separate** readings. The stretch tends to plastic, whose own law has the spiral pair above. This is a change of law at the limit, not a sequence of points on the unit circle converging to a point inside it.

**Proved.** Already at ten, write $s$ for Lehmer's number and $L$ for its degree-ten law. The star identity gives

$$(x-1)L(x)=x^8(x^3-x-1)+x^3+x^2-1.$$

Differentiating at 1 gives $L(1)=-1$. Thus $s-1$ has inverse $[(L(x)-L(1))/(x-1)]_{x=s}$. At each circular conjugate $z$, the multiplier $z-1$ is nonreal. If $|z-1|=1$ then $\Re z=1/2$, making $z$ a sixth root of unity, impossible for degree ten. The same ring therefore gives a spiral without taking the rank to infinity.

## Which counts does a unit connect?

**Proved for exact readings.** Move a window along with all its points and a unit takes $N$ addresses to exactly $N$. There is no automatic rule changing $N$ to a larger count. A nonidentity unit fixes just address zero: $(U-1)A=0$ in a field. Where that address lands depends on the drawing.

- In the [counted cubic strip](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers), whole turns are discarded. Multiplication by the root does not even act on addresses modulo whole turns without choosing a representative: $A$ and $A+1$ give the same shares but their products differ by $t$, not a whole turn. Choose the representative with real reading $u$ in $[0,1)$. A fixed turn would require $(t-1)u$ whole; $1<t<2$ for both cubic roots used here, so $u=0$. Its rank is zero. In the ball its radius is $(1/(2N))^{1/3}$, not zero, and tends to zero. Multiplication neither preserves the reach strip nor supplies the new climb ranks.
- In the [direct quartic ball](cover-readings.md#what-if-the-other-roots-place-the-dot-without-a-chart), zero is the centre at every count. The positive reading selects $[0,1)$; the other three coordinates place the dot. Multiplication by $t$ takes that interval to $[0,t)$ and a ball to an ellipsoid. Going backward gives an exact inclusion instead: the interval shrinks to $[0,1/t)$ and the largest length factor is $1/|b|$. If the first $N$ places reach unscaled radius $R$, their inverse images all occur by the count of places through radius $R/|b|$, including ties. They need not be the first $N$ there. The common zoom to the unit ball comes after this selection.

## Can the quartic grow the whole ball from one dot?

**Yes, from zero.** The step is not $t$ but $t-1$. The law gives the addresses, their parent and all three coordinates. A round boundary, the order in which we show dots and the zoom to the unit ball are still choices. No coordinate is a count. This grows the **same** direct cover, not one with smaller holes.

### The parent and its four or five children

**Proved.** Use the quartic $t^4=t+1$ above. Write $A=k+at+bt^2+ct^3$ with whole coefficients and window reading $w=A(t)$ in $[0,1)$. The place consists of the real and imaginary parts at the upper complex root $z$ and the reading at the negative root $s$. The identity

$$(t-1)(t+t^2+t^3)=1$$

gives the inverse $\beta=t+t^2+t^3$ between four and five. Multiply by $\beta$ and subtract the unique whole number $d=\lfloor\beta w\rfloor$ that brings the reading back into the window. Thus each address has one parent. Its reverse branches, from a parent $B$ of reading $v$, are

$$A=(t-1)(B+d),\qquad d=0,1,2,3,\quad\text{and }4\text{ if }v<\beta-4.$$

Equality would put the child at the excluded endpoint 1. This is a test on the parent, not a choice of a fifth point to suit the count.

### Why one seed suffices

**Proved with a finite check.** The free coefficients $e=(a,b,c)^\mathsf{T}$ determine $k$ by the window. The parent changes them to $Te+w\mathbf1$, where

$$T=\begin{pmatrix}1&2&2\\1&1&2\\1&1&1\end{pmatrix}
 -\mathbf1\begin{pmatrix}t&t^2&t^3\end{pmatrix}.$$

Indeed the last coefficient becomes $k+a+b+c$, the middle adds $c$ to that and the first adds $b+c$. For the maximum absolute row sum, the first four powers of $T$ have norms below $1.531,1.410,.953,.482$. To check, substitute $(1220744,1490216,1819172)/10^6$ in the row. Each entry differs by less than $10^{-6}$ by bracketing $t$ between 1.220744084 and 1.220744085. The rounded matrix has power norms below $1.5302,1.4097,.9521,.4812$ by multiplication. Telescoping the difference of powers costs at most $4(1.531)^3(3\cdot10^{-6})<.00005$ in any of the four.

Four steps therefore leave at most $.482\|e\|_\infty+5$: the four window terms cost less than $1+1.531+1.410+.953$. This strictly decreases the largest absolute coefficient whenever it is at least ten. The [finite check](../../../src/experimental/quasicrystal/tests/parent.rs) takes **all** $19^3$ triples in the remaining box to zero in at most sixteen more steps, including excursions outside the box. The box certifies the rule once. It is not searched to deal the dots.

For that check and the fifth branch, the [window reader](../../../src/experimental/quasicrystal.rs) encloses the first three powers in units of $2^{-80}$ and requires both bounds to decide the same translate. To verify the three stored floors, bracket $t$ by $m/2^{100}$ and $(m+1)/2^{100}$ with $m=1547476971575551454208138955788$. The law changes sign and the corresponding powers at both endpoints give the same floors. The only recurrent edge is zero back to itself. Skip it and every address occurs along exactly one path.

### Where to stop

**Proved for exact readings.** Substitution gives $-.725<s<-.724$. Since $(t-1)(s-1)|z-1|^2=-1$, the parent contracts the plane by $\sqrt{(t-1)(1-s)}$ and the axis by $1/(1-s)$. Both are below $5/8$ but they differ. The reverse step turns the plane, flips the axis and expands them unequally, not by a similarity. Removing the digit moves the place by $d(1,0,1)$, of length at most $4\sqrt2$.

Every dot through radius $R\ge16$ therefore has its parent inside $5R/8+6\le R$. Start at zero. Pass over parents beyond this inner bound and drop children beyond $R$. No path back to an eligible dot is lost. A bounded window and bounded places contain only finitely many addresses, since the four independent real coordinates invert to bounded coefficients. Thus traversal ends. For smaller radii grow through 16 and cut back.

**Measured.** Start with the bulk radius rounded up plus 1.5. If short, one can enlarge the search; neither run needed it. Count digit trials without the skipped loop, then candidates passing the window before the radius cut. The ball count includes the seed.

| Requested | Radius | Digits tried | Candidates | In ball | Different addresses in order |
|---:|---:|---:|---:|---:|---:|
| 4,096 | 22.5 | 20,094 | 18,212 | 5,653 | 0 |
| 100,000 | 60.5 | 209,179 | 189,527 | 110,297 | 0 |

Recompute each place from its whole coefficients. As in the direct dealer, sort on binary64 squared length, then on $(k,a,b,c)$ in ascending order. There were no equal computed lengths in either ball. Every candidate squared length missed the outer cut by more than $10^{-8}$. These comparisons test the floating implementation, not a proof of exact radial order. Only after sorting does the replay call the direct dealer to compare each requested address. Extending the prefix keeps every unscaled point. The dealer divides by the greater of the bulk radius and the last retained radius, so **displayed** positions need not stay fixed.

```sh
cargo test --release --features experimental --lib quasicrystal::tests::parent:: -- --nocapture
```

## Does a spiral cover the ball better?

**Measured.** The crystal and plastic use the counted strips at all their rests, with the same ball chart. This is [the plastic reading compared with powers in the cube](../../../src/cover.rs), not plastic by powers. The quartic places dots directly. All six readings succeeded.

| Dots | Reading | Closest pair | Largest hole | Crowded dots |
|---:|---|---:|---:|---:|
| 100,000 | Crystal | 0.4043146 | 1.2244130 | 33 |
| | Plastic | 0.4826668 | 1.3439834 | 66,384 |
| | Quartic | 0.8211675 | 1.2836773 | 0 |
| 1,048,576 | Crystal | 0.3704510 | 1.1446407 | 121 |
| | Plastic | 0.4932939 | 1.5531364 | 158,493 |
| | Quartic | 0.8212625 | 1.2763049 | 0 |

Distances are in [spacings](ball-bands.md#what-is-read). A crowded dot has another centre closer than 0.75 spacings. The hole is the greatest distance in the closed ball to the nearest centre, read from the cells.

The quartic keeps every pair farther apart than the other two covers' closest pairs, yet the crystal leaves the smallest hole at both counts. Plastic improves the closest pair over the crystal but crowds thousands more dots. A spiral in the ring is not enough to predict either result. The quartic also changes the way the dots are placed, so its advantage in separation cannot be assigned to the spiral alone.

```sh
cargo test --release --features experimental --lib spiral_readings_in_the_ball -- --ignored --nocapture
```

## Two Salem windows

**Result.** A Salem lap gives a turn and a change of scale, but one orbit piles up at a point. The same number gives a different construction: use one reading as a window and the other three as ordinary coordinates. A second unit of the same ring gives a shrinking parent for every dot. Neither construction needs a pole or a counted radius.

**Proved.** Name the two laws by the absolute values of their discriminants. Divide by $x^2$ and put $y=x+1/x$.

| Law | Polynomial | In $y$ | Larger root $Y$ | Stretch $s$ | Turn |
|---|---|---|---|---:|---:|
| 507 | $x^4-x^3-x^2-x+1$ | $y^2-y-3$ | $(1+\sqrt{13})/2$ | 1.722084 | 130.646° |
| 275 | $x^4-3x^3+3x^2-3x+1$ | $y^2-3y+1$ | $(3+\sqrt5)/2$ | 2.153721 | 78.990° |

The second $Y$ is golden squared. In each row $Y>2$ and the other root $V$ lies between $-2$ and $2$. The four readings are $s=(Y+\sqrt{Y^2-4})/2$, $b=1/s$, $z=\exp(i\arccos(V/2))$ and its conjugate. The two quadratics in $y$ are irreducible. The square root defining $s$ cannot belong to the real quadratic field: under its other embedding the radicand is negative. Thus each quartic is irreducible. The first stretch is least among Salem quartics: the whole trace $a=Y+V$ is at least one, so $1\le (Y-2)(2-V)\le (Y-2)(Y+1)$, with equality throughout for 507.

### One point moved repeatedly

**Proved.** Extend the [four-coordinate integer rule](salem/ladders.md#which-lorentz-screw-does-the-integer-rule-itself-carry) to $F=(x-e)f$ for either quartic $f$ and $e=1$ or $-1$. Let $M$ multiply by $x$ modulo $F$. In the power basis put $B_{ij}=\operatorname{tr}(M^{|i-j|})$. Pairing evaluations at reciprocal roots gives

$$B(P,P)=2P(b)P(s)+2|P(z)|^2+P(e)^2.$$

The first term has one positive and one negative direction, the others three positive directions. Each product survives multiplication by $x$ exactly. The [integer replay](../../../src/experimental/quasicrystal/salem.rs) checks the whole matrix identity for the inverse lap and both signs, not just a few points. There is no rounding in the identity; fixed-size integer storage still has a limit.

The two null directions are the polynomials $F(x)/(x-r)$ for $r=b,s$, respectively: only the evaluation at $r$ survives. These are directions over the root field, not integer eigenvectors. The axis is $f$, supported at $e$. For a null point other than infinity divide by $P(b)$ to read

$$p=(\sqrt2\,\Re P(z),\sqrt2\,\Im P(z),P(e))/P(b).$$

Then $P(s)/P(b)=-\|p\|^2/2$. The lap multiplies the plane by $sz$ and height by $se$, exactly the [conformal motion](salem/ladders.md#a-shared-quartic-that-spins-and-scales-a-point) for $e=1$, with an extra reflection for $e=-1$. The axis sign is not another turn: preservation of a nonsingular form pairs eigenvalues with reciprocals, leaving at least one $±1$ in odd dimension. That limits the independent motions of **this lap**, not the number of coordinates one can read from different addresses.

**Measured.** Take the inverse lap toward zero with $e=1$. Start at coefficients $(0,1,3,1,-3)$ for 507 and $(0,1,1,3,-3)$ for 275, lowest power first. Both have zero form at every step checked. Each half-open shell between successive radii contains one orbit point. Report radius relative to its start and count per shell volume relative to the first shell.

| Inverse laps | 507 radius | Relative density | 275 radius | Relative density |
|---:|---:|---:|---:|---:|
| 1 | .580692 | 5.107 | .464313 | 9.990 |
| 4 | .113706 | 680.22 | .046477 | 9,960.34 |
| 8 | .012929 | 462,703.50 | .002160 | 99,208,399.20 |

**Proved.** Those ratios are $b^k$ and $s^{3k}$. A turn cannot compensate for that change of volume.

### Can the sum stand still while every ray moves forward?

**Proved.** In the [shared quartic's pole frame](salem/ladders.md#which-lorentz-screw-does-the-integer-rule-itself-carry), write $h=\log\lambda>0$ for the boost and $\theta$ for the turn. Use $(t,p,z)$ with complex transverse coordinate $p$ and squared norm $-t^2+|p|^2+z^2$. Start $m$ future null rays at equal energy on the equator, $\omega=e^{2\pi i/m}$. At forward tick $n$ they are

$$v_j=(\cosh nh,\ \omega^j e^{i\sigma_j n\theta},\ \sinh nh),\qquad 0\le j<m.$$

Every boost is forward. A sign $\sigma_j=-1$ reverses only the turn, not time or energy. Uniform signs give one common motion. Mixed signs prescribe different motions to labelled rays.

For the reversed set $S$, the transverse sum is $-2i\sin(n\theta)\sum_{j\in S}\omega^j$. Thus the centre stays on axis exactly when that subset balances, unless the sampled turn is a multiple of $\pi$. The full sum never stands still: its axial component is $m\sinh nh$. Divide the sum by the square root of minus its squared norm to get the finite centre. It is timelike since distinct future rays have negative inner product and at least two rays turn together. For a balanced set the centre is $(\cosh nh,0,\sinh nh)$, not the zero vector. This uses the stated energies, not just the directions.

**Three or seven?** Divide the indicator polynomial of $S$ by $\Phi_m$. Two assignments have the same transverse sum at tick one exactly when the remainders agree. For prime $m$, $\Phi_m=1+x+\cdots+x^{m-1}$, so two different indicators can differ by a multiple only if one is full and the other empty. Thus with calibrated phases and turn magnitude, one complex sum identifies **every mixed assignment** for three or seven. Extra phases cost precision.

| Phases | Sign assignments | Balanced | Distinct sums | Least separation of transverse means |
|---:|---:|---:|---:|---:|
| 3 | 8 | 2 | 7 | .505830 |
| 6 | 64 | 10 | 19 | .252915 |
| 7 | 128 | 2 | 127 | .023828 |
| 8 | 256 | 16 | 81 | .060135 |
| 12 | 4096 | 100 | 361 | .017540 |

**Exact enumeration**, with the last column measured at tick one in binary64. For seven the closest distinct means are about 21 times closer than for three. Errors below half the separation in complex norm still allow nearest matching.

**What else to read.** In the boundary chart $w=p/(t-z)$ the multiplier is $k=\lambda e^{i\theta}$ or its conjugate. The two uniform choices have identical $\Re w_0$, spatial sum and chart mean (zero) at every tick. But $C_n=\sum_j\omega^{-j}w_j$ has ratio $C_{n+1}/C_n=k$ or $\bar k$. A constant nonzero complex chart factor cancels; conjugating the chart and phase labels reverses the inferred sign. Sampling at a half-turn hides it even with labels. If just ray zero doubles its boost, the transverse sum remains zero under a common turn, but the chart sum becomes $(\lambda^{2n}-\lambda^n)e^{in\theta}$. Averaging after projection is a different observation.

For 6, 8 or 12, alternate the signs. Both parity classes balance. Exchanging them even leaves $C_n=m\lambda^n\cos(n\theta)$ unchanged. Weighting the same terms by $(-1)^j$ instead gives $\pm im\lambda^n\sin(n\theta)$, separating them. The subtraction is on readings, not a negative source.

**Scale check.** At curvature $-1/R^2$ the balanced centre travels $D=Rnh$. The angle $\psi$ of each ray to the forward pole satisfies $\cos\psi=z/t=\tanh nh$, hence $R\tan\psi=R\,\mathrm{csch}(D/R)$ for $n>0$. The pole is approached, never reached. Choosing $R=2\sqrt2$ supplies that prefactor by hand; changing $R$ changes lengths but not the angle. This identifies neither an E8 nor a Leech lattice.

[Forward replay](../../../examples/salem_exchange/screw/bundles.rs): `cargo test --locked --offline --example salem_exchange screw::bundles -- --nocapture`.

### A point at every admitted address

**Proved.** Now use the quartic alone. Keep all $A\in\mathbb Z[s]$ with $w=A(b)\in[0,1)$ and place them at $(\Re A(z),\Im A(z),A(s))$. This is **not** the null projection. Since $s$ is a unit, multiplying by it takes the set **onto** the window $[0,b)$: divide any address there by $s$ to go back. Its plane turns without growing; only the axis stretches. A round cut becomes an ellipsoid. The axis is distinguished even before the cut: every address in the plane $\Im A(z)=0$ has height in $[0,1)$. Indeed $A(z)=A(z^{-1})$ implies $A(s)=A(s^{-1})$ by irreducibility. There are no nonzero dots exactly on the axis, since $A(z)=0$ forces the whole address to vanish.

**A shrinking parent, proved.** Take $U=s(1-s)$ so the hidden multiplier $\delta=b(1-b)$ is positive. Both factors are units since $f(0)=1$ and $f(1)=-1$. In contrast $s^2-1$ has norm $f(1)f(-1)$, either $-3$ or $-11$, not a unit. The two plane scales $\sqrt{2-V}$ are 1.81735 and 1.27202. The axis reverses with scales $s(s-1)$ of 1.24349 and 2.48479. All exceed one, unlike the lap alone.

Given a dot, take $k=\lfloor w/\delta\rfloor$ and parent $A/U-k$. Its window coordinate is the fractional part of $w/\delta$. Since $\delta$ is .24349 or .24873 to five places, the digits are 0 through 4. The inverse linear part has largest scale $q<1$; subtracting the digit moves the point by at most $4\sqrt2$. Thus outside any radius greater than $4\sqrt2/(1-q)$ the parent moves inward, and every orbit eventually enters that ball. There are only finitely many seeds there: the fourth coordinate is bounded too and the embedding is a lattice. To reverse, take $U(\mathrm{parent}+k)$ and keep just the children in the window. This gives a parent rule, not five equally sized children or a similarity of the clipped ball.

**Proved separation.** The two factors $x^2-Yx+1$ and $x^2-Vx+1$ have resultant $(Y-V)^2$. Hence $\Delta=(Y^2-4)(V^2-4)(Y-V)^4$, giving $-507$ and $-275$. For the existing $x^4-x-1$ the resultant with $4x^3-1$ is $-256-27=-283$. The [norm bound](cover-readings.md#what-if-the-other-roots-place-the-dot-without-a-chart) gives distance greater than $\sqrt3/\sqrt[3]2$ before zoom, since a difference has hidden magnitude below one and nonzero integer norm. Divide by the bulk spacing $(\sqrt{|\Delta|}/2)^{1/3}$: the bounds are .61337, .67921 and .67597 respectively, rounded. **Cited:** the [quartic field table, page 2](https://sites.math.rutgers.edu/~tunnell/courses/571/571-f19/disc.pdf) gives minimum absolute field discriminant 275 for two real places and one complex pair. A power basis multiplies it by a squared index. Thus 275 maximizes **this bound** for such quartics, not necessarily the closest pair after a finite cut.

### Which window covers the ball?

**Measured.** The [test dealer](../../../src/experimental/quasicrystal.rs) takes the nearest addresses to zero and applies one common zoom as above. Squared distances and zoom use binary64. To reproduce the window words, bisect $f$ on $[0,1]$ 100 times with rational endpoints, retaining the positive sign on the left. For powers one through three, both endpoint powers times $2^{80}$ have the same floor. The dealer bounds the integer translate from both sides. The [ball replay](../../../src/experimental/fill/tests/bands/spiral.rs) uses the same closed-ball holes and spacings as the crystal comparison.

| Dots | Reading | Closest pair | Largest hole | Crowded |
|---:|---|---:|---:|---:|
| 4,096 | Crystal | .467915 | 1.117734 | 8 |
| | Direct quartic | .821263 | 1.245720 | 0 |
| | Salem 507 | .831765 | 1.259274 | 0 |
| | Salem 275 | .848464 | 1.222542 | 0 |
| 16,384 | Crystal | .365134 | 1.149475 | 16 |
| | Direct quartic | .821263 | 1.247859 | 0 |
| | Salem 507 | .832167 | 1.286838 | 0 |
| | Salem 275 | .848401 | 1.304717 | 0 |
| 100,000 | Crystal | .404315 | 1.224413 | 33 |
| | Direct quartic | .821168 | 1.283677 | 0 |
| | Salem 507 | .832167 | 1.335028 | 0 |
| | Salem 275 | .848464 | 1.266622 | 0 |

Salem 275 kept the closest pair farthest apart at all three counts, yet left the **largest** hole at 16,384. Crystal left the smallest hole each time. The direct quartic turns and changes plane scale with its defining root; neither Salem root does. The Salem windows gain that freedom from the second unit, not from taking more laps.

```sh
cargo test --release --features experimental --lib quasicrystal::salem -- --nocapture
cargo test --release --features experimental --lib salem_windows_in_the_ball -- --ignored --nocapture
```

## How far do neighbours reach out of a plane?

**Proved.** At one centre take the unit displacements $v_j$ to its $k$ nearest neighbours. For every unit normal $a$,

$$M=\frac1k\sum_j v_jv_j^\mathsf{T},\qquad
a^\mathsf{T}Ma=\frac1k\sum_j(a\cdot v_j)^2.$$

In an orthonormal eigenbasis the right side is a weighted average of the eigenvalues, with the squared coordinates of $a$ as weights. Its minimum is the least eigenvalue. Call this the **span**. It is zero exactly when the links lie in a plane through the centre, and at most $1/3$ since the trace is one. Read it **before** pooling centres: differently tilted planes can average to $I/3$ despite each having span zero.

**Controls.** Two perpendicular pairs in one plane give zero. The six axial neighbours of a cubic lattice give $I/3$, hence full span, yet that lattice still has sheets one spacing apart. Span ignores length. It cannot tell us a cell's volume or the largest hole.

```sh
cargo test --release --features experimental --lib local_span_in_the_ball -- --ignored --nocapture
```

**Measured.** With six neighbours, seven and fourteen both give nearly flat neighbourhoods by powers at the median, but not at their rests. At twelve neighbours that separation disappears: at 100,000, fourteen by powers even has the **highest** median span. All four deals use radius by order. Order alone does not explain the contrast.

Take the [first sample of 8,192 centres](ball-bands.md#which-way-the-sheets-lie), one per stratum of deal indices. The caps are the subset with $|y|>0.9r$ in the unit ball. Neighbours may lie anywhere. Every centre had at least fourteen neighbours within three spacings; none was dropped from span. Each span column gives the **tenth percentile / median** (sorted indices $\lfloor n/10\rfloor,\lfloor n/2\rfloor$ from zero). The [sheet gap](ball-bands.md#what-is-read) is the median in spacings on successful fits among those same centres; the number of fits follows it.

| Dots | Deal | Whole, 6 | Whole, 12 | Gap / fits |
|---:|---|---:|---:|---:|
| 100,000 | Crystal | .00100 / .19484 | .22851 / .26009 | 1.053 / 8135 |
| | 14 rests | .00190 / .19599 | .22226 / .25891 | 1.044 / 8134 |
| | 7 powers | .00014 / .00174 | .08033 / .23773 | 1.233 / 8127 |
| | 14 powers | .00041 / .00089 | .23836 / .27039 | 1.249 / 8127 |
| | Plastic at rests | .00005 / .10996 | .00127 / .23167 | 1.188 / 8146 |
| | Direct quartic | .09536 / .15899 | .24063 / .25912 | .959 / 102 |
| 1,048,576 | Crystal | .00013 / .19524 | .22558 / .25993 | 1.059 / 8183 |
| | 14 rests | .00022 / .18836 | .22083 / .25391 | 1.050 / 8187 |
| | 7 powers | .00011 / .00036 | .00050 / .25035 | 1.148 / 8182 |
| | 14 powers | .00010 / .00062 | .15612 / .25974 | 1.179 / 8177 |
| | Plastic at rests | .00001 / .13886 | .13407 / .24989 | 1.098 / 8173 |
| | Direct quartic | .09536 / .15899 | .24171 / .25912 | .959 / 45 |

| Dots | Deal | Caps, 6 | Caps, 12 | Gap / fits of sampled |
|---:|---|---:|---:|---:|
| 100,000 | Crystal | .00347 / .19819 | .23941 / .26691 | 1.054 / 720 of 762 |
| | 14 rests | .00575 / .18773 | .23729 / .26458 | 1.047 / 792 of 833 |
| | 7 powers | .00311 / .15279 | .21874 / .26873 | 1.104 / 741 of 790 |
| | 14 powers | .00304 / .15774 | .22171 / .26071 | 1.106 / 779 of 818 |
| | Plastic at rests | .00078 / .00240 | .00173 / .08307 | 1.579 / 762 of 799 |
| | Direct quartic | .09536 / .15899 | .24063 / .25912 | .959 / 7 of 848 |
| 1,048,576 | Crystal | .00067 / .18296 | .22971 / .26071 | 1.048 / 787 of 796 |
| | 14 rests | .00084 / .18519 | .23008 / .26237 | 1.049 / 812 of 816 |
| | 7 powers | .00033 / .10881 | .01371 / .24932 | 1.108 / 817 of 826 |
| | 14 powers | .00019 / .00158 | .00255 / .25587 | 1.179 / 749 of 760 |
| | Plastic at rests | .00008 / .00046 | .00023 / .00133 | 1.752 / 809 of 827 |
| | Direct quartic | .09536 / .15899 | .24063 / .25912 | .959 / 5 of 772 |

Order by squared distance, retaining box order on equality. Only the direct quartic had cutoff ties within a relative $10^{-12}$: 1,442 / 2,369 at six / twelve neighbours at the smaller count, 1,428 / 2,415 at the larger. Each was an isolated pair of unit links whose sum had length below $10^{-10}$, checked by the replay. Exchanging them changes any mean squared projection by less than $2\cdot10^{-10}/k$, since reversing a link leaves its square unchanged.

The quartic's advantage survives both neighbourhood sizes **in the low tail**, not at the median. Its small fitted gap describes almost none of the sample: just five fits in the larger caps. At that count fourteen by powers reaches .25587 at the cap median with twelve neighbours but only .00255 at the tenth percentile. Compare the [polar distances](ball-bands.md#what-keeps-the-poles-even) and [whole-ball holes](#does-a-spiral-cover-the-ball-better): the quartic improves the closest pair over crystal, not the largest hole. It changes both the law and the placement. [Reading three independent turns through the same chart](ball-bands.md#a-third-turn-instead-of-order) is a different test.

## What if the same radii go to different rays?

**One dot per volume slot does not fix the local sheets.** Keep all the rays, and keep all the radii. For fourteen by powers at 100,000, shuffling which ray receives each radius takes the median six-link span from .00089 to .12661. Yet the twelve-link span falls and far more centres have a close neighbour.

**Measured.** The indexed assignment gives increasing radii to successive rays: [rank by climb at rests, index by powers](ball-bands.md#does-rank-put-the-sheets-there). For **golden**, sort the ray labels $i$ by the unsigned words `turn::golden(i)` and give out the same slots in that order. For **shuffled**, start again in label order. Swap each position $i$ from the last down to one with `turn::rank(word, i+1)` using successive xorshift words (left 13, right 7, left 17, seed `0x13ba0d57`). Use the same permutations for all four deals at a count. The [replay](../../../src/experimental/fill/tests/bands/directions/span.rs) checks each pair of angular shares bit for bit and that the distinct volume words are each assigned exactly once.

Each entry is **median span at six / at twelve / crowded centres / probe distance**.

- Span and crowding use the same **8,192** ray labels per row, the first stratified sample above. No missing spans or cutoff ties. Count a centre if any other dot lies within .75 spacings, strictly. These are sample counts, not whole-ball totals.
- Probe distance is the root mean square distance to the nearest dot in spacings, **not** the largest hole. Use the same 8,192 points for all rows, from triples of uniform shares in the ball chart (top 53 bits of the same generator, seed `0x93bfe849`). Every nearest distance was below the three-spacing search radius.

| Dots | Deal | Original | Golden | Shuffled |
|---:|---|---:|---:|---:|
| 100,000 | 7 rests | .19484 / .26009 / 3 / .496979 | .13439 / .18424 / 6,685 / .616112 | .12802 / .18788 / 6,719 / .588866 |
| | 14 rests | .19599 / .25891 / 2 / .497550 | .14898 / .21092 / 6,256 / .568575 | .12771 / .18796 / 6,738 / .586975 |
| | 7 powers | .00174 / .23773 / 4,958 / .530655 | .00034 / .00084 / 7,964 / .676419 | .12809 / .19017 / 6,696 / .588480 |
| | 14 powers | .00089 / .27039 / 514 / .516872 | .00014 / .00094 / 7,729 / .675003 | .12661 / .18897 / 6,714 / .590641 |
| 1,048,576 | 7 rests | .19524 / .25993 / 1 / .496554 | .11510 / .16927 / 7,035 / .606142 | .12584 / .18725 / 6,733 / .590193 |
| | 14 rests | .18836 / .25391 / 1 / .495331 | .13419 / .19914 / 6,862 / .578568 | .12703 / .18682 / 6,738 / .586538 |
| | 7 powers | .00036 / .25035 / 1,003 / .519065 | .00035 / .00324 / 8,160 / 1.188533 | .12677 / .18798 / 6,728 / .588033 |
| | 14 powers | .00062 / .25974 / 2,935 / .513649 | .00004 / .00130 / 7,892 / 1.069019 | .12804 / .18789 / 6,680 / .588800 |

By powers, golden makes even the twelve closest links nearly planar at the median. Shuffling raises the six-link span by powers but lowers it at rests. All sixteen changes increase both sampled crowding and probe distance. These two permutations show that the pairing matters. They do not establish that the original pairing is optimal, or that disrupting a local plane improves coverage.

```sh
cargo test --release --features experimental --lib same_radii_on_different_rays -- --ignored --nocapture
```
