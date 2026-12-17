# Recurrence steps, strides and switches

Start with a law on consecutive counts. Taking its inverse, sampling it at a stride and alternating it with a second law are three different operations.

## When addition or subtraction is a shift

Let $\phi,\rho>1$ solve $\phi^2=\phi+1$ and $\rho^3=\rho+1$. On the **quadratic** golden and cubic plastic laws respectively:

| History | Add its next value: $(E+1)s$ | Subtract its current value: $(E-1)s$ |
|---|---|---|
| Golden | $E^2s$ | $E^{-1}s$ |
| Plastic | $E^3s$ | $E^{-4}s$ |

For example $\rho^4=\rho^2+\rho$ and $\rho^5=\rho^2+\rho+1$, so $\rho^4(\rho-1)=1$. On a plastic history whose first three values are $(1,2,3)$, the next three are $(3,5,6)$: the difference $6-5$ recovers the value four ticks before the 5. Integer undo works because the constant term of each monic law is a unit; the **particular delays** are additional identities, not a consequence of invertibility alone. [Power identities and two-term partitions](../../research/handbook/arithmetic.md)

Multiplication has a different advantage: [golden and plastic powers meet only at one](../scale.md#why-the-powers-meet-only-at-one), so each mixed product $\phi^a\rho^b$ has a unique pair of net counts: $(2,-1)+(-1,1)=(1,0)$ multiplies back to $\phi$. The order of the moves is lost. Irrational $\log\phi/\log\rho$ makes signed log scales dense, **not** safely decodable at fixed measurement precision. [Coverage versus separation](../../proofs/frame/scales.md#can-a-pair-of-powers-approximate-a-scale-chosen-later)

<a id="one-coefficient-pulse-reads-a-hidden-coordinate"></a>

### Which coordinate does changing one coefficient reveal?

Keep the same meter throughout: on the triple $(i,j,k)$ read only $i+j$.
Use the [signed cubic](../pump/unified.md#one-law-two-coefficients) $x^3+ax^2+bx-1$:
one tick takes the state to $(j,k,i-bj-ak)$. The first three meter readings are
$$u=i+j,\qquad v=j+k,\qquad w=k+i-bj-ak.$$
Only the **first** transition's coefficients enter $w$. Eliminating $i,k$ gives
$$w-u-(1-a)v=(a-b-2)j.$$

On the line $a-b=2$, the next reading is determined by the preceding two.
For fixed coefficients there, the pair of readings is an autonomous rank-two clock:
$(u,v)\mapsto(v,u+(1-a)v)$. All triples $(u-j,j,v-j)$ give those same readings,
with exactly one integer $j$ free. In particular $(1,-1,1)$ changes sign at each
tick and sounds like zero forever. One signed word $j$ kept at the marked epoch
recovers the triple; a bit recording its sign does not give its magnitude.

**Check the step and the meter separately.** For this fixed golden
companion, $T(i,j,k)=(j,k,i+2j)$ and $M(i,j,k)=i+j$. Convert by
$B(i,j,k)=(u,v,j)$. The new step is
$T'(u,v,j)=(v,u+v,v-j)$, and $M'$ reads the first coordinate.
On the three coordinate vectors, $BT$ and $T'B$ both give the columns
$(0,1,0),(1,2,0),(1,1,1)$; $M'B$ and $M$ both give $(1,1,0)$.
The inverse subtracts $j$ from $u,v$.

Swapping $u,v$ and conjugating the step still gives the same
characteristic polynomial and commutes with conversion, but keeping the
meter on the first slot now reads $v$. On $(1,0,0)$ it returns zero
instead of one. Conversely, storing $(u,v,J)=(u,v,2j)$ gives the correct
step $(v,u+v,2v-J)$ and meter on its image, but an unrestricted integer
target would admit $(0,0,1)$, whose inverse needs a half-integer.

Dropping $j$ altogether still gives both the step on $(u,v)$ and the
required meter: changing the lift by $h(1,-1,1)$ leaves the next
reading $v$ unchanged. Keep the pair if these are the only readings
required. The coefficient change below shows when it stops sufficing.

Keep the original triple. On the first transition change $b$ from $-2$ (golden) to $-1$ (plastic), leaving $a=0$; then restore $b=-2$. The change replaces the term $2j$ in the next state by $j$. An **additive impulse** would keep the transition and add a supplied amount to the state instead.

The fixed meter now reads $(0,0,1)$ from $(1,-1,1)$ instead of $(0,0,0)$. With the change, $j=u+v-w$. But if only the two sums survive, both $(1,-1,1)$ and $(0,0,0)$ leave $(u,v)=(0,0)$. Changing the two-sum update cannot tell them apart. The chosen coefficient matters: $(2,-2,2)$ at $b=-1$ and $(1,-1,1)$ at $b=0$ both read $(0,0,2)$ and give identical sums after restoring golden. This differs from [separating two independent clocks](separation.md).

At a **fixed input state**, $\partial_b w=-j$ and $\partial_a w=-k$; a finite
coefficient difference gives these slopes exactly because the tick is affine in
the coefficients. Neither slope differentiates an equilibrium as it moves with
the dial. Off the line, divide the displayed residual by $a-b-2$ to recover
$j$, then subtract $j$ from $u,v$. For integer coefficients and observations the
division must be exact to give an integer lift. If each reading can err by
$\epsilon$ and the coefficients are known, the worst-case error in $j$ is
$(2+|1-a|)\epsilon/|a-b-2|$. At $a=0$, $b=-2\pm1/d$, the tape perturbation
$(-1,-1,1)$ attains $3d$ units of middle-word error. Thus the measurement
changes smoothly while its inverse becomes arbitrarily sensitive.
Replay: `cargo test --features experimental --example frame_rulers orientations::pair_sum`.

### A moving face and bulk from one history

Place the successive integer triples $v_n=T^n v$ as **points** in oriented three-space, with $T(x,y,z)=(y,z,x+y)$. Their labelled forward edge has a particularly cheap inverse:
$$e_n=v_{n+1}-v_n=(T-I)v_n=v_{n-4},\qquad v_n=T^4e_n.$$
This is the cubic shift identity above, not just a statement about the growing eigenvalue. In fact $x^5-x^4-1=(x^3-x-1)(x^2-x+1)$, so $(T-I)T^4=I$ on the triple. It adds no state slots. A [free five-slot law](separation.md#what-order-is-visible-inside-one-five-slot-clock) can also have a sixth-turn component; it need not describe this triple orbit.

Three **points** give two edges from their common base. The second is $v_{n+2}-v_n=e_n+e_{n+1}$, so the doubled oriented triangle area is
$$F_n=e_n\wedge(e_n+e_{n+1})=v_{n-4}\wedge v_{n-3}.$$
A fourth point supplies a third edge. Subtracting earlier columns from later ones in the determinant gives the **sixfold signed tetrahedron volume**
$$D_n=\det[e_n,e_{n+1},e_{n+2}]=\det[v_n,v_{n+1},v_{n+2}].$$
The last equality applies $T^4$ to all columns; $\det T=1$. Thus $D_{n+1}=D_n$ for every integer tick in either direction. No periodic return is assumed. The face is not fixed: in oriented Euclidean normal coordinates $N_n=*F_n=e_n\times e_{n+1}$ it follows $N_{n+1}=T^{-\mathsf T}N_n$. This is the **reciprocal law** $x^3+x^2-1$ on normals, not another freely driven clock.

For $v_{-4}=(1,0,0)$, the first three forward edges at tick zero are the first, third and second coordinate vectors. Their determinant is $-1$. The doubled face normal starts at $(0,-1,0)$ and is $(1,0,-1)$ two ticks later: its length grows from $1$ to $\sqrt2$, while the signed volume remains $-1/6$. Negate the seed and **every face reading agrees**, but the volume is now $+1/6$. A time-labelled signed edge recovers the current state; even an entire sequence of these face readings does not. A fourth point in the face plane instead gives zero volume. Run `cargo run --features experimental --example atlas -- FRAME.EXT` for the signed, zero-orbit and coplanar controls. [Exterior action](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes).

**What span does each new vertex have to cover?** Keep the first vertex as base. Put $A=|e_n|^2$, $B=|N_n|^2$. The three Gram determinants are $A,B,D_n^2$: subtracting earlier edges changes neither area nor bulk. Thus the successive heights above the base point, line and plane have squares
$$A,\qquad B/A,\qquad D_n^2/B.$$
These are the [Gram pivots](rulers.md#does-a-unit-change-require-another-direction): base volume times orthogonal height gives the next volume. Their product is $D_n^2$. The coplanar control loses the last direction; the zero orbit has no first direction, so stop before dividing. These lengths measure a marked Euclidean cell, not force or the maximum over all frames.

Iterating the edge and normal steps above from the same seed gives $(A,B)=(1,1),(1,1),(1,2),(2,3)$ at ticks 0 through 3. The heights generate exactly $\mathbb Q(\sqrt A,\sqrt B)$ here: multiply the first two to recover $\sqrt B$. The degrees are $1,1,2,4$ since $2,3,6$ are nonsquares. At tick 3 the lengths are $\sqrt2,\sqrt{3/2},1/\sqrt3$. No coordinate left the integers and no rank changed.

**Can the face alone give back the cell?** Write $N=e\times Te$ and $D=\det[e,Te,T^2e]$. Since $T^\mathsf TN=T^{-1}e\times e$ and $T^{-1}=T^2-I$, the vector triple product gives
$$w=N\times T^\mathsf TN=-D e,\qquad q=-N\cdot T^2w=D^2.$$
In fact for any proposed $N$, $Tw=(T^{-\mathsf T}N)\times N$, so $w\times Tw=-N(w\cdot T^{-\mathsf T}N)=qN$. Thus for $q>0$ exactly two edges lift the face: $\pm w/\sqrt q$. Four steps recover the base. This inverse is rational on the unit-volume orbit ($|D|=1$ in sixfold units). Double its initial normal instead: $w=(4,0,0)$, $q=8$, and the edges require $\pm\sqrt2(1,0,0)$. The formula does not divide through $q=0$.

For the history starting at $e$, $N=(m_1,m_1+m_2,m_0)$ in [adjacent minors](rulers.md#three-inputs-inside-the-split-six): the first coordinate of the next normal is $m_2$. This change is unimodular, unlike the gradient's determinant 23. For $(1,-3,0)$ the gradient vanishes modulo 23 but the normal $(6,2,-9)$ does not.

## One step, its reverse and its stride

For integers $a,b$, the recurrence with characteristic polynomial $L_{a,b}(x)=x^3+ax^2+bx-1$ keeps three consecutive values $(u,v,w)$ in time order. One step is the state transition $T(u,v,w)=(v,w,u-bv-aw)$. In these coordinates, with the state written as a column, $T$ is the companion matrix with rows $(0,1,0)$, $(0,0,1)$ and $(1,-b,-a)$. It has determinant 1, so $T^{-1}(v,w,z)=(z+bv+aw,v,w)$ also stays integral. The roots multiply to one, and $\operatorname{tr}T=-a$ and $\operatorname{tr}T^{-1}=b$. Reversing **time**, not reciprocating sample values, exchanges the traces and sends $(a,b)$ to $(-b,-a)$.

| [Signed parameter](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q$ | −2 | −1 | 0 | 1 | 2 |
|---|---|---|---|---|---|
| Positive root of $F_q=L_{0,-q}$ | inverse supersilver | inverse supergolden | unity | plastic | golden |
| Positive root of $R_q=L_{q,0}$ | supersilver | supergolden | unity | inverse plastic | inverse golden |

These are nine positive gains, at coefficients $(0,-q)$ and $(q,0)$. The full $F_2=(x+1)(x^2-x-1)$ admits $1,-1,1,\ldots$ as well as quadratic golden histories. The unity cubic repeats any triple, not only constants. A positive root never specifies the seeds. [Equations in both orientations](../../proofs/frame/laws.md#what-changes-when-both-super-ratios-face-forward)

**Power sums.** $p_n=\operatorname{tr}(T^n)=\sum_i\lambda_i^n$ obeys the same cubic: multiply each root equation by $\lambda_i^n$ and sum. Start with $p_0=3,p_1=-a,p_2=a^2-2b$. These are exact integer traces, not rounded powers. For plastic the other roots are conjugates of magnitude $\rho^{-1/2}$, so $|p_n-\rho^n|\le2\rho^{-n/2}$. For example $p_{10}=17$ and $2/\rho^5<1/2$, hence $\rho^{10}$ rounds to 17. This bound needs contracting conjugates; it does not apply to the inverse just because it is also a unit. [Conjugate clocks](../../research/handbook/arithmetic.md)

**Sample every $h$ steps.** The characteristic polynomial for the sampled recurrence uses coefficients $(-\operatorname{tr}T^h,\operatorname{tr}T^{-h})$. Squaring gives $(2b-a^2,b^2+2a)$; cubing gives $(a^3-3ab-3,b^3+3ab+3)$. Sampling plastic every two steps gives $(-2,1)$, not $(0,-1)$: the three spaced samples $(3,1,-1)$ predict $3-1+2(-1)=0$. Correct prediction on that grid need not recover skipped values: for the unity polynomial $x^3-1$, both triples $(1,2,3)$ and $(1,4,5)$ repeat their initial $1$ every three steps, but disagree between those samples. [Sampling and integer lift](../../proofs/frame/laws.md#what-changes-if-the-clock-skips-ticks)

[`rank::Clock`](../../../src/experimental/rank/clock.rs) implements these operations: `station(q, orientation)` selects a named recurrence, `step` and `undo` move one step forward and back on the same three-value state, and `stride(h)` returns a `Clock` for sampling every $h$ steps. Its `law()` supplies the coefficients to `rank::Reader` for the spaced samples, not the original consecutive values. Sampling every second step and then every third gives the same characteristic polynomial as sampling every sixth step when the arithmetic fits. That polynomial need not be the lowest-order one for the observed samples. An arithmetic refusal is not evidence against the recurrence.

**Equal traces.** For $b=-a$, $L=(x-1)(x^2+(a+1)x+1)$. When $|a+1|<2$, the second factor is a rotation with $2\cos\theta=-a-1$: $a=0,-1,-2$ give periods 3, 4, 6. At $(-3,3)$ the law is $(E-1)^3$, so even $s_t=t^2$ fits (successive differences of $0,1,4,9$ give $1,3,5$ then $2,2$ then $0$). At $(1,-1)$ the repeated root is $-1$: $T^2$, **not** $T$, is unipotent. A fit on this line alone does not establish periodic input. [Trace-plane derivation](../../proofs/frame/intervals.md#where-does-an-interval-sit-among-all-nine-laws)

### Can an exact recurrence rule out zero?

**One four-state cycle modulo five rules out zero for the plastic cubic
started at $(1,2,-1)$.** With $a=0,b=-1$, the next word is $u+v$.
The first three steps append $3,1,2$. Modulo five the state starts at
$(1,2,4)$ and each step doubles all three entries: the next states are
$(2,4,3),(4,3,1),(3,1,2)$, then the starting state. None of their first
entries is zero, so no integer term is zero. Change only the last seed
to $-2$ and the first zero is at tick 4. A residue of zero by itself
does not establish an integer zero: the positive seeds $(1,2,5)$ give
a zero residue at tick 2 and remain positive forever.

The [published Lean statement](https://math.mit.edu/~drew/alpoge-anon-claude/project-03/logs/SkolemProblem.lean)
reads three seeds in time order and takes coefficients **latest first**:
`[0,1,1]` here, not `[1,1,0]`. In general the coefficient list sets
the order; shorter seed lists are zero-padded and excess seeds ignored.
[Sutherland's verification](https://math.mit.edu/~drew/alpoge-anon-claude/project-03/index.html#SkolemProblemProved)
checks `w106464.w765667` in `Statements.SkolemProblemProved` against
that statement. `SkolemDecidable` gives a computable yes/no predicate;
`SkolemZeroSet` gives a computable finite list of points and progressions.
`skolemBound_explicit` guarantees a zero at or before $B(N,M)$ **if any
zero exists**, for order $N$ and integer coefficients and seeds bounded
in absolute value by $M$. `skolemZerosPeriodic_explicit` says that
strictly beyond $B(N,M)$ zero membership depends only on the residue
modulo the positive period $P(N)$, not that the values repeat.
For $N=3,M=2$, the bound already uses $P(3)=(12^7)!$ and a term
$2^{2^{\operatorname{tower}(4,452)}}$, where each tower step exponentiates
base two. The general bound proves termination, not a practical scan.
Use the four-state exclusion for this input; if the residues include
zero, step exactly to verify a candidate or find another proof.
A timeout, overflow, or fitted recurrence does not certify the observed
stream.

**An inexpensive refutation is not always available.** The sequences
$(n-K)2^n$ and $(n+K)2^n$ both obey $u_{n+2}=4u_{n+1}-4u_n$, with
seeds $(-K,2(1-K))$ and $(K,2(1+K))$ respectively. The Lean statement
would take `[4,-4]`. The factor $2^n$ never vanishes: for $K>0$ the
first sequence first hits zero at $K$ and the second never does.
For $K=4$, stepping starts `-4,-6,-8,-8,0` and `4,10,24,56,128`.
The second sequence has a zero residue for **every** modulus: for
$m=2^a q$ with $q$ odd, take $n\ge a$ with $n+K$ a multiple of $q$.
So even a complete modular orbit cannot exclude a zero by checking
for absence of a zero residue here. Use the closed form instead.

The separate law $u_{n+2}=u_n$ with seeds $(0,-2)$ steps through
$(-1)^n-1$. Modulo three the two-state orbit excludes zero on odd
indices; modulo two both residues are zero. The closed form confirms
zero at every even index, including the seed. A bounded word scan
can also stop before a real zero: with $K=100$ the first sequence's
term at $n=58$ does not fit `i64`, yet the term at $100$ is zero.
Neither running out of time nor overflowing answers `SkolemDecidable`.

### Is a reading nonnegative now or eventually?

Those are different tests from asking whether it ever equals zero.
$2^n-2$ starts at $-1$, hits zero at tick 1, and is nonnegative from
tick 1 onward. Its law is $x^2-3x+2=(x-1)(x-2)$, with chronological
coefficients `[-2,3]` and seeds `[-1,0]`. For integer $K>0$,
$(n-K)2^n$ has chronological coefficients `[-4,4]` and seeds
`[-K,2(1-K)]`. The polynomial $(x-2)^2$ has a repeated root,
but the order is still two. The factor $n-K$ settles the signs:
negative before $K$, zero at $K$, positive after. Use these formulas
for these inputs, not a search for a long enough run of one sign.

[Ouaknine and Worrell, §§1–2](https://arxiv.org/abs/1307.2779)
take nonnegativity (including zero) at all indices or at all sufficiently
late indices. Their order-five result uses an integer recurrence with a
nonzero coefficient on the oldest term. Their reduction from “never
zero” uses $u_n^2-1\ge0$ for integers; squaring can raise the order,
so the order-five sign result does not directly cover order-five zero search.

The [published Lean sign statement](https://math.mit.edu/~drew/alpoge-anon-claude/project-03/logs/SkolemPositivity.lean)
uses coefficients **oldest first**, unlike the zero statement above.
`PositivityOrderFive` applies at order at most five, requires matching
coefficient and seed lengths and a nonzero constant term, and allows repeated roots.
`positivitySimple` and `ultimatePositivitySimple` keep those two
requirements, add distinct characteristic roots, and do not restrict the
order to five. The former asks about every index; the latter asks about
the tail. [Sutherland's check](https://math.mit.edu/~drew/alpoge-anon-claude/project-03/index.html#SkolemPositivityProved)
compares `w888854.w765667` in `Statements.SkolemPositivityProved` to
the published statement. These declarations establish computability on
their respective domains, not the complexity bounds of the 2013 paper
or a guarantee for readings that only fit a recurrence on a finite prefix.

### Which plastic strides keep both old taps?

**Exactly 1, 7, 11 and 29.** Read every $n$th word of a plastic history. For these four strides the next word after $(u,v,w)$ is still $u+v$, plus respectively $0,7,22,3480$ copies of $w$. Keep the **spaced** words, not three consecutive fine ticks.

Indeed write $P_n=\operatorname{tr}T^n$, $Q_n=\operatorname{tr}T^{-n}$. The coarse rule is $u-Q_nv+P_nw$. With the newest gain set to $P_n$, replacing the first two terms by $u+v$ costs exactly $(1+Q_n)v$ in prediction minus truth. A middle reading of 1 is possible at every spacing: prescribe it there and run the integer clock backwards.

The near-integer at 29 is the same identity. Divide the coarse cubic by $x^2$ at $x=\rho^{29}$:

$$x-3480=x^{-1}+x^{-2}.$$

This also holds with $x=T^{29}$ and $3480I$ in place of 3480. The small positive error on the growing ray is **two earlier readings added together** on an arbitrary history; it need not be small there.

**How many low bits agree?** Write $n=14t+r$, $0\le r<14$. Count factors of two in the following entry, taking zero to mean unlimited agreement. That is exactly how many bits of the next word agree for **every** input, even when `Clock::stride` cannot fit the full gain.

| $r$ | Entry |
|---|---:|
| 0 | $4$ |
| 1 | $8t(2-t)$ |
| 7 | $24t$ |
| 11 | $-20t$ |
| 2, 4, 8, 9 | $2$ |
| other | $1$ |

For example stride $455=14\cdot32+7$ works on a byte but fails on the ninth bit. Only the four stated strides make the entry zero.

**Why this covers every stride.** Start $Q$ at $(3,-1,1)$ and use $Q_{j+3}=Q_j-Q_{j+2}$. Since $T^7=2T^2+2T+I$, $T^{-14}-I$ is divisible by 4. In the binomial expansion of $1+Q_{r+14t}$ the coefficient of $\binom tj$ for $j>0$ is therefore

$$\Delta^j Q_r=\operatorname{tr}\big(T^{-r}(T^{-14}-I)^j\big),\qquad 4^j\mid\Delta^j Q_r.$$

The first fourteen values modulo 4 leave only $r=0,1,7,11$ to check. At 0 the constant is 4 and the first difference is $-16$. At 11 the constant vanishes and the first difference is $-20$. At 1 and 7 the constants vanish and the first two differences are $(8,-16)$ and $(24,-288)$ respectively. Thus at 1 the first two terms combine to $8t(2-t)$; at 7 the second term has an extra factor of two even after removing $8t$.

For $j\ge2$, remove $t$ from each remaining term (also $t-2$ at $r=1$, where the remainder starts at $j=3$). The denominator $j!$ costs at most $j-1$ factors of two, since $\sum_{k\ge1}\lfloor j/2^k\rfloor<j$. At least $j+1$ remain, strictly more than in the corresponding leading coefficient. The removed factors are actual zeros when they vanish. This proves the table, independently of the [finite replay](../../../examples/frame_rulers/stride.rs): `cargo test --locked --offline --features experimental --example frame_rulers old_taps`.

### What can forward switches undo?

**Either tick in 23 more ticks, on every signed triple.** Use plastic $T(a,b,c)=(b,c,a+b)$ and padded golden $G(a,b,c)=(b,a+b,-c)$, not the charge-two companion above. Read `TTGTGG` in time order. Its matrix $D=G^2TGT^2$ acts as the [last-tick quarter turn](../../research/recursive/dimension-dial.md#how-long-until-the-area-predicts-itself) in another integral basis:

$$DP=PR,\qquad P=\begin{pmatrix}1&0&0\\-1&0&-1\\3&1&1\end{pmatrix},\quad \det P=1,\qquad R=TG^{-1}:(a,b,c)\mapsto(a,-c,b).$$

Thus four blocks restore every point. Rotate the circuit to start with the tick to undo and play the remaining letters. This restores the [paired frame](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) and the unit sphere with both triples moving together: intermediate positive normalizations cancel. It cannot recover a discarded radius, reconstruct hidden columns from an area or keep counts nonnegative: $Ge_3=-e_3$.

**Reversing the spelling is not inversion.** It gives $H^{-1}W^{\mathsf T}H$ for a word of matrix $W$, where $H(a,b,c)=(b,a+b,c)$. Indeed $HT=T^{\mathsf T}H$ and $HG=G^{\mathsf T}H$. Up to scale this symmetric form is forced: commuting with $G$ leaves a block $\left(\begin{smallmatrix}a&b\\b&a+b\end{smallmatrix}\right)$ and separate entry $c$ since $-1$ misses the binary spectrum. The plastic equation forces $a=0,c=b$. So $H$ sends the growing column $(1,\rho,\rho^2)$ to $\rho(1,\rho^2,\rho)$, the [stationary area direction](#can-two-turning-triples-give-a-stationary-area).

**Shortest words.** The first nonempty identity takes 24 ticks. Its twelve spellings are exactly the six starts of the repeated block and the six starts of its reversal. A shorter inverse would give a shorter identity. The [exact search](../../../examples/dimension_dial/area.rs) checks through length 17 directly. For longer words it matches the images of all three axes after 17 ticks against each suffix undone from the target, counting repeated matrices with multiplicity. Run `cargo test --locked --offline --example dimension_dial forward_switches`.

If the integral basis is ours to choose, a quarter turn takes **six** ticks and a half turn **twelve**. Repeating either to identity proves both lower bounds. Equality forces one of the twelve six-letter blocks above, once or twice respectively. All work: cycling a block conjugates its matrix, and reversal gives a conjugate of $D^{\mathsf T}$, hence of $R^{-1}$. Reversing one plane axis and the fixed axis conjugates $R^{-1}$ to $R$.

**Keep the supplied axes** and either quarter turn takes **24** ticks, the half turn **33**. Here are shortest words in time order. The last one supplies the negative unit shear for [tuning a forecast](../sensing.md#can-seven-gains-identify-a-moving-plane).

| Action | Ticks | One spelling |
|---|---:|---|
| $R$ | 24 | Undo $G$ in 23 ticks, then apply $T$ |
| $R^{-1}$ | 24 | `TGTGGTTGTGGTTGTGGTTGTGGG` |
| $R^2$ | 33 | `TTGGGGTGGTTGTGGTTGTGGTTGTGGGTGGTG` |
| $c\gets c+a$ | 33 | `TTGGTGTTTGTTGTTGTGTTTGTTTGTGTGGTG` |
| $c\gets c-a$ | 35 | `TTGTGGTTGTTTTTTGTTTGTGTTGTGGGTTGTGG` |

Asking only for the normalized area to return or to follow one of these turns on **every** sphere input saves nothing. Every area direction occurs and $W$ sends it along $W^{-\mathsf T}$. Agreement on all directions forces this matrix to be a scalar multiple of the requested rotation, and determinant one fixes the scalar. Conversely the rotations preserve the divisor. Returning the [additive lattice](../leech/shell.md#when-does-a-stretch-return-the-additive-lattice) or predicting a [cell gain](../sensing.md#can-twelve-volumes-predict-a-switch) asks less than restoring every edge.

**Which frames are reachable?** Every matrix of $SL_3(\mathbb Z)$ is a forward word. Write $S_{ij}=I+E_{ij}$. Now that inverses are available, take
$$M=GTGT^{-2},\qquad M^2=S_{31}^{-1},\qquad C=M^2T:(a,b,c)\mapsto(b,c,a).$$
Cycling the axes gives $S_{23},S_{12}$; commutators $S_{ij}S_{jk}S_{ij}^{-1}S_{jk}^{-1}=S_{ik}$ for distinct indices give the rest. Powers add arbitrary row multiples, and $S_{ij}S_{ji}^{-1}S_{ij}$ swaps two rows with one sign change. Euclid clears a primitive first column to $e_1$, then the remaining determinant-one block, then the first row. See [Riley on elementary generators](https://arxiv.org/abs/math/0504091).

**Can one word move a whole list of triples?** Put the triples in columns, in order. Compare the two row lattices (all integer combinations of the three rows). They must agree. Only at rank three is there a second test: pick any three independent columns in the source and check that the corresponding determinant has the same sign in the target.

Indeed each tick is an invertible integer row operation of determinant one. Conversely, Euclidean row reduction puts a basis of the common lattice above zero rows in each array. Matching the bases and undoing the target reduction gives an integer row change of determinant $\pm1$. Below rank three we can flip a zero row to absorb a minus sign, even for the all-zero array. At rank three every nonzero three-column determinant changes by that same factor, so one sign check suffices.

For a single triple this compares just the coordinate gcd. Even matching all column gcds and rational relations can fail: $(e_1,e_2)$ and $(e_1,e_1+2e_2)$ have primitive independent columns, but only the second row lattice requires both entries to have the same parity. Equal volume alone also fails: $\operatorname{diag}(2,1,1)$ and $\operatorname{diag}(1,2,1)$ require different entries to be even.

**Which polynomial reader follows both clocks?** If $F(Wu,Wv)=W^{-\mathsf T}F(u,v)$ for each tick, then $F$ is a constant multiple of $u\times v$. The identity holds for every integer shear and hence, by polynomial dependence on its parameter, every real shear. These generate $SL_3(\mathbb R)$ by row reduction. At $(e_1,e_2)$ the shears adding either vector to $e_3$ fix only multiples of $e_3^*$ in the dual. Every independent pair completes to a determinant-one basis, and continuity covers dependent pairs. Likewise a common scalar polynomial on two moving triples is constant; on three it depends polynomially only on their determinant $d$ (evaluate at $e_1,e_2,d e_3$ for $d\ne0$). For a vector and a covector instead, the only invariant quadratic form up to scale is $f(u)$: transitivity kills the pure terms and the mixed coefficient must commute with every shear. Neither a positive metric nor a multiplication table follows from these invariants.

### Which six slots can I multiply?

The [mixed register](../frames.md#keep-the-whole-state-two-commuting-integer-steps) stores **one number** on $(1,\rho,\rho^2,\phi,\phi\rho,\phi\rho^2)$. Write its two rows as $A,B$ in the cubic ring. Then
$$
(A+\phi B)(C+\phi D)=(AC+BD)+\phi(AD+BC+BD).
$$
Both unit steps commute. The [geometric midpoint](../frames.md#how-much-space-does-a-step-halfway-between-the-two-need) $\sqrt{\phi\rho}$ needs twelve rational coordinates for arbitrary sums at every tick.

The [six area slots](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) hold a vector and its reader. Their wedge square gives a **volume**, not another six-slot state. The commands need not commute. Halfway through the relative quarter turn uses $1/\sqrt2$. Averaging the commands instead gives $M=(T+G)/2$ with integral inverse
$$
L(x,y,z)=(y+z-x,x,y-z),\qquad L^3(x,y,z)=2(2z-x,x-z,y-x).
$$
Move the reader by $L^{\mathsf T}$, not by averaging the two reader moves. The triple inside the last parentheses has determinant one. Thus **three averages cost one binary place**: precisely the vectors in $2^k\mathbb Z^3$ stay integral through $3k$ averages. Necessity follows by undoing from the endpoint; sufficiency follows because every intermediate undo is integral. There is no such denominator cost for switching whole commands.

### Did the reader take the same step?

**One dot product can miss a split forever.** Start with vector $(1,0,0)$ and reader $(1,0,-1)$. Plastic sends the vector to $(0,0,1)$. Padded golden sends the reader to $(-1,1,1)$ instead of $(-1,-1,1)$. Both answers are one. Every subsequent matched step preserves the answer, including the wrong one.

If the two actors can compare trusted receipts, send the one bit naming the step. Suppose instead each can inspect its **current ordered basis** modulo two, but has no log. Can each keep a label that updates on its own, depends only on that basis and always catches the first split? **Three bits suffice, even after adding and mixing a fourth axis.** Both sides label the vector basis $W$; a reader holding $W^{-\mathsf T}$ converts back first. The starting axes and tick boundaries must agree.

Start at `000`. On plastic move the three bits as a vector. On padded golden do the same, then flip the first bit. From $(x,y,z)$ the two first bits are $y$ and $y+1$. Compare after each tick. If the vector side is trusted and the two commands are the only possibilities, a mismatch names the other command. Undo it on the reader and take the trusted step before continuing. For example, from golden to plastic apply $TG^{-1}$, the quarter turn above, on the reader too. **Do not** infer that equal labels authenticate a history: any number of plastic steps from `000` still gives `000`.

**Why a frame label rather than a running checksum?** Append a fixed fourth axis without changing the bits. To exchange axes three and four, send $(x,y,0)$ to $(y+1,x+y,1)$ and use the inverse on the other half. This exchange and the two old generators reach every invertible binary four-frame: the first three axes already admit all swaps and shears, so move any chosen pair there.

Here is a finite proof that different routes agree. [The transport and census](../../../src/experimental/frame/tag.rs) reduce a matrix $A$ by column additions, tracking the corresponding label permutations. Check the identity and, for each of the $15·14·12·8$ bases, all eight labels and each generator $s$, check $L_{sA}=L_s L_A$. This proves composition by induction on words. The census uses the actual clock steps on columns, not the elimination path. Run `cargo test --locked --offline --features experimental --lib frame::tag`.

**Why not two bits?** The relative swap modulo two fixes no label. Neither can a conjugate. These are exactly the nonidentity changes $I+uf$ with $f(u)=0$ for a column $u$ and row $f$: choose a basis starting with $u$ and a vector on which $f$ reads one. In dimension three every involution has this form since $(A-I)^2=0$ forces rank at most one for $A-I$. The subgroup fixing a label therefore has odd order (pair inverses). It divides $7·6·4=168$, so its index is at least eight. In dimension $d$, the $2^{d-1}$ shears with one fixed nonzero $u$, including the identity, must all send a given label to different labels: any two differ by such a slip. This proves eight at four and rules it out at five.

**Build the missing axis back.** Keep just three independent columns of the four. Row operations can take them to the first three unit columns. The unknown last column is now $(x,y,z,1)$. Adding the last coordinate to any of the first three flips precisely that label bit. Thus **all eight completions have different labels**. Carry the measured label through the same reduction and undo the row operations on that one column. [`tag::complete`](../../../src/experimental/frame/tag.rs) does this without a search. With the three columns in hand the label can repair one erasure or check a proposed fourth column. It cannot also authenticate the repaired value: every label fits.

Even for one dot, keep an unknown bit as a direction $u$, not a zero. If both $v$ and $v+u$ fit, carry $Av$ and $Au$. A reader $g$ gives a definite answer exactly when $g(Au)=0$; otherwise a fresh reading chooses the lift. For example, lose the third coordinate. No number of padded golden steps exposes it in slot two. One plastic step puts it there. Moving the original slot-two reader **with** the frame instead keeps it blind.

**What if the axis must come back out?** Exchanging the third and fourth axes gives the same label from zero as `GTTT`, which never touched the fourth. To name the new axis and the old subspace after arbitrary mixing, retain its moving column $u$ and dual row $f$ with $f(u)=1$. Read a point $v$ as the new bit $f(v)$ and the old part $v+u f(v)$ in $\ker f$. Both pieces follow the change of frame. In dimension $d$ the pair costs exactly $(2^d-1)2^{d-1}$ choices **per old label**: each pair admits every old basis in its kernel. Choose a deterministic ordered basis of that kernel by elimination. Under a move, express the moved kernel basis in the next chosen one and transport the old label by that smaller matrix. This repeats at any depth. Removing an axis is lossless for a point only if its bit is zero or kept separately.

**What turns when the bits return?** On the [plastic direction screen](../plastic/modes.md#the-step-as-a-screw-about-the-growth-pole), $z/y$ multiplies by $\lambda/\rho$, the nonreal root divided by the real one. This is loxodromic on the extended complex plane: a turn with contraction $\rho^{-3/2}$, fixing zero and infinity. Seven steps restore every binary column, yet contract the screen radius by $\rho^{-21/2}$. Appending an axis needs no such motion. The screen forgets scale and collapses the whole plane $y=0$ to one point at infinity.

### Which span stretches most around a fixed point?

Plastic fixes zero. Around it, take a unit segment or unit area in any
direction and ask for the greatest Euclidean stretch after $n>0$ ticks.
Optimize anew each time, unlike following [one moving face](#a-moving-face-and-bulk-from-one-history).
These are geometric ratios, not mechanical forces.

Write $G=(T^n)^{\mathsf T}T^n$ with eigenvalues $l\le m\le h$. Their
product is one. In orthonormal principal axes the squared length factors
are $l,m,h$ and the squared area factors are $lm,lh,mh$. Thus the
two **squared maxima** are $h$ and $1/l$. Together they give the whole
spectrum, since $m=1/(lh)$. The field they generate is the splitting
field of
$$p(x)=x^3-A_nx^2+B_nx-1,\qquad
A_n=\|T^n\|_F^2,\quad B_n=\|T^{-n}\|_F^2,$$
the traces of $G$ and $G^{-1}$. Here the squared Frobenius norm sums
the squared entries.

| $n$ | $(A_n,B_n)$ | Discriminant | Field of both readings |
|---:|---:|---:|---|
| 1 | (4,4) | 5 | $\mathbb Q(\sqrt5)$ |
| 2 | (5,6) | 49 | $\mathbb Q(2\cos(2\pi/7))$, degree 3 |
| 3 | (7,7) | 512 | $\mathbb Q(\sqrt2)$ |
| 4 | (11,7) | 592 | degree 6, group $S_3$ |

Equal traces give the factor $x-1$ and the quadratic
$x^2-(A_n-1)x+1$. Otherwise the only possible rational root, $1$, fails.
At tick 2 substituting $x=2+y$ gives $y^3+y^2-2y-1$, the relation for
$y=\zeta+\zeta^{-1}$ from summing the seventh roots of unity, $\zeta$
primitive. For an irreducible cubic the group permutes the roots
transitively and is even exactly when the discriminant is a square.
Thus at tick 4 **either reading alone costs degree three, both cost six**.
This is not a nested tower.

Even the **unsquared** maxima need no further extension. Swap the last
two coordinates by $J$. Since $JTJ=T^{\mathsf T}$, $JT^n$ is symmetric
and its square is $G$. For each simple eigenvalue $\lambda$ of $G$, the
characteristic polynomial of $JT^n$ has just one root among
$\pm\sqrt\lambda$. Its gcd with $x^2-\lambda$ over $\mathbb Q(\lambda)$
is linear, so the length is already in that field.

**The quadratic case never returns.** At ticks 5 through 8 the trace
pairs are $(18,9),(32,16),(55,23),(96,24)$. For $n\ge1$,
$$A_{n+5}\ge2(A_n+A_{n+1}),\qquad B_{n+5}\le2(B_n+B_{n+1}).$$
Indeed $T^5=I+T+T^2$ and $T^{-5}=I-T^{-1}$, giving the second bound
by the squared triangle inequality. For the first, $A_n$ is increasing
since $T$ never shortens a nonnegative column. Also $T^{n+2}\ge T^n$
entrywise: a column $(a,b,c)$ after one or more ticks has $c\ge a$.
In the square of the three-term sum keep just the cross term between
the first and last powers, worth at least $2A_n$. Hence $A_n>B_n$
for every $n\ge4$. The cubic stays irreducible, with distinct roots.

**Double the frame.** In the eight [split coordinates](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes)
the Euclidean squared factors are $l,m,h$, their reciprocals and two
ones. In the orthonormal wedge basis, squared stretch is a weighted
average of products of four of these entries, with weights the squared
coordinates of a unit blade. The four largest therefore give maximum
four-volume $\max(h,1/l)$ after taking the square root. A maximizing
plane is even null for the
split norm $ab-f(u)$. If $m\le1$, take the upper $h$-axis, the two
lower axes perpendicular to it and the $a$ slot. If $m\ge1$, take
the lower $l$-axis (factor $1/\sqrt l$), its perpendicular upper plane
and the $b$ slot. These are the left images of the corresponding pure
upper or lower element under Zorn multiplication. Since
$p(1)=B_n-A_n$, the lower choice wins at tick 2, both tie at 1 and 3,
and the upper choice wins from tick 4 onward.

Run `cargo run --locked --offline --features experimental --example atlas -- FRAME.EXT`
to check the traces, discriminants and symmetric square roots on integer columns.

### Which maximizing cells come from a single direction?

Use an oriented orthonormal frame $H,M,L$ of **input** Gram axes for $h,m,l$, in that order. Such a rotation preserves the Zorn product on both triples. Write $U,V$ for upper and lower slots and $E,F$ for the diagonal units. Equality in the wedge bound forces the four-plane to contain every strictly expanding direction and no contracting one: all its nonzero minors must use the expanding indices and omit the contracting ones.

From tick 4 on the compulsory three-space is
$$W=U(\mathbb RH)+V(H^\perp).$$
Every maximizer adds a line in $\mathbb RE+\mathbb RF$. Only $E$ or $F$ keeps the entire plane null because the diagonal norm is $ab$. These two planes are exactly $U(H)O$ and $O U(H)$ in the split algebra $O$. Their intersection recovers the label by multiplication: $V(M)V(L)=-U(H)$, and all other basis products in $W$ vanish except the reverse. At tick 2 exchange upper and lower, using $V(L)$ instead: $U(H)U(M)=V(L)$, and the left image now adds $F$.

**Ticks 1 and 3.** Only $U(H),V(L)$ are compulsory. Two more directions come from the neutral slots $aE+xU(M)+yV(M)+bF$, with norm $\det\left(\begin{smallmatrix}a&x\\y&b\end{smallmatrix}\right)$. A plane of singular matrices has a common row or column direction: two rank-one generators with both pairs independent would have invertible sum. Both families occur. For $z=\alpha U(H)+\beta V(L)$, $[\alpha:\beta]\in\mathbb{RP}^1$, the neutral parts of $zO$ and $Oz$ respectively are
$$\binom{c}{d}(\alpha,-\beta),\qquad \binom{\beta}{\alpha}(c,d),\qquad c,d\in\mathbb R.$$
These follow by multiplication in the oriented frame. Thus the two isolated choices become two whole projective lines. `FRAME.EXT` checks both hands on all eight columns, including mixed labels.

No rational four-plane attains the maximum at any positive tick. It would contain $U(H)$ and hence also $U(L)$ by conjugating the algebraic eigenline (the two extreme eigenvalues are conjugate in every case above). But $U(L)$ contracts.

**Where to start versus where to arrive.** With the [plastic eigenvectors](#how-does-a-growing-plane-determine-its-faster-line) below,
$$\rho^{-n}T^n=\frac{r\ell^\mathsf T}{\ell\cdot r}+O(\rho^{-3n/2}).$$
The conjugate plane gives the remainder. Taking the Gram matrix on each side of the map gives rank-one limits: the best input line tends to $\mathbb R\ell$, its output to $\mathbb Rr$. Starting on the invariant line $r$ instead gives four-volume factor $\rho^{2n}$ on $U(r)O$: the line grows by $\rho^n$ and its lower perpendicular plane by the same area factor, since the dual cross transforms by $T^n$. Dividing by $h$ gives the limiting fraction $(\ell\cdot r)^2/(\|\ell\|^2\|r\|^2)<1$. The fastest persistent direction need not be the best initial one.

## How much can a stationary point stretch its neighborhood?

The [paired shear](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) fixes the unit and both diagonal axes. Yet after $n$ positive ticks it adds $n u_2$ to $u_1$ and subtracts $n f_1$ from $f_2$. Put an independent set of $k$ edge columns $X$ at that fixed center. Call the eight-slot map $A$. In the **external Euclidean metric**, the squared volume ratio is
$$\frac{\det(X^\mathsf T A^\mathsf T A X)}{\det(X^\mathsf T X)}.$$
It is rational on rational cells. Neither the unchanged center, the preserved split norm nor the unit determinant bounds this ratio uniformly in time for $1\le k<8$.

On $(u_2,u_1)$ and $(f_1,f_2)$ the Gram blocks are $\left(\begin{smallmatrix}1+n^2&\pm n\\\pm n&1\end{smallmatrix}\right)$. Each has determinant one and trace $2+n^2$, so the singular values of the **map** are $\sigma,\sigma^{-1}$ on each block, with $\sigma=(n+\sqrt{n^2+4})/2$. Four more are one. In right singular coordinates Cauchy–Binet makes the ratio a weighted mean of products of $k$ squared singular values, weighted by squared minors of $X$. Choosing the corresponding axes attains either extreme. Hence with $d=\min(k,2,8-k)$,
$$\sigma^{-d}\ \le\ \text{volume ratio}\ \le\ \sigma^d.$$
For example, at ranks 1 through 8 the exponents are $1,2,2,2,2,2,1,0$. In contrast, take the two edges $u_2,f_1$, then all four neutral axes, then $u_1,f_2$. Every prefix has squared ratio $(1+n^2)^d$: each completed block contributes one. The [replay](../../../examples/atlas/frame.rs) checks these Gram blocks from actual multiplications on either hand, including undo. This marked flag need not follow the maximizing directions.

**New fields without new coordinates.** For $d>0$ the extremes require $\mathbb Q(\sqrt{n^2+4})$ since neither $\sigma$ nor $\sigma^2$ equals its conjugate. At ticks 1 through 4 the radicands reduce to $5,2,13,5$: not a nested tower. Nevertheless one can force arbitrarily many independent square classes. Take $n$ divisible by four and by every prime in earlier radicands. Then $(n/2)^2+1$ is odd, coprime to those primes and strictly between successive squares. Some new prime occurs to odd power, so adjoining the new extreme doubles the joint field degree. It is the request for an extremal measurement that costs this extension, not iterating the integer shear.

## How does a null four-plane name a direction?

Use the [split Zorn product](../../atlas/frame.md) on $O$ and its polar
pairing $B(a,b)=N(a+b)-N(a)-N(b)$. A nonzero null $a$ gives a left
image $aO$. It is a linear space, not assumed to be an ideal. Any
paired clock $G$ carries it to $(Ga)O$ since $G$ is onto and preserves
multiplication. No rate or choice of length is needed.

**Compare two left images.** On two copies of $O$ put
$$D_a(x,y)=(ay,\bar a x),\qquad \overline{(p,u,f,q)}=(q,-u,-f,p).$$
Alternativity gives $D_a^2=N(a)I$, hence
$D_aD_b+D_bD_a=B(a,b)I$. For null $a$ choose $c$ with $B(a,c)=1$.
Every vector killed by $D_a$ is then in its image, and conversely.
That image has dimension eight. Each half is totally null by norm
composition, hence of dimension at most four by signature $(4,4)$.
So both have dimension four and $aO=\ker L_{\bar a}$.

For another nonzero null $b$, proportional labels give the same plane.
If $B(a,b)\ne0$ the anticommutator rules out any common nonzero kernel
vector. Otherwise, for independent labels, choose $c$ with
$B(b,c)=1,B(a,c)=0$. On $\ker D_a$ both $D_b,D_c$ still act, so the same
argument halves its dimension to four for the joint kernel. A nonnull
vector perpendicular to $a,b$ exists since their common perpendicular
has dimension six. Its operator is invertible, exchanges the halves and
preserves the joint kernel. Hence **two** dimensions in each half.

**Recover the label.** Given a basis of $aO$, solve $\bar z w=0$ for
every basis vector $w$. A nonzero solution must be null (otherwise
left multiplication is invertible), so $aO\subseteq zO$ forces
$z\in\mathbb R a$ by the intersection count. Magnitude and sign are
lost; the zero label produces only the zero space. Conjugation gives
the right-hand version with $w\bar z=0$. The hand must be specified.

**How close are the planes?** Use the ordinary Euclidean ruler now.
Normalize $a,b$ to length one. Set $c=a\cdot b$ and $d=B(a,b)$.
The four squared principal sines between the two left images are
the two roots, each taken twice, of
$$t^2-(1-c^2+d^2)t+d^2=0.$$
Thus the two dot products predict not just the intersection but the
cost in perpendicular distance of mistaking one plane for the other.

To see this, write $K(p,u,f,q)=(q,-f,-u,p)$, so $B(a,b)=Ka\cdot b$.
Transposing the Zorn blocks gives $D_a^\mathsf T=D_{Ka}$. For a unit
null label the anticommutator with this transpose is $I$, so
$D_a^\mathsf T D_a$ is the orthogonal projection off $\ker D_a$.
Squared sines are the eigenvalues of that distance form for $b$
restricted to the first half of $\ker D_a$.

Decompose $b=ca+dKa+w$ with $w$ perpendicular to both in the Euclidean
ruler. On $\ker D_a$, $D_b=dD_a^\mathsf T+D_w$ has orthogonal summands:
the first lands in the orthogonal complement and the second stays in
the kernel. There $W=D_w$ and its transpose act, with
$W^2=N(w)I=-cdI$ and $W^\mathsf TW+WW^\mathsf T=|w|^2I$. Thus
$P=W^\mathsf TW$ satisfies $P^2-|w|^2P+c^2d^2I=0$ and has mean eigenvalue
$|w|^2/2$ by trace. The halves have identical spectra: take a unit
$K$-fixed vector perpendicular to $a,w$ (the fixed space has dimension
four). Its operator exchanges halves and anticommutes with $D_a,W,W^\mathsf T$,
so commutes with $P$. This gives equal multiplicities; shifting by $d^2$
gives the polynomial above. Conjugation preserves angles as well.
In particular joining orthonormal bases of the two planes gives
absolute determinant $d^2$: project the second basis off the first
and multiply the four principal sines.

Exact replay: `cargo test --locked --offline --features experimental --example atlas null_planes`.

### When do noisy cell volumes still identify the hand?

Give the observer neither the four edges nor the hand. Each reading starts
again with the **same** four independent edges in $zO$ or $Oz$ for a
nonzero null $z$. Read the ratio of final to initial Euclidean four-volume
after $C_p(X)=(pX)p$. These are sixteen fixed experiments, not one orbit.

Moufang gives $C_p(XY)=(pX)(Yp)$. For $N(p)=3$ the two marker clocks
scale the split norm by 3 and the edge clock by 9. Thus the
[three-clock formula](#which-clock-predicts-the-volume-when-the-product-has-three-clocks)
gives a left gain of $27\|pz\|^2/\|z\|^2$, and a right gain with $zp$
instead. After division by 27 this is squared Euclidean distance from
$p$ to the kernel of the marker product: multiplication by a null
element is a scaled isometry off its kernel. The kernel is $O\bar z$
on the left experiment and $\bar z O$ on the right.

For four-vectors $x=(s,u)$ and $y=(t,v)$ write
$A(x)=(s,u,-u,s)$ and $B(y)=(t,v,v,-t)$. These are orthogonal copies
of four-space scaled by $\sqrt2$, with split norm $|x|^2-|y|^2$ on
their sum. Every totally null four-plane is a graph $y=Qx$: projection
to $x$ is injective, and nullity makes $Q$ orthogonal. Distance squared
to that graph is $|y-Qx|^2$, by minimizing over the graph coordinate.
So for $p=2A(e_j)+B(e_i)$ the gain is
$$G_{ij}=27(5-4Q_{ij}).$$

**Which tables are possible?** Every orthogonal $Q$ occurs exactly once
up to projective scale of the marker. For each hand the kernel determines
the marker line by the annihilator equations above. The map to graphs is
continuous by constant rank. Its domain is the compact connected
six-manifold $(S^3\times S^3)/\{\pm1\}$ (simultaneous sign). Its image
in the six-manifold $O(4)$ is closed by compactness and open by invariance
of domain, hence one whole component. For $z=(1,0,0,0)$ in block notation,
$pz=0$ gives $Q=\operatorname{diag}(-1,1,1,1)$ and $zp=0$ gives $-I$.
Thus negative determinant identifies a left cell, positive a right cell.

**Fit or refuse.** Set $M_{ij}=(135-G^{\rm obs}_{ij})/108$. In the
Frobenius norm (root sum of squared errors, not error per reading),
the nearest admissible table comes from the orthogonal polar factor.
Indeed for $M=U\Sigma V^\mathsf T$ the fit maximizes
$\sum_i\sigma_i(U^\mathsf T QV)_{ii}$. Each positive singular value
forces that diagonal entry to one, fixing the whole axis. Thus the
minimum squared error in $M$ is $\sum_i(\sigma_i-1)^2$. If nonsingular,
the unique fit is $UV^\mathsf T$ with the sign of $\det M$. For the
other sign add $4\sigma_{\min}$ to the squared error: a determinant
minus one orthogonal matrix has trace at most two here, and flipping a
least axis attains the bound. At singularity the kernel allows both signs.
Compare **both** distances with the declared error budget: neither in
range rejects the model, both in range leave the hand undecided.

Error **strictly below 108** in the raw gain table always preserves the
hand: in $M$ this is less than one, too little to make the segment from
the true orthogonal matrix singular. This radius is sharp. The left cell
above and the right cell marked by $(0,0,0,1)$ give graphs differing
only in the first diagonal sign. Their first gains are 243 and 27. At
135 both fit equally; one more unit toward 27 reverses the decision.
The `null_planes` replay checks these gains and mixed markers from the
transported edge Gram determinants, without assuming a measured marker.

## When do five mixed samples generate all eight slots?

Two incomplete triples can fill the whole integer [Zorn algebra](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) together. Take only successive elements
$$X_i=U(T^i u)+V(S^i f),\qquad T(a,b,c)=(b,c,a+b),\qquad S=T^{-\mathsf T}.$$
Allow sums, differences and products with either bracketing, **not** separate access to the upper and lower slots, division or extra probes. Write
$$d=\det[u,Tu,T^2u],\qquad e=\det[f,Sf,S^2f],\qquad
h=(u\times Tu)\cdot(f\times Sf).$$
The first five generate every integer element **if and only if** $\gcd(d,e,h)=1$. If they fail, waiting never helps. Generation supplies combinations of the data, not eight independent observations.

For example take $u=(-1,-1,0)$ and $f=(-2,1,0)$. Both [cyclic volumes](rulers.md#the-hankel-volume) are five: neither side suffices alone. But $h=7$. Indeed with $g=-f\times Sf$ the upper columns $u,Tu,3T^2u+2g$ have determinant $15-14=1$. Change only $f$ to $(1,-1,2)$: now $e=-25$ and $h=0$, so even the whole orbit fails modulo five.

**Proof.** It suffices to generate modulo every prime: a nonzero finitely generated abelian quotient of the additive lattice has a quotient of prime order. The clock laws $T^3=I+T$ and $S^3=I-S^2$ give
$$X_{i+3}+X_{i+2}-X_i=U(T^{i+4}u),\qquad
X_i+X_{i+1}-X_{i+3}=V(S^{i-1}f).$$
Six samples therefore span both separate orbits: three consecutive vectors span each by its reversible cubic law. Five already suffice **with products** over each prime field. If either span has dimension below three, the combined orbit lives in at most five dimensions, so its first five vectors span it by Cayley–Hamilton. Otherwise the filters at $i=0,1$ give two independent vectors on each side. Two planes cannot annihilate each other in three dimensions. A nonzero pairing therefore produces a multiple of the first diagonal idempotent $E$; over the field, $EX_i$ and $X_iE$ separate the slots.

If either volume survives, crossing vectors on that side fills the other, then pairings give both diagonals. Otherwise each span is generated by its first two columns. As for the [two paired probes](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes), their pairing determinant is $h$: if nonzero, $f\times Sf$ completes the upper basis. If zero, enclose the spans in planes $A,B$ with $B^\perp\subset A$. For two planes this is exactly degeneracy of the pairing; for a smaller span, extend the other to a plane first and include its annihilator in the extension of the smaller one. Now $A\times A\subset B$ and $B\times B\subset A$, so even with both diagonals the products stay in six dimensions.

**Why not four?** For $u=e_1,\ f=e_1+e_3$ the upper volume is a unit. Yet modulo two the first four samples lie in the closed subalgebra
$$ (a,x,y,b):\qquad x_1=y_2+y_3,\qquad a+b=x_2+x_3+y_2.$$
The fifth lies outside. Check closure on all 36 ordered basis products and replay the two volume-five cases with `cargo test --locked --offline --features experimental --example atlas mixed_zorn`.

## How does a growing plane determine its faster line?

Take the [split octonion clock](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes). Write $U(x)$ for a pure upper triple, $V(y)$ for a pure lower triple and $E,F$ for the two diagonal idempotents, in order. Plastic acts by $T(a,b,c)=(b,c,a+b)$ above and $S=T^{-\mathsf T}$ below. Put

$$r=(1,\rho,\rho^2),\qquad \ell=(1,\rho^2,\rho),\qquad A=\operatorname{ann}r,\qquad K=\ker\ell.$$

**Proved.** $Tr=\rho r$, $S\ell=\rho^{-1}\ell$ and $\ell(r)=3+2\rho$. The other two roots of $x^3-x-1$ are conjugates with modulus $1/\sqrt\rho$ since the product of all three is one. So $T$ contracts $K$ and $S$ expands $A$ at reciprocal rates. Here a rate is the exponential factor per tick: in suitable real plane coordinates the remaining motion is a rotation, not necessarily a Euclidean rotation in the original slots. For example on $A$ take

$$f=(-\rho,1,0),\qquad g=(-\rho^2,0,1),\qquad Sf=-\rho g,\qquad Sg=f-\rho^2g.$$

Give rate $(\sqrt\rho)^j$ degree $j$. The five spaces in increasing order are

$$V(\mathbb R\ell),\quad U(K),\quad \mathbb RE+\mathbb RF,\quad V(A),\quad U(\mathbb Rr).$$

The table gives the **span** of products, by degree; a dash means zero. In the middle, $D$ is the two-dimensional diagonal space.

| Left / right | −2 | −1 | 0 | 1 | 2 |
|---|---|---|---|---|---|
| −2 | — | — | −2 | −1 | $F$ |
| −1 | — | −2 | −1 | $E$ | 1 |
| 0 | −2 | −1 | $D$ | 1 | 2 |
| 1 | −1 | $F$ | 1 | 2 | — |
| 2 | $E$ | 1 | 2 | — | — |

Indeed $UV=(x\cdot y)E$, $VU=(x\cdot y)F$, $U(x)U(y)=V(x\times y)$ and $V(x)V(y)=-U(x\times y)$. The two plane pairings are nondegenerate since $\ell(r)\ne0$. Crossing $r$ with $K$ spans $A$ and crossing $\ell$ with $A$ spans $K$. The diagonals select rows on the left and columns on the right.

In particular $f\times g=r$. Thus **any basis** of the growing lower plane multiplies to a generator of the faster upper line, scaled by minus its oriented area in this basis. Conversely the line recovers the plane by annihilation in the lower slot. The entire growing three-space is even the intersection $U(r)\mathbb O_s\cap\mathbb O_s U(r)$: the left image adds only $E$ and the right image only $F$. On the shrinking side the upper plane basis $(-\rho^2,1,0),(-\rho,0,1)$ multiplies to $V(\ell)$.

Both threes are totally null for $ab-x\cdot y$. Internally the product line kills the whole three on both sides, and no nonzero plane component does, since its alternating area with some partner is nonzero. Thus all triple products vanish and each algebra is associative. Neither is an ambient ideal: the two opposite lines multiply to $(3+2\rho)E$ or $(3+2\rho)F$ in reverse order. Neither contains a nonzero rational vector, by independence of $1,\rho,\rho^2$ over $\mathbb Q$. This is a real decomposition of the paired clock, not a splitting of the integer lattice. Padded golden instead has an extra neutral axis in each triple, from its eigenvalue $-1$.

### Can two turning triples give a stationary area?

Run **two copies of the clock**: $(t,u,v)\mapsto(t,Tu,Tv)$, $T(a,b,c)=(b,c,a+b)$. Exactly two nonzero [six-sphere readings](../../research/recursive/dimension-dial.md#a-quadratic-three-ball-shadow-of-the-six-sphere) can stay constant along an orbit:
$$Q=\frac{2u\times v}{t^2+|u|^2+|v|^2},\qquad Q_\pm=\pm\frac{\sqrt{3\rho^2-4}}{\rho^4}\,\ell,\qquad \ell=(1,\rho^2,\rho).$$
The axis is the [bin weight](../plastic/modes.md#a-conserved-three-bin-mixer-is-not-the-growing-clock). Two copies of the growing state $(1,\rho,\rho^2)$ give zero. Divide the last two entries of $Q$ by their sum: either sign gives the [open tree's first-return shares](../ladder/star.md#what-happens-if-one-arm-never-sends-the-tip-back) $\rho^{-2},\rho^{-3}$ for two and three ticks.

Take $t=0$, $D=3\rho^2-4$ and $\beta=(-\rho+i\sqrt D)/2$, a root of $z^3-z-1$. Put
$$u+iv=e=2(1,\beta,\beta^2)=x+i\sqrt D\,y,\qquad x=(2,-\rho,2-\rho^2),\quad y=(0,1,-\rho).$$
Then $x\times y=2\ell/\rho$ and $|e|^2=4(1+\rho^{-1}+\rho^{-2})=4\rho^3$. This gives the positive sign; conjugation reverses it. Each tick $Te=\beta e$ scales both numerator and denominator by $1/\rho$.

Conversely, the numerator moves by $T^{-\mathsf T}$, so a constant nonzero reading lies on its only real eigenline $\mathbb R\ell$. Both inputs lie in $\ker\ell$. The denominator must decay as $\rho^{-n}$, forcing $t=0$. Write $u+iv=ae+b\bar e$. After scaling the denominator by $\rho^n$, only this term can vary:
$$8\operatorname{Re}\!\left(a\bar b(1+\beta^2+\beta^4)(\beta/\bar\beta)^n\right).$$
The geometric sum is nonzero since $|\beta|<1$. The first three powers of $\beta/\bar\beta$ are distinct points on a circle. No vertical line contains all three after nonzero scaling. Hence $a=0$ or $b=0$, and the remaining complex factor cancels.

**Which scale makes the coordinates exact?** Three ticks put $(1,\beta,\beta^2)$ on the unit sphere without a square root for normalization. Write $z=u+iv=(\beta^3,\beta^4,\beta^5)$ and $M=uu^{\mathsf T}+vv^{\mathsf T}$. Since $|\beta|^2=1/\rho$, the three squared lengths of the pairs $(u_j,v_j)$ are the [plastic ring shares](../../research/recursive/ring/ball.md):

$$\operatorname{diag}M=(\rho^{-3},\rho^{-4},\rho^{-5})=(q,p^2,pq),\qquad (p,q)=(\rho^{-2},\rho^{-3}).$$

Keep the three-tick return and split the two-tick return once more. This explains why the lengths squared sum to one. A common phase changes neither $M$ nor $Q$; conjugation keeps $M$ and reverses $Q$.

**Double the coordinates.** Applying $T^3$ to $x,y$ gives $2u,2v/\sqrt D$ in $\mathbb Z[\rho]$: three integer coefficients per entry, not an [ordinary integer grid](../ladder/star.md#what-happens-if-one-arm-never-sends-the-tip-back). Keep applying $T$ for the homogeneous reading, or $\sqrt\rho\,T$ to stay on the unit sphere. Both $\rho$ and $\sqrt\rho$ are algebraic units since $\rho^{-1}=\rho^2-1$.

Two is sharp even allowing algebraic integers in any number field. At any phase $M_{12}=\rho^{-3}\operatorname{Re}\beta=-1/(2\rho^2)$. If a positive integer $N$ clears all coordinates, $N^2M_{12}$ is integral, so $N^2/2$ is a rational algebraic integer and $N$ is even.

Can each pair use its own integer multiplier? At one instant $\rho^{-2}(\beta^{-1},1,\beta)$ needs no doubling in the middle. But each normalized tick multiplies every $z_j$ by $\sqrt\rho\,\beta$ (or its conjugate). The dot product of the same pair on consecutive ticks is $-\rho^{3/2}M_{jj}/2$, again half a unit. **Every fixed pair multiplier must be even** to store both ticks.

**Stationary does not mean stable.** A nonzero component along $r=(1,\rho,\rho^2)$ in either starting triple grows by $\rho^{3/2}$ per tick relative to the turning mode. Common normalization leaves that ratio alone. By the [rank-one limit](#which-maximizing-cells-come-from-a-single-direction), dividing both triples by $\rho^n$ leaves multiples of $r$ plus $O(\rho^{-3n/2})$. At least one multiple is nonzero, so the denominator stays away from zero while the leading cross product vanishes: $Q_n=O(\rho^{-3n/2})$.

For a **known stationary orbit**, keep $Q$ or $M$ itself if that is all you need. To display the moving triples, keep the fixed seed $z$ and advance one unit phase by $\sqrt\rho\,\beta$ per tick. For the other hand conjugate both seed and multiplier. Restore the phase to unit length as needed and form each frame afresh. This avoids feeding rounded triples back into $T$; it neither corrects angular drift nor preserves an arbitrary input.

**Even here $Q$ alone cannot predict the next reading.** Replace $x$ by $x+cy$ with $c=-2x\cdot y/|y|^2=2(2\rho-1)/(1+\rho^2)$. Both lengths and the cross product agree. After one tick the cross products still agree, but the denominators differ by $c(4-2\rho+c)>0$ since $Tx\cdot Ty-x\cdot y=2-\rho$ and $|Ty|^2-|y|^2=1$.

**Does the area need a winding between ticks?** Run the same [real constant generator](../sensing.md#does-this-work-between-actual-plastic-ticks) on both triples. For a fixed start, compare the forecasts at time $s=1/3$ for windings $k=0,1,2$. If all three agree, every winding gives the same area at every real time, even though the inputs can differ. Zero stays zero.

Indeed the multiplier on $e$ is $\rho^{-s/2}\exp(is(\arg\beta+2\pi k))$. At a third of a tick the three inverse transposes differ by third turns on the conjugate plane in mode coordinates. Positive normalization cannot hide that turn unless the nonzero normal lies along $\ell$. Then the only winding dependence in the scaled denominator above is through the phase $\exp(2is(\arg\beta+2\pi k))$. Again the three points force $a\bar b=0$. Either pure mode gives
$$Q(s)=\frac{Q_\pm}{1+\rho^s t^2/(|u|^2+|v|^2)}.$$
At $s=1/2$ even the reflected pair passes: increasing $k$ by one negates both triples in $\ker\ell$. It fails at $s=1/3$, since passing with $t=0$ would make its reading constant.

**Rational ticks keep the factor, not the field.** For the unit seed $(\beta^3,\beta^4,\beta^5)$, at $s=m/n$ the normalized multiplier satisfies $\eta^n=(\sqrt\rho\,\beta)^m$ for every winding. Thus $\eta$ is an algebraic unit. Each complex entry $w$ stays integral, hence so do $w+\bar w$ and $(w-\bar w)/i$. No fixed number field suffices even for one winding: at $s=1/n$ the multipliers approach 1 without reaching it for large $n$, and their conjugates are bounded by the largest conjugate modulus of $\sqrt\rho\,\beta$. Bounded degree would leave only finitely many monic integer minimal polynomials, since their coefficients are symmetric sums of those conjugates.

To vary the reading instead of the phase alone, start a pure mode with $t^2=|u|^2+|v|^2$. The fraction of $Q_\pm$ left at time $s$ is $1/(1+\rho^s)$: at $s=-1,0,1$ it runs from the two-tick tree share $\rho^{-2}$ through $1/2$ to the three-tick share $\rho^{-3}$.

**Which three samples put the turning pair on the rim?** Take the same three integer ticks with the same positive gains on both copies. Require the readings *before normalization* to recover any starting triple. The unique shortest span uses ticks **0, 2, 3** from the first sample. Put $s=1/\rho$. The first four samples are $a,b,c,a+b$, so use

$$A(a,b,c)=\big(\sqrt{s^3}\,a,\ \sqrt{1-s^4}\,c,\ s^2(a+b)\big).$$

Undo the gains and subtract the first reading from the last to recover $b$. This changes the reader, not the clock. It even reduces the squared length of every nonzero triple by $s^5[(a-\rho b)^2+b^2]+s^4c^2$.

For $w=A(u+iv)$ at $t=0$, the [area identity](../../research/recursive/dimension-dial.md#a-quadratic-three-ball-shadow-of-the-six-sphere) gives $\sqrt{1-|Q_{\rm out}|^2}=|\sum_j w_j^2|/\sum_j|w_j|^2$. The output reaches the rim of the three-ball when its real and imaginary parts are perpendicular and equally long. For the seed $(1,\beta,\beta^2)$ the sum of squares vanishes:

$$s^3+(1-s^4)\beta^4+s^4\beta^6=s+\rho\beta+\beta^2=0.$$

Here $\beta^4=\beta^2+\beta$, $\beta^6-\beta^4=1+\beta$ and $1+s^4=\rho$. Common phase, further ticks and conjugation preserve zero. The squared gains are unique up to scale since $1,\beta^4$ are independent over the reals.

Why skip tick 1? For three consecutive samples put $p_j=|w_j|^2/\sum_i|w_i|^2$ and $\theta=\arg\beta$. Taking the real part after removing the middle phase bounds the same ratio:

$$|p_0e^{-2i\theta}+p_1+p_2e^{2i\theta}|\ \ge\ \cos(2\theta)=(\rho-1)/2>0.$$

Equality requires dropping the middle sample and sharing power equally between the ends. The only other choice spanning three ticks, $0,1,3$, loses $c$.

Even arbitrary **rational** linear mixing cannot reach the rim. If the same rational matrix on both copies made the sum of squares vanish, sending $\beta$ to its real conjugate $\rho$ would give a sum of real squares equal to zero. Every row would annihilate $(1,\rho,\rho^2)$, forcing the zero matrix by rational independence.

One [exact cubic replay](../../../examples/atlas/plastic_layers.rs) checks the product table, stationary area and weighted readings before and after a tick: `cargo test --locked --offline --features experimental --example atlas plastic_planes`.

## When do opposite actions share three directions instead of one?

In the real split algebra $O$, take nonzero null $a,b$. Write $B(x,y)=N(x+y)-N(x)-N(y)$.
Both $aO$ and $Ob$ are [four-planes](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes). They equal the kernels of multiplication by $\bar a$ on the left and $\bar b$ on the right, respectively: inclusion follows from the inverse identities, then dimensions agree.
To lie in both, $ax$ must pass one test. Polarize $(ax)\bar x=N(x)a$:

$$(ax)\bar b=B(x,b)a-(ab)\bar x.$$

If $ab=0$, the test has rank one, so the common space is the hyperplane $a(b^\perp)$ in $aO$. Otherwise the second term has rank four since $ab$ is nonzero and null. The first can cancel at most one rank. The common space already contains $ab$, so it is **exactly its line**. This explains the growing three above: $U(r)^2=0$. Orthogonality alone cannot tell: $U(e_1)$ pairs to zero with both itself and $U(e_2)$, but only the first product vanishes.

**Same rates, different overlap.** Take $a=E+U(e_1)$ and $b=F+sU(e_1)$. Both are idempotents and $B(a,b)=1$ for every real $s$. A step by $(1+3a)/2$ on the left doubles $aO$ and halves its complementary kernel, since left multiplication by $a$ is a projection. The analogous right step doubles $Ob$. Their expanding spaces meet in three dimensions at $s=-1$, but in just one everywhere else: $ab=(1+s)U(e_1)$. Exchanging the two markers gives $ba=0$ throughout. These are norm-preserving actions, not product automorphisms.

`FRAME.EXT` checks both steps at $s=-1,1,2$ on the four columns of $y=a(c,v,0,0)$. Its top slots are $(c,v)$. The right expansion defect $4y-y(1+3b)$ is $3(c,-sc e_1,(1+s)e_1\times v,0)$, leaving either three free parameters or only $v_1$.

**How close are the two planes before they meet?** Use the ordinary Euclidean metric on the eight slots, not $B$. The four principal sines (singular values of projection from $aO$ onto the orthogonal complement of $Ob$) are
$$0,\quad t,\quad t,\quad 1,\qquad t=\frac{\|ab\|}{\|a\|\|b\|}.$$
Thus the two extra directions approach continuously even as their exact count jumps. In the replay $t=|1+s|/\sqrt{2(1+s^2)}$: the four input columns have squared lengths $1,1,2,2$ and the defect columns are orthogonal with squared lengths $9(1+s^2),0,9(1+s)^2,9(1+s)^2$.

To see the general formula, write $p^*=(d,g,u,h)$ for $p=(d,u,g,h)$. The Zorn product gives $L_p^\mathsf T=L_{p^*}$ and likewise on the right. For null $p$, Moufang gives $L_p L_{p^*} L_p=L_{p p^* p}=\|p\|^2 L_p$: polarize the inverse identity to get $(p p^*)p+N(p)\overline{p^*}=B(p,\overline{p^*})p$. So multiplication by $p$ on either side is an isometry times $\|p\|$ off its kernel, meaning on the Euclidean orthogonal complement.

Consequently the nonzero singular values of $D:x\mapsto(ax)\bar b$, divided by $\|a\|\|b\|$, are precisely the nonzero principal sines. Put $m=\|ab\|$. In the polarized formula above the second term has four singular values $m$ when $m>0$. Restrict to $B(x,b)=0$: on this hyperplane $D$ has norm at most $m$ and still stretches a subspace of dimension at least three by $m$. By min-max its second and third singular values are $m$. Its squared Frobenius norm is $\|a\|^2\|b\|^2+4m^2-2m^2$, since the cross pairing of the two terms before subtraction is $\langle a,(ab)b^*\rangle=m^2$. Rank three now fixes the top value. For $m=0$ only the rank-one term remains.

### Where is the Riemann sphere in these angles?

Fix the four-space of right labels
$$b=dF+xU_1+yU_2+zV_3,\qquad (\alpha,\beta)=(d+iz,x+iy).$$
Every nonzero member is null. On the left take
$$a=AE+BF+h(U_1+V_1)+p(U_2+V_2),\qquad AB=h^2+p^2,\quad a\ne0.$$
Multiplication $b\mapsto ab$ stays in the four-space. Its new $(d,z,x,y)$ are
$(Bd+hx+py,Bz+hy-px,Ax+hd-pz,Ay+pd+hz)$. Thus it is complex linear with matrix
$$H=\begin{pmatrix}B&h-ip\\h+ip&A\end{pmatrix}.$$
This Hermitian matrix has rank one and $\|a\|^2=A^2+B^2+2(h^2+p^2)=(\operatorname{tr}H)^2$.
So $H/\operatorname{tr}H$ projects orthogonally onto the line perpendicular to $\ker H$.

Write $w=(\alpha,\beta)$ and let $k$ span $\ker H$. The middle principal sine between $aO$ and $Ob$ is exactly the **normalized chordal distance**, half the chordal metric on $\mathbb{CP}^1$ in [Carne, *Complex Analysis*, Ch. 3, §3.1](https://www.dpmms.cam.ac.uk/~tkc10/complex_2007/Chapter3.pdf)
$$t=\frac{\|Hw\|}{|\operatorname{tr}H|\|w\|}
=\frac{|k_1\beta-k_2\alpha|}{\|k\|\|w\|}.$$
Both points of $\mathbb{CP}^1$ vary freely: take any nonzero $w$ and use $H=I-kk^*/\|k\|^2$ for any desired kernel line. In particular $A=B=h=1,p=0$ and $w=(1,s)$ give $|1+s|/\sqrt{2(1+s^2)}$ for real $s$. This recovers the earlier **distance**, not the earlier left label $E+U_1$.

**Three fixed readings.** Use kernels $[1:0]$ (infinity in the chart $\alpha/\beta$), $[1:1]$, $[1:i]$ and call the squared distances $D_0,D_1,D_i$. With $S=|\alpha|^2+|\beta|^2$,
$$|\beta|^2/S=D_0,\qquad \bar\alpha\beta/S=(1/2-D_1)+i(1/2-D_i).$$
These give every entry of $ww^*/S$ and hence its image line, without dividing by a possibly zero component. Two fixed readings cannot suffice: on the unit sphere with coordinates $(2\Re(\bar\alpha\beta),2\Im(\bar\alpha\beta),|\alpha|^2-|\beta|^2)/S$, each squared distance is half of one minus a dot product with the probe's sphere point. Antipodes perpendicular to both probes tie.

**What is lost?** On unit right labels this is the Hopf map $S^3\to S^2$ ([Hopf, *Über die Abbildungen der dreidimensionalen Sphäre auf die Kugelfläche*, 1931, §5](https://eudml.org/doc/159489): with $\alpha=x_1+ix_2$, $\beta=x_3+ix_4$ his chart (4) is $\alpha/\beta$, and his (1) is the sphere point above with its second coordinate negated). Every phase $e^{i\theta}w$ gives the same answers to all these probes. The plane $Ob$ already identifies opposite signs but not other phases, leaving a circle even after that identification. This is not a discrete covering, nor a parametrization of the full null quadric. [Exact mixed products and inverse](../../../examples/atlas/null_planes.rs): `cargo test --locked --offline --features experimental --example atlas sphere_distances`.

**Added here:** the classical chordal metric and Hopf map appear as a principal sine between split null planes, where a null left label acts by a rank-one Hermitian projector and three fixed probes recover the sphere point.

### Which angles recover the hidden phase?

Suppose the sphere point $n=(2\Re(\bar\alpha\beta),2\Im(\bar\alpha\beta),|\alpha|^2-|\beta|^2)/S$ is known. Recovering the **real** line of $b$ takes three more fixed mixed angles, or just two if their labels can depend on $n$. These are extra readings after learning $n$, not a lower bound on a joint experiment.

Use left labels $U_1$, $U_1+U_2-V_1+V_2$, $E-F-U_1+V_1$ in that order. They are null. With the same right label $b$, their squared product lengths divided by the respective squared left lengths are
$$d^2+y^2,\quad ((d-z)^2+(x-y)^2)/2,\quad ((x-d)^2+(y+z)^2)/2.$$
So the three readings $2t_j^2-1$ are the components of $r=\Re q$, where
$$q=(\alpha^2-\beta^2,\ i(\alpha^2+\beta^2),\ -2\alpha\beta)/S.$$
Expansion gives $n\cdot q=0$, $q\cdot q=0$, $q\cdot\bar q=2$ and $n\times r=\Im q$. Thus $r$ is a unit tangent. Changing phase by $\theta$ multiplies $q$ by $e^{2i\theta}$, so the tangent runs once around its circle as $\theta$ runs modulo $\pi$. For example, $(1,1)$ and $(i,i)$ give the same $n$ and the same first two readings but opposite third readings.

**Inverse.** Omit an index $k$ maximizing $|n_k|$ and set
$$r_k=-\sum_{j\ne k}n_jr_j/n_k.$$
With $n$ exact, the Euclidean error multiplier from the two retained components to $r$ is $1/|n_k|\le\sqrt3$ by Cauchy–Schwarz. At an axis the omitted component is zero. Now $q=r+i(n\times r)$ gives
$$\frac{(\alpha^2,\beta^2,\alpha\beta)}{S}=\tfrac12(q_1-iq_2,-q_1-iq_2,-q_3).$$
Take a square root of either **nonzero** square and divide the mixed term by it. This works at either pole and leaves exactly the common sign.

**Why not fewer?** On a fixed phase circle one continuous scalar cannot distinguish every point. Moreover for any fixed nonzero null left label the squared sine is a real quadratic in the four real coordinates divided by $S$. Grouping the terms in $w,\bar w$, the only phase dependence is $\Re(e^{2i\theta}Q(w))/S$ for a homogeneous complex quadratic $Q$. Even a nonzero such quadratic vanishes on some complex line (including a possible root at infinity). There the first of any preset pair is constant and the second alone must fail.

`cargo test --locked --offline --features experimental --example atlas sphere_` checks both stages. The [phase replay](../../../examples/atlas/null_planes.rs) compares the quadratic forms on four axes and six pair sums, which fixes all coefficients by polarization.

### How many left steps move the Riemann sphere?

**Three always suffice.** For an invertible complex two-by-two matrix $M$, the exact test for **at most two** is
$$\frac{(\operatorname{tr}M)^2}{\det M}\in\mathbb R.$$
We want the action $[w]\mapsto[Mw]$ on every line of the [four-space of labels](#where-is-the-riemann-sphere-in-these-angles), including infinity. Count real split octonion left multiplications in sequence, not a multiplication by their regrouped product. The intermediate vectors need not stay in the four-space.

**Prior art.** A square matrix is a product of two Hermitian matrices, at least one nonsingular, exactly when it is similar to its adjoint ([Bosch, *Note on the factorization of a square matrix into two Hermitian or symmetric matrices*, 1987, Theorem 2](https://doi.org/10.1137/1029077), which traces these results to Frobenius, 1910). A nonscalar two-by-two matrix is similar to its adjoint exactly when its trace and determinant are real, so the test is that theorem up to scale, and $(\operatorname{tr}M)^2/\det M$ is the Möbius map's conjugacy invariant in Carne's §3.3. Added here, beyond these sources: the count of at most three, its realization by real split left steps, and the coefficient field below.

Drop the null condition on the **left** label above. Its action on the four-space is still $H$, now any Hermitian matrix, and $N(a)=\det H$. A nonsingular $H$ moves the sphere bijectively. A rank-one $H$ sends every point except its kernel to a single point; at the kernel the output is zero, not a projective point. None of this requires a product automorphism. The normalized chordal distance $t$ need not stay fixed: the wedge of two columns gains $\det M$, so
$$t(Mv,Mw)=\frac{|\det M|\,\|v\|\|w\|}{\|Mv\|\|Mw\|}\,t(v,w).$$
As $w\to v$ the factor becomes the stretch of a short curve in Carne's Exercise 7.

**Why two can fail.** Any real-linear lift restricting to this projective map acts on the four-space by $cM$ for one nonzero complex $c$. Indeed, after applying $M^{-1}$ each nonzero vector is multiplied by a scalar; addition of complex-independent vectors forces their scalars to agree. Compare dependent vectors through a third independent one.
On all eight slots $D=L_a L_b$ satisfies
$$D^2-2\operatorname{Re}(ab)D+N(a)N(b)I=0.$$
Polarize $L_aL_{\bar a}=N(a)I$ with $\bar b$ to get $D+L_{\bar b}L_{\bar a}=2\operatorname{Re}(ab)I$, then multiply by $D$. Restrict the quadratic to the four-space. For nonscalar $cM$ its monic quadratic is unique, so its trace and determinant are real. Their ratio in the test is independent of $c$. Identity needs no steps; pad any shorter word by the unit.

**How to build two.** For nonzero trace scale it to one; the test then gives real determinant. For zero trace scale the determinant to be real instead. A nonscalar matrix with real trace $r$ and real determinant $d$ has a basis $v,Mv$ (otherwise every line is fixed). In that basis it factors as
$$\begin{pmatrix}0&-d\\1&r\end{pmatrix}
=\begin{pmatrix}-d&0\\0&1\end{pmatrix}
\begin{pmatrix}0&1\\1&r\end{pmatrix}.$$
The diagonal factor multiplies just the first row by $-d$, leaving the trace entry $r$ in the second row. Both factors are Hermitian. If $C$ is the basis matrix, replace factors $H,K$ by $CHC^*$ and $(C^{-1})^*KC^{-1}$. This works even for a repeated root without two eigenvectors.

**How to build three.** Scale $M$ to real determinant. Solve $\operatorname{tr}(MH)=0$ for traceless Hermitian $H$: two real homogeneous equations in three real unknowns. Any nonzero solution has $H^2=\lambda I$ with $\lambda>0$. Now $MH$ has real trace and determinant, so apply the two-factor construction and multiply on the right by $H$. The result is $\lambda M$.

**What field do these Hermitian factors need?** For entries over $K(i)$ with $K\subseteq\mathbb R$, the smallest real coefficient field containing $K$ is $K(|\delta|)$, $\delta=\det M$. Indeed, if a Hermitian word gives $cM$, one nonzero entry of $M$ recovers $c$ by division. Its determinant $c^2\delta$ is real, so $|\delta|=|c^2\delta|/|c|^2$ belongs to the real coefficient field. Conversely take $c=\bar\delta+|\delta|$ for nonreal $\delta$, otherwise one. Then $c^2\delta$ is real and the remaining construction uses field operations alone. Thus $z\mapsto(1+i)z$ needs $\sqrt2$ over the rationals in this alphabet. Unlike the length obstruction, this necessity only concerns Hermitian factors.

**A spiral requiring three.** Read rightmost first:
$$\begin{pmatrix}2&0\\0&1\end{pmatrix}
\begin{pmatrix}0&1+i\\1-i&0\end{pmatrix}
\begin{pmatrix}0&1\\1&0\end{pmatrix}
=(1-i)\begin{pmatrix}2i&0\\0&1\end{pmatrix}.$$
The test gives $2+3i/2$. In the chart $z=\alpha/\beta$ this fixes zero and infinity, and takes $1\to2i\to-4\to-8i\to16$. The squared distance to infinity falls from $1/2$ to $1/257$. The [integer replay](../../../examples/atlas/frame.rs) checks the four real columns, the orbit and its distances, and a two-step translation. It also checks the companion product on every column for $r\in\{0,2\}$ and $d\in\{-1,1\}$, including the double root at $(2,1)$. Both sides are affine in each parameter separately, so these four pairs determine every coefficient. Run `cargo run --locked --offline --features experimental --example atlas -- FRAME.EXT`.

### Which clock predicts the volume when the product has three clocks?

Let $C(xy)=(Ax)(By)$ for real linear split-norm isometries. The **edges** move by $C$, but the **marker** of a left cell moves by $A$ and the marker of a right cell by $B$: $C(zO)=(Az)O$ and $C(Ow)=O(Bw)$. Here $B$ denotes the second clock; write $P$ for the full split pairing. For nonzero null markers the Euclidean four-volume multipliers are
$$J_C(zO)=\frac{\|Az\|^2}{\|z\|^2},\qquad J_C(Ow)=\frac{\|Bw\|^2}{\|w\|^2}.$$
The middle principal sine therefore changes by $t'/t=g_C(zw)/(g_A(z)g_B(w))$ for $g_M(x)=\|Mx\|/\|x\|$ when $zw\ne0$. When $zw=0$ it stays zero, since the transported product is zero. The converse follows by invertibility.

**Why different clocks?** Join orthonormal bases of $zO$ and $wO$ into eight columns. Their absolute determinant is
$$D(z,w)=\frac{P(z,w)^2}{\|z\|^2\|w\|^2}.$$
Indeed write $z=(a,u,f,b)$ and put primes on the slots of $w$. The [four-column chart](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) gives the joined determinant before normalization as $\det(aK_w-a'K_z)$. This is $((au'-a'u)\cdot(af'-a'f))^2=(aa'P(z,w))^2$ by nullity. Divide by the two chart volumes $a^2\|z\|^2$ and $a'^2\|w\|^2$. Continuity of the constant-rank image planes removes both chart restrictions. Conjugation gives the right-hand determinant too.

Transport the eight columns by $C$. Since $|\det C|=1$, their new determinant magnitude is both $D(z,w)$ and $J_C(zO)J_C(wO)D(Az,Aw)$. Thus the ratios of actual to predicted volume multipliers multiply to one whenever $P(z,w)\ne0$. Each null line belongs to a triple of pairwise nonorthogonal null lines: choose a null partner with pairing one and add to their sum an orthogonal vector of norm $-1$ from the remaining signature $(3,3)$. The three positive ratios must each be one. The same proof uses $B$ on the right. More generally if the three clocks scale the split norms by nonzero $\alpha,\beta,\gamma$, respectively, then $|\det C|=\gamma^4$ and $P(Az,Aw)=\alpha P(z,w)$. So the left prediction picks up $\gamma^2/|\alpha|$ and the right $\gamma^2/|\beta|$.

**A visible difference.** Take $p=2E+F/2$ and $Ax=px$, $By=yp$, $Cx=(px)p$. Moufang gives the three-clock identity; $C$ moves the unit, so is not an automorphism. At $z=E+U(e_1)$ and $w=E+U(e_2)$ both markers start at squared length two. The two volumes scale by $4$ and $17/8$, not the $17/2$ predicted by substituting $C$ for either marker clock. The middle squared sine changes from $3/4$ to $9/17$. `FRAME.EXT` checks the transported Gram determinants and both angle readings with denominators cleared.

### Can one moving reference cover every null label?

**Yes, in four positions, using five charts.** This is a choice of
coordinates for a given label, not recovery from five scalar readings.
Work over the reals with $N(a,u,f,b)=ab-f(u)$ and
$P(x,y)=N(x+y)-N(x)-N(y)$. A nonzero null vector up to scale has
$8-1-1=6$ dimensions. The split signs give
$(S^3\times S^3)/\{\pm1\}$: two equal-length four-vectors normalized
together, up to simultaneous sign. This counts labels, not the
directions around one observer or the lengths of moving arms.

Use a nontrivial idempotent $p$ and its complement $q=1-p$.
Both have trace one and norm zero by $p^2-(a+b)p+N(p)1=0$
for $p=(a,u,f,b)$, so $P(p,q)=1$. When $\alpha=P(p,z)\ne0$, project
$z/\alpha$ onto $\{p,q\}^\perp$ to get six coordinates $w$. The inverse is
$$ [z]=[q+w-N(w)p]. $$
Indeed the coefficient of $q$ is one and nullity fixes the other.
If $\alpha=0$, try exchanging $p,q$. But the standard diagonal pair
misses **every** label with $a=b=0$, even after any number of
[paired ticks or diagonal exchanges](../representations.md#can-the-two-diagonals-trade-places-on-every-tick).

Instead hold the label fixed and move
$p_0=(1,e_1,e_2+e_3,0)$ by $(u,f)\mapsto(Tu,T^{-\mathsf T}f)$.
Try $p_0,1-p_0,p_1,p_2,p_3$ in order. Their span contains the unit
and three successive differences $p_{j+1}-p_j$ perpendicular to it.
The first four pairings $P(p_0,p_j)$ are $0,-2,-1,-1$; the tick
preserves $P$, so the differences have Gram matrix
$$ \begin{pmatrix}4&-3&1\\-3&4&-3\\1&-3&4\end{pmatrix}. $$
Its leading minors $4,7,6$ are positive. Together with the unit this
exhausts the four positive directions. No nonzero null vector can be
perpendicular to all five poles. The label $(0,e_1,-e_3,0)$ needs the
last one. The standard first diagonal $(1,0,0,0)$ needs the
complement: every $p_j$ has last slot zero. Move the label and
reference **together** and a zero pairing stays zero forever.

**Why not fewer?** Any first null pole lies in a totally null four-space.
Start with $\{(a,u,0,0)\}$; if the pole is outside, intersect with its
perpendicular and add its line. The first pairing vanishes on that
whole space, so three further pairings still miss a nonzero vector.
Even three complementary pairs span at most four directions since each
pair sums to the same unit. This lower bound concerns charts chosen
by zero/nonzero tests: follow the all-zero answers. Replay
`cargo test --locked --offline --features experimental --example atlas one_moving_pair`.

### Can seven volume readings recover the marked plane?

**Yes, and six cannot.** Start each probe with the **same** unknown cell: four independent edges spanning a left image $zO$, with $z$ nonzero and null. Read only the exact ratio of new to old Euclidean four-volume. Choose the next command from earlier answers. This is a reset experiment, not one continuous orbit. The target is the plane, equivalently the projective marker $[z]$, not its scale or the original edges. The hand is known.

Paired determinant-one clocks alone cannot do this. Even a switched word fixes the two labels $E,F$ and gives volume ratio one for both. Instead choose any $p$ with $N(p)\ne0$ and move the edges by $C_p(X)=(pX)p$. Moufang gives $(pX)(Yp)=C_p(XY)$, with norm factors $N(p),N(p),N(p)^2$. Thus the preceding formula reads

$$\frac{J_{C_p}(zO)}{|N(p)|^3}=\frac{\|pz\|^2}{\|z\|^2}
=\operatorname{dist}(p,O\bar z)^2.$$

Indeed the [null projection argument](#how-does-a-null-four-plane-name-a-direction) applied on the right by conjugation says multiplication by $z/\|z\|$ is an isometry off its kernel $O\bar z$. Recovering this kernel recovers the marker: solve $wz=0$ on a basis of it. The same-hand intersection count gives exactly one line of solutions.

**Read a matrix entry.** For $x=(s,u)$ and $y=(t,v)$ set $A(x)=(s,u,-u,s)$, $B(y)=(t,v,v,-t)$. These orthogonal four-spaces have squared lengths $2\|x\|^2,2\|y\|^2$ and opposite split signs. The kernel is a graph $A(x)+B(Qx)$ for an orthogonal $Q$: projection to the first four-space is injective by nullity, hence onto, and the lengths must match. At $p=A(x)+B(y)$, minimizing $2\|x-w\|^2+2\|y-Qw\|^2$ gives $\|Qx-y\|^2$. Thus each corrected ratio gives $y^\mathsf TQx$ whenever $\|x\|\ne\|y\|$.

**Three, two, one, then one.** Read three independent linear coordinates of the first column. Their intersection with the unit sphere has at most two points, including the tangent case. For each surviving prefix the next column lies on a unit sphere in its orthogonal complement. In dimension $d$ choose the same $d-1$ rows for all surviving complements, with restrictions of full row rank on each. Failure for a given complement is a proper polynomial condition (use its own basis to see a successful choice); a finite union cannot exhaust the choices. Avoid equal probe lengths too. So two more readings suffice for column two and one for column three. The fourth has at most two choices without a reading. Among at most sixteen completions, choose one final pair $x,y$ avoiding $y^\mathsf T(Q-Q')x=0$ for every distinct pair and avoiding equal lengths. These too are finitely many proper polynomial conditions; enumerating integer choices suffices. No claim of noise tolerance follows.

The same seven readings even **identify the hand** if it was not supplied. For a right cell $Oz$ the distance kernel is $\bar z O$ instead of $O\bar z$. The construction searches both kinds of graphs. Solving for the label on each side cannot succeed on both: [opposite images](#when-do-opposite-actions-share-three-directions-instead-of-one) intersect in one or three dimensions, never four.

**Why not six?** Projective null labels form the compact smooth six-manifold $(S^3\times S^3)/\{\pm1\}$ with simultaneous sign, by the same split coordinates. Even allow any real scalar smooth in the label for each fixed past. Keep a compact connected component of possible labels without boundary. If the next reading is constant on it, keep it; otherwise choose an attained regular value in the interior of the range (Sard's theorem) and keep one component of that level. This loses only one dimension. After five answers at least one dimension remains. The component contains a circle (in dimension one it is a circle), and no continuous real reading embeds a circle. Adaptivity cannot separate that last pair.

**Exact replay.** For $z=E+F\pm(U_1+V_1)$ six zero matrix entries still allow both labels. The column axes in order are $2,1,4,3$ up to signs. With the same plane restored before each probe, try this finite menu: repeat the sixth probe, use $x=(1,1,1,1),y=(2,2,2,2)$, or use $x=(1,1,2,2),y=(1,2,2,4)$. The corrected gains split the sixteen completions into one group, five groups of sizes $1,4,6,4,1$, or sixteen singleton groups, respectively. Only the last command can identify the plane on this record. [Moved-edge Gram determinants](../../../examples/atlas/null_planes.rs) check both original labels against all three commands and also distinguish $E,F$: `cargo test --locked --offline --features experimental --example atlas seven_volumes`.

## Three cubic ticks from one golden pair gate

Let $G_{ij}$ replace the **ordered** pair $(u_i,u_j)$ by $(u_j,u_i+u_j)$ and leave the third register alone. The following are straight-line identities over the integers. Read the whole row as **one native tick**, not each gate as one tick.

| Native law | Input $(a,b,c)$ after the pair gate(s), in order | Final wiring | Result |
|---|---|---|---|
| Plastic | $G_{12}:(b,a+b,c)$ | swap wires 2,3 | $(b,c,a+b)$ |
| Supergolden | $G_{13}:(c,b,a+c)$ | swap wires 1,2 | $(b,c,a+c)$ |
| Supersilver | $G_{13}:(c,b,a+c)$, then $G_{31}:(a+2c,b,c)$ | rotate left | $(b,c,a+2c)$ |

With ordered ports selectable and permutations free, these cost respectively **one, one, and two** golden gates. With wire permutations charged as transpositions, the displayed schedules additionally use one, one, and two swaps; this is not a routing optimality claim. For the free-wiring lower bound, zero gates give only a permutation. Every one-gate map is a wire permutation before and after a single fixed gate; its entries are zero or one, never the coefficient two required by supersilver. The [basis-column replay](../../../examples/joining_return/super_ratio.rs) exhausts those possibilities and compares repeated compiled ticks with the native clocks: `cargo test --locked --offline --features experimental --example joining_return golden_pair_schedules`.

This is **synthesis, not conjugacy**. The isolated two-word golden tick satisfies $G^2-G-I=0$. So do its synchronized direct sums, changes of basis, and induced maps on invariant subspaces and quotients. None can have one of these irreducible cubics as its minimal polynomial. A third register and routing between ticks change the operator. If a pickup reads only native tick boundaries, the compiled and native clocks agree for every seed and cannot be distinguished there; an intermediate gate read has no such guarantee.

**A fixed read can cost two swaps.** Put the three registers on a line.
Allow only adjacent gates in either order and adjacent swaps $S_{ij}$.
Charge one step each, with no spare register, free relabelling or fused
routing. Compare the final triple alone with also reading physical wire
1 just after each gate, before any further swap. The required reads
come from the table above. Execute each row below from left to right.

| Law | Shortest for the endpoint | Required reads | Shortest with those reads |
|---|---|---|---|
| Plastic | $G_{12} S_{23}$ | $b$ | $G_{12} S_{23}$ |
| Supergolden | $S_{12} G_{23}$ | $c$ | $S_{23} G_{12} S_{23} S_{12}$ |
| Supersilver | $S_{12} G_{23} G_{32} S_{23}$ | $c,a+2c$ | $S_{23} G_{12} G_{21} S_{12} S_{23} S_{12}$ |

Both shortcuts first report $b$ instead of $c$; try $(0,1,0)$.
The same replay command checks the three rows on all basis inputs
and exhausts shorter words over the six adjacent operations.

**The two extra swaps are necessary for every integer $k\ge1$.**
Target $(b,c,a+kc)$ and require wire 1 to read $c$ after odd gates
and $a+jc$ after even gate $j$. Track coefficients, not one seed.
Each gate adds its second input to the sum of the wires. The total
increase is $kc$, so no added input can contain $a$ or $b$: all
coefficients are nonnegative. Starting with one pure $c$, each gate
therefore preserves that wire’s value and adds it to another. It
cannot add to $b$, since no later gate could remove the extra $c$.
Exactly $k$ gates exchange $c$ with the growing sum.

At least one swap must first bring $a,c$ together. Every operation
has determinant $-1$ and the target has determinant $1$, so even $k$
requires at least two swaps. For the endpoint alone, start with
$S_{12}$, alternate $G_{23},G_{32}$ for $k$ gates and append $S_{23}$
only for even $k$. This attains both bounds.

With the required reads, the last gate must use wires 1 and 2:
the untouched wire carries $b$. Immediately afterwards the order is
$(c,a+kc,b)$ for odd $k$ or $(a+kc,c,b)$ for even $k$. These take
two or three more adjacent swaps respectively. Start with $S_{23}$
and alternate $G_{12},G_{21}$ to attain those orders and every
required read; finish as in the last two rows. These are operation
counts, not timings.

## Refine a super-ratio pulse without changing its total

For supergolden ($p=1$) and supersilver ($p=2$), the direct ruler $w>1$ obeys $w^3=pw^2+1$. At $z=1/w$ the native children $C(z)=pz+z^3$ have total 1. Replacing one child at tick $a$ adds $z^a(C-1)$ to the arrival tape. The exact discounted reading stays 1, even when multiple pulses arrive together. The tape is not fixed.

Use one epoch and the same two receivers for all trains: the sign read $T(-1)$ and the sixth-turn read $T(\zeta_6)$, with $\zeta_6=e^{i\pi/3}$. Starting from $C$:

| Refine one child at | Pulse count in each train | Sign readings in order | Sixth-turn readings |
|---|---:|---|---|
| Lag 1 vs lag 3 | $2p+1$ | $1,\ 1$ | $-(p+1)+(2p-2)\zeta_6,\ 1$ |
| Lag 2 vs lag 3, after the common lag-1 refinement | $3p+1$ | $-p-1,\ p+3$ | not needed for the sign contrast |

The second row gives $(-2,4)$ and $(-3,5)$: equal total and equal count do not fix the alternating read. Replaying either tape against itself gives zero contrast. Delaying either whole tape one tick negates its sign read and rotates its sixth-turn read by $\zeta_6$.

**Forced read versus free clock.** If the **first** two refined tapes are installed as separate renewal rules $T$, their denominators are $1-T=(1-C)(1+z^a)$, $a=1,3$. Both have the alternator $\Phi_2(z)=z+1$; only lag 3 adds $\Phi_6(z)=z^2-z+1$. Neither factor belongs to the bare cubic, which has no unit-circle roots: a direct root $x$ of modulus one would have $|x-p|=1$, hence $\operatorname{Re}x=p/2$. For $p=2$ this forces $x=1$, and for $p=1$ it forces $x=e^{\pm i\pi/3}$; none solves $L_{-p,0}(x)=0$. Reversal reciprocates roots and preserves these cyclotomic factors, not a prepared arrival tape.

For an integer triple the direct step is $(a,b,c)\mapsto(b,c,a+pc)$ and the undo is $(a,b,c)\mapsto(c-pb,a,b)$. Reading that undo with the words reversed gives $(a,b,c)\mapsto(b,c,a-pb)$, the companion of $x^3+px-1$. A reverse state step can use subtraction. A reciprocal **launch** evaluated at $z=w>1$ cannot use any nonempty strictly delayed train of positive integer pulses to make unit total: every retained term $w^t$ with $t>0$ already exceeds one.

**Which trees leave a given tape? (Proved.)** Start one pulse at cost 0. Each split puts $p$ labeled short children at the next cost and one long child three later. Let $F$ count the unsplit pulses by cost and $Q$ the splits. Each split removes one pulse and adds $C$, so $F-1=(C-1)Q$. Because $C-1=z^3+pz-1$ has constant term $-1$, the cost-$t$ coefficient reads $Q_t=N_t-F_t$, where $N_t=[t=0]+pQ_{t-1}+Q_{t-3}$ counts the pulses arriving at $t$. So the tape fixes every split count, cost by cost.

The series stops exactly when $F$ has discounted mass one: $z^3+pz-1$ is monic with no rational root, hence irreducible, and so it divides $F-1$ exactly when $1/w$ is a root of $F-1$. A tree exists exactly when, in addition, every $Q_t\ge0$; $F_t\ge0$ already gives $Q_t\le N_t$. Each cost independently chooses which $Q_t$ of its $N_t$ arrivals split, so ignoring the order of independent splits there are $\prod_t\binom{N_t}{Q_t}$ labeled trees.

These are three readings, from coarse to fine: the exact scalar admits, the tape fixes the counts, and only the binomial choices remain.

| Tape $F$ | $p$ | Splits $Q$ | Labeled trees |
|---|---:|---|---|
| $1$ | either | none | 1, the unsplit root |
| $z^2+z^3+z^4$ | 1 | $1+z$ | 1 |
| $z^3+2z^4+z^5+z^6$ | 1 | $1+z+z^2+z^3$ | 2: the root's long child or the third short one splits |
| $z+2z^2+z^3+z^4$ | 2 | $1+z$ | 2: either short child splits |
| $2z^2+z^7$ | 1 | $1+z-z^2+z^4$ | none: one pulse reaches cost 2, which must keep two |
| $3z^2+4z^3+z^6+z^8$ | 2 | $1+2z+z^2-z^3+z^5$ | none: three pulses reach cost 3, which must keep four |

The last two tapes are nonnegative with discounted mass exactly one, yet no tree leaves them. The two trees in each tied row leave the same tape, so every reading of that tape, scalar or receiver, agrees on them. The [replay](../../../examples/joining_return/pulse_trees.rs) checks the rows. It enumerates every labeled tree with at most seven splits, node by node and without the product: 626 trees on 341 tapes at $p=1$, 9,525 on 645 at $p=2$. On every tape the count equals the product.

**Which count was wrong? (Proved.)** Fix $p$, the starting tick and the last possible bin, including trailing zeros. Suppose at most one count changed. Reduce the reported tape minus 1 modulo $z^3+pz-1$, keeping three integer coefficients. An error of signed size $d$ in bin $t$ leaves exactly $dz^t$. Multiplication by $z$ sends $(a,b,c)$ to $(c,a-pc,b)$ and is invertible over the integers since $z(z^2+p)=1$. Thus every power is primitive and the gcd of the three coefficients is $|d|$.

For a nonzero discrepancy, match the two signed multiples of successive powers within the horizon. There is at most one match: at the positive real root $0<z<1$ the powers are positive and strictly decreasing. Reject if none matches; otherwise subtract $d$ at that bin. For zero discrepancy change nothing. In **both** cases require nonnegative counts and run the split test above: even a perfect mass check admits the two impossible tapes. This repairs a tape, not the labels of its tree.

Distinct valid tapes therefore differ in at least three bins: one nonzero term cannot vanish, and two cancelling terms would give the same signed multiple of two distinct powers after matching their gcd. The root $1$ and its first split $pz+z^3$ attain three when the horizon includes tick three. The report $pz$ is two errors from the root but just one from the split. Two errors are neither always correctable nor always detectable as multiple errors. The [bounded integer replay](../../../examples/joining_return/pulse_trees.rs) checks both values of $p$ in nine bins, including a dropped count and a spurious last arrival: `cargo test --locked --offline --features experimental --example joining_return pulse_trees`.

**Which tree is it?** Give the root label 1. Append two bits per edge, with digits $0,\ldots,p-1$ for the short children and $p$ for the long one. At each cost visit arriving paths in increasing numerical order. Rank subsets with “split” before “keep”; combine the ranks in mixed radix, earliest cost first, with the binomial counts above as bases. In the first tied row, address 0 splits path 5 (long) and address 1 splits path 64 (three shorts). In the second, 0 splits path 4 and 1 splits path 5.

No search through the other trees is needed. Start with the full interval of $M$ addresses, numbered $0$ through $M-1$. If $k$ of the next $n$ paths must split, the split branch takes the first $k/n$ of the interval by the binomial ratio. The other branch takes the rest. Follow the tree to encode or the address to decode, adding children only for chosen splits. This reconstructs the same ordered arrivals at each cost, leaving a singleton at the end. The replay decodes every enumerated tree's rank back to its split paths. Since the independent count is $M$, every address occurs once.

With the tape known, $\lceil\log_2 M\rceil$ bits are necessary and sufficient at fixed width, zero for a unique tree. For $p=1$, $2z^4+2z^5+2z^6+z^7$ chooses one of three arrivals at cost 4. Its two-bit address `11` is unused. An impossible tape has **no** address, not even 0.

**Physical control.** Calibrate unit pulses, transit delays and the fixed receiver's gain, phase, linear range and losses independently. Keep the epoch and receiver settings fixed, observe after the last arrival but within the calibrated ringdown window, and resolve the sign or both sixth-turn quadratures against the repeat-the-same-train sham and one-tick delay. Count pulses separately; if calibration or window sensitivity cannot resolve the predicted contrast, report it as unresolved rather than a null. The exact replay predicts contrasts, not measured persistence or intrinsic randomness.

**How much precision does one supersilver reading need?** Drop the promise of a complete cut. Let arbitrary nonnegative counts of at most $B$ arrive on three consecutive slots of a known epoch, and read $W=c_0+c_1z+c_2z^2$ at $p=2$, where $z$ is a root of $z^3+2z-1$. That cubic is irreducible, so $1,z,z^2$ are independent over the rationals and $W$ determines the counts. A difference $d$ of two such triples has $|d_i|\le B$ and a nonzero integer norm $d(z)\,|d(z')|^2$. The complex conjugates have $|z'|^2=w$, so $|d(z')|\le B(1+\sqrt w+w)$ and

$$|d(z)|\ \ge\ \frac{1}{(1+\sqrt w+w)^2B^2}\approx\frac{0.0454}{B^2}.$$

Conversely the $(B+1)^3$ readings lie in $[0,(1+z+z^2)B]$, so two of them lie within $1.66/B^2$. The unit powers $z^k$ attain this order. $z^6=1-4z+4z^2$ separates $(1,0,4)$ from $(0,4,0)$ by $0.0087$, the closest pair at $B=4$; truncating to six fractional bits reads both as $116/64$ and loses the decision. Resolving the full range takes between $\log_2((B+1)^3-1)$ and $3\log_2B+5.2$ bits. One scalar carries three counts only by carrying as many bits as they do, and the precision grows with $B$.

**The sharp lower limit.** Write $\Delta_B$ for the smallest positive gap. Then
$$\liminf_{B\to\infty}B^2\Delta_B=\frac1{(2+3z^2)(1+z+w)}=\frac1{9-z+5z^2}\approx0.104445.$$
Indeed, subtract the real reading from its conjugate. For $d=a+bx+cx^2$,
$$|d(z')-d(z)|^2=|z'-z|^2|b-c\overline{z'}|^2=(2+3z^2)(b^2+zbc+wc^2).$$
The maximum is $MB^2$ at $b=c=B$, where $M=9-z+5z^2$. Thus $1\le\Delta_B(\sqrt M B+\Delta_B)^2$ by the norm, giving the lower limit bound since $\Delta_B=O(B^{-2})$.

To approach that corner, reduce $x^k$ modulo the cubic to $d$. Then $d(z')=(z')^k$ has dense directions: otherwise some power of $z'$ is real, identifying two conjugates of $z^k$. But $\mathbb Q(z^k)$ has degree three by the tower law (the two moduli differ, ruling out degree one). Along a subsequence the direction approaches that of $(z'-z)(1-\overline{z'})$. Subtracting $z^k$ does not change the limiting direction, so the invertible real map $(b,c)\mapsto(z'-z)(b-c\overline{z'})$ gives $b/c\to1$ with both growing. Since $a/c\to-z-z^2$ has magnitude below one, the actual cap $B=\max(|a|,|b|,|c|)$ satisfies $B/c\to1$. Now $|d(z')|^2/B^2\to M$ and the norm is one, attaining the bound in the limit.

The replay below compares every positive difference through $B=64$ by the sign of its integer norm. Only $B=12$ comes within 12% of the limit: the minimum there is $z^9=-7+10z+12z^2$. The limit is a lower envelope, not a prediction for every cap.

A promised complete cut is different. Split every leaf before depth $n$ and the reading is $W=w^n$, so uniqueness forces the three slots to the coefficients of $w^n=(2+z^2)^n$, stepping $(a,b,c)\mapsto(2a+b,c,a)$. That reading carries no message.

**The first aliases.** On four slots the law itself is an alias: $(1,0,0,0)$ and $(0,2,0,1)$, one leaf and its split, read the same. Every alias that wide is an integer multiple of $z^3+2z-1$, since the difference vanishes at $z$ and the monic cubic is irreducible; three slots have none. Keeping the pulse count as well adds $d(1)=0$, so an alias is a multiple of $(x-1)(x^3+2x-1)$ and needs five slots: $(1,0,2,0,1)$ and $(0,3,0,1,0)$, four pulses each. Replay `cargo test --locked --offline --features experimental --example joining_return supersilver_reading`.

Run `cargo run --locked --features experimental --example joining_return -- --super-ratio`.

## Chain two laws on one clock

Instead of **sampling** a fixed law every other tick, **change** the law every tick. Start with $(x_0,x_1,x_2)=(a,b,c)$. Take one forward update at charge $p$, then one reciprocal update at charge $r$, on the same rolling triple. The reciprocal update does not reverse the buffer or undo the first update. Together they send the seed to

$$U(a,b,c)=(c,\ a+pb,\ -ra+(1-rp)b).$$

**Every point in the five-by-five trace grid is realizable.** Write $o_n=x_{2n+1}$ for odd readings and $e_n=x_{2n}$ for even ones. The forward tick gives $e_n=o_{n+1}-p o_n$; the reciprocal tick gives $e_{n+2}=o_n-r o_{n+1}$. Eliminating $e$ gives the law $L_{-p,r}(S)$ on the pair clock $S$. The first three odd reads recover the original seed **without division**: $(a,b,c)=(o_1-po_0,\ o_0,\ o_2-po_1)$. Thus $U$ is the companion of $L_{-p,r}$ in a different integer basis, not just a fit to one seed. This constructs off-axis laws using the nine on-axis laws.

**Which clock phase did you keep?** The even readings are the filtered odd readings $(S-p)o$, so they obey the same recurrence, but $(1-rp)b=e_2+r e_0$. If $rp\ne1$, divisibility is necessary and sufficient; a compatible triple has **one** seed, not $\lvert1-rp\rvert$ alternatives. At $(p,r)=(2,-2)$, even reads $(0,0,-5)$ give $b=-1$; $(0,0,-4)$ are impossible. If $rp=1$, any $b$ fits whenever $e_2=-r e_0$, and no number of later even reads can recover it: $e_{n+2}=-r e_n$. At $(1,1)$ the missing odd signal is a constant; at $(-1,-1)$ it alternates. These are not sampling predictions for an unknown drive: order and phase are given.

**A return with flow.** Switching the two plastic orientations gives $L_{-1,1}=(S-1)(S^2+1)$, so every seed returns after four pairs, not necessarily after one. The seed $(1,0,0)$ has exact period eight in raw ticks: $1,0,0,1,-1,1,0,0$, then repeat. From $(0,1,0)$ every pair emits $(0,1)$ instead: the boundary state returns, the running total grows by one, and the even-only observer sees the same zeros as from an empty history. [Replay both phases](../../../examples/frame_rulers/interval/switch.rs) with `frame_rulers --interval`.

## Read through the fold on the original clock

**Which side, if the charge is unknown?** Hold one forward cubic at a known zero. Four consecutive readings $(a,b,c,d)$ satisfy $d-a=qb$. When $b\ne0$ this gives $q$ directly. Against the fold $q_*=3/\sqrt[3]{4}$, the residual $d-a-q_*b=(q-q_*)b$ tests the side without dividing. With independent errors at most $e$ per reading, require a known sign of $b$ and a residual exceeding $(2+q_*)e$ in magnitude to certify both signs. For a reciprocal hold read the four words backwards. Orientation matters: $[0,1,-2,2]$ fits forward $q=2$ (two real negative roots) **and** reciprocal $q=1$ (a conjugate pair).

**When is one more word worth reading?** On that same prefix the two held laws predict different fifth words: forward gives $1+2(-2)=-3$; reciprocal gives $1-1(2)=-1$. Reversing four stored words adds no observation. At zero error, a delivered $-3$ keeps only the forward candidate in the nine-law bank; $-1$ keeps only the reciprocal; $-2$ rejects the bank rather than forcing a choice. Four zeros also fit every candidate, but all predict zero: buying a fifth zero identifies none. These are tests of an uninterrupted hold, not evidence against a later switch. Run `cargo run --locked --offline --features experimental --example frame_rulers -- --interval 0 0 1 -2 2` for the prefix receipt, then append the observed fifth word to the command.

**Remove a folded component without estimating its seeds.** At the forward fold the positive and repeated negative roots cube to $4$ and $-1/2$. Thus $G(S)=(S-4)(2S+1)^2$ kills every fold history, including the generalized mode; $S=E^3$ means **sample every third tick**, not cube the readings. The same stencil does something more useful to a second forward law. Its stride equation is $P(S)=S^3-3S^2+(3-q^3)S-1=0$. Subtract $4P$ from $G$ to get, on that law,

$$-4x_t-15x_{t+3}-12x_{t+6}+4x_{t+9}=(4q^3-27)x_{t+3}.$$

The multiplier is the cubic discriminant: $-59,-31,-27,-23,+5$ at charges $-2,-1,0,1,2$. For reciprocal laws reverse the four weights; the same multiplier returns the word at $t+6$. This covers both orientations of all nine named laws (unity is shared). On a fold plus **one known partner of the same orientation**, apply the row to the sum and divide by the partner's multiplier. For example, at ticks $0,3,6,9$ the fold tape $[9,-4,22,60]$ plus plastic $[1,1,1,2]$ gives $[10,-3,23,62]$. Its contrast is $-23$: the plastic count at tick 3 was **1**, despite the observed $-3$. Ordinary arithmetic on the same four readings gives the entire result.

**Cost and refusals.** Four reads span nine ticks. An error of at most $e$ at each costs at most $35e$ in the contrast, attained by the signs of the weights. Zero need not mean fold: a nonzero unity history repeating $[0,1,0]$ is silent on this phase. For a single excited law the contrast and the relevant middle word must both have resolved signs to name the discriminant sign. For several partners one reads a weighted sum, not their identities; for an exact integer partner a nondivisible contrast rejects the model. This is a linear held-history test, not a Newton update or a gain from root coincidence. [Nine-law control, both folds and phase alias](../../../examples/frame_rulers/interval/stride.rs).

## Which adjacent word can separate the clocks?

The exact window $[2,1,-2,4]$ fits just forward $q=2$ and reciprocal $q=1$ in the nine-law bank. Both predict $-3$ next, so waiting for that word buys no distinction. Running each law back from the same held window predicts two **different** predecessors, $-6$ and $-1$. If the adjacent older sample is available, buy it: the two closed error intervals at $\pm2$ are disjoint. Reversing the window reverses the separating direction, but by itself adds no evidence.

The reader chooses before the extra sample arrives. For equal read-error bounds $e$, a read is guaranteed to certify the orientation only if every pair of candidate values at that port differs by more than $2e$. Doubling the four words makes the two predecessor predictions $-12$ and $-2$; at $\pm5$ they both permit $-7$, so neither tap is bought. A delivered value can still settle it: $-12$ fits only forward $q=2$. Buy neither if the separating port is unavailable. The nonzero window $[-1,1,-1,1]$ also buys neither: the two $q=2$ orientations predict the same words on both sides even at zero error.

Run `cargo run --locked --offline --release --features experimental --example frame_rulers -- --interval` for the [one-read witness](../../../examples/frame_rulers/interval/outside.rs). The held words are exact; only the extra word has the stated error budget. This is an orientation certificate within the named clock bank, not a detector guarantee on noisy histories.

## Reversible clock filters

In the cyclic state basis $\mathbb Z[x]/P$, the step acts as $x$. An integer-linear map commuting with the step sends $x^j$ to $x^ju$, where $u$ is the image of $1$. Thus every such map is a polynomial filter $u(E)$. Only the **units**, with $|\operatorname{Res}(u,P)|=1$, are reversible on all integer states. For example, doubling every word commutes with the clock but cannot be undone on an odd word. On the six irreducible dial laws and quadratic golden $G$, every unit is a signed time shift. The reducible laws:

- **Unity**, $x^3-1$: $u\mapsto(u(1),u(\omega))$ is injective, and $u(\omega)\equiv u(1)\pmod{1-\omega}$. A unit has $u(1)=\pm1$ and $u(\omega)=\pm\omega^j$. Since $1-\omega$ (norm 3) does not divide 2 (norm 4), the signs agree and $u=\pm x^j$.
- **The station $(1,-1)$**, $(x-1)(x+1)^2$: $A=u(1)$, $B=u(-1)$ and $C=u'(-1)$ determine $u$, and a unit has $A,B=\pm1$. For $u=c_0+c_1x+c_2x^2$, $c_1=(A-B)/2$ and $C=c_1-2c_2$, so $C$ is even exactly when $A=B$. Hence $k=-BC$ has $(-1)^k=AB$, and $Ax^k$ has value $B$ at $-1$ and slope $Ak(-1)^{k-1}=C$ there: $u=AE^{-BC}$.
- **The golden cubics**: $F_2=(x+1)(x^2-x-1)$, whose factors have resultant 1, so $\mathbb Z[x]/F_2\cong\mathbb Z\times\mathbb Z[\phi]$ with independent signs. Delays give $(\pm(-1)^k,\pm\phi^k)$. The flip $J=3+2E-2E^2$ gives $(-1,1)$, with $J^2=1$. Every unit is $\pm E^k$ or $\pm JE^k$; [the filter $g$](../../proofs/frame/laws.md#when-does-an-integer-split-act-as-a-shift) is $JE^5$. On $R_2=(x+1)(x^2+x-1)$ the flip is $-1+2E+2E^2$.
- **The station $(-3,3)$**, $(x-1)^3$: the ring is $\mathbb Z[\Delta]/\Delta^3$. Its units $s(1+a\Delta+b\Delta^2)$ factor as $sE^k(1+c\Delta^2)$, with $k=a$ and $c=b-\binom a2$. The shear $1+c\Delta^2$ fixes affine histories and adds $2c$ to $t^2$. [The plastic stencil](../../proofs/frame/laws.md#when-does-an-integer-split-act-as-a-shift) is $-(1-2\Delta-3\Delta^2)=-E^{-2}(1-6\Delta^2)$: a pure delay until curvature appears.

So among these laws only $F_2$, $R_2$ and $(-3,3)$ have a reversible commuting filter that is not a signed delay. [Classification and quartet witness](../../../examples/frame_rulers/symmetry.rs)

[All recurrence and plastic-number proofs](../algebra.md).
