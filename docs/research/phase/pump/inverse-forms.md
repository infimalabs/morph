# Three different ways to invert a pump experiment

Running a tick backward asks **which states could have produced this landing?** Reading the reciprocal asks **how does the same state look on a different scale?** Negating the charge asks **what happens under another command?** Only the first attempts to undo time.

## 1. The backward tick branches

For a finite landing $y$, clear the denominator to get $2z^3-3yz^2+1+qy=0$ and exclude poles. At a simple rest $r$, substitute $r^3=qr+1$ to factor the inverse polynomial as $(z-r)^2(2z+r)$. Count $r$ only once; the double root does not mark two distinct histories.

### How many starts can the same held rest hide?

Fix the charge $q=-p$, $0<p\le2$, the native family and the exact number $n$ of accepted ticks. Read **only the positive rest of that family** as the final state. Allow signed starting states; exclude poles. The forward-family rest has exactly $n+1$ distinct possible starts. The reciprocal-family rest has exponentially many. These are counts at a single endpoint, not convergence rates or probabilities of hitting it.

**Forward family.** For $F(x)=x^3+px-1$ with positive root $r$, clearing the Newton landing equation at $r$ gives $(x-r)^2(2x+r)=0$. The predecessors are $r$ and $-r/2$. Every negative target has just one predecessor: on $x<0$ the tick increases strictly from $-\infty$ to $1/p$ and lands strictly above its input; nonnegative inputs land at or above $r$. Each backward depth adds exactly one more negative start to the chain. At $p=0$ both native maps coincide: the negative branch now runs up to $+\infty$ at the excluded pole $0$, and the same $n+1$ count holds.

**Reciprocal family.** Here $g(x)=x^3+ax^2-1$ at [drive](../../../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $a=-p$ has positive root $r>p$. Write $D=x-g/g'$, $s=2p/3$ and $b=D(p/3)=p/9-3/p^2<0$. The other predecessor of $r$ is $w=(p-r)/2<0$, since the cleared equation is $(x-r)^2(2x+r-p)=0$. The two poles at $0,s$ divide the dynamics:

- On $x<0$, $D$ increases from $-\infty$ to $+\infty$ and $D(x)>x$ (use $D'=gg''/(g')^2$). Every landing $y$ has a negative predecessor $A(y)$. Iterating $A$ decreases without bound: a finite limit would be a negative fixed point, but $g$ has none.
- On $0<x<s$, $D$ tends to $-\infty$ at both ends and increases then decreases about its maximum $b$. Thus **every $y<b$ has three distinct predecessors below $s$**: one negative and two positive. Inputs above $s$ land at or above $r$.

Choose $k$ so $A^k(s)<b$. The negative inverse is increasing, so from *every* $y\le s$ one can back up $k$ times, then choose any of three predecessors, all again below $s$. Start this construction at $w$ one step behind the rest. Distinct parents cannot share a child: a valid tick has just one output. Any leftover depth can be filled with negative predecessors. The number $C_n$ of exact starts therefore obeys

$$3^{\lfloor(n-1)/(k+1)\rfloor}\le C_n\le 3^n,\qquad n\ge1.$$

For **supersilver** ($p=2$), $b=-19/36$ and $D(b)=3473/68742>0>A(s)$, so $A^2(s)<b$: three backward steps suffice per fork. One fork you can check directly is landing $-1$, with starts $1,\,(-3+\sqrt{17})/4,\,(-3-\sqrt{17})/4$. The [native tick example](../../../../examples/pump_entry/mirror.rs) checks all three and the turning value with `pump_entry --mirror`.

**Information price.** After 31 ticks at $q=-2$, the forward rest has 32 possible starts; the reciprocal rest has **21,244,022** (exact count below). A fixed-length label identifying the start in the worst case needs 5 bits versus 25. In general the costs are $\lceil\log_2(n+1)\rceil$ and $\Theta(n)$ bits for fixed $p>0$; the three-way fork gives a lower bound, not an exact growth rate or a floating-point rollback algorithm. If **every** state stayed positive, both trees at their exact rest shrink to the constant trajectory: the only positive predecessor of $r$ is $r$ itself.

#### Count supersilver starts without listing them

For $p=2$, a finite partition gives the exact count at any depth. Keep $x<s=4/3$: the upper branch never returns there. Split at $0$ and at $c_i=D^i(2/3)$ for $0\le i\le14$. The next image $c_{15}>s$ escapes. In increasing order the interior cuts are

$$c_9,c_3,c_{10},c_4,c_{11},c_5,c_{12},c_6,c_{13},c_7,c_1,c_{14},0,c_8,c_2,c_0.$$

These cuts make **17 open intervals**. Each maps strictly monotonically across whole intervals, possibly escaping at either end. This follows from the cuts themselves: $c_i$ maps to the next orbit point, $0^-$ maps in the limit to $+\infty$, and $0^+$ and $s^-$ to $-\infty$. At the left end, $D(x)\to-\infty$ as $x\to-\infty$. The [integer replay](../../../../examples/pump_entry/histories.rs) certifies the order and escape by enclosing each image on a grid of $1/30{,}000{,}000$, rounding both ends outwards and checking the intervals never overlap or straddle a turning point or pole.

Start with one path per interval. At each tick send its count once to every interval its image covers. Any point inside a destination has exactly one inverse per incoming branch. The target $w=(2-r)/2$ lies between $c_{14}$ and zero ($2.20<r<2.22$ by substitution). No finite cut or its images can equal $w$: the cuts are rational, while $x^3-2x^2-1$ has no rational root. No boundary paths have been discarded. Add the counts for $w$ at depths $0,\ldots,n-1$, plus one for the constant rest. This counts distinct starts, not repeated visits to the rest.

`cargo run --features experimental --example pump_entry -- --histories 31` prints **21,244,022 signed starts, 25 identifying bits**. Depths 0 through 5 give $1,2,3,6,11,18$. The replay reports overflow rather than wrapping a count above `u128`; the recurrence itself is an integer identity.

#### How many histories become visible over the complex numbers?

At $q=-2,-1,0$, **both native families have exactly $(3^n+1)/2$ distinct complex starting states** that land at their own positive rest $r$ after $n$ ticks. The difference in the [real counts](#how-many-starts-can-the-same-held-rest-hide) is about *where* the starts lie, not how many there are in total. Because the coefficients and target are real, the nonreal starts come in conjugate pairs.

For either polynomial $P=F_q$ or $R_q$, extend $N(z)=z-P(z)/P'(z)$ to the complex sphere. At these three charges $P$ has three simple roots (its discriminant is $4q^3-27\ne0$). The numerator and denominator have no common zero, so $N$ has degree three: a target has three preimages **counting multiplicity**. A pole maps to infinity, and infinity stays there since $N(z)\sim2z/3$. Neither can be a hidden ancestor of a finite rest.

When do two of the three preimages coincide? Off the poles $N'=PP''/(P')^2$. Each root is fixed and is a double preimage of itself: $P''$ is nonzero there. The only remaining critical point is the inflection, $0$ for $F_q$ or $-q/3$ for $R_q$. At $q=-2,-1$ that point is rational, so all its iterates are rational or infinity. The positive rest is irrational (the monic integer cubic has no root among $\pm1$), so that orbit never reaches it. At $q=0$ the remaining critical point is the double pole at zero and also cannot reach $r=1$. All other poles are simple and infinity has local degree one. Thus, in the entire inverse tree of $r$, **only $r$ itself has fewer than three distinct predecessors**. It has two.

Start with $C_0=1$. Distinct parents have disjoint sets of children, and the rest occurs at every depth, giving $C_{n+1}=3C_n-1$. This gives the stated count, not $3^n$ distinct histories. For instance, after three neutral ticks the multiplicity is 27, but there are 14 distinct starts: four real and five nonreal conjugate pairs. At neutrality there is also an exact rotation symmetry: $N_0(\omega z)=\omega N_0(z)$ for $\omega^3=1$, so all three root trees are rotated copies. Neither the count nor this rotation measures basin area, fractal dimension or bitwise undo.

Run `cargo test --locked --offline --features experimental --example pump_entry complex_starts`. The [check](../../../../examples/pump_entry/complex_starts.rs) clears the neutral iterate's unity equation to an integer polynomial $p_n$, verifies $p_n=p_{n-1}^2s_n$ exactly over the rationals from $p_0=z-1$, and proves $(z-1)s_1\cdots s_n$ squarefree by reduction modulo $2^{61}-1$. At depths 1–3 the distinct counts are 2, 5 and 14. It also checks numerically that $-r/2$ reaches each cube root $r$ and the rotation $N_0(\omega z)=\omega N_0(z)$. Other charges require checking critical orbits anew; at a multiple-root charge even the rational map's degree can change.

## 2. A reciprocal changes the sensitivity, not the history

Where both charts are defined, $w=1/x$ gives $w'=(3w-qw^3)/(2+w^3)$. A large landing has a small reciprocal; a landing near zero has a large reciprocal. At a regular finite input pole the *limiting* reciprocal of the next state is zero, but there is no accepted affine step there. In particular the original program refuses $x=0,q=0$. At $x=0,q=-1$ the original step is legal and returns 1, even though the initial reciprocal is undefined. A discrete sign change does not imply that the instrument sampled a zero.

## 3. A below-unity station is not an undo command

From $1/2$ the +2 tick gives −1 and the −2 tick sends that to −1/5, not $1/2$. Reversing the sign and order of the commands is not a general inverse.

## What must be recorded to undo one tick?

With exact real arithmetic and the charge already known, **the landing sometimes identifies the old state on its own**. Otherwise record which of two or three sorted real predecessors was used. That is a branch choice, not a copy of the state. It does **not** guarantee bit-for-bit undo after rounding.

**Same branch, different bits.** At zero charge the exact tick is $N(x)=(2x+x^{-2})/3$. Take $a=5/4$ and the next binary64 number $b=a+u$, where $u=2^{-52}$. Both lie on the increasing branch $x>1$. Their exact landings differ, but both round to the same word. To see why, $N(a)=157/150$ lies $11u/75$ above its nearest binary64 value. On $[a,b]$, $x^3<2$, so $0<N'(x)=2(1-x^{-3})/3<1/3$. Even the larger landing is less than $(11/75+1/3)u=12u/25$ above that word, inside its half-ulp rounding boundary. This collision does not depend on how accurately the inverse cubic is solved.

The current [`earlier` example](../../../../src/experimental/pump.rs) checks that the native ticks agree too. A candidate can pass forward replay without identifying which start was committed. If the host knows the menu is exactly $\{a,b\}$, one extra bit saved **before** the tick distinguishes them; no decoder given only the common landing and branch can do so. For arbitrary inputs, a saved 64-bit state is sufficient, not a claim about the minimum. Run `cargo test --locked --offline --features experimental --doc pump::earlier`.
