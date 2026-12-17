# Which small laws contain which others?

**Seven fits inside each of the last three laws.** The difference is the other factor. In one case it is golden itself: three coordinates can all grow by the golden ratio while the three hidden coordinates all shrink by its reciprocal. That is an exact similarity of the readings. It says nothing yet about the largest hole in a ball.

**How to read the map.** Each row says $x^d=q(x)$, with $d=r+2p$ for $r$ real rests and $p$ complex pairs. So the formula for $q$ is also the [delay and shear](nested-centres.md#the-same-move-with-one-more-delay): shift the coefficients one place, take the last coefficient $c$ off the end, then add $c$ times the coefficients of $q$ in ascending order. The new first entry is $q(0)c$. This is a signed cycle and a shear except for 28, which multiplies the returned register by seven and is **not** a unit step.

**Proved** by the [whole-number replay](#checking-the-map): the discriminant $D$ of the power basis, the signature, the folds and the forms. **Cited:** bold discriminants attain the least absolute field discriminant of their signature, by [NumberDB, table T160](https://numberdb.org/T160) (degrees two through four and the totally real six). This is a minimum for a signature, not a ranking of covers. **Measured:** the last column points to the actual comparisons. Where there is no such deal it links field data or a tested identity instead.

| Law | Feedback $q(x)$ | $D$ | $(r,p)$ | Smaller ring or change of generator | [Midpoint](#which-ticks-line-up) | Form | Reading and evidence |
|---|---|---:|---|---|---|---|---|
| Golden | $1+x$ | **5** | 2,0 | none | (0,2,3) | $N_2$ | [disk by powers](../../../viz/docs/sources.md#fixed-plastic-disk) |
| Sixth turn | $-1+x$ | **−3** | 0,1 | none | none: periodic | $N_2$ | [six-step return](../../atlas/harm.md), not a cover |
| Plastic | $1+x$ | **−23** | 1,1 | none | (0,5,7) | $N_3$ | [powers](cubic-box.md), [plane ordered by real rest](nested-centres.md) |
| Plastic squared | $1-x+2x^2$ | **−23** | 1,1 | plastic $=x^2-x$ | none | $N_3$ | [powers, `-2 1 -1`](cubic-box.md) |
| Supergolden | $1+x^2$ | −31 | 1,1 | none | none | $N_3$ | [powers](cubic-box.md), [plane tile](rauzy-tiles.md) |
| Supersilver | $1+2x^2$ | −59 | 1,1 | none | none | $N_3$ | [ball by powers](ball-bands.md) |
| Seven | $1+2x-x^2$ | **49** | 3,0 | none | none | $N_3$ | [crystal at rests](rounding.md), [powers](cubic-box.md) |
| Fourteen | $-1+2x+x^2$ | **49** | 3,0 | seven $=-x$ | none | $N_3$ | [both orders](fourteen.md) |
| Third clock, `-3 -4 -1` | $1+4x+3x^2$ | **49** | 3,0 | seven $=x^2-4x-2$ | none | $N_3$ | [three turns](one-ring.md#a-share-from-each-of-three-laws) |
| Two complex pairs | $-1-x+x^2+x^3$ | **117** | 0,2 | sixth turn $=x^2-x^3$ | none | $2/2$ | [two planes](https://www.lmfdb.org/NumberField/4.0.117.1), no cover measured here |
| Golden Salem | $-1+3x-3x^2+3x^3$ | **−275** | 2,1 | golden $=2-2x+3x^2-x^3$ | none | $2/2$ | [turn, axis and window](spiral.md#two-salem-windows) |
| Small Salem | $-1+x+x^2+x^3$ | −507 | 2,1 | $y=1+2x+x^2-x^3$, $y^2=y+3$ | none | $2/2$ | [turn, axis and window](spiral.md#two-salem-windows) |
| One more delay | $1+x$ | −283 | 2,1 | none | none | $N_4$ | [direct ball](spiral.md) |
| Four real, with golden | $-1-x+3x^2+x^3$ | **725** | 4,0 | golden $=2x+x^2-x^3$ | none | $2/2$ | [one hidden reading](cover-readings.md#does-hiding-one-reading-of-a-law-remove-a-lattices-sheets) |
| Four rests | $-1+x+4x^2$ | 1957 | 4,0 | none | none | $N_4$ | [two reaches](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers) |
| Seven with golden | $1+2x-7x^2-2x^3+7x^4+x^5$ | **300125** | 6,0 | $t,g$ below | none | $2/3$, $3/2$ | [six real readings](https://www.lmfdb.org/NumberField/6.6.300125.1), [round golden ball](twenty-one.md#golden-joined-to-seven) |
| Twenty-one | $-1+8x-8x^2-6x^3+6x^4+x^5$ | 453789 | 6,0 | seven $=x^3-3x$ and $w$ below | none | $2/3$, $3/2$ | [round split and walk](twenty-one.md) |
| Twenty-eight | $7-14x^2+7x^4$ | 1075648 | 6,0 | seven $=2-x^2$, $(7x-6x^3+x^5)^2=7$ | none: nonunit | $2/3$, $3/2$ | [direct ball](twenty-one.md), [third turn](one-ring.md#what-the-next-half-angle-breaks) |

## Same addresses, different steps

**Proved.** A fold names *a* rest of the smaller law, not necessarily the one used to open a window. In the third clock the inverse substitution is $x=t^2-t-1$ for seven's $t$. In fourteen the sign change is its own inverse. [Changing the order of the rests](one-ring.md) can change the cover even in the same ring.

Plastic gives a stronger distinction. If $\rho^3=1+\rho$ and $y=\rho^2$, then $y^2=y+\rho$, so **both power bases recover the same whole addresses without division**. In the same coefficient frame multiplication by $y$ is two plastic steps. The real multiplier squares; on the drawn complex plane the angle doubles and the length multiplier goes from $1/\sqrt\rho$ to $1/\rho$. A powers dealer instead asks for the steps $1/\rho^2,1/\rho^4$ rather than $1/\rho,1/\rho^2$. The first pair shares one step with the second, not the whole orbit. Nor is changing to the basis $1,y,y^2$ an orthogonal change: its last column is $(0,1,1)$. Compare the [coefficient turn with the projected turn](nested-centres.md#which-turn-follows-the-golden-stretch).

## Which ticks line up?

**Only golden and plastic have a midpoint among the eighteen steps above.** Take a nonzero address $A$ and read $A,xA,x^2A,\ldots$ in one fixed frame. A midpoint at $(0,m,n)$ requires **three distinct addresses** with $2x^m A=A+x^n A$. Returning to the same address three times does not count. These are orbit ticks, **not** the dealer's indices. The property belongs to the step: plastic squared loses even the line, and the golden step inside the sextic [has a midpoint](twenty-one.md#can-two-shortest-links-make-a-golden-midpoint) although the listed sextic generator has none. Likewise one generator of seven does not test products of two independent units.

**All lines for plastic.** Write $\rho>1$ for its real root and $\beta$ for its upper complex root, with $q=|\beta|=\rho^{-1/2}$. Shift the first tick to zero and put $n=m+k$ with $m,k>0$. In the fixed complex plane the starting reading is nonzero, so alignment makes $s=(\beta^m-1)/(\beta^n-1)$ real. It must be rational: anything irrational in the cubic field generates the field, which is not real in this embedding. Thus conjugation gives the same fraction at $\rho$ and hence in the whole address. Conversely any line in the addresses projects to a line here. This excludes a pure growth-axis seed with zero complex reading; it cannot occur for a nonzero whole address.

Since $0<s=(\rho^m-1)/(\rho^n-1)<q^{2k}$, the equality $1=\beta^m+s(1-\beta^n)$ requires

$$1<q^m+q^{2k}+q^{m+3k}.$$

The sum decreases in either index. On $m+k=15$ it is convex in $m$, and even at $q=87/100$ both ends $(1,14),(14,1)$ give less than one. This is an upper bound on $q$ because $x^3-x-1$ is negative at $(100/87)^2$ and increasing above one. Hence $n\le14$. Reduce each $\rho^i-1$ for $1\le i\le14$ to three coefficients and divide by their positive gcd. They point forward at $\rho$, so opposite signs cannot give another match. Only two directions repeat:

| Primitive direction | Ticks | Multipliers | Fraction from tick zero |
|---|---|---|---|
| $(0,1,1)$ | 5 and 7 | 1 and 2 | $1/2$ |
| $(2,4,3)$ | 13 and 14 | 3 and 4 | $3/4$ |

Thus $2x^5=1+x^7$ and $4x^{13}=1+3x^{14}$. Each pair of offsets is coprime: **any integer stride of magnitude greater than one removes every plastic alignment**. Changing the [projection](trading-places.md#does-the-midpoint-return) or [wrapping a turn](trading-places.md#does-the-dealer-keep-the-half) is a different question.

**Why the midpoint search stops.** A nonzero seed cancels in a field, so the law must divide the relation, which then holds at every root. A sixth turn is periodic: average the squared length over its six steps to put the orbit on a strictly convex sphere. For 28 the constant seven cannot divide the first nonzero coefficient of any midpoint relation ($\pm1$ or $\pm2$). Every remaining row is a unit with roots both outside and inside the unit circle. The earliest tick cannot be the midpoint: at an inside root two positive powers cannot sum to two. Reversal excludes the latest.

Thus $H=x^{m+k}-2x^m+1$ must vanish. At each root $z$, $2-z^k=z^{-m}$ has modulus at most three (use the left side inside the circle and the right outside). The product of those moduli is one, so at any outside root of modulus $r$, **$r^m\le3^{d-1}$ and $r^k<3$**. For every row except the sixth turn and twenty-eight the absolute trace of $x^{16}$ is at least $5d$: sum coefficient $i$ of $x^{16+i}$ for $0\le i<d$, the diagonal of multiplication by $x^{16}$. Hence some $r^{16}\ge5$. Since $5^{11}>3^{16}$ and $d\le6$, every such row ends at **$m\le54$, $k\le10$**.

**All unit cubics.** For an irreducible $P=x^3+ax^2+bx+c$ with $c=\pm1$, a real root is different from $\pm1$. Reverse if needed to give it modulus $r>1$. For every outside root, $r\le r^k\le2+1/r$, so $r<5/2$. The inverse roots obey the same bound by reversing time. Summing roots and inverse roots gives $|a|,|b|\le7$. At the sign $e$ of the chosen real root, $1\le|P(e)|<(r-1)(7/2)^2$, so $r>53/49$. Powers 29 and 15 of this lower bound exceed nine and three respectively. Exclude rational roots $\pm1$, check $m\le28$, $k\le14$, then include each reversal $(bc,ac,c)$ with $m$ replaced by $n-m$. This leaves exactly six oriented laws:

| [Lab cubic](../../../viz/docs/sources.md#custom-cubics) | Entry | Midpoint | Reversed entry | Midpoint |
|---|---|---|---|---|
| Plastic | `0 -1 -1` | $(0,5,7)$ | `1 0 -1` | $(0,2,7)$ |
| Tribonacci | `-1 -1 -1` | $(0,3,4)$ | `1 1 -1` | $(0,1,4)$ |
| Sign-alternated supergolden | `1 0 1` | $(0,5,7)$ | `0 1 1` | $(0,2,7)$ |

Only the forward plastic and tribonacci entries have a real root above one and pass the Lab's by-powers constructor. The shared seven-tick relation factors as $(x-1)(x^3-x-1)(x^3+x^2+1)$. Compare [Schinzel's exceptional ratios, quoted by Pintér and Ziegler, Lemma 2](https://arxiv.org/abs/1005.3624); the finite proof does not use the theorem.

**Outside the table.** Test only factors present in the seed. All must agree on the same ticks.

* For $d\ge2$, multiplying $x^d-x^{d-1}-\cdots-1$ by $x-1$ gives $x^{d+1}-2x^d+1$. With the growing root active its positive powers order the ticks. That root satisfies $\sum_{j=1}^d r^{-j}=1$, hence $r\ge\varphi>\sqrt2$. Then $r^k=2-r^{-m}<2$ forces $k=1$ and fixes $m=d$.
* A periodic addition of order $h$ requires $h$ to divide both offsets by equality in the triangle inequality. Only constants survive the coprime shapes above. Active reciprocal roots $z,1/z$ require both $z^a+z^b=2$ and $z^{-a}+z^{-b}=2$ for offsets from the midpoint. Thus $z^{a+b}=1$ and both powers equal one, impossible for a nonperiodic root.
* Repeated roots can change the answer. At $T=I+D$ with $D^3=0$, a nonconstant orbit is linear in time if $D^2A=0$, giving all equal time gaps. Otherwise $DA,D^2A$ are independent (apply $D$), so both time and its square would have to average, impossible at distinct ticks. For $C+(-1)^j(U+jV)$ from an active double root at $-1$ with independent $U,V$, comparing their coefficients forces equal parity and equal time gaps, hence exactly even gaps.

**Replay.** Run `cargo test --features experimental --lib bands::midpoints`. The [whole-number checks](../../../src/experimental/fill/tests/bands/midpoints.rs) shift and feed back through tick 64 for the sixteen bounded searches and 42 for cubics. Products and shifts are checked in signed 128 bits; every stored coefficient has magnitude below $2^{126}$, leaving room to double and subtract one. The large rational comparisons split into smaller powers before clearing denominators.

## Three joins with seven

**Proved.** For the least totally real sextic take

$$t=-5-10x+10x^2+15x^3-2x^5,\qquad g=-4-19x+13x^2+29x^3+x^4-4x^5.$$

Then $t^3=1+2t-t^2$ and $g^2=1+g$. Their six products $t^i g^j$, $0\le i<3$, $0\le j<2$, give the whole power lattice: their trace matrix is a tensor product because all pairs of readings occur. Its determinant $49^2\cdot5^3=300125$ is the original determinant, so the index is one. Equivalently write every address as $a+gb$ with $a,b$ heptagon addresses. One golden step is just $(a,b)\mapsto(b,a+b)$. Group the six readings by the value of $g$: one triple scales by $\varphi$, the other by $-1/\varphi$. This is a field inside the real 35-gon field, not the full list of 35-gon readings.

This embedded step [gives a midpoint at tick two](twenty-one.md#can-two-shortest-links-make-a-golden-midpoint), but two shortest links can never meet there.

For twenty-one the quadratic instead has $w=-1-6x+4x^2+5x^3-x^4-x^5$, $w^2=w+5$. The round step is $2+w$, not golden. For twenty-eight the quadratic is generated by $\sqrt7$. Neither quadratic is golden. Do not transfer the tensor **basis** to these two fields: $49^2\cdot21^3$ and $49^2\cdot28^3$ are each $7^2$ times the corresponding power discriminant. Products span only one in seven addresses.

## What the units keep

**Proved.** $N_d$ multiplies all $d$ readings of an address, counting a complex pair as its squared modulus. It is the determinant of multiplication, hence integral and multiplicative. A unit and its inverse have integer determinants whose product is one: units preserve the absolute form, norm-one units the signed form. In particular a cubic form is not a Euclidean length.

Here $m/n$ means first take a relative norm of degree $m$ over the smaller field of degree $n$, then its $N_n$. For example, for a pair $x,x'$ above the same reading the relative quadratic is $(a+bx)(a+bx')=a^2+(x+x')ab+xx'b^2$. A general unit multiplies this by its own relative norm, a unit downstairs. Only relative norm one fixes it unchanged. This qualification matters for a dilation: it can preserve the final product while enlarging three of the factors.

## Checking the map

Run [the whole-number replay](../../../src/experimental/fill/tests/bands/laws.rs) from the root. The determinant and polynomial operations refuse overflow rather than wrap.

```sh
cargo test --locked --offline --features experimental --lib bands::laws:: -- --nocapture
```

**Proved.** Newton sums fill the matrix $\operatorname{Tr}(x^{i+j})$; its determinant is the squared Vandermonde. Each real reading contributes one positive square to the trace of a square and each complex pair contributes one positive and one negative. Thus sign changes of successive leading minors starting at one count complex pairs by symmetric elimination. The isolated zero in the delay quartic lies between opposite signs: its two-by-two pivot has negative determinant. The replay checks that condition and reduces every displayed fold by the larger law in whole numbers.

**Why the list of smaller fields stops there.** Ignore the rational field and distinguish fields, not suborders of the same degree. The quadratic discriminants are nonsquares, and none of the monic cubics has a rational root (test $\pm1$). The quartics have no such root either. In an integral quadratic factorization the constants must be $\pm1$. For the delay quartic the sum and difference of the middle coefficients would have opposite parity; for 1957 the linear and cubic coefficients would have to agree up to sign. For the other four, solving for the middle coefficients requires square roots of $-3,5,13,5$ respectively in table order, all irrational. In each sextic the replay exhibits roots of irreducible laws of coprime degrees two and three, so even a single root generates degree at least six. Seven's cubic is cyclic since its discriminant is a square; each join therefore has cyclic group of order six and just one subfield of each proper nontrivial degree.

Subfield degrees divide the degree. This excludes any intermediate field in degrees two and three. For a quadratic inside a quartic, its field discriminant squared must divide the power discriminant by the discriminant tower formula and the square of the order index. Both 283 and $1957=19\cdot103$ are squarefree. The other quartics have the indicated quadratic and cannot have a second: two would give a biquadratic field, with square discriminant since all permutations of the four conjugates would be even. None of the four discriminants is square.
