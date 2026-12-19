# Restoring readings and pricing errors

Start with the check imposed by the [four-law sum](separation.md#separate-four-added-histories). A named hole, an unknown bad tick and an unknown sensor zero require different evidence. Integer counts and wrapping words also have different repair thresholds.

## Bound the split and count its repairs

**At most four laws below degree four.** A unit resultant stays a unit modulo every prime, so the members of an exact set share no factor modulo 2. A reversible law has constant term $\pm1$; at degree at most 3 it therefore reduces to a product of $x+1$, $x^2+x+1$, $x^3+x+1$ and $x^3+x^2+1$. Each of these lies in at most one member, so there are at most four members. With four, $x^2+x+1$ is a whole member of degree 2: at most $3+3+3+2=11$ words. [The quartet](separation.md#separate-four-added-histories) attains both, since modulo 2 its product is $(x+1)^3(x^2+x+1)(x^3+x+1)(x^3+x^2+1)=(x+1)(x^3+1)(x^7+1)$; for instance $x-1$ and $x+1$ meet $(-3,3)$ at resultants 0 and 8. The bound counts lasting modes only. The one-sided law $E$, whose histories vanish after tick 0, meets each member at $|P(0)|=1$, so a start-up impulse still splits off.

**What each extra reading buys.** Multiplied out, the quartet's laws give the check row $1,-1,-2,1,1,4,-4,-1,-3,8,-5,1$, oldest word first: its weighted sum vanishes on every lawful 12-word window. No weight is zero, so 12 words refill any one named hole. At the weights $\pm1$, ticks 0, 1, 3, 4, 7 and 11, the refill needs no division and silently absorbs a disturbed neighbour. The even weights sit at ticks 2, 5, 6 and 9, the zeros of the product modulo 2; there the refill is a division that also tests the data, and an odd change at tick 0 makes the refill at tick 2 fail. A 13th word adds the row shifted one tick, giving each tick a column of two weights. These columns are distinct up to sign, so one word off by $\pm1$ is located and fixed. Ticks 1 and 6 have columns $(-1,1)$ and $(-4,4)$, so $+4$ at tick 1 reads as $+1$ at tick 6. With 14 words no two columns are proportional, and one wrong word of any size is located and fixed.

**If the sensor wraps.** Suppose each tick supplies a residue modulo $M=2^b$, $b\ge1$, not a clipped reading. The same shifted checks cancel *any* lawful quartet background: for a disturbance $d$ added to background $x$, $H(x+d)=Hd$. They also miss a disturbance that is itself lawful. Adding a lawful pilot to a linear channel therefore buys no extra sensitivity by itself; if the received background is already known tick by tick, subtract it directly.

| One disturbance, all other words correct | Exact integers | Wrapping words |
|---|---:|---:|
| Refill a marked hole | 12 | **14** |
| Locate and correct an unknown nonzero error | 14 | **21** |

To reproduce the thresholds, write the row above modulo two as `110110011011`, oldest first. Slide it one place per check, padding with zeros. A marked hole needs a column with at least one 1: that row has an odd, hence invertible, weight. At 13 words tick 6 still has none; at 14 every column does. For an unknown fault the columns must also be distinct. At 20 words ticks 6 and 13 still have identical binary columns; at 21 all columns are nonzero and distinct (ticks numbered from zero). These are genuine ambiguities at **every** width: a top-bit error $M/2$ times an even weight vanishes, and times any odd weight it is just $M/2$.

Conversely, take the lowest bit set anywhere in the observed check results. At that bit, the results across rows spell the faulty tick's binary column: the unknown error is a power of two times an odd number. One odd-weight row then gives its size by modular division. This corrects **a residue**, not the number of rollovers. More generally, for a consistent marked hole with column $c$, the integer is fixed only modulo $M/\gcd(M,c_0,c_1,\ldots)$; an independent physical range must select its lift.

**GA card · when an area survives the word format.** Mark two missing ticks $i,j$. Let $u,v$ be their columns of integer check weights, with one coordinate per acquired check row. The two missing counts $x,y$ contribute $xu+yv$. In the exterior product $u\wedge v$, the coefficient on rows $r,s$ is $u_rv_s-u_sv_r$. An **odd** coefficient gives an invertible two-by-two system modulo $2^b$. If all coefficients are even, the columns are dependent modulo two; multiply a nonzero binary dependence by half the modulus to exhibit two different fills with identical checks. This is an exact integer test, not a physical area measurement.

For ticks 6 and 13, rows 2 and 5 see $(x+y,-x-3y)$: the signed area is $-2$, nonzero over the reals. Yet through 20 words the two columns agree modulo two, so adding half the modulus to *both* holes changes no check. At word 21, row 9 sees $y$ alone. Rows 2 and 9 now have area $+1$: read $y$ and subtract it from the first sum. More generally all 21 binary columns are nonzero and distinct, hence any two are independent over the two-element field. **The same 21-word window that locates one arbitrary error also refills any two marked holes** (all other words exact). That is not a promise to locate two unknown faults.

The longer wait is a price of *passively* reading this particular recurrence, not a limit of error-correcting codes. If the sender can encode 11 data words, one sum-check word repairs a marked hole. Four designed check words correct one unknown error in 15 words: use the distinct four-bit columns numbered 1 through 15, reserving 1, 2, 4 and 8 for the checks. Those four columns form the identity, so the sender can make every check sum zero modulo $M$, and the same lowest-bit decoder applies. These are extra transmitted checks, not observations a passive sensor gets for free. [Wrapping-byte replay](../../../examples/frame_rulers/symmetry.rs)

Four is minimal **for systematic checks linear in the native wrapping arithmetic**: with $r$ check words the $11+r$ columns need distinct nonzero reductions, so $11+r\le2^r-1$. It is not a bound on encoding bytes. For example, reinterpret bytes as elements of the field of 256 elements and use 13 distinct column labels $t$ with columns $(1,t)$. Two check bytes suffice: any two columns have nonzero determinant, and a nonzero error gives $(e,te)$, identifying its label by division. This encoder uses XOR and field multiplication, *not* addition and multiplication modulo 256. Neither encoder is an extra observation of the unchanged physical signal.

**How long before a digital pilot repeats?** A different question has a different answer: the shortest common period of all $b$-bit quartet histories is $84\cdot 2^{b-1}$ ticks. Modulo 2 the quadratic factor has order 3, and both irreducible cubics have order 7: their roots are nonidentity elements of the multiplicative groups of the fields of 4 and 8 elements. Two order-seven clocks do not make a 49-tick clock. The triple factor $(x+1)^3$ first divides $x^4-1$ among powers of two. Hence the clock $T$ on the 11 stored words has order $\operatorname{lcm}(3,7,4)=84$ modulo 2. Now $T^{84}=I+2B$ for an integer matrix $B$; each squaring gains at least one factor of 2 in its difference from $I$. This gives the claimed upper bound.

For sharpness, any common period $L$ must still be divisible by 21 after reduction modulo 2. It must also repeat the allowed drift histories $t$ and $t(t-1)/2$ at tick zero. Thus $L$ is even and $2^b$ divides $L(L-1)/2$, forcing $2^{b+1}\mid L$. The bounds meet. Ten zeros followed by one attain the common period (its first eleven shifted states form an integer basis). At eight bits this is a reproducible **10,752-tick digital pilot**; a constant seed returns sooner. Neither the 12th check word nor the 21st fault-location word marks a return. This finite clock relies on genuine wrapping, not on driving unbounded integer histories into a saturating converter.

**A ladder past four laws.** Quartics escape the bound. The trinomials $x^n-x-1$ and $x^n-x^{n-1}-1$ give golden at $n=2$, plastic and supergolden at $n=3$, and $x^4-x-1$ and $x^4-x^3-1$ at $n=4$; modulo 2 these quartics are the irreducibles $x^4+x+1$ and $x^4+x^3+1$. Together with $(-3,3)$ all 15 pairs are exact, so every 19-integer window splits into six histories. The ladder breaks at $n=5$. Modulo 2, $x^5-x-1\equiv(x^2+x+1)(x^3+x^2+1)$, and it meets golden at resultant 4 and supergolden at 8; $x^5-x^4-1=(x^2-x+1)(x^3-x-1)$ contains plastic. The ladder's check row has 20 weights, zero at ticks 1, 3, 4 and 8. So 20 words test the window but cannot refill those holes, and 21 still miss tick 4. With 22 every hole refills and one $\pm1$ error is fixed; 23 fix one error of any size. [Ceiling, check rows and ladder witness](../../../examples/frame_rulers/symmetry.rs)

For example, at 22 readings the first and sixth ticks have columns $(1,0,0)$ and $(3,0,0)$. A three-count error at the first tick and a one-count error at the sixth give the same discrepancies. The fourth check, available at reading 23, breaks that tie; no two nonzero columns are then proportional. This is why the last reading is needed for unknown error size, not for a known hole.

## Removing drift, restoring a word, pricing error

**Drift.** $\Delta^k=(E-1)^k$ kills any polynomial baseline of degree $<k$. On quadratic golden it delays by $k$ ticks; on plastic by $4k$. Thus $5+k$ words suffice: difference, separate, advance each component to undo its delay. A quadratic baseline costs three extra words and delays plastic by 12 ticks. For a general full cubic, $\det(T-I)=-L_{a,b}(1)=-(a+b)$. Only $|a+b|=1$ guarantees an integral inverse for arbitrary input. At $a+b=0$, a constant component is indistinguishable from baseline. [Drift witness](../../../examples/frame_rulers/drift.rs)

## What happens to the clock when a dot starts driving it?

Keep the [three starts](totals.md#where-does-one-dot-go-as-the-clock-grows) $(37,53,65)$.
If a fourth start was active somewhere between 53 and 65, **one value is
unknown, not a new value at each tick**. Call it $h$. Twelve ticks later the
four-clock window is

$$ (261+3h,\;338+3h,\;518+2h,\;559+4h). $$

No slot is known. Yet the second minus the first is exactly 77. The first
minus the third is $h-257$: one signed reading restores the mark. Even
modulo six this difference restores its residue, where **no individual
slot can**. The four coefficients are all nonunits. Neither this nor any
further reading modulo six can separate 54 from 60. The physical range
$54\ldots64$ still matters.

Give [`LevelClock::from_window`](../../../src/experimental/rank/level/delayed.rs)
the rows $(37,0),(53,0),(0,1),(65,0)$, each standing for $a+bh$, and
law $(-1,-1,0,0,1)$. This advances **all** admissible histories together.
For a later exact reading use `LevelRead::level` and check the range.
For residues subtract the baseline and use
[`Residues::observe`](../../../src/experimental/rank/residues.rs).
Independent intervals on the four slots forget the cancellation. Using
the midpoint 59 instead would even report zero for $(h-59)^2$ when 25
is possible.

**Can the smaller clock itself keep time?** Yes, with a dated conversion.
Let $T_d$ drop the first word and append the sum of the first two,
$d\ge2$. Write $S=T_{d+1}$, let $D$ delete the marked slot and $I_h$
insert it. At tick $n$ the small reading and its family of lifts are

$$ D_n=T_d^n D S^{-n},\qquad L_n(x,h)=S^n I_h(T_d^{-n}x). $$

Undo a tick by prepending the last word minus the first and dropping
the last. Thus $D_{n+1}S=T_dD_n$ and $D_nL_n(x,h)=x$. The receiver needs
the insertion site, elapsed ticks and allowed marks. It can replay from
the smaller window, or carry both affine rows forward to avoid replay.
If the mark is known, just keep the full window. These are exact integer
maps, not bounds on word growth or noise.

No **fixed** nonzero additive conversion commutes in either direction.
On the image both laws $X^d-X-1$ and $X^{d+1}-X-1$ would vanish.
Their difference is $X^d(X-1)$, invertible even modulo a composite:
each clock is reversible and $X^d-I=X$ on the common image. For example,
the first two plastic words $(a,b)$ take a golden tick $(b,a+b)$
**plus** the correction $c-a-b$ in the second word. This is a
[golden residual](../../proofs/frame/histories.md#does-an-opposite-tone-reject-noise),
not an autonomous golden component.

### When do three of six slots suffice for every future product?

Use the [mixed register](../frames.md#keep-the-whole-state-two-commuting-integer-steps)
$X=A+\phi B$ with $A,B$ in $\mathbb Z[\rho]$. Read $z(X)=A+hB$.
This is a linear reading of the two rows, **not** permission to substitute
an arbitrary $h$ for $\phi$ in a product. With $Y=C+\phi D$ put
$\delta=1+h-h^2$. Then

$$z(XY)-z(X)z(Y)=\delta BD,\qquad z(\phi X)-h z(X)=\delta B.$$

The same number prices the lost product and the next observation.
Taking $X=Y=\phi$ proves that the reading passes all products through
unchanged exactly at $\delta=0$. Over the reals these are the two
golden roots. No integer works. For an **unknown** $h$ keep the two
rows: in clock order $(a,c,b)$ for a row $(a,b,c)$, multiplying by
$\rho$ takes a plastic tick for every candidate at once. For a product
of two such families at the same unknown, keep $BD$ as well and subtract
the displayed correction from $z(XY)$. For $q$ factors the unreduced
polynomial needs at most $q+1$ cubic rows. The six quadratic monomials
of one triple are different again: they advance **both** factors by
plastic, not one by each ruler.

**Fixed integer setting, wrapping modulo $m$.** To answer every future
sum and product at this setting, keep $z$ and $w=\delta B$. They are
necessary: read now and after multiplication by $\phi$. They suffice:
for any multiplier $C+\phi D$ the pair becomes

$$ ((C+hD)z+Dw,\quad \delta Dz+(C+(1-h)D)w). $$

Thus two entries with the same pair remain interchangeable even inside
a larger expression. Equivalently, lift either pair to **any** compatible
register before multiplying. With $g=\gcd(m,\delta)$ there are exactly
$m^3(m/g)^3$ answers to the two probes: choose $B$ to give any attainable
$w$, then $A$ to give any $z$. At $h=3$ keep only the triple modulo five;
modulo 25 add one base-five digit per slot; modulo two keep all six bits.
A changed setting can invalidate the saving. Modulo five, $0$ and
$\phi-3$ agree forever here but disagree immediately at $h=0$.

**Does a repeated move settle?** Track the reader as well. Reading
$sA+tB$ after multiplying by $\phi$ is the old reading with weights
$(t,s+t)$. This works even at $s=0$. The mixed move $U=1+\phi\rho$
therefore acts on the pair of weights by

$$ M=\begin{pmatrix}1&\rho\\ \rho&1+\rho\end{pmatrix},\qquad
\det M=1+\rho-\rho^2=\rho^{-2}. $$

It scales $s^2+st-t^2$ by the same unit. It preserves every ideal of
the mixed ring and has an integer inverse $\rho^2(1-\rho/\phi)$.
It does **not** change rank. Its two fixed directions are precisely
$(1,h)$ for the two product-preserving settings. For real $\rho$,
all other directions approach the positive golden one under repetition.
At a nonreal plastic root $\beta$ the **other** direction attracts:
the squared moduli of $1+\phi\beta$ and $1+(1-\phi)\beta$ differ by
$(2\phi-1)(-\rho+1/\rho)<0$. Their ratio is nonreal since $\beta$ is.
In the two eigenvector coordinates the ratio of components therefore
turns and shrinks each step (a loxodromic action). Only the direction
settles. The unnormalized register can still be reversed exactly.

**Can both rows collapse to one number?** Modulo 59 take two midpoints:
average the register with its value after 29 plastic steps, then average
that result with its value after 29 golden steps. Division by two means
multiplication by 30. This selects **one** of six independent readings:

$$ \tfrac{1+\rho^{29}}2\;\tfrac{1+\phi^{29}}2\,X
   \quad\longleftrightarrow\quad X(\phi=26,\rho=4). $$

Indeed, the plastic roots $4,13,42$ have 29th powers $1,-1,-1$;
the golden roots $26,34$ give $1,-1$. Substitution and squaring suffice
to check these residues. Evaluating at all six pairs is invertible:
interpolate first in the two distinct golden roots, then in the three
distinct plastic roots. The two averages keep one evaluation and zero
the other five. A golden half-difference instead selects $(34,4)$.
One golden step short, even the selected multiplier is no longer
idempotent. This uses the [29-step return](../../proofs/unity.md)
in **modular** arithmetic, not rounding in the real embedding.

If the host fixes the pair, every sum and product, however deeply
nested, can be evaluated on that single residue. If it may ask for any
pair later, every combination of six residues is possible. No smaller
checkpoint answers them all.

[Replay](../../../examples/frame_rulers/handoff.rs):
`cargo test --locked --offline --features experimental --example frame_rulers handoff`.
It compares all eleven openings with direct four-word steps, counts
the indistinguishable inputs, runs the compressed product modulo 25
and tests both the inverse and the two midpoints on all six basis vectors.

### Can one quadratic reading recover all six words?

**Seven consecutive readings recover six wrapping words and one unknown
constant sensor offset.** Without moving the origin the same turn gives
one reading forever. Use $N(A+\phi B)=A^2+AB-B^2$ and read its constant
coefficient $Q=[1]N$. Normalize the move above by one plastic step:
$V=\rho U=\rho+\phi\rho^2$ has $N(V)=1$. Instead of $X\mapsto VX$,
turn about **1**: $X\mapsto1+V(X-1)$. The receiver knows the turn, the
origin and the width, not the initial mark or the sensor zero.

```sh
cargo run --example six_parts -- --norm-read 1 1,0,0,0,0,0 1
cargo run --example six_parts -- --norm-open 1 0,0,0,0,0,0,0
```

The fixed mark 1 reads all zeros with offset 1. The second command
recovers both. Append `0` to demand a known zero instead: the tape is
impossible. Words are unsigned residues, width 1 through 64. With an
unknown offset **every** seven-word tape fits, so this is not error
detection. A known offset gives one check.

**Why seven?** Put $Y=X-1$ and $L(A+\phi B)=2[1]A+[1]B$. Reading $n$
gives $1+Q(Y)+L(V^nY)$ plus the offset. Thus the six differences are
$d_n=L(V^n(V-1)Y)$. Here is the [inverse](../../../examples/six_parts/observe.rs)
using only divisions by five, a unit at every binary width.

Let $p_n$ be the sum of $V^n(V-1)Y$ and its golden conjugate.
Its constant coefficient is $d_n$ and
$p_{n-1}+p_{n+1}=H p_n$ with $H=V+V^{-1}=2\rho+\rho^2$.
For $n=2,3$ recover $p_n=a+b\rho+c\rho^2$ from

$$a=d_n,\quad b+2c=d_{n-1}+d_{n+1},\quad
5(b+c)=d_{n-2}+d_{n+2}-2d_n.$$

Indeed $H^2=4+5\rho+5\rho^2$. Now write $V^2(V-1)Y=A+\phi B$.
Then $p_2=2A+B$ and $(p_3-\rho p_2)/\rho^2=A+3B$. Undo two turns by
golden conjugation of the multiplier, then use
$(V-1)^{-1}=(V^{-1}-1)(1-\rho-\rho^2)/5$. Add 1 and subtract the
predicted first reading from the received one to find the offset.
With seven independent unknown words six readings cannot suffice.

**What does a single bit see?** Modulo two the [mixed
product](../frames.md#can-a-better-order-make-nested-products-cheaper)
is in the field of 64 elements. Golden conjugation is eighth powering,
so $N(X)=X^9$ takes values in the field of eight. Its nonzero fibres
have size nine: $V^3=1+\phi$ so $V$ has order nine and its powers
already fill the kernel. A multiplier changes the norm by its own norm.
Hence three bits suffice for any future multiplications followed by
$Q$; they are necessary since $1,\rho,\rho^2$ as multipliers read
$a,b,b+c$ of a norm $a+b\rho+c\rho^2$. Adding a reference breaks that
equivalence. No multiplication-only schedule recovers the full mark.

In the cubic field $[1]$ is the trace. The three successive squares
starting at $1+\rho$ give a trace-orthonormal basis: their traces are
one and distinct pairs have product of trace zero. In that basis
$Q=\sum_i(a_i+b_i+a_ib_i)$ for the three golden pairs. This is squared
length divided by two modulo two on three triangular lattices, with
Gram matrix $\left(\begin{smallmatrix}2&-1\\-1&2\end{smallmatrix}\right)$
each. The [index-three glue](../frames.md) to the 72 roots
of $E_6$ does not change reduction modulo two. The $9+27=36$ lit marks
have one or three occupied pairs. They are exactly the opposite root
pairs: congruent roots have half-sum and half-difference in the lattice
with squared lengths totalling two, so one vanishes by evenness. This
identifies **parity**, not an integral isometry of the mixed product.

Even with a **known** zero, six one-bit readings cannot identify all
marks if each reads $Q$ after an invertible affine change, adaptive
or not. The first split leaves 36 on one side and only 32 possible
five-bit suffixes. Here $1$ and $\phi+\phi\rho$ both start with six
ones at zero offset. The seventh reading gives one and zero respectively.
Replay all 128 mark/offset pairs and every width:
`cargo test --locked --offline --example six_parts translated_norm`.

### Can a cubic reading recover the missing phase?

**Yes, with the right reference.** On the same six binary slots, the
quadratic and cubic norms together leave three possible nonzero marks.
The sixth-degree norm cannot separate them. One more cubic reading
can, if the reader chooses where to put zero from the first two replies.

Here the caller can ask for a **whole** norm of $X+u$ for a chosen
reference $u$, with $X$ held fixed and no sensor offset. Count requests,
not arithmetic or transmitted bits. Each single-norm price is sharp:

| Norm on the field of 64 elements | Bits per reply | Marks per nonzero reply | Worst requests |
| --- | ---: | ---: | ---: |
| Quadratic $P(X)=X^{1+8}$ into the plastic field | 3 | 9 | 3 |
| Cubic $G(X)=X^{1+4+16}$ into the golden field | 2 | 21 | 4 |
| Sixth degree $X^{63}=P(X)^7=G(X)^3$ | 1 | 63 | 63 |

The powers multiply the conjugates fixing the destination field. On
nonzero marks the images have sizes $7,3,1$: $P(\rho)=\rho^2$,
$G(V)=\phi^2$ and every nonzero mark has 63rd power one. Multiplication
alone can update each answer but never break its ties. Translation
changes the question. After the first query, eight replies cannot name
nine marks, nor can two four-way replies name 21. The last row only
tests $X=u$; in the worst case exclude 63 candidates. For $P$ use
$0,1,\phi$: subtract the first reading and 1 from the other two to
get $B,A$ respectively for $X=A+\phi B$.

**Combine the two readers.** Zero is immediate. Otherwise write
$g=G(X)$ and choose $r=1,V,V^2$ with $G(r)=g$. Then $R=rP(X)^4$
has both requested norms: $P(r)=1$, squaring undoes the fourth power
in the plastic field, and $G$ is one on its nonzero elements.
Thus $X=R\alpha$ for $\alpha\in\{1,\phi,\phi^2\}$: the common
kernel has order three since $\gcd(9,21)=3$. Read

$$G(X+\rho R)/g=G(\alpha+\rho)=\alpha^3+\alpha+1=\alpha.$$

Two extra bits are necessary and sufficient. For **any fixed** nonzero
$u$, the two marks $u\phi,u\phi^2$ agree at zero and adding $u$ merely
swaps them. Even reading all three norms at both origins fails. If the
caller can send six raw bits, send those instead: the joint protocol
uses seven reply bits for a nonzero mark. Its advantage is that the
port never has to expose a coordinate.

**Cubic alone.** Keep $r$ as above. Write $X/r=\alpha s$ with $s$ in
the seven-element plastic multiplicative group. These products fill
the kernel of $G$: the two factors have coprime orders three and seven.
Ask at $r,\phi r$ and divide both answers by $g$. For $u=1,\phi$ they
are $u^2p+uq$ where

$$p=\alpha\,\mathrm{Tr}(s),\qquad q=\alpha^2\,\mathrm{Tr}(1/s),
\qquad \mathrm{Tr}(s)=s+s^2+s^4.$$

Expand $G(\alpha s+u)$: the two cubes cancel and the cross terms
give these traces. The two rows have determinant one. Both traces are
one for $s=1$; otherwise precisely one is one. Indeed $\rho,\rho^2,\rho^4$
have trace zero, their reciprocals trace one. So $p$ or $q^2$ gives
$\alpha$. If $s$ is still unknown, it is one of $t,t^2,t^4$ with
$t=\rho$ if $p=0$, $t=1/\rho$ otherwise. Add $r\alpha\phi t$.
The normalized reply is $G(s/t+\phi)$, respectively $1,\phi,\phi^2$
for $t=\rho$; the last two swap for its reciprocal.

**Try the port.** [The example](../../../examples/six_parts/parity.rs)
uses modes `2`, `3`, `6` and `joint`. One digit per reply, low bit
first in the basis $1,\rho,\rho^2$ or $1,\phi$. `joint` reads $G,P$
then the shifted $G$ if needed. Give `--parity-open` a prefix to see
the next request, or the whole tape to get the mark. Here $1$ and
$\phi$ both start `11`; the adaptive third reply distinguishes them.

```sh
cargo run --example six_parts -- --parity-read joint 0,0,0,1,0,0
cargo run --example six_parts -- --parity-open joint 11
cargo run --example six_parts -- --parity-open joint 112
cargo test --locked --offline --example six_parts parity::
```

These are exact **parity** costs. They do not count continuous degrees
of freedom. For instance in the [mixed real coordinates](../../research/recursive/six/parts.md)
$(a,z;b,w)$, $a,b$ real and $z,w$ complex, holding $ab,zw,a|z|^2,b|w|^2$
fixed still permits $z\mapsto cz,\ w\mapsto w/c,\ a\mapsto a/|c|^2,\
b\mapsto b|c|^2$ for every nonzero complex $c$. Its phase is periodic;
its log-radius is unbounded. The three binary choices are not a
discretization of that circle.

## Restore a level from one later difference

**Proved.** Suppose a known monic integer law $P(X)=X^d+\sum_{i<d}p_iX^i$, $d\ge2$, governs one uninterrupted tick. Its companion $T$ shifts the history $(x_0,\ldots,x_{d-1})$ left and appends $x_d=-\sum_{i<d}p_i x_i$. These are overlapping histories of one channel, not unrelated simultaneous ports.

Let $D$ subtract the newest slot from each earlier one. The differences $\delta_i=x_i-L$ leave the newest level $L=x_{d-1}$ free. Write $\delta_{d-1}=0$ and keep $y=L-x_d$ from the next history. Insert $x_i=L+\delta_i$ and $x_d=L-y$ into the law: $(L-y)+\sum_{i<d}p_i(L+\delta_i)=0$. Collect the terms in $L$:

$$P(1)L=y-\sum_{i=0}^{d-2}p_i\delta_i.$$

Changing coordinates to $(\delta,L)$ is an integer shear. Replacing $L$ by $y$ therefore gives determinant $P(1)$, up to sign if the readings are reordered. The remaining next differences are just $\delta_{i+1}+y$ with $\delta_{d-1}=0$.

- At $P(1)=\pm1$ every integer input has an integer inverse. For plastic, $(-6,-3)$ followed by $-5$ restores $(8,11,14)$.
- At $|P(1)|>1$ exactly one residue of $y$ works for each $\delta$. For $X^2+1$, $1,-5$ gives $L=-3$; $1,-4$ fails parity. Even more ticks cannot give a division-free integer **linear** inverse: $T\mathbf1\equiv\mathbf1\bmod P(1)$, so every later difference of this initial vector is divisible by $P(1)$.
- At $P(1)=0$ a nonzero right side is inconsistent. If both sides vanish, the equation leaves all integer levels open. Since $T\mathbf1=\mathbf1$, no later difference can distinguish them while the law persists. Alternating 1 and 3 or 9 and 11 gives identical readings forever.

[`rank::restore_history`](../../../src/experimental/rank/level.rs) distinguishes `Incompatible` from `Unobservable` before reconstructing a word. Even a unique integer solution must put every recovered count and the extra count in `i64`. Run `cargo test --locked --offline --features experimental --lib rank::level::tests`. The replay first learns from absolute counts and then withholds the levels of fresh histories. The supplied law need not be minimal, but it must hold on the new tick. Differences alone cannot select it: adding seven to the quarter turn changes its minimal law from $X^2+1$ to $(X-1)(X^2+1)$ without changing a single difference.

### Which later tick restores the level?

**Proved.** Keep the clock running under one law. At delay $k\ge1$ observe $y_k=x_{d+k-2}-x_{d+k-1}$, even if no earlier difference arrived. Run the same calculation with $L=0$ to get $b_k$. Then

$$y_k-b_k=P(1)H_{k-1}L,\qquad \sum_{n\ge0}H_n z^n=\frac1{1+p_{d-1}z+\cdots+p_0z^d}.$$

Indeed the response to a unit shift starts with $d$ ones, so its first $d-1$ differences vanish and the next is $P(1)$. Differences follow the same law by linearity. These initial conditions give exactly the displayed series. A zero coefficient checks only the baseline. Every other row requires exact division and all quotients must agree.

The gcd of the observed coefficients is one exactly when an integer linear combination gives $L$ without division, by Bézout. The vector of $d$ consecutive $H$ values starts at $(0,\ldots,0,1)$ with negative indices set to zero. For $|p_0|=1$ the companion has an integer inverse, so advancing it preserves that gcd of one. Hence $d$ consecutive **coefficients** have gcd $|P(1)|$, not necessarily one: $X^2+X+1$ gives three. On golden, delays 3 and 4 have coefficients $-2,-3$. Subtract the second baseline-adjusted reading from the first to recover $L$.

For $X^d-X-1$, $H_n$ counts ordered words of cost $n$ on letters costing $m=d-1$ and $m+1$, by expanding the geometric series. In residue $r$ modulo $m$, $0\le r<m$, the first reachable cost is $r(m+1)$: at least $r$ expensive letters are needed. All higher costs in that class follow by adding cheap letters. Thus $r$ costs are missing per class, $m(m-1)/2$ altogether. For $d>2$ the last missing cost is $(m-1)(m+1)-m$, so the last blind delay is $m(m-1)$. Golden has none.

**Checked.** [`LevelClock` and `restore_delayed`](../../../src/experimental/rank/level/delayed.rs) advance once per tick, not once per arrival. For plastic with differences $(-6,-3)$ and level 14, delays 1, 2, 3, 6 and 8 give $-5,-6,-8,-19,-33$. Miss the first and the second is blind, but the third restores the history. Without a clock, $-8$ could instead be the first difference at level 17.

### How many bad differences can we correct?

**Proved.** Trust the marked differences, law and clock. Two distinct levels disagree at exactly the $t$ observed delays with nonzero sensitivity. With at most $b$ bad transmissions, two fits would therefore require $t\le 2b$. This is sharp: divide those delays between two true tapes, at most $b$ each, and send the common readings elsewhere. Both fit. Yet two agreeing plastic readings at delays 6 and 7 suffice for that particular tape with $b=1$. Both sensitivities are $-2$. A gcd of one is neither needed nor sufficient for correction: at delays 7 and 8 the coefficients $-2,-3$ permit the same two-tape tie.

**Checked.** [`correct_delayed`](../../../src/experimental/rank/level/correct.rs) counts one vote per integral quotient. A blind contradiction or fractional quotient costs every level one error. A skipped tick costs none. A unique fit comes with the one-based delays that fail direct replay. One bad **raw count** can change two adjacent differences with opposite signs. Run `cargo test --features experimental --lib rank::level`.

For the [golden and plastic sum](separation.md#when-one-law-can-read-through-another), $00001$ continues $1,3,5$. Receive $1,-2,-2$ rather than $0,-2,-2$. Sensitivities $1,1,3$ give levels $2,1,1$. Trusting the first receipt shifts all five words up one. Substitution into the seed formulas shifts golden by $(0,-1)$ and plastic by $(1,2,2)$. Allow one error: after two receipts either level fits, after three only 1 does. Revising the estimate [cannot recall an emitted signal](../../research/recursive/renewal.md#what-does-a-late-correction-cost). Run `cargo test --features experimental --example frame_rulers a_provisional_level`.

### What if the sensor, not the transmission, is wrong?

**Proved.** Trust the mark, clock, law and transmitted differences. With sample errors $e_k$ and $e_0=0$, the received difference is $y_k+e_{k-1}-e_k$. Summing from the mark gives $L-x_{d+k-1}-e_k$. One bad sample therefore costs one mismatch, even at the last tick.

On a complete prefix this change is invertible. The distance between levels counts nonzero **partial sums** of sensitivities. The same two-tape argument guarantees recovery for every fault pattern exactly when this count exceeds twice the raw fault budget. One bad transmission can spoil every later sum.

**Checked.** Plastic starts with sensitivities $-1,0,-1$, hence sums $-1,-1,-2$. Sample $20,25,33$ instead of $19,25,33$ after level 14. On $-6,-5,-8$ the step votes are 15, a blind contradiction, and 14. Two bad transmissions leave a tie. The cumulative votes are 15, 14 and 14. [`correct_counts`](../../../src/experimental/rank/level/correct.rs) recovers 14 and locates the first bad sample. For $X^2+1$ the steps $2,0,-2$ give sums $2,2,0$: the third step sees the level but its sum does not.

Preserve tick marks: treating plastic's blind second difference $-6$ as the first gives 15 on a clean tape at 14. `correct_counts` refuses gaps. Use [`correct_split_counts`](gaps.md#correct-a-raw-count-across-lost-transmissions) for raw faults across gaps and `correct_delayed` for transmission faults.

### Which elapsed count was it?

**Proved.** Suppose the first receipt after the marked history lost its timestamp, its delay lies in a finite set $K$, and the ticks since then are known, including gaps in the receipts. Each pair $(k,L)$ fixes a whole tape. A hypothesis survives a receipt exactly when its clocked reading matches. A blind reading checks only its baseline and leaves $L$ open. A missing receipt checks nothing. Differences obey the law, and a monic order-$d$ law fixes a sequence from any $d$ consecutive terms. Hence two hypotheses with known levels that predict the same next $d$ differences agree on every later difference, and no suffix separates them. If their predictions differ, observing a slot where they differ excludes at least one of them.

**Checked.** [`LostTimestamp`](../../../src/experimental/rank/level/elapsed.rs) gives each candidate delay its own clock. It reports one delay and level, one level, one delay with a blind level, neither, or a contradiction.

- **Plastic, $K=\{1,3\}$, differences $(-6,-3)$.** A receipt of $-8$ reads level 17 at delay 1 or level 14 at delay 3. The next receipt is $-6$ or $-11$ respectively, so the second difference decides. A next receipt of $-7$ leaves no hypothesis.
- **Plastic, $K=\{1,2,3\}$.** A receipt of $-6$ reads level 15, a blind level, or level 12. A second receipt of $-9$ excludes delay 1 and names level 15 at delay 2. The survivors are the tape $6,9,12,15,21,\ldots$ and the same tape one tick later. They agree on every later difference, so the level and the delay stay ambiguous for good.
- **$X^2+1$ with equal initial words.** Each two ticks negate the tape. So level $L$ at delay 1 and level $-L$ at delay 3 give the identical suffix $2L,0,-2L,0,\ldots$: distinct levels and timestamps.
- **$X^2+1$ a full period apart.** Delays 1 and 5 share one level on two clocks.

**Can the caller switch laws now?** Compare the current counts, not just
the predicted differences. Borrow each clock from `replay.candidates()`.
[`LevelClock::window`](../../../src/experimental/rank/level/delayed.rs)
gives its count rows oldest first. Evaluate each with `at` on that
candidate's **original** level and check that it fits `i64` before passing
the words to `next_word`. This does not check counts already dropped from
the window. `restore_delayed` checks the intervening tape and returns the
original history instead.

After the plastic receipts $-6,-9$ above, both clocks read $(21,27,36)$
and forecast $21+27=48$. In contrast, under $X^3+X^2$ with three equal
initial counts, receipt 2 at delay 1 or 3 gives level 1. The windows are
$(1,1,-1)$ and $(-1,1,-1)$. The old law negates the newest count, so
both append 1 and then agree forever. Switch **before** that tick and
plastic appends 2 or 0. Keeping only the agreed future loses that choice.

**Which future receipts are worth asking for?** Once every surviving level is known, write one row per hypothesis giving its next $d$ predicted differences. Borrow the pairs from `replay.candidates()`, clone each clock and call `step()` on the copy. Evaluate each returned `LevelRead` with `at` on the original level. A fixed set of slots preserves the whole future partition exactly when it hits a disagreement for each pair of distinct rows. The [small replay](../../../src/experimental/rank/level/elapsed/tests.rs) checks every subset and minimizes the number of slots, not the wait or an adaptive cost. Blind levels, no survivors or exhausted arithmetic give no certificate.

For the plastic $-8$ above, the very next difference suffices. For opposite quarter-turn phases **zero** checks suffice to obtain the full partition: there is just one future, still with two possible starts.

For plastic with equal initial words and receipt 2, delays 1, 4 and 6 give levels $-2,-2,-1$. Their next three differences are $(0,2,2),(2,4,4),(2,3,4)$. The first slot leaves the last two tied. The **second slot alone** distinguishes all three: one check instead of a two-receipt prefix, at the same wait. Call `replay.skip()` for the first slot, then `replay.receive(value)` for the second. A 4 identifies delay 4 and level $-2$. Calling `receive(0)` instead of skipping would have selected delay 1. Predictions alone eliminate nothing.

Overflow refuses the replay instead of excluding a delay. Run `cargo test --features experimental --lib rank::level`. There is no claim about speed or about an unbounded set of delays.

## Restore one reading

**Known erasure.** On the [quadratic-golden plus plastic sum](separation.md#when-one-law-can-read-through-another), $GF_1s=0$, or $s_0+2s_1-2s_3-s_4+s_5=0$. A nonzero coefficient solves for its missing tick if division is exact and the result fits `i64`. The absent $s_2$ coefficient is a genuine blind spot: $000000$ and $001000$ both fit. A seventh word supplies a shifted row containing $s_2$; when both rows hold they cover every single known hole, not every pair: $2001000$ and the all-zero tape differ only at ticks 0 and 3. Reading the tape backward reverses the coefficients; it adds no observation. [Erasure witness](../../../examples/frame_rulers/erasure.rs)

**Unknown bad tick.** Assume an exact integer sum history except for at most one wrong word. Slide the six weights above across the tape. The vector of discrepancies is the signed error times the column for its tick. With seven words the columns are $(1,0),(2,1),(0,2),(-2,0),(-1,-2),(1,-1),(0,1)$. They are nonzero and distinct even up to sign: a unit fault is correctable, while six words miss tick 2. An unknown *size* still lets tick 0 masquerade as tick 3. With eight words append one shifted row: the columns are $(1,0,0),(2,1,0),(0,2,1),(-2,0,2),(-1,-2,0),(1,-1,-2),(0,1,-1),(0,0,1)$. No two are proportional. A nonzero discrepancy now identifies at most one tick and one integer correction; reject if none fits. This is a generic error-location argument; the **seven/eight thresholds** come from the golden–plastic product polynomial.

For example, $[2,0,0,0,0,0,0,-2]$ repairs to **1 at tick 3**. Before the eighth word, changing tick 0 to zero was equally consistent unless only a unit error was allowed. The repaired tape differs from the all-zero history at just three positions: two bad counts can therefore look exactly like one fault on the other history. The [control](../../../examples/frame_rulers/erasure.rs) deletes each candidate tick in turn and refits the separate histories to check the discrepancy calculation.

## Account for offset and noise

**Unknown zero.** For one full cubic $P$, $P(E)(s+c)=P(1)c$ on a lawful history. If $P(1)\ne0$, applying $H=(E-1)P$ eliminates a common unknown offset. With exactly five words, the least peak change needed for a compatible **real** tape is $|Hy|/\sum_i|H_i|$: the triangle inequality is attained by correcting along the signs of the row. For plastic $H=(1,0,-1,-1,1)$; $(0,0,0,0,5)$ needs $5/4$ counts, so an error allowance of one is insufficient. At $P(1)=0$ the offset was unobservable already. [Shared-reference witness](../../../examples/frame_rulers/interval/level.rs)

**Can six readings fit the same offset?** Use the existing [`--interval` input](../../proofs/frame/intervals.md#what-does-a-stretch-of-readings-say-before-the-next-tick) with six counts. It reports the known-zero integer fit separately from a forward plastic **real** history with one unknown zero. The [delayed golden identity](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics) gives the check row $H=(1,0,-1,-1,1)$. Apply it to the first and last five readings to get $u,v$. The least peak correction to the six samples is

$$\max\left(\frac{|u|}{4},\frac{|v|}{4},\frac{|u+v|}{6},\frac{|u-v|}{6}\right).$$

Why these four checks suffice: an error in one sample moves $(u,v)$ horizontally, vertically or along one of the two diagonals, as seen from the two shifted rows of $H$. Adding the six allowed error segments gives a convex polygon whose edges have only those directions. Its edge bounds are exactly the four above: each row has absolute coefficient sum 4, and their sum and difference each have sum 6. Inside or on the boundary, one correction makes both rows zero, so one plastic history plus a constant fits all six readings.

Try `--interval 1 0 0 0 0 4 0`: the residuals $(4,-4)$ each pass the five-reading test at one count, but their difference requires $8/6=4/3$ counts. With `--interval 1 4 0 0 0 0 2`, the pair $(4,2)$ fits exactly at the one-count boundary. A pass means the model is compatible, not that it generated the readings. The four bounds are exact for six samples, not arbitrary windows.

**Noise price of an exact target.** Let $A$ map the five seed values to a window, $\ell$ specify the desired golden value at a named tick, and $G=A^\top A$ be invertible. For independent unit-variance errors the minimum-variance unbiased linear weights solve $A^\top w=\ell$: $w=A G^{-1}\ell$, since any additional vector in $\ker A^\top$ is perpendicular. Thus

$$\operatorname{Var}(w^\top y)=\ell^\top G^{-1}\ell=-\frac{\det\begin{pmatrix}G&\ell\\\ell^\top&0\end{pmatrix}}{\det G}.$$

The determinant ratio follows by subtracting $\ell^\top G^{-1}$ times the upper block row from the last row. For five words the raw oldest golden read has weights $(1,0,-1,-1,1)$ and variance 4. Calibrating instead to unit response to the **unit-energy** shape $(1,1,2,3,5)/\sqrt{40}$ scales the weights by $\sqrt{40}$, so the variance becomes 160. No physical noise was reduced by changing the units. [Exact Gram variances and window latency](../../proofs/frame/histories.md#where-in-a-window-is-the-golden-part-quietest)

## Restart a clock after a command-menu change

### What does one new legal clock command cost the restart record?

**In the modulo-four shear, allowing one more edge raises the restart
record from three to four bits at phase P, and from two to four bits
at phase Q.** The full snapshot costs six bits at either known phase.

For a finite graph of known phases, let each legal edge \(e:p\to q\)
apply a total linear map \(M_e\) over \(\mathbb Z/m\) and then read rows
\(C_e\). Legality must depend only on phase. Start with zero row modules
at every phase and repeatedly add the spans of \(C_e M_e\) and \(L_q M_e\)
to \(L_p\). Each round includes the observation rows of one more command
in a legal continuation, so the finite closure is exactly the span of
all those rows. Two openings at phase \(p\) have equal future replies
exactly when their difference is in the annihilator of \(L_p\). Otherwise
some actual observation row distinguishes them: agreement on all actual
rows would imply agreement on their span. The pullback condition maps
the annihilator into the successor annihilator, so a read and a successor
label are both well-defined without recovering a full state.

For a matrix of integer lifts of generators of \(L_p\), nonzero Smith
factors \(d_i\) give \(\prod_i m/\gcd(m,d_i)\) distinct image words, hence
that many continuation classes. The ceiling of the binary logarithm
is the least fixed-width payload: an exact record cannot merge a
distinguished pair, and one label per image word suffices. Field rank
alone does not count residues of a nonunit coefficient.

Here A adds \(2y\) to \(x\), B adds \(z\) to \(y\), and both read the
updated \(x\). A loops at P; B enters or stays at Q. Before Q admits A,
the row generators at P are \(x,2y\) and at Q just \(x\). After Q
admits A to P, both banks generate \(x,2y,2z\): A exposes \(2y\),
and B followed by A exposes \(2(y+z)\). Those rows are closed under both
pullbacks. Store \(x\) and the corresponding parity bits, dropping
unneeded bits on a phase change. The class counts are 8 and 4 before
admission, 16 at each phase after.

At P, openings \((0,0,0)\) and \((0,0,1)\) shared a label but now give
`[0,0]` and `[0,2]` on B then A. At Q, \((0,0,0)\) and \((0,1,0)\)
likewise split on A. No function of the old labels alone can recover
the new ones. These are permission changes, not arithmetic refusals:
every permitted update is total. The graph phase is known separately.
Pairwise distinguishing continuations need not be one legal diagnostic
policy: if two first choices leave a branching phase permanently and
read different coordinates, each pair may be separable even though one
run can read only one coordinate. The payload bound prices neither
that acquisition nor the cost of executing a command.

The [replay](../../../src/polynomial/legal_record_tests.rs) refines literal
transition tables on all 64 openings per phase and compares the resulting
partitions and labelled transitions with row closure and packed updates.
Run `cargo test --locked --offline -p morph --lib legal_record`. For
stamped repair requests and actual bytes, see the
[warm-checkpoint example](../../examples/session.md#can-a-warm-checkpoint-accept-a-newly-legal-command).

### Can feedback shorten exact recovery?

**For a linear target on an affine set of openings, even the cheapest
realized branch works as a fixed word.** This is recovery of a fact
about the opening, not a requirement to put the live clock back.

Take openings \(a+H\) for a subgroup \(H\) of a finite module. Commands
have total affine updates and truthful affine reads. The known phase
determines legality and advances with the command. Charge the actual
ordered word, including any required return to a named phase; its price
cannot depend on the hidden state or replies. The public transcript
includes the commands and their replies.

For a legal word \(w\), stack the linear parts of its successive reads
pulled back to the opening into \(R_w\). Put \(K_w=H\cap\ker R_w\).
The word recovers \(Tx\) exactly while leaving at least \(s\) possible
openings per transcript if and only if

\[
K_w\subseteq\ker T,\qquad |K_w|\ge s.
\]

Indeed the openings giving the same replies as \(x\) are exactly
\(x+K_w\). This remains the **entire** set reaching a realized feedback
leaf with word \(w\): matching each reply forces the next choice and
the same stop. Thus success at that leaf forces both conditions.
Now run \(w\) regardless of replies. Every nonempty reply class is a
translate of the same kernel, so any representative gives the right
answer and every class meets the floor. Earlier prefixes can only have
more possibilities. The terminal phase admits the same phase-only
continuations. Conversely a fixed word is a feedback policy, so the
optimal worst prices agree. Rows from different branches cannot be
pooled: on binary triples, permanently choosing one coordinate to read
can distinguish any given pair but never recovers the triple.

Two changes separate the claims:

- Restrict the triples to `000,010,100,101`. Read the first bit, then
  the second on zero or the third on one. Two reads suffice and one
  cannot give four answers. Each coordinate is the sole difference of
  some pair, so a preset needs three. This set is not affine: it
  contains zero but not `010` plus `100`.
- On the modulo-four clock above, take known \(x=1\), start and finish
  at Q and ask for both opening parities. The A increments read
  \(2y\) and \(2(y+z)\) on `ABAB`. Each answer class has four openings.
  The two As must see different B-count parities; one B must separate
  them and another must return to Q. At prices two for A and one for B,
  six slots suffice and five do not. A floor of
  five is impossible even from the target alone. `ABAB` restores
  \((1,0,0)\), but sends \((1,0,1)\) to \((3,2,1)\): the next B reads
  three instead of one. A branch that restores its own openings need
  not restore others. This is why [feedback can save a tick on raw
  return](#when-does-feedback-shorten-a-restoring-diagnosis).

The [replay](../../../src/polynomial/affine_feedback_tests.rs) compares
literal traces, kernel sizes and legal feedback trees:
`cargo test --locked --offline -p morph --lib affine_feedback`.

### When do changing probe rights make nonlinear checkpoints smaller?

**Two labels suffice, but affine cells need four**, even if they are not
parallel. Take all 16 binary openings \((x,y,z,w)\) with uniform prior.
Seal a label before a mandatory public read of \(x\). Either \(y\) or
\(z\) can then be requested, once, regardless of the value of \(x\).
All requests, reads and answers are public. Every possible public prefix
must retain at least two openings. Only the probe permission changes:

| Public \(x\) | Probe for request \(y\) | Probe for request \(z\) |
|---|---|---|
| 0 | \(y\) | None |
| 1 | \(z\) | \(y\) |

Store \(b=z+xy\) over \(\mathbb F_2\). On \(x=0\), read \(y\) or return
\(b\). On \(x=1\), read the other coordinate and add \(b\) to the reply.
The label and policy ignore \(w\), so every public prefix retains both
\(w\) values. One label alone fails: on \(x=0\), \(z\) varies and has no
permitted probe.

If an affine cell meets both \(x\) branches, its two slices are translates of
the same direction space. The \(x=0\) slice must fix \(z\), hence so must the
\(x=1\) slice. The \(z\) probe cannot then distinguish two \(y\) values on
\(x=1\), so both slices fix \(y\) as well. Each slice has at most two
openings. A cell entirely in \(x=0\) must fix \(z\), so it has at most four;
one entirely in \(x=1\) cannot contain all eight openings, since \(z\)
does not determine \(y\) there. Its affine size is thus at most four too.
Dividing 16 by four gives the lower bound for any affine partition.
Publishing \((y,z)\) attains four labels without reading either bit again.

Grant just the missing \(z\) probe on \(x=0\) and the common affine label
\(y+z\) suffices: read the requested bit on \(x=0\), or read the other bit
and add the label on \(x=1\). One label still fails because the other bit
alone cannot answer on \(x=1\). The two surviving openings differ only in
\(w\); this does not protect the unrequested coordinate. With those
permissions replaced by both native probes (one for each target), no
checkpoint is needed and every one-request final trace retains four
openings. Under the original nonlinear policy on \(x=0\), asking \(z\)
alone leaves four openings but then asking \(y\) shrinks that same trace to
two. On \(x=1\) the first read already makes both payload bits known.
The floor counts the whole transcript, not how many openings a second
request would retain if run alone.

The [literal replay](../../../src/polynomial/branch_probe_record_tests.rs)
tries the permitted reads and constant answers for every affine cell
and follows both winning policies through their public prefixes:
`cargo test --locked --offline -p morph --lib parity_record_branch_probes`.

### How much can one late parity read replace?

**Even a nonlinear checkpoint needs \(d-r\) bits** on the full
\(\mathbb F_2^d\) cube. The sender writes a deterministic label before
the request and surviving probe menu are named. The receiver has the
label, the public request and menu, and at most one truthful read of a
permitted linear bit. There is no privacy constraint or private side
information. Here \(r\) is the largest dimension of a subspace \(H\)
such that, for each permitted request row \(t\) and menu, \(t|_H\)
is zero or equals \(p|_H\) for some surviving probe row \(p\).

For any nonempty label cell \(S\), let \(H=\operatorname{span}(S-S)\).
On that label the decoder can return a constant, or read a fixed
probe \(p\) and apply a Boolean function of its reply. The only
nonconstant functions of one bit are identity and negation. Therefore
\(t\), or \(t-p\) in the probe case, is constant on \(S\), hence
vanishes on \(H\). This applies to every permitted request and menu,
so \(S\) lies in a translate of an admissible \(H\) and contains at
most \(2^r\) points. There must be at least \(2^{d-r}\) labels even
for arbitrary partitions. Conversely, label by coset of any maximizing
\(H\). From a known coset representative \(a\), return \(t(a)\) in
the zero case, or \(p(x)+(t-p)(a)\) after the chosen read. Thus this
many labels suffice.

**All parities and up to \(f\) announced coordinate outages:** it is
possible to leave \(r\) dimensions unrecorded exactly when
\(d\ge(f+1)(2^r-1)\). Every linear functional on \(H\) extends to a
request row on the cube. Consequently each of the \(2^r-1\) nonzero
functionals must be the restriction of at least \(f+1\) coordinates:
otherwise those coordinates may all be lost. Conversely, embed
\(\mathbb F_2^r\) in the opening cube by assigning \(f+1\) coordinates
to each nonzero functional, with leftover coordinates set to zero
on \(H\). The functionals separate its points and at least one copy
of each survives. For \(r=0\) no probes are needed; if the menu can
disappear altogether, all \(d\) bits must be retained. If one of two
coordinates can fail *after* the receiver selects its only read,
the missing reply can occur on the whole label cell. For all requests
that forces two stored bits, versus one with an announced outage.

On the modulo-four clock at Q, retain \(x\) and the sealed opening
parity \(y+z\bmod 2\). The reply to a later A needs this parity after
an odd number of Bs, or \(y\bmod 2\) after an even number. For the latter
one authorized same-opening view of either \(y\) or \(z\) suffices.
If neither is available, openings \((1,0,0)\), \((1,1,1)\) still
share that checkpoint and both replies on `BB`; the now-legal A reads
1 versus 3. The missing result is the next command, not a difference
in that observed prefix. A separately authorized sealed bit is one
read and makes no state change. A live A observes the current parity
by executing the command; it cannot be counted as a free preview.
An authorized `AABB` from Q recovers that current parity and restores
the expanded continuation record in four live ticks, not necessarily
the raw state. These costs do not grant diagnostic permission.

The one-read proof cannot be applied to two reads: on the cell
\(c=ab\) over three binary coordinates, reading \(a,b\) and taking
AND answers \(c\), but even both reads fail on the whole affine hull,
\(\mathbb F_2^3\). This is a failure of the cell argument, not an
alphabet gap. The [replay](../../../src/polynomial/parity_record_tests.rs)
checks arbitrary partitions and literal Boolean read policies on small
cubes, then uses the clock's actual modulo-four transitions.
Run `cargo test --locked --offline -p morph --lib parity_record`.

### How much must a checkpoint keep when a selector changes the request?

**Store what the selected branch can ask for, not everything any branch
could ask for.** An opening consists of a binary selector \(s\) and an
independent uniform payload \(v\in\mathbb F_2^d\), with all pairs possible.
The sender knows both when it writes the public checkpoint label.
The receiver reads \(s\) publicly before the request; it has no useful
read afterward. Count the selector observation separately. Requests
are chosen from the visible menu, not as private signals about \(v\).

Let \(U_s\) be the span of the request rows at \(s\). Within a fixed
selector each label must fix every row in \(U_s\), since the receiver
must be ready for any one of them. There are \(2^{\dim U_s}\) distinct
vectors of answers. Encoding the evaluations of a branch basis, padded
to the largest width, attains \(\max_s\dim U_s\) bits and leaves
\(2^{d-\dim U_s}\) possible payloads after selector and answer. A single
affine map on \((s,v)\) instead has the **same** payload row span at every
selector. It needs \(\dim(\sum_s U_s)\) bits: the kernel must annihilate
each branch's request rows, and evaluating a basis of their sum suffices.

**Three exact alphabet sizes.** For \(n=2^a\) selectors and \(n\)
independent \(w\)-bit blocks (\(w\ge1\)), permit the selected block alone.
Arbitrary label cells need \(2^w\) labels; one affine map needs \(2^{nw}\).
Between them, partitions into possibly nonparallel **affine cells** need
exactly \(n2^w\). If a cell meets \(p\) selectors, the directions of all
its fixed-selector slices are the same. They must keep each of the \(p\)
selected blocks constant, so the cell has at most \(p\,2^{w(n-p)}\)
points, no more than \(2^{w(n-1)}\) since \(p\le 2^{p-1}\). Divide the
full opening count by that bound. Publishing the selector and selected
block together attains it with affine cells. Both this partition and
the selected-block-only code keep \(2^{w(n-1)}\) openings after the
selector and exact answer. A single affine map that succeeds leaves one.

**Eight-opening control.** Read \(x\), then answer \(y\) if \(x=0\)
or \(z\) if \(x=1\). Storing only the selected bit retains two
openings per transcript; four affine lines do too. If \(x=1\) instead
permits a late \(y+z\) probe, a single affine label \(y\) suffices for
exactness. It cannot preserve two openings: at \(x=0\) the one-bit
affine label must determine \(y\), so on \(x=1\) that label and the
answer \(z\) fix both bits even if the probe reply is private. If both
requests become legal at either \(x\) and no late probes are allowed,
every label must fix both \(y,z\) within each selector. The failure is
loss of the **request restriction**, not a change to the probe menu.

The [literal partition and read-policy replay](../../../src/polynomial/parity_record_tests.rs)
checks the three alphabet sizes and which transcripts retain two openings:
`cargo test --locked --offline -p morph --lib parity_record_selector`.

### Which commands can run on a partial repair?

**At Q, an opening \(x\) and one sealed parity bit for \(y\) can
execute every B and any A preceded by an even number of committed Bs.**
After \(b\) Bs the current \(y\) has parity \(y_0+bz\bmod 2\).
B reports \(x\) without depending on that parity. A adds twice the
current parity to \(x\); at odd \(b\), the two still-compatible \(z\)
parities give replies two apart. A successful reply has not narrowed
that pair, and refusing an A neither advances the clock nor reads out
the missing bit. This gives the longest safe prefix of a fixed command
tape under the expanded menu, not permission to skip, reorder or probe.
Here commands have no hidden effects beyond the specified update and read.

`A` and `BBA` complete with the partial record. `BA` stops after B
unless the opening \(z\) parity is also available. Compare the three
policies with both parity fields ready by the shared cutoff: one charge
per completed tick, five per unanswered command, and opening \(y,z\)
field fees of one and two. `BBA` bills \(7,4,6\) for no, partial and full
repair; the last two give the same trace. `BA` bills \(6,7,5\); `BB`
bills \(2,3,5\). The sender's fields are evidence bits, not wire lengths.
Requested fields are charged even when missing or late; waiting can
also leave no time for the final command.

The [replay](../../../src/polynomial/partial_repair_tests.rs) checks all
words through length seven against literal modulo-four openings and
executes the paid controls. Run
`cargo test --locked --offline -p morph --lib clock_partial_repair`.

### Can live diagnosis put the clock back?

**Six fixed ticks recover and restore the current continuation record;
eight recover it and restore the raw state.** Start at Q with only the
old \(x\) label, permission to use the expanded A/B menu, and no retained
parity report. `AAB AAB` and `AAB AABBB` (spaces are not commands) both
finish at Q. The first A of each pair reports \(x+2y\) and \(x+2(y+z)\)
respectively, modulo four. Their differences from the opening \(x\)
give both missing parities. Each AA pair restores \(x\).

For a fixed word, let \(b\) count the preceding Bs at an A. The increment
read at that A is \(2(y+bz)\); B itself repeats the current \(x\).
Both even and odd \(b\) must occur to distinguish the parities. Write
\(a_e,a_o\) for the counts of those As. Universal restoration of \(x\)
requires \(a_o\) and \(a_e+a_o\) even, so each kind must occur at least
twice. With \(k\) total Bs, the final \(y\) is \(y+kz\). Restoring its
parity needs \(k\) positive and even; restoring raw \(y\) needs a
positive multiple of four. At least four As and two or four Bs are
therefore necessary, respectively. The words meet those bounds and
finish with B.

With odd \(z\), the six-tick run leaves \(y\) shifted by two: the next A
or B gives the same read and successor label, but a later admitted
direct read of \(y\) distinguishes it. The eight-tick run leaves even
that read unchanged. Both runs still execute and settle every command
and receipt; matching an endpoint does not undo external effects. In
the comparison, a separately authorized same-opening seal ready by the
deadline costs two fixture units, versus one per live tick. It is
cheaper when available and does not move the clock. If the full chosen
tape cannot run legally by the deadline, hold rather than execute a
non-restoring prefix. The seal is old evidence, not a fresh probe.

The [replay](../../../src/polynomial/diagnostic_return_tests.rs) compares
every fixed word through length eight against literal ticks on all 64
openings and checks the next commands, direct read and receipt charges.
Run `cargo test --locked --offline -p morph --lib clock_diagnostic_return`.

### When does one false reply make feedback cheaper?

**For $d\ge1$ independent bits and one possible false reply, a fixed
word needs $3d$ native reads; feedback needs $2d+1$ in the worst case.**
Each command reads one chosen coordinate without moving the opening.
Repeats are legal and the false reply can occur anywhere. These counts
do not include decision turnaround.

With at most two preset visits to a coordinate, the two openings
differing only there can produce the same reports: split the
disagreements between their lie allowances. Three visits per bit
suffice by majority. With feedback, read each bit twice. Agreement
settles it; at the first mismatch read once more to resolve the bit.
The lie has now been spent, so read the remaining bits just once. A
lie in the first pair costs $d+2$ reads; a lie on the last necessary
second visit costs $2d+1$. No lie uses $2d$.

For the adaptive lower bound, follow an honest transcript. Every
coordinate needs two visits before it can end: a different bit could
have matched a lone report by lying. Just before the last coordinate
gets its second visit, at least $2d-1$ reads are already spent.
Disagree on that visit. Either bit remains possible, and honest
reports on other coordinates cannot break this tie. One more visit
is necessary. The bound includes $d=1$, where feedback ties.

The same argument for $t$ possible false replies gives
$(2t+1)d$ preset and $(t+1)d+t$ adaptive. With residual allowance $r$,
read the next coordinate until one bit has $r+1$ votes. Its minority
count is exactly the number of lies those reads used. Subtract it
before the next bit: each coordinate costs its majority quota plus
its minority, with total minority at most $t$. For the lower bound,
on an honest path wait until just before the last coordinate reaches
$t+1$ visits. Give the opposite bit on its next $t$ visits and honest
reports elsewhere. Both values still fit, so that coordinate needs
another visit. Fixed visits fewer than $2t+1$ still allow a common
word by dividing its disagreements.

A noisy transcript is not necessarily one coset of a common
observation kernel. Two equal native replies settle a bit with one
lie allowed, but a different transcript on that same word (`01`)
leaves both bit values. A word from a successful adaptive leaf
therefore need not succeed on every opening and fault placement.
If there are $s$ additional independent bits that are never read,
each exact terminal transcript still admits exactly $2^s$ distinct
openings. This counts openings, not possible false-reply schedules,
and says nothing about their posterior probabilities.

With four target bits the latest lie needs nine reads. If a decision
slot follows each two-reply comparison while the lie is still
unspent, the same contingent word takes thirteen elapsed slots.
The preset finishes in twelve and meets a common cutoff of twelve;
the last corrective reply on the contingent word misses it. These
are declared slot prices, not measured delivery times.

**One shared turnaround attains the optimal read count for every
$t$.** Send $t+1$ reads per coordinate in one fixed batch. Take
majorities, breaking ties either way. Let $m_i$ count minority votes
and $M=\sum_i m_i\le t$. Reversing bit $i$ costs
$M+t+1-2m_i$ disagreements. Thus only a bit with $2m_i>M$ can still
vary: changing any other bits as well never reduces that cost. There
is at most one such bit.

If it exists, the other coordinates have spent exactly $M-m_i$ lies.
Request $t-2(M-m_i)$ further reads of bit $i$ in one batch. Including
the first votes, that gives $2(t-M+m_i)+1$ votes there, enough for a
strict majority. No follow-up is needed otherwise. This uses at most
$(t+1)d+t$ reads, matching the lower bound.

If a batch must finish before spending $w$ idle slots to issue the next
batch, the optimal worst elapsed time is

$$\min\{(2t+1)d,\ (t+1)d+t+w\}.$$

Charge one slot per reply, no wait for final decoding and no overlap.
A first batch shorter than the preset bound needs a second on some
path. The longest read path then also uses a second batch, so it pays
at least one wait on top of the adaptive lower bound. Batching beats
the preset exactly for $w<t(d-1)$. With four bits, one lie and one
wait slot, it finishes in ten even on the late mismatch. Serial
confirmation wins on a first-pair mismatch in seven; the preset wins
against both worst cases at four wait slots.

The [replay](../../../src/polynomial/noisy_coordinate_tests.rs)
searches literal one-lie words and adaptive subtrees on small cubes,
counts distinct openings with spare coordinates, and enumerates
fault patterns through $t=3$ for the batched reader.
Run `cargo test --locked --offline -p morph --lib noisy_coordinate`.

### Can a pending reply redirect the last read?

**With one possible lie, reserve just the final issue slot.** Allow
one native read or idle per slot. A read issued in slot $s$ arrives
at the end of $s+w$, usable from $s+w+1$. Unlike a batch barrier,
this permits more issues while waiting. For $d\ge1$ the optimal
worst last issue slot is

$$
T=\min\left\{3d,\ \min_{1\le r\le d}\max(3d-r,\ 2r+w+1)\right\}.
$$

The answer is due by $T+w$: charge the final drain once, including
for preset schedules. Equivalently, at an answer deadline $D$ ignore
issues after $D-w$ since their results cannot help.

Follow an honest transcript. Each bit needs at least two visits or
its opposite could match by lying once. If exactly $r$ bits get two,
there are at least $3d-r$ reads. When $r>0$, the last second visit
among these bits occurs no earlier than slot $2r$. Flip that reply.
Until it arrives, every issue stays unchanged, even in an adaptive
schedule with idles. Both values fit the split pair and can match
every other bit honestly. A third visit must still be possible,
giving the second lower bound.

For $r=0$ use triples throughout. Otherwise issue the $r$ pairs
first. Issue triples for the rest except that the very last triple
lacks its third visit. At the proposed last slot all pairs are in.
If one split, redirect the slot there: the lie is spent, so the
truncated triple is already truthful. Otherwise complete the triple.
When $r=d$ there is no triple; use the extra slot only for a split.
Idle before the reserved slot if needed.

For three bits and lag two, two pairs and a truncated triple need
seven issues including the reserved slot. Decode by nine, against
eleven for either nine preset issues or six issues followed by a
two-slot barrier and a correction. At lag **six** the preset is
optimal: even one pair requires slot nine. With no lag the bound
returns $2d+1$.

**Keep the pending reads in order.** For two bits with lag two,
suppose three issues have returned just $A=0$, leaving two issue
slots. With $A,B$ pending, issue $B$ and then either $A$ on a split
or $B$ on agreement. With $B,A$ pending, the final choice sees only
one vote per bit. Either first $B$ value admits a clean opening.
Each bit still needs three visits in total: if a bit ends with only
two, split those votes and let the two openings spend their lies
on opposite visits. Five slots cannot supply six.

For any fault allowance, keep each opening's remaining lies (or mark
it impossible) and a queue of the last $w$ commands, including idle
slots. Choose the next issue **before** branching on the report due
that slot. Append the command and remove the oldest; for each possible
reply subtract one from every disagreeing opening, dropping those
below zero. Drain with idles after the issue limit. An empty branch
is irrelevant; every nonempty branch must finish with one opening.
This recursion is exact by backward induction: the queue fixes the
next observation, and an adaptive liar can realize every surviving
history by assigning its disagreements to the corresponding reads.
During issue slots an extra read can always replace an idle if the
reader ignores it; this uses unrestricted reads and no separate fee.

**A split need not exhaust the faults.** Two bits, three lies and
lag four require twelve issue slots. Send four $A$, then five $B$.
If the four $A$ reports disagree, spend the last three issues on $A$:
seven votes settle it and at most two lies remain on $B$. Otherwise
$A$ is settled and eight $B$ visits suffice.

To rule out eleven, only the first six slots can affect routing.
Fix their reports. Two openings differing in one bit can still tie
if the number of outstanding visits to it is at most the sum of
their remaining allowances: split the disagreements between them.
These outstanding visits include reads in flight; no later report
can change their number. On an honest run some bit $B$ has at most
three visits in the first six. Its opposite still fits, so it needs
seven visits overall. This leaves just four for $A$, necessarily all
in the first six by the same argument. Now invert the fourth $A$
reply. It arrives too late to change the first six issues. The two
$A$ values retain two and zero lies, forcing three more $A$ visits.
The $B$ alternatives with majority $A$ have spent one lie in common,
so $B$ still needs five visits overall. That requires twelve, even
allowing different later orders on this branch.

The [pending-reply game](../../../src/polynomial/pipelined_coordinate_tests.rs)
checks both sides of the deadline, reverses the queue and replays
the twelve issues under every allowed flip pattern:
`cargo test --locked --offline -p morph --lib noisy_coordinate`.

### When does feedback shorten a restoring diagnosis?

**Feedback cuts the worst raw restore from eight ticks to seven,
but does not cut the six-tick worst continuation-record restore.**
Use the same expanded A/B menu and opening \(x\). Starting at Q, issue
one A to learn \(p=y\bmod 2\); if it moved \(x\), issue A again to
restore \(x\). Issue B, then A to learn \(q=(y+z)\bmod 2\); again repeat
A only if it moved \(x\). A final B returns to Q. The missing \(z\)
parity is \(p\mathbin{\mathrm{xor}}q\). For raw return, when \(z\) is
odd, issue two further Bs. No choice needs an unsettled reply.

Two openings with the same observed \(x\) and odd \(y\), one even and one
odd in \(z\), rule out five ticks for the record. On the odd-\(z\) branch,
restoring \(y\) parity requires a positive even number of Bs. With only
five ticks there must be exactly two Bs, the last tick must be B to finish
at Q, and both kinds of A (before and after the first B) must be observed.
Only the first kind moves \(x\); it must occur at least twice to restore
\(x\). Those two As must also be issued on the even-\(z\) branch because no
odd-position A has distinguished them yet. There the first odd-position A
also moves \(x\); the third A cannot finish the restore without a fourth
and a final B. For raw return the odd-\(z\) branch requires at least four
Bs. It needs two As of its moving kind and one of the other kind to learn
both parities, so six ticks cannot suffice.

Each live tick emits one receipt. In order \((y\bmod 2,z\bmod 2)=
(0,0),(0,1),(1,0),(1,1)\), feedback delivers respectively **4, 5, 6, 5**
ticks for the record and **4, 7, 6, 7** for raw return. With seven unit
slots, both feedback policies can commit, but the raw preset must hold.
Charging one slot at each of the two feedback decisions changes the
worst elapsed times to eight and nine; the preset then meets an earlier
deadline at either quality. At eight elapsed slots this feedback policy
cannot guarantee raw restoration and holds before issuing. A separately
authorized, matched opening seal can supply both parities without moving
the clock; an attempted read costs two units, and late or mismatched advice
does not certify the opening. With neither available advice nor time to
finish legally, hold before the first tick.

Record return on odd \(z\) still permits a raw shift in \(y\), visible if
a subsequent menu admits a direct \(y\) read. The
[replay](../../../src/polynomial/adaptive_diagnostic_tests.rs) checks all
64 openings. For each budget it tests whether **some** command has a
winning continuation for **every** possible reply. A separate literal
evaluation advances the original/live pairs without using the parity
update or the lower-bound argument. Run
`cargo test --locked --offline -p morph --lib clock_adaptive_diagnostic`.

[All recurrence and plastic-number proofs](../algebra.md).
