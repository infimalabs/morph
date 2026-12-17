# One quantity as six whole numbers over golden and plastic

**An exact golden or plastic step is reversible; rounding after the step need not be.** Carrying six integer coefficients also permits exact sums of differently scaled quantities. Two simultaneous conjugate averages distinguish only four independent combinations of the six coefficients. Take one of those averages again after known steps of the *other* ratio and it can recover all six. The experiment covers two of the four non-neutral settings.

For a first example, [follow one credit through the six numbers](walk.md). It shows which readings lose the credit and when two ordinary counters suffice.

For the contemporary “one step look back + 1 predict” experiment, see the [midpoint forecast and its controls](../response.md#count-observations-separately-from-predictions). The register reconstructs a **current** value from different views; the forecast uses the error of a newly delivered reading to revise a prediction for a value not yet observed.

```sh
cargo run --release --example six_parts
```

The command runs the comparisons below. The kernel is not changed.

## The form

Write $\phi^2=\phi+1$ and $\rho^3=\rho+1$. The degrees two and three are coprime, so the [joint field has degree six](../../handbook/arithmetic.md): its elements have unique **rational** coordinates on $1,\rho,\rho^2,\phi,\phi\rho,\phi\rho^2$. The [example](../../../../examples/six_parts.rs) represents the subring $\mathbb Z[\phi,\rho]$ with integer coordinates $(a\ b\ c\mid d\ e\ f)$. This includes both generators and their reciprocals, but not every field element: $1/2$ needs a denominator.

The ring identities have no size limit. The executable has one: six signed `i128` coefficients (96 bytes per quantity) and `i128` intermediates. A step, product, trace or reconstruction that exceeds this range is rejected rather than wrapped, even if later cancellation would bring the result back in range. From one, 184 consecutive golden multiplications fit; the 185th does not.

| Step | Result | Work |
|---|---|---|
| $\times\phi$ | $(d\ e\ f\mid a{+}d\ \ b{+}e\ \ c{+}f)$ | 3 additions |
| $\div\phi$, which is $\times(\phi-1)$ | $(d{-}a\ \ e{-}b\ \ f{-}c\mid a\ b\ c)$ | 3 subtractions |
| $\times\rho$ | $(c\ \ a{+}c\ \ b\mid f\ \ d{+}f\ \ e)$ | 2 additions |
| $\div\rho$, which is $\times(\rho^2-1)$ | $(b{-}a\ \ c\ \ a\mid e{-}d\ \ f\ \ d)$ | 2 subtractions |

Both ratios have whole-number reciprocals in this form, so a reverse step is as exact as a forward one. A general product takes 36 integer multiplications by the schoolbook rule. The program checks each step against that product, and checks that $\phi\rho$ satisfies $X^6-3X^4-4X^3+X^2+X-1=0$.

### Which factor can I inspect later?

**For three factors keep 36 coefficients if the host names the axis now, 96 if it can decide later, and all 216 if it can inspect two axes together.** This counts rational-linear storage for an arbitrary sum of ordered outer products, not a single factored input. It assumes sufficient width. Use the full array at order two: 36 coefficients already give both views by transposition. At order one keep the original six.

Write $e=(1,\rho,\rho^2,\phi,\phi\rho,\phi\rho^2)$ and let $x_1,\ldots,x_n$ be the mixed numbers in one term. Sum over terms. Leaving axis $j$ open means the host may apply any linear reading there and multiply the other factors. Keep six registers

$$B_{ji}=\sum_{\rm terms}[e_i]x_j\prod_{k\ne j}x_k,\qquad 0\le i<6.$$

For reading weights $w_i$, return $\sum_i w_i B_{ji}$. A later scalar lens on that result costs no more state: `checked_pairing` with the six basis elements exposes every coefficient (the last two positions of each row swap). A fixed final lens with no later changes may need less. Merely reordering the basis permutes the weights and slots together.

**Share the product, not the axis.** Every bank gives the same scalar in the mixed field, $P=\sum_i e_i B_{ji}$. Store it once and omit $B_{j0}$ from each bank: recover it by subtraction since $e_0=1$. When concatenating two independent blocks distribute over their sums. Multiply their two $P$ values; multiply each saved slice on either side by the *other* side's $P$. No inverse is needed, even when a whole block multiplies to zero. A known gain on a closed factor scales every slice; a gain on the open factor instead mixes its six slices by the matrix for multiplication. Neither action recovers a discarded axis.

**Why exactly $6+30n$ for $n\ge3$?** Extend scalars to the complex numbers. The six embeddings give invertible coordinates (the two evaluation matrices have distinct roots); multiplication becomes pointwise. For a fixed open axis, the bank keeps precisely the array entries whose other indices all agree: six constant tuples and $6\cdot5$ with a different index at the open position. With at least three axes the exceptional position is unique. All counted entries vary independently, and extending scalars preserves matrix rank. This proves the lower bound even for a nonlinear decoder of a linear record. At order two either position can be called exceptional, so do not count twice.

**Where it fails.** Swapping the last two factors of $(1,\rho,\phi)$ leaves the first bank unchanged but moves the $\rho$ reading on the second axis from $\phi$ to zero. Now sum the three cyclic rotations, and compare with the three rotations in reverse order. All three banks agree: each factor occurs once at each position with the same remaining product. But selecting $1$ on the first axis and $\rho$ on the second returns $\phi$ versus zero. At order three, two such selections with arbitrary weights can read the whole array.

Run `cargo run --locked --offline --features experimental --example six_parts -- --product` for the [fold](../../../../examples/six_parts/axes.rs). It builds the excluded products with prefix and suffix passes, stopping on a wide intermediate. Replay `cargo test --locked --offline --features experimental --example six_parts late_axis` against direct golden and plastic steps on all 216 basis terms.

### Switching to one product step

Suppose the next commands are all “golden **and** plastic,” but later the caller wants separate steps again. Use $\theta=\phi\rho$. Its polynomial above supplies one recurrence and an exact inverse. Run `cargo run --release --example six_parts -- --product` to switch, step in either direction and restore the mixed coefficients. The switch does not require a new observation.

**Six coordinates in either chart, but not the same integer grid.** Let $L$ be the integer span of $1,\theta,\ldots,\theta^5$. To see which mixed coefficients it misses, ignore anything in $L$. Then $1$ and $\phi\rho$ vanish, and $\theta^2$ gives $\rho^2\equiv-\phi\rho^2$. The next three columns, expanded using the two original equations, impose exactly these remaining relations:

| Column | Relation after eliminating earlier columns |
|---|---|
| $\theta^3=(1+2\phi)(1+\rho)$ | $\rho\equiv-2\phi$ |
| $\theta^4=(2+3\phi)(\rho+\rho^2)$ | $\phi\rho^2\equiv4\phi$ |
| $\theta^5=(3+5\phi)(1+\rho+\rho^2)$ | $7\phi\equiv0$ |

Thus every mixed state has the class of $k\phi$, where $k=-2b-4c+d+4f\bmod 7$ in the order $(a,b,c\mid d,e,f)$. This expression vanishes on all six columns and takes value one on $\phi$, so all **seven** classes occur. Only class zero has integer power coordinates. Multiplication by $\theta$ sends the class to $-2k\bmod 7$, since $\theta\phi=\rho+\phi\rho$. The missing distinction moves with the state; it is not a fixed tag one can set aside and forget.

For a scalar port the class row is a **functional**, not the missed register. [Pair it by the field trace](../../../proofs/unity.md#which-six-moves-expose-the-missing-residue): modulo seven the product clock misses a whole line of inputs that a returning six-read walk separates.

The class returns after six product steps, not necessarily the quantity. With reciprocal golden there are still seven classes, but they return after three steps. [Which pairs give period six?](../../../math/frames.md#when-do-the-missing-classes-have-period-six)

**Keep the whole state.** Store six signed power numerators with a shared, implicit denominator seven. For example $\phi$ switches to $(-4,-1,1,1,-2,1)/7$; dropping the denominator changes the quantity. The last numerator modulo seven already carries the class: no extra per-state tag, copied input or heap storage. Given numerators $(a,b,c,d,e,f)$, one product step sends them to $(f,a-f,b-f,c+4f,d+3f,e)$. This takes four adds/subtractions and two small constant multiplies versus five additions for the two original steps. Both representations use six `i128` words (96 bytes). Switching in costs one fixed integer matrix application; switching back costs another and six exact divisions by seven. The numerators can reach the word limit sooner. This is a choice of operations, not a compression or speed result.

The [witness](../../../../examples/six_parts/product.rs) builds the six columns by actual steps and computes their determinant independently. On all $3^6$ mixed states with entries in $\{-1,0,1\}$, it compares both directions with separate generator steps and with ordinary integer matrices built by ring multiplication; all see the same state. It also exercises a refused conversion and a refused step without changing the input. None of these charts recovers the order of past commands. Substituting complex conjugate roots preserves the polynomial identities; it does not turn a single rounded observation into six exact coefficients.

### What if only the displacement survived?

**Two base-seven digits of the displacement’s power coefficients recover the starting class. One does not.** Write $x=P(\theta)+k\phi$ with $P$ integral. Since the class returns, $\Delta=(\theta^6-1)x$ has integral power coefficients. Unlike the [five-word displacement](../../../proofs/joining.md#what-can-rotate-with-the-six-step-clock), this one need not reveal the class modulo seven.

Evaluate those coefficients modulo 49 at **19**. To lift $-2$ to a sixth root, put $z=-2+7j$ in $z^2-z+1$: we need $1-5j=0\bmod7$, so $j=3$. Then $z^3=-1$ and the sextic above reduces to $5z+3=98$, hence evaluation respects reduction to six coefficients. It kills $(\theta^6-1)P$. For the other term,
$$
(\theta^6-1)\phi=2-\theta-2\theta^2+6\theta^3+5\theta^4
\quad\Longrightarrow\quad
\Delta(19)\equiv-7k\pmod{49}.
$$
Negate and divide the residue by seven. One product tick multiplies that residue by 19, moving the recovered class by $-2\bmod7$. No nonzero class has a six-periodic mixed representative: multiplication by $\theta^6-1$ is injective in the field.

For the one-digit failure take $x=\phi-(2+2\theta^2-2\theta^3-3\theta^4)$. Its class is one but its displacement has coefficients $7(4,-1,-5,11,20,11)$, indistinguishable from zero modulo seven. This is a limit on reading **power coefficients**, not on the original mixed state.

If consecutive states are available, form $W=\theta x+2x$ instead. Since $(\theta+2)\phi=\theta^3-\theta-1$, this too has integral powers. Now evaluate at $-2$: the sextic gives 49, so $W(-2)\equiv-7k\pmod{49}$ without waiting six ticks. [Replay](../../../../examples/six_parts/product.rs): `cargo test --locked --offline --features experimental --example six_parts product`.

## Out and back

Sizes 1 to 4,096 go out by one step and back by its reverse. The rounded path takes the nearest whole number after each step, decided by the sign of the ratio's own equation at the two half-way fractions, with no floating point.

| First step | Rounded after each step | Six parts |
|---|---:|---:|
| $\times$ golden | 4,096 of 4,096 | 4,096 of 4,096 |
| $\div$ golden | 2,531 of 4,096 | 4,096 of 4,096 |
| $\times$ plastic | 4,096 of 4,096 | 4,096 of 4,096 |
| $\div$ plastic | 3,092 of 4,096 | 4,096 of 4,096 |

The first size lost to rounding is 1 under $\div$ golden: it goes to 1 and returns as 2. The two rounded counts equal those of the [nine-setting probe](../../../../examples/quantity_return.rs), which covers all four settings.

- **Chains.** 1,000 chains of 12 steps drawn from the four start at size 1,000. Rounded after each step, 389 return when undone last step first and 251 when undone first step first. Six parts return in all 1,000 either way.
- **Order is not recorded.** Six parts return whatever order the reverses come in, because products do not depend on order. That is exact, and it is also a blind spot: a swap of two steps leaves no trace.

## Where information collapses

Sizes 1 to 4,096 after repeated rounded $\div$ golden. Output 1 attains the largest input count in every row; on a tie the program reports the smallest such output.

| Divisions | Distinct rounded outputs | Inputs giving the most common output | Distinct six-part outputs |
|---:|---:|---:|---:|
| 1 | 2,531 | 2 | 4,096 |
| 5 | 370 | 20 | 4,096 |
| 10 | 33 | 232 | 4,096 |
| 20 | 1 | 4,096 | 4,096 |

After 20 rounded steps, output 1 leaves all 4,096 starts possible. The exact map remains one-to-one because it has an inverse; all six-part intermediates in this table fit.

## What each reading sees

The **golden reading** is the arithmetic mean over the three plastic conjugates at fixed $\phi$; the **plastic reading** averages over the two golden conjugates at fixed $\rho$. Keep the integer trace numerators $G$ and $P$ with fixed denominators 3 and 2. The plastic roots sum to 0 and their squares to 2; the golden roots sum to 1. Thus the means are $G/3$ and $P/2$, with

$$G=(3a+2c,\ 3d+2f)\ \text{on}\ 1,\phi\qquad P=(2a+d,\ 2b+e,\ 2c+f)\ \text{on}\ 1,\rho,\rho^2 .$$

One reads as $[3,0]/3=[2,0,0]/2=1$ in the respective bases. The mixed input $(3\ 1\ 4\mid 1\ 5\ 9)$ reads as $[17,21]/3$ and $[7,7,17]/2$. Comparing numerators *within* either reading is exact because its denominator is fixed. No rounded division is needed.

Both are linear. The program finds by elimination that $G$ sees 2 of the 6 parts, $P$ sees 3, and the two side by side see 4. They share one, the sum over all six roots, which either reading gives. **Two parts are seen by neither, even side by side.** They are $\sqrt5\,\rho$ and $\sqrt5\,(3\rho^2-2)$ with $\sqrt5=2\phi-1$: the golden difference times a plastic number whose three roots sum to zero. A test checks that $\sqrt5\,\rho$ is not zero and reads as zero both ways.

Among the 729 quantities whose parts are each −1, 0 or 1 there are 265,356 pairs:

| Told apart by | Pairs |
|---|---:|
| golden reading alone | 572 |
| plastic reading alone | 2,754 |
| both | 261,868 |
| neither | 162 |

One pair neither separates is $(-1\ 0\ {-1}\mid -1\ {-1}\ {-1})$ and $(-1\ {-1}\ {-1}\mid -1\ 1\ {-1})$. On the same 729, the golden reading takes 81 values with 9 quantities sharing one; the plastic reading 343 with 8; side by side 567 with 2; the six parts 729 with 1. The ranks are exact statements about all quantities. The counts are of this set only.

## Readings taken while it moves

A still reading loses parts. The same reading taken again after the quantity moves by a step of the **other** ratio gets them back. A step of the reading's own ratio adds nothing.

| Readings side by side | Parts seen of 6 |
|---|---:|
| golden, still | 2 |
| golden, before and after one golden step | 2 |
| golden, before and after one plastic step | 4 |
| golden, before and after one and two plastic steps | 6 |
| plastic, still | 3 |
| plastic, before and after one plastic step | 3 |
| plastic, before and after one golden step | 6 |

Recover the six coefficients by exact division of each numerator by a common divisor. With $g_0,g_1,g_2$ the golden **traces** (three times the means) before and after one and two plastic steps, on each of $1$ and $\phi$ separately,

$$23a=5g_0-6g_1+4g_2,\qquad 23b=-6g_0-2g_1+9g_2,\qquad 23c=4g_0+9g_1-6g_2 .$$

With $u,v$ the plastic **traces** (twice the means) before and after one golden step, $5\,(a\ b\ c)=3u-v$ and $5\,(d\ e\ f)=2v-u$. The divisors are the absolute determinants of the root-power sum matrices $\begin{pmatrix}2&1\\1&3\end{pmatrix}$ and $\begin{pmatrix}3&0&2\\0&2&3\\2&3&2\end{pmatrix}$: their signed determinants are the polynomial discriminants $5$ and $-23$. Neither polynomial has a repeated root.

- **Case.** $(3\ 1\ 4\mid 1\ 5\ 9)$ gives successive golden trace numerators $(17,21),(14,37),(17,35)$ and plastic trace numerators $(7,7,17),(6,16,31)$. Each sequence recovers the input. Both recover all 729 small inputs.
- **A wrong numerator can be refused.** Change one integer numerator by 1 in any of the six places, up or down, for each of the 729: all 8,748 changed golden lists and all 8,748 plastic lists fail the divisibility check.
- **Where that fails.** Change one number by 23 in a golden list, or by 5 in a plastic list, and the division comes out whole: none of 8,748 is refused. Each passes as the reading of another quantity.

## The number one

One is $(1\ 0\ 0\mid 0\ 0\ 0)$. It is the same in every reading.

| What is done to one | Result | Parts that change |
|---|---|---|
| out by golden, back by golden | $(1\ 0\ 0\mid 0\ 0\ 0)$ | none |
| out by golden then plastic, undone golden first | $(1\ 0\ 0\mid 0\ 0\ 0)$ | none |
| out by golden, never brought back | $(0\ 0\ 0\mid 1\ 0\ 0)$ | $1,\ \phi$ |
| out by plastic, never brought back | $(0\ 1\ 0\mid 0\ 0\ 0)$ | $1,\ \rho$ |
| out by golden, back by plastic | $(0\ 0\ 0\mid -1\ 0\ 1)$ | $1,\ \phi,\ \phi\rho^2$ |
| out by plastic, back by golden | $(0\ {-1}\ 0\mid 0\ 1\ 0)$ | $1,\ \rho,\ \phi\rho$ |
| one whole unit added | $(2\ 0\ 0\mid 0\ 0\ 0)$ | $1$ |
| $\div$ golden, rounded, $\times$ golden | $(0\ 0\ 0\mid 1\ 0\ 0)$ | $1,\ \phi$ |

A wrong reverse registers in a mixed part. A reverse in the wrong order registers nowhere. The rounding loss has the same reading as a golden step never undone.

**Splitting one.** Three golden widths $(2\mid-1),(2\mid-1),(-3\mid2)$ and three plastic widths $(0\ {-1}\ 1),(-1\ 1\ 0),(2\ 0\ {-1})$ each sum to one. Split one by golden, each piece by plastic, each of those by golden: the 27 leaves sum to $(1\ 0\ 0\mid 0\ 0\ 0)$ exactly. Leave one leaf out and the rest fall short by $(8\ {-8}\ 0\mid -5\ 5\ 0)$, exactly that leaf's value. The value is shared by 4 leaves: the 27 take only 9 values, because two golden widths are equal and order is not recorded. The shortfall names a value, not a place.

### What does the gap between two and three buy?

`cargo run --locked --offline --release --example six_parts -- --degrees` compares instruments that measure the same **rational signal**, not an unknown six-part state. Every conjugate of a rational $x$ contributes $x$, so its raw trace at degree $m$ is $mx$. No particular quintic polynomial is needed to test this scalar reading at degree five. Write the two observed sums as $L=mx+e$, $H=nx+f$, with $m<n$. Bound each error by one in *raw trace units*, before division.

| Degrees | Shortest integer decoder | Reads / adds or subtracts / divides | Worst error if signs vary separately | Worst if both errors are identical |
|---|---|---|---:|---:|
| 2, 3 | $H-L$ | 2 / 1 / 0 | 2 | 0 |
| 2, 5 | $H-2L$ | 2 / 2 / 0 | 3 | 1 |
| 3, 5 | $2L-H$ | 2 / 2 / 0 | 3 | 1 |

**Why these are exact bounds.** A decoder $aL+bH$ returns every noiseless rational input exactly when $am+bn=1$. For integer coefficients, Bézout’s identity says this is possible precisely when the degrees are coprime; neither adjacency, primality, nor degree two is necessary. With separately bounded errors the worst error is $|a|+|b|$, attained by choosing their signs. With identical errors it is $|a+b|$. The program searches coefficients in increasing order of $|a|+|b|$ and checks all four error corners at $x=1/2$. Doubling counts as one addition; these are not machine timings.

**Where adjacency matters.** To cancel an unknown common offset, one needs $a=-b$. For an exact integer decoder that forces $b(n-m)=1$: the gap **must** be one. Among primes only 2 and 3 are consecutive, because one of two consecutive integers is even. Among integer degrees generally the benefit belongs to the gap, not the pair.

**When division is allowed, the preference can reverse.** For separately bounded errors, use $H/n$: one reading, one division, maximum error $1/n$. No exact rational-linear decoder can improve that bound, since $1=|am+bn|\le n(|a|+|b|)$. For common error, use $(H-L)/(n-m)$: two readings, one subtraction, at most one division, zero common error for every pair. Its separate-error bound is $2/(n-m)$; a *larger* gap improves that bound. If the interface already sends $H/n$, the caller does no arithmetic. Adding error *after* normalization instead would test a different instrument. No physical acquisition cost or noise versus degree was measured.

Finally the nonzero mixed value $(2\phi-1)\rho$ and zero give the same two stationary traces. No scalar decoder separates them. A [known probe move](#readings-taken-while-it-moves) changes that experiment; adjacency alone does not.

### Can the difference tell a real step from a change in the meter?

**Use the difference to reject a shared offset, not as a general change alarm.** Run `cargo run --locked --offline --release --example six_parts -- --change`. On a flat signal with a jumping common offset, the two/three difference gave no false alarms; the high reading alone gave ten. With separate errors and no common offset, the result reversed: fifty false alarms against none. Both caught both clean steps, as did the other two detectors.

The generated signal is either constant at 8 or goes from 8 to 12 and back. A change of at least 2 in either direction triggers an alarm. A hit must be on the right tick and in the right direction. The command tries every transition between the chosen raw errors, not a random sample. It prints hits, misses and false alarms separately: extra alarms cannot buy credit for a missed step.

Three two-tick examples explain the result. Write $L_2=2x+c+l$, $H=3x+c+h$: $c$ is the shared offset; $l,h$ are the separate channel errors. The wider-gap comparator substitutes $L_1=x+c+l$ for $L_2$.

| What changed | What the detector sees |
|---|---|
| At $x=8$, $c$ jumps from −3 to +3; no separate errors | $(L_2,H)$ goes from $(13,21)$ to $(19,27)$. Both differences stay constant. But $H/3$ rises by exactly 2 and fires; $(H+L_2)/5$ rises by $12/5$ and fires too. |
| $x$ rises from 8 to 12; $(l,h)$ flips from $(−1,+1)$ to $(+1,−1)$, with $c=0$ | $(L_2,H)$ goes from $(15,25)$ to $(25,35)$. The two/three difference reads 10 both times and misses. The one/three difference divided by two goes from 9 to 11: it just catches the rise. |
| At $x=8$, $l=+1$ stays put and $h$ goes from −1 to +1 | The two/three difference rises by 2 and fires falsely. The normalized one/three difference rises by only 1 and stays quiet. |

The common offset drops out of **either** difference. The separate error left in the decoded level is $h-l$ for widths two and three, but only $(h-l)/2$ for one and three. With both error sources on the stepped stream, the two/three arm missed 8 of 128 changes and made 120 false alarms. The wider gap missed none and made 24 false alarms. The rule fixed before the run required two/three to be no worse on either count in any row and strictly better somewhere against each rival. **Drop the general recommendation.**

The single high reading was cheaper to carry: one raw read and no combination, against two reads and a subtraction for either difference. All four detectors store one previous numerator. Comparing its change against a scaled threshold avoids division even with the wider gap. These are logical costs, not speed measurements. The test assumes simultaneous affine readings with the same raw-error bounds at different widths. It measures neither a host's error distribution nor changes in an unknown six-part state.

### A third step that comes back exactly

**Multiply by the difference, not the product:** $u=\phi-\rho$. Its inverse is $1+\rho+(\phi-1)\rho^2$. Both have coefficients in $\{-1,0,1\}$. A caller can now reach an exact scale from one that no chain of golden and plastic multiplications or divisions can reach. Multiplying by $u$ amounts to subtracting the plastic-stepped state from the golden-stepped state. Undoing it needs no rounded division. This is a third independent *multiplicative* step, not a seventh coefficient.

**What the theorem says.** The mixed field has two real embeddings and two complex pairs. [Dirichlet’s unit theorem for orders, Conrad, Theorem 1.1](https://kconrad.math.uconn.edu/blurbs/gradnumthy/unittheorem.pdf) gives $\mathbb Z[\phi,\rho]$ unit rank $2+2-1=3$. Golden and plastic are independent already: their fields intersect only in $\mathbb Q$, and a nonzero power of golden cannot be rational (compare its conjugate). The theorem predicts another independent unit. [The two relative norms](../../../proofs/unity.md#do-the-three-familiar-steps-reach-every-unit) show why these three suffice for **every** unit up to sign.

**What the search certifies.** Run `cargo run --locked --offline --release --example six_parts -- --unit`. The program tries $\phi+a+b\rho+c\rho^2$ with $a,b,c$ in $\{0,-1,1\}$, seeks an inverse with all six entries in the same set, and stops on the first independent pair. Exact ring multiplication gives `(0 −1 0 | 1 0 0) × (1 1 −1 | 0 0 1) = (1 0 0 | 0 0 0)`. No claim about the smallest possible step depends on search order.

To exclude *all powers*, let $G(x)$ be the product of conjugates fixing golden and $P(x)$ the product fixing plastic: **norms**, not the trace sums used as readings. For nonzero $x$, the quotient $C(x)=x^6/[G(x)^2P(x)^3]$ is multiplicative. It is a sign on every signed product of powers of the old steps: $G(\phi)=\phi^3$, $P(\phi)=-1$, $G(\rho)=1$, $P(\rho)=\rho^2$. The program computes each norm from sums of powers (the pair product is $(s_1^2-s_2)/2$ and the triple product is $(s_1^3-3s_1s_2+2s_3)/6$). For $u$ the numerator and denominator are respectively `(-14 −21 46 | −38 −61 54)` and `(2 1 −2 | 2 1 −2)`. They differ even up to sign. This is a real field, so a real number other than $\pm1$ has no nonzero power equal to $\pm1$. No nonzero power of this new step is a signed product of the other two.

**What a sensor sees.** From one, the new step gives golden trace `(0,3)` and plastic trace `(1,−2,0)`. The previously invisible $h=(2\phi-1)\rho$ now gives `(2,−4)` and `(0,5,0)`; $k=(2\phi-1)(3\rho^2-2)$ gives `(9,−18)` and `(−10,0,15)`. These are raw numerators. Both instruments now respond to both directions, but the two golden responses are proportional: responding is not identifying. Nor does the new step save a reading: the plastic trace after the mixed step is exactly the trace after a golden step **minus $\rho$ times the original plastic trace**. Given the original reading the two probes carry the same information for that instrument.

**Which “bottom”?** Among real quadratic units $r>1$, the other root is $\pm1/r$; the integral trace $r-1/r$ is at least 1, or $r+1/r$ is at least 3. Thus $r\ge\phi$, with equality for golden. This quadratic-unit minimum is distinct from the [two Pisot extrema](../../handbook/scales.md#pisot). Another classification says golden and plastic are the only real $r>1$ for which both $r+1$ and $r-1$ are integer powers of $r$ ([Aarts, Fokkink and Kruijtzer, pp. 57–58](https://www.nieuwarchief.nl/serie5/pdf/naw5-2001-02-1-056.pdf); [worked account](../../phase/morphic-numbers.md)). A third *unit* does not make a third such morphic number.

### What do all three norms miss?

**A turn and a change of scale can both disappear.** On the mixed six,
the quadratic norm $P$ returns three coordinates and the cubic norm $G$
returns two. Taking either result's remaining norm gives the same scalar
of degree six. It is a check, not a sixth independent coordinate.

Allow real coefficients. Evaluate at the two golden roots and, for each,
at the real plastic root and one chosen complex root $\beta$. This gives
$(a,z;b,w)$ in $(\mathbb R\times\mathbb C)^2$; the omitted values are
complex conjugates. The evaluation is invertible by interpolation. Now

$$P=(ab,zw),\qquad G=(a|z|^2,b|w|^2),\qquad N=ab|zw|^2.$$

When all components are nonzero, keep $z$ alongside $P,G$: recover $a$
from $a|z|^2$, then $b$ and $w$ by division. Equivalently every ambiguity
is multiplication by exactly one

$$\left(|s|^{-2},s;\ |s|^2,s^{-1}\right),\qquad s\in\mathbb C^*.$$

The missing component carries a circle of angles and an unbounded
log-radius. Both add under multiplication (angles modulo a turn).
This description needs the nonzero condition: $(a,0;0,0)$ gives zero
for all three norms and the retained $z$, whatever $a$. Such partial
zeros cannot occur on a nonzero rational register.

**An integer motion inside that ambiguity.** Take
$V=\rho+\phi\rho^2$. Its quadratic norm is 1 and its cubic norm is
$1-\phi^2+\phi^3=\phi^2$. Hence

$$W=V^3/\phi^2=5+2\rho+4\phi(\rho+\rho^2),\qquad P(W)=G(W)=1.$$

All powers give the same norm answers even after any common sequence
of multipliers. Yet the first real coordinate grows since $W>1$, so
the corresponding complex radius shrinks. Its angle never repeats.
If a positive power evaluated to a real number at $\beta$, writing
the power as $u+v\rho+w\rho^2$ over the golden field would give
$v=\rho w$ by taking imaginary parts. Thus $v=w=0$ by independence,
but a golden element with cubic norm one is 1.

**Hold one mark while the other moves.** Keep a copy of unity. Read
$P(X)$, $P(1+X)$ and $P(1+WX)$, three triples. Subtract $1+P(X)$
from each of the last two. With a bar for golden conjugation this gives

$$t_0=X+\bar X,\qquad t_1=WX+W^{-1}\bar X,\qquad
X=\frac{(2\phi-1)(\rho-1)}{20}(t_1-W^{-1}t_0).$$

Indeed $W-W^{-1}=4(2\phi-1)\rho^4$. The division is exact on valid
integer reports, not an inverse modulo two: $W$ reduces to 1 there.
$W$ and $W^{-1}$ tie even on **both** norms after adding 1, since
$1+W=W(1+W^{-1})$. Moving the reference with the mark preserves that
tie. Holding it for the next reading breaks it. The host supplies the
relative move and the reference, not an absolute real scale.

Pass six signed 32-bit coefficients to the [echo](../../../../examples/six_parts/unit.rs).
The inverse checks the recovered mark against the first triple as well
as the differences. Replay with `cargo test --example six_parts joint_norm`.

```sh
tape=$(cargo run --quiet --example six_parts -- --echo 5,2,0,0,4,4)
cargo run --quiet --example six_parts -- --echo-open "$tape"
```

### When should the observer spend its second reading?

**Before undoing the turn.** Suppose the unknown mark is $X=W^k$,
the meter returns just the constant coefficient $[1]P$ modulo $2^b$,
and every reading includes the same unknown additive offset. Start
with $1+X$, turn to $1+VX$, then undo. One extra exposure during the
turn recovers the offset and **all** $b-1$ bits of $k$ present in the
mark. Spending it on return repeats the first reading. Turning the
reference too gives $V(1+X)$ and also repeats it. One reading alone
permits every phase by changing the offset.

These are the first two readings of the [seven-word experiment](../../../math/recurrences/repair.md)
on entry $1+X$. No table of powers is needed. At eight bits $k=1$
with offset 250 gives `6,14`; a restart with these two words returns
`phase=1 mod 128 offset=250`. The first command accepts a signed
64-bit exponent, the second needs only the readings. Widths are 1–64.

```sh
pair=$(cargo run --quiet --example six_parts -- --spiral-read 8 1 250)
cargo run --quiet --example six_parts -- --spiral-open 8 "$pair"
```

**Why this switch?** Write $T(Y)=Y+\bar Y$. Since $P(V)=P(X)=1$,
the difference is $D(k)=[1]T((V-1)W^k)$. For $d\ne0$,

$$\frac{W^d-1}{2^{1+\nu_2(d)}}\equiv
\begin{cases}\rho& d\text{ odd},\\ \rho+\rho^2&d\text{ even}\end{cases}
\pmod 2.$$

Indeed $W=1+2\rho\bmod4$. Squaring once adds $\rho^2$ to the leading
direction; later squarings preserve it. Odd powers and inversion
preserve it too. This proves the period $2^{b-1}$. Modulo two,
$T(A+\phi B)=B$, and multiplying either direction by $\rho^2$ gives
constant coefficient one. Thus
$\nu_2(D(j)-D(k))=1+\nu_2(j-k)$: every first differing bit moves up
exactly one place. Reject an odd difference; otherwise lift $k$ one
bit at a time and subtract $[1]P(1+X)$ from the first word. Every
even difference fits, so this does not certify the promise or detect
arbitrary drift. For a polynomial offset, [hold the first setting until
the last tick](../../../proofs/frame/histories.md#can-one-switch-reject-drift-without-losing-a-phase-bit).

More generally read $P(R+X)$ then $P(S+W^hX)$ through the same tap.
The contrast uses $W^h\bar S-\bar R$ in place of $V-1$, plus a known
constant. For $b\ge3$ it recovers every phase **iff** $S-R$ has odd
$\phi\rho^2$ and even $\phi\rho$ coefficients. These are exactly the
two leading-direction tests above. Missing the even-step direction
merges phases half a period apart; missing the odd-step direction
confines the differences to one class modulo four. In particular,
keeping any one reference while taking more $W$ steps cannot replace
the switch: that half-period pair has identical contrasts for every
$h$. The host needs a reference change or a relative $V$ turn for
the last bit.

**If switching is expensive**, hold $R=S=\phi\rho$ and take one
$W$ step. This gets exactly $b-2$ bits for $b\ge2$. The extra factor
$W-1$ costs one bit; its leading $\rho$ times the two directions gives
$\rho^2$ and $1+\rho+\rho^2$. Both have constant tap one after
multiplication by $\rho$ modulo two. A one-bit loss
is optimal for any number of such fixed-reference readings.
Replay `cargo test --example six_parts spiral`.

### Can a mixed step settle toward integers?

**Use the gap between the cuts.** The distance between $1/\phi$ and $1/\rho$ is $d=\rho^2-\phi$. Its reciprocal

$$z=\frac{\phi\rho}{\phi-\rho}=1+\rho+\phi(\rho+\rho^2)$$

is a degree-six [Pisot number](../../handbook/scales.md#pisot). No product $\phi^m\rho^n$ with both exponents positive has this property: shrinking the other real value requires $\rho^n<\phi^m$, but shrinking the complex pair with golden fixed requires $\phi^{2m}<\rho^n$.

For the gap, the five other values of $z$ all shrink. The other real one is $1/(\rho^{-1}+\phi)$. If $\beta$ is a nonreal plastic root, $|\beta^{-1}|^2=\rho$ and $2\Re(\beta^{-1})=-\rho^2$. Thus the squared lengths of the two complex gaps are

$$|\beta^{-1}-1/\phi|^2=\rho+\phi^{-2}+\rho^2/\phi,\qquad
|\beta^{-1}+\phi|^2=\rho+\phi^2-\phi\rho^2.$$

With $1.3247<\rho<1.3248$ and $1.6180<\phi<1.6181$ from the defining equations, the first three reciprocals have modulus below $0.62$, the last two below $0.953$. Only one embedding sees $z>1$, so it cannot come from a smaller field. From $n=29$ on, the integer trace of $z^n$ is its nearest integer: the omitted terms total at most $3(0.62)^n+2(0.953)^n<1/2$. This is a sufficient bound, not a first-return claim.

The experimental [`SixRegister::checked_inverse`](../../../../src/experimental/frame.rs) needs just the six coefficients, not the steps. It uses the product with the golden conjugate to reduce inversion to one cubic row. A unit has total norm $1$ or $-1$, so the signed adjugate gives the only candidate modulo $2^{64}$. The exact product must still be one. At step 29, $d^{29}$ fits but its inverse does not. Replay with the wider arithmetic here: `cargo test --locked --offline --features experimental --example six_parts mixed_inverse`.

**Why two rows rather than three pairs?** Either order works. Write $X=A+\phi B$ and the first norm $A(A+B)-B^2$ costs two plastic products. Read the same array by columns as $X=U+\rho V+\rho^2 W$ and the first norm instead multiplies three conjugates to land in golden. For $\phi^k$ these intermediate results are $(-1)^k$ versus $\phi^{3k}$; for $\rho^k$ they are $\rho^{2k}$ versus $1$. Neither grouping always keeps smaller numbers. The replay compares both inverses on every input with coefficients in $\{-1,0,1\}$. Permuting slots changes neither the answer nor the number of independent coordinates, even when applied separately to each index of an array.

### Which unit keeps long products small?

**If the host sets a limit per input slot, put the one at the end of each plastic row.** Replace $(1,\rho,\rho^2)$ by $(\rho^{-2},\rho^{-1},1)$ in both rows. The worst growth factor per multiplication falls from $\phi^2\rho^5$ to $\phi^2\rho\sqrt{4+2\rho-\rho^2}$. The generator additions are unchanged. This changes **which factors fit the input box**. Rewriting a fixed stream cannot change its exponential rate.

Here each factor has six independent integer coefficients in $[-1,1]$ in the chosen basis $u(1,\rho,\rho^2,\phi,\phi\rho,\phi\rho^2)$, for a common integral unit $u$. Measure the largest absolute output coefficient after $n$ factors and take the limiting $n$th root of its worst case, with unrestricted intermediate precision. In these coordinates multiplication is $(x,y)\mapsto uxy$, not $xy$. The exact rate is

$$\max_\sigma |\sigma(u)|(1+|\sigma(\phi)|)
\begin{cases}
\rho^5 & \sigma(\rho)=\rho,\\
M=\sqrt{4+2\rho-\rho^2} & \text{otherwise}.
\end{cases}$$

Indeed the maximum modulus across embeddings and the largest coefficient bound each other up to fixed factors by the invertible evaluation matrix. A single embedding multiplies magnitudes. A corner maximizes each row, and the two rows can align since golden stays real. On the real plastic root take all plus signs. At $\beta$, the signs of the three pairwise real products for $(1,\beta,\beta^2)$ are $-,+,-$, so $1-\beta+\beta^2$ realizes all three bounds at once and has modulus $M$. Repeating a maximizing corner attains the rate. A fixed change of output basis costs only a constant factor; a slot permutation preserves the box itself.

**Why no other unit wins.** The candidate $u=\rho^{-2}$ has rate $\phi^2\rho M$. Suppose a unit does at least as well. Write $\rho^2u=A+\phi B$ with $A,B\in\mathbb Z[\rho]$. At either plastic root $x=\rho,\beta$ the two golden placements then satisfy

$$|A(x)+\phi B(x)|\le L,\qquad |A(x)-B(x)/\phi|\le\phi L,
\qquad L=\begin{cases} M/\rho^2 & x=\rho,\\1 & x=\beta.\end{cases}$$

Solving gives $|A(x)|<1.45L$ and $|B(x)|<1.18L$. Since $L(\rho)<1.262$, each row has absolute cubic norm below four. A nonzero row must be a unit: divisibility of its norm by two or three would force every coefficient divisible by that prime (the cubic has no root in either residue field), hence its cube would divide the norm. Such a row is $\pm\rho^i$: normalize its real value into $[1,\rho)$ by sign and powers. Any value above one would have both conjugates inside the unit circle, contradicting [the least Pisot number](../../handbook/scales.md#pisot).

The bounds on both placements now give $-2\le i\le2$ for $A$ and $-1\le j\le1$ for $B$. If both are present their signs oppose by the real bound. They must have the same exponent: for $1\le|k|\le3$ the cosine of $k\arg\beta$ is below $0.52$ (use $\beta^3=1+\beta$). Thus $|\beta^k-\phi|\ge\phi\sqrt{1-0.52^2}$, and multiplying by $|\beta^j|\ge1/\sqrt\rho$ still exceeds one. With equal exponents, or one row zero, substitution leaves exactly

$$u=\pm\rho^{-2}\quad\text{or}\quad u=\pm\phi^{-1}\rho^{-2}.$$

**Which geometry survives?** In the [icosian marking of $E_8$](../../../math/golden/icosian.md#which-golden-cross-term-does-the-eight-dimensional-metric-measure), take one simple root $e$ and its partner $te$ with $t=\phi-1$. Put each column $(a,b)$ at $(a+b)e+bte$ in a separate copy. This embeds the six slots in $E_8^3$. Both clocks extend to invertible lattice maps: golden acts on every pair, plastic takes the three lattice vectors to $(Z,X+Z,Y)$. They commute. Neither preserves the Euclidean metric: golden sends $e$ to $e+te$, and plastic sends $(0,0,e)$ to $(e,e,0)$. Each doubles the squared length in its example. This is a scalar action on a lattice, not a product of geometric vectors.

**Will the next multiply fit?** For $u=\rho^{-2}$ start the accumulator at $\rho^2$ (the new coordinates of one). For each incoming register `x`, call `acc.checked_mul(x.undo_plastic()?.undo_plastic()?)`. Apply the two undo steps to the small factor, not to an intermediate product that might already have overflowed. For fixed physical factors, encode each by two forward plastic steps instead of reusing its old digits.

Any 21 factors in this box fit `i64`, in any order. Each embedding of the physical product is bounded by $7.7^n$. Solving for the two rows loses no factor since golden interpolation has absolute row sums $1,2/\sqrt5$. To recover the shifted coordinates multiply each row value by $x^2$ at each plastic root $x$ and interpolate. Its weights are

$$x^2(x^2-1,x,1)/(3x^2-1).$$

Each absolute weight is below $0.55$ at $\rho$ and $0.375$ at either complex root (use $|3\beta^2-1|^2=23/(3\rho^2-1)$ from the cubic discriminant). Hence slots stay below $2(7.7)^{21}<2^{63}-1$.

**Exactly 22 factors are safe.** For the last step it suffices to check corners, since each slot is linear in each input separately. At $(\phi,\beta)$ the maximizing corner has both rows $(1,-1,1)$ up to one overall sign. The replay checks its 22nd power. Any other corner loses a factor of at least $1/0.89$: the three other row magnitudes up to sign are below $1.56$ by squaring, and $(1.56+\phi M)/(\phi^2 M)<0.89$. Opposite maximizing rows cancel even more. In golden interpolation, either coefficient of the dominant placement has weight below $0.448$. Bounding the real plastic placements by $6.1^{22}$ and the remaining complex pair by $4.75^{22}$ now bounds each slot by

$$0.55(6.1)^{22}+2(0.375)\big(0.448(0.89)(7.676)^{22}+(4.75)^{22}\big)<2^{63}-1.$$

By 23 repetitions of the maximizing corner some slot must overflow: a slot bound $K$ gives modulus at most $K$ times the rate, while the product has modulus the rate to power 23. Even $7.6^{22}>2^{63}$.

Replay `cargo test --locked --offline --features experimental --example six_parts balanced_grid` for all 64 repeated corners, the overflow witnesses and a change of coordinates on fixed factors.

## Roots and complex numbers

The six integers do not say which root is meant. $1+\phi\rho$ reads as 3.143439 through the two real roots, 0.181279 through the other golden root, and as two complex pairs through the plastic equation's complex roots. Complex readings therefore need no extra parts. Those figures are displayed with floating point and decide nothing.

Holding all three plastic roots in one expression takes more. The irreducible $X^3-X-1$ has [discriminant](../../phase/station-primes.md) $-23$, not a square. Its splitting field has Galois group $S_3$ ([Conrad, Galois groups of cubics](https://kconrad.math.uconn.edu/blurbs/galoistheory/cubicquartic.pdf)). The only subgroup of index two is $A_3$, so its only quadratic subfield is $\mathbb Q(\sqrt{-23})$. Adjoining $\sqrt5$ therefore doubles the degree to **12**, with group $S_3\times C_2$. Its three index-two subgroups (kernels of the sign character, the second-factor character, and their product) give the quadratic subfields with square classes $-23,5,-115$. None is the class of $-1$, so **the ordinary imaginary unit is not in this field**.

## Cost beside benefit

| | Rounded whole number | Six parts |
|---|---|---|
| Integers per quantity | 1 | 6 |
| A golden or plastic step | scale and round | 3 or 2 additions |
| General product | 1 multiplication | 36 multiplications |
| Returns, $\div$ golden first | 2,531 of 4,096 | 4,096 of 4,096 |
| Chains returned of 1,000 | 389 | 1,000 |
| Results left after 20 $\div$ golden | 1 | 4,096 |

- **Digits grow whichever way the value goes.** After 40, 80 and 160 golden steps from one the largest part has 27, 55 and 110 bits going up and 28, 56 and 111 going down. For plastic it is 15, 31 and 64 up and 8, 16 and 32 down. A value near zero is written with large parts that cancel.
- **A cheaper form does the trips.** An initial whole number and two signed exponent counters suffice for multiplication and undo. Only the counters change; their bit lengths can grow. That form is not closed under addition of quantities that took different steps. Six parts support the 27-leaf sum as well.
- **Two settings of four.** Golden is the setting at 2 and plastic at 1. The settings at −1 and −2 have cubic equations with [discriminants](../../phase/station-primes.md) −31 and −59. No product of $\sqrt{-23}$, $\sqrt{-31}$, $\sqrt{-59}$ and $\sqrt5$ is a rational number, so by the argument above the four degrees multiply: all four settings together would take $2\cdot3\cdot3\cdot3=54$ parts.

## When does more precise state change a control decision?

Run `cargo run --locked --offline --release --example feedback_population -- --state` from the root. The [controller](../../../../examples/feedback_population/state.rs) uses the [population replay’s](../governor.md#when-does-changing-the-step-size-pay) 2,560 scored cases, delayed observations, command bounds, speed limits, disturbances, 96 service ticks and terminal return. The *law* is different from that replay but identical across the four representations here. No training or per-plant gain selection.

At an eligible tick, add $\phi$ times the delivered service deficit to the balance. If the balance is strictly above $1$ or below $-1$, request one unit in that direction, limited to $[0,2G]$ for goal $G$. Subtract $\phi$ times the **actual** signed move. Wait until its effect could reach the sensor before acting again. Each arm observes its own plant: disturbances and prehistory match, but readings are allowed to diverge *after* different commands. Service is scored even while the controller waits.

| Balance | Retained bytes | Balance adds/subtractions | Multiplications | Bill at move price 1 |
|---|---:|---:|---:|---:|
| Binary64 | 8 | 228,394 | 228,394 | 4,388,811 |
| Two `i128` counts, $a+b\phi$ | 32 | 960,910 | 9,333 | 4,388,811 |
| Six `i128` coefficients | 96 | 960,910 | 9,333 | 4,388,811 |
| Hold interval and current count | 48 | 228,394 | 0 | 4,388,811 |

Across **144,926 decisions from zero balance, no arm changed a command** relative to binary64. All four paid the same bill at *each* movement price. The direct exact arms compare $2(a-t)+b$ with $-b\sqrt5$ at threshold $t$, squaring only for opposing signs. Those squares fit these runs, not every `i128` input. Counts cover source arithmetic on the balance and its thresholds, not comparisons, loop control, instructions or timings. Bytes exclude the common plant, sensor, command and offline log. Preparation adds are printed separately from per-update work; at zero there are none.

**The pre-run prediction fails at a stable boundary.** Start a steady plant already at its goal of 12. Set the balance to $1+F_{81}\phi-F_{82}=1+\phi^{-81}$, where $F_0=0,F_1=1$. This rounds to exactly 1 in binary64 even with a correctly rounded initial value; the witness does not rely on subtracting two rounded Fibonacci products. Float holds. All exact arms increase the command by one, then undo it. Two decisions differ; tracking error rises from zero to one and travel from zero to two. At move prices 0, 1 and 8 exactness costs **1, 3 and 17 more**, respectively. It reproduced the mathematical rule, not a better service outcome. This is a constructed counterexample, not a measured frequency of such initial states.

**Prepare once if the offset stays fixed.** Only $b$ changes in $a+b\phi$.
Keep $b$ and the inclusive interval of counts that hold. Compare against
its ends, then debit only the move made. Changing $a$ requires a new
interval; this state need not recover $a$. If $a$ is known to stay zero,
just keep $b$: only zero holds.

To find the ends, greedily subtract the largest fitting $F_k$ ($k\ge2$)
from $|a|$, adding $F_{k-1}$ to a count $m$ each time. The remainder
after selecting $F_k$ is below $F_{k-1}$, so selected indices never
touch. Even the first Fibonacci number above $2^{127}$ fits `u128`.
Each digit contributes $F_k-\phi F_{k-1}=(-1/\phi)^{k-1}$ to
$r=|a|-m\phi$. Summing the even and odd geometric tails separately gives
$-1<r<1/\phi$. Thus $m\le (|a|+1)/\phi$ fits `i128`, and
$b=-\operatorname{sign}(a)m$ holds. Only its neighbour toward zero
could also hold, exactly when $r\le-1/\phi$.
That needs $F_2$. After removing it the smallest remaining index decides
the sign: terms of the opposite parity start at least three indices later
and sum to less than its magnitude. Hence the neighbour holds if that
index is even or none remains. This also includes equality at $a=\pm1$.

At the constructed boundary preparation costs 240 additions/subtractions
(including taking the magnitude), versus three additions and three
multiplications for the first direct comparison. For one decision keep
the direct test. Across 95 decisions the interval needs 97 further adds
and no multiplies versus 664 adds and 567 multiplies directly. These
counts start with the supplied coefficients, not generation of the test
input. `cargo test --locked --offline --example feedback_population band_`
checks both ends against [`Golden::signum`](../../../../src/ring.rs),
including the signed limits, and replays a restart at the command bounds.

**Buying the observation, not the representation.** In a separate eight-tick instrument, the required command is the first coefficient $a=\pm1$ of a hidden six-part quantity. Both signs give the same full initial plastic trace. One golden probe step reveals a second trace; $(3u-v)/5$ on their first components recovers $a$ in every arm. Returning the probe takes a second tick, then the command first serves at tick 3. All arms pay three units of missed service, one decision, two probe moves and two actuator moves including return. The resulting bills are **4, 8 and 36** at the three prices; holding at zero costs **8** throughout. Probing helps, ties, then loses. An equally likely guess is not an observation; these figures compare to holding, not an optimal probabilistic policy. State motion exposes a reading, but nothing requires the receiver to keep all six coefficients.

From one, a separate repeated-probe stress rejects golden step 185 before issuing it. Pose 184 stays valid; there is no wrapped reading or new actuator command. That range limit is not hit by the population run. No live actuator, CPU budget, arbitrary six-part ordering, or general-purpose controller is established here.

## What is not shown

- **Order and size.** The program never decides which of two six-part quantities is larger, nor rounds one to a whole number. A caller that allocates needs both.
- **Use in the kernel.** The six-part balance was exercised in the control experiment, not added to the library's partition or scale API. The work counts are arithmetic operations, not timing measurements.
- **Fewer multiplications.** 36 is the schoolbook count. Faster products exist and are not tried.
- **Other readings.** Only equally weighted conjugate means are classified, still or after known steps. No recovery from arbitrary or unknown motions is claimed.

## Can a paid change of view extract a weak signal?

**A golden step turns a zero reading into a signed one.** Can a sensor distinguish the two states $x_0+s(2\phi-1)\rho$ for $s=\pm1$? Subtract the reading of the known reference $x_0$ in each view. Both [stationary traces](#what-each-reading-sees) miss the displacement: only $b$ and $e$ change, by $-s$ and $2s$. In the second plastic channel the two rows give

$$\text{at rest: } 2(-s)+2s=0,\qquad \text{after multiplying by }\phi:\ {-s}+3(2s)=5s.$$

Why five? The hidden pair $(-1,2)$ is perpendicular to the first row $(2,1)$. **Any** second row $(u,v)$ reads $(2v-u)s$ on that pair: its determinant with the first row is the signed gain. The golden row $(1,3)$ gives the [same five](#readings-taken-while-it-moves) used for reconstruction. The other invisible direction $(2\phi-1)(3\rho^2-2)$ affects neither row. Both reads must concern the [same entry](../../probes.md#recover-six-coefficients-through-one-restricted-instrument); a replacement can change the sign.

* **Shared additive error:** the first residual is the error itself. Subtract it from the second to get $5s$.
* **Separate errors bounded by $E$:** the second residual lies within $E$ of $-5$ or $5$. These intervals separate exactly when $E<5$. At $E=5$ both signs can give zero on both reads. At $E=6$ the intervals are $[-11,1]$ and $[-1,11]$; inside $[-1,1]$ neither sign is ruled out.

If a wrong answer is forbidden, refuse in the overlap. After the first read, let refusal cost $R$ and a probe including the return trip cost $C$. If the probe settles the sign with probability $q$, its expected bill is $C+(1-q)R$. **Probe if $C<qR$**; equality ties. Error bounds alone do not give $q$ when the intervals overlap.
