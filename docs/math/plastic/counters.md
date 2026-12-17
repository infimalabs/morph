# Reading a wrapping plastic counter

A counter reports residues, not an absolute time. Choose the question your readings support: [relative gain and lag](#reading-gain-and-lag-on-a-wrapping-clock), [resume a faster forecast](#what-if-the-logger-threw-the-detail-away), [an integral split](#two-readings-tell-whether-the-split-needs-fractions), [which factor vanishes modulo 23](#which-factor-did-the-counts-see), or [how long the counter takes to repeat](#how-long-a-wrapping-counter-takes-to-repeat).

From the checkout, use `cargo test --features experimental --lib frame::wrapped` for byte gain and lag, `cargo test --features experimental --example frame_rulers -- factor_planes prime_factors trace_lattice two_endpoint` for the modulo-23 probes, and `cargo run --features experimental --example frame_rulers -- --demix` for the period table.

A wrapping counter is a finite clock, not an unbounded register. For the difference made by an instruction pointer, a zero test and checked rather than wrapping updates, see [the conditional two-counter replay](../../research/cameras/extension-boundaries.md#when-do-two-counter-changes-become-a-program).

## Reading gain and lag on a wrapping clock

Given plastic windows $s,d$ (oldest count first), can an unknown gain and lag explain $d=gT^ns$ modulo 256? **Seven bits per primitive window decide this, and fewer cannot.** The full windows also give the gain and lag when they fit. This checks a relation between receipts, not absolute age, clipping or source identity. Write [the volume](../recurrences/rulers.md#a-ruler-read-from-the-current-state) as $F(s)=\det K_s$.

**Which bases work.** Modulo two, the two odd-charge cubic orientations reduce to $t^3+t+1$ or $t^3+t^2+1$. Neither has a binary root, so each is irreducible. For any nonzero binary base, a dependence among $s,Ts,T^2s$ would annihilate $s$ by a polynomial of degree at most two, coprime to the clock law and therefore invertible. Thus **all seven** nonzero parity triples give odd $F$, hence a basis at every binary word width. The five even-charge clocks reduce to a cyclic permutation: only the **three** one-hot parity triples work (weight two stays in the even-parity plane; `111` is fixed). For an odd-charge clock and nonzero integer $s$, stripping a common $2^k$ scales the determinant by $2^{3k}$ and leaves it odd. In particular the three coefficients in $d=K_s w$ are each known modulo $2^{b-k}$ from $b$-bit words iff all entries of $d$ are divisible by $2^k$ ($k<b$); do not divide a rounded or saturated capture.

**Remove common twos.** Let $k,j$ count trailing zero bits common to the base and capture respectively, counting a zero triple as $b$ at width $b$. Reject $j<k$. A zero capture allows every lag and requires gain zero modulo $2^{b-k}$. Otherwise divide by $2^k,2^j$ respectively to get primitive $s',d'$ at width $h=b-j$. Read $(a,b,c)$ as $a+c\rho+b\rho^2$: a tick multiplies by $\rho$. Thus $s'$ is a unit. The reader multiplies by its adjugate, leaving its odd norm $-F(s')$ to divide out at the end.

**One more direction than gain and lag.** Every quotient has exactly one expression

$$d'/s'=u\rho^n E^m,\qquad E=81(1+2\rho^2),$$

with $u$ odd modulo $2^h$, $n$ modulo $7\cdot2^{h-1}$ and $m$ modulo $2^{h-1}$. Modulo two, $\rho$ runs through the seven nonzero residues. Divide out that phase. At each further bit, the three possible corrections toggle independent directions:

| Bit (low bit is 0) | Odd gain | Add the old period to the lag | Next bit of $m$ |
|---|---|---|---|
| 1 | $1$ | $\rho+\rho^2$ | $\rho^2$ |
| 2 onwards | $1$ | $\rho^2$ | $\rho$ |

Indeed $\rho^7=1+2(\rho+\rho^2)$ and $81\equiv1\bmod4$. Squaring $1+2B$ gives $1+4(B+B^2)$; squaring $1+2^iD$ for $i\ge2$ preserves the direction $D\bmod2$ one bit higher. The inverse toggles the same direction. This proves existence, uniqueness and the stated periods by induction. For a pure clock fit ($m=0$), the $\rho^2$ bit alone selects whether to divide by the old period's power of $\rho$. Reject if the $\rho$ bit then remains set. The scalar left after all corrections gives $u$, hence $g=2^{j-k}u\bmod 2^{b-k}$.

**Other binary clocks.** For the heptagon, reduce $t^7$ using $t^3=-t^2+2t+1$: it is $9+14t-14t^2=1+2B$. Here $B\bmod2=t+t^2$ is neither zero nor one in the field of eight, so $B+B^2=B(1+B)$ is nonzero. The first squaring therefore gains exactly one bit, and the same induction gives order $7\cdot2^{h-1}$. Reversed plastic has plastic's order because its step is the inverse. For golden, $t^2=t+1$ gives $t^3=1+2t$; its reduction has order three in the field of four, and $t+t^2=1\bmod2$. The same lift gives $3\cdot2^{h-1}$. These are orders of the step, not periods of arbitrary even states.

**A motion the volume misses.** On bytes $N(E)=81^3\cdot17\equiv1\bmod256$: choose 81 as the unique inverse cube root of $N(1+2\rho^2)=17$ among odd bytes. So the volume ratio gives $u^3$, regardless of $m$. Even the [sum reading](#can-i-tell-which-way-i-went-if-my-ruler-moved-too) is blind: $J(E)=0$ since $z(E)=2\rho+\rho^2\bmod4$ and $z(E)-z(E)^2=\rho\bmod4$. Odd scalars also read zero, so $J$ reads exactly $-n\bmod4$ for a primitive byte mark. Yet $E^{64}=1+128\rho\bmod256$ fails the clock test on the **last** bit.

**Repair with yes/no fits.** For primitive windows, label each by its $m$ relative to $(1,0,0)$. Labels add on products. Two windows fit iff their labels agree, so all $2^{h-1}$ labels are necessary: merging two misclassifies a comparison with one of them. Exactly one in $2^{h-1}$ primitive targets fits a fixed base. To undo a relative drift, test the fit at widths $2,\ldots,h$ in order. On refusal at width $i+1$, multiply the capture by $E^{2^{i-1}}$; this fixes that bit without changing earlier ones. The $h-1$ answers identify the correction, optimal for binary replies. This recovers a mathematical factor, not the cause of the mismatch. Replay `seven_fit_bits_repair_drift_invisible_to_volume_and_sum_phase` for all 128 byte classes.

**One false fit costs five extra comparisons.** On a fixed pair of primitive byte windows, seven honest answers suffice; with one possible lie, **12 adaptive fits are optimal, against 255 fixed fits**. The receiver sees only yes or no, not the windows or the gain and lag. It may repeat any question. Testing $E^r s$ against $d$ at width $k+1$ asks exactly whether $m\equiv r\bmod 2^k$: one prefix, low bits first. This restriction matters in [Ulam’s game](https://en.wikipedia.org/wiki/Ulam%27s_game).

1. Extend the guess one bit at a time: test a zero next bit, set it on refusal. After four bits test the whole guessed prefix. Do the same for the last three bits, checking the full seven. A pass certifies the block: a wrong bit cannot be repaired by later bits, and hiding it would take a second lie.
2. On a failed check the lie is spent, even if the check lied. Restart from the last certified prefix and read all remaining bits once. That costs $5+7$ or $9+3$ calls; without a lie stop at nine. The same replay tries every possible lie, including both checks. Without checks, a false final yes makes 64 look like zero.

**Why not eleven?** With $d$ bits left and $d+r$ calls, at most $r(r-1)/2$ bits can be protected. For $r=0$ even one bit cannot be protected: there are only enough transcripts for the honest cases. Otherwise start with a whole subtree of $2^d$ candidates. Whenever a question splits the current subtree, answer no and keep the entire child opposite the queried prefix. These questions are disjoint. After $r$ such splits all $2^d$ original candidates would still be possible (each needs at most one lie), but just $d$ calls would remain. That leaves no room for a future lie on even one still-honest candidate.

So after $j<r$ splits a question must be constant on the retained subtree, unless $j=d$ already. Answer it truthfully there. The retained subtree still has $d-j$ bits and a lie available, with only $r-1$ spare calls. Induction gives the bound by summing $r-1,r-2,\ldots,1$. Checking blocks of those sizes attains it: failure at block $i$ wastes $i$ checks and at most $r-i$ bits. Four spare calls cover only six bits.

**Why 255 fixed?** Weight each tree edge by the number of tests of its child prefix. Two leaves’ answers differ by their path weight, which must be at least three to correct one lie. Collapse two sibling leaves, retaining the smaller of their edge weights on their parent’s incoming edge as an addition to its old weight. Distances to other leaves retain the smaller distance; each collapse saves at least two tests. The last two leaves need three, hence $126\cdot2+3$. Test every singleton and the zero child of every internal node: two singletons and the first divergence always separate a pair three times.

With **unrestricted** yes/no questions eleven suffice. Ten cannot: $128(10+1)>2^{10}$ transcripts counting no lie and every possible lie position. For eleven, assign distinct nonzero four-bit labels to the questions, including the four single-bit labels. Ask for the seven data bits and four parity bits chosen so the labels of the yes answers XOR to zero. The observed XOR now names the one bad reply or says none. A clock fit cannot in general ask for such a parity.

**Signed control.** From $(6,0,4)$, one tick back gives $(-2,6,0)$. Multiplication by six produces bytes $(244,36,0)$. The full answer is gain $6\bmod128$, lag $223\bmod224$, independently: a gain of 134 fits too. At full primitive byte precision the period is 896, not the quartet's 10,752. With base $(1,0,0)$, capture $(1,2,0)$ already fails modulo four: returning to the same binary state requires lag 0 or 7 modulo 14, which gives $(1,0,0)$ or $(1,2,2)$ up to odd gain. A direct timestamp and a calibrated gain need none of this inversion if the instrument already reports both. [Allocation-free reader and finite-word checks](../../../src/experimental/frame/wrapped.rs).

**If the receive-side zero is unknown.** Suppose the reference triple is known and the received counts are $y_i=x_i+a$ for $x$ a scaled, shifted plastic history. One more acquisition fixes the byte offset: $a=y_0+y_1-y_3\bmod256$. Subtract it from the first three counts and apply the same reader. This is sufficient as well as necessary: if the centered triple fits, its predicted fourth count equals $y_3-a$ by construction. Three cannot always suffice, even without wrapping: from reference $(1,0,0)$, the original history begins $(1,0,0,1,0)$, while **one minus the history four ticks later** begins $(1,0,0,0,-1)$. Offset, gain and lag all differ but the first three observations agree.

The fourth count fits the zero; it does not independently verify it. Corrupting just that fourth `1` to `0` in the first history makes the four-word fit select the second history. The acquired fifth `0` rejects its prediction `255`: it must satisfy $y_4=y_2+y_3-y_0\bmod256$. This check misses precisely errors with $e_4=e_2+e_3-e_0$, including any error confined to the second count. For a general named law the same [offset residual](../sensing/fits.md#trace-plane-and-an-unknown-zero) is $L(1)a$: coefficient $-q$ forward, $q$ reciprocal. Odd charge fixes all eight bits; charge $\pm2$ fixes at most seven from this residual, and unity removes the offset entirely from the check. No fifth count or zero correction authenticates the instrument.

## Can I tell which way I went if my ruler moved too?

If you issue the grants, keep the kernel's [credit](../../../src/lib.rs) to resume. If you choose the steps of a counter, count them directly. The experimental reader below is for a different job: you see two counters, neither of which tells you what it did. You choose when to look. The question behind the experiment is whether the same rule can advance both the counter and the ruler you read it against.

Take a mark $x$ and its neighbour $rx$. Replace $x$ by their sum or the larger minus the smaller. Ask the same of a second mark. **On plastic, two bits per mark tell how many more sums one took than the other, modulo four.** Neither needs to know the other's starting point or how long it ran. On golden even the parity of that count can disappear.

What supplies the next neighbour? Keep two consecutive powers for golden, three for plastic. In either window append the sum of the first two, then combine each adjacent pair with the same choice of sign. The result is a window of the same kind, ready to go again. The extra requirement is that [both choices stay on the original ruler](../../research/identities/numbers.md#the-rule-has-an-adding-half-and-a-subtracting-half). Simply reusing the last two numbers does not force that: $(2,3)\to(3,5)$ already changes their ratio.

Read [`plastic_sum_phase`](../../../src/experimental/frame/wrapped.rs) on each mark and subtract modulo four. Compare that difference before and after. One sum against one subtraction advances it by one. Swap their roles and it retreats by one. Both took the sum? The reading holds, just as if both had subtracted. Multiplying both marks by the same unit changes nothing in the comparison, even if the unit changes at every reading.

**Why four?** Each sum shifts the exponent by $n$ and each subtraction by $-\ell$, with $(n,\ell)=(3,4)$ for plastic and $(2,1)$ for golden. Append $\ell$ sums and $n$ subtractions to any history. You are back at the very same mark. Even exact endpoints cannot rule out any number of these loops. On golden one loop hides a single sum.

**How to read it.** Use coefficients in $1,\rho,\rho^2$ modulo eight. At least one must be odd: then $x$ is nonzero in the field of eight elements, so $x^7=1\bmod2$. Set

$$z(x)=(x^7-1)/2\bmod4,\qquad J(x)=[\rho^2]\left(z(x)-z(x)^2\right)\bmod4.$$

The brackets pick a coefficient. For a product the two $z$ values combine as $a+b+2ab$. Subtract its square and the cross terms cancel modulo four. Thus $J(xy)=J(x)+J(y)$. Now $z(\rho)=\rho+\rho^2$ and its square is $2+3\rho+2\rho^2$, so $J(\rho)=-1$. A step by $\rho^3$ adds one, a step by $\rho^{-4}$ adds zero. With only coefficients modulo four, taking two sums looks just like taking two differences: the exponents differ by 14.

**The reading can be another mark.** The relative step $U=(\rho+1)/(\rho-1)=\rho^7$ has $J(U)=1$ and $U^4=1\bmod8$. Replace each mark by $U^{J(x)}$ modulo eight. Read it again and get the same two bits. Multiply two such replacements and get the replacement for their product. This preserves the comparison, not the original marks.

**If you kept time.** Start at one. After $t$ steps with $p$ sums the exponent is $(n+\ell)p-\ell t$. The entire parity tape tells time modulo $n+\ell$ and nothing about the choices. With $t$ known, [the period above](#reading-gain-and-lag-on-a-wrapping-clock) gives exactly $p\bmod 2^{h-1}$ from the final $h$-bit coefficients.

One linear reading suffices. Multiply by $r^{\ell t}$ to remove the all-subtraction motion. Read the top coefficient on plastic, the sum of both coefficients on golden. The normalized mark is $(1+2B)^p$ with $1+2B=r^{n+\ell}$. If two counts first differ at bit $j$ (numbering from zero), their marks first differ at bit $j+1$, in direction $B$ for $j=0$ and $B+B^2$ thereafter by the squaring proof above. The reading is odd on both directions: on plastic they reduce to $r+r^2,r^2$, on golden to $r,1$. So lift the count one bit at a time, keeping whichever of the two candidates matches the next bit.

**If order matters.** Even with time, sum then subtract and subtract then sum have the same endpoint. Instead put $A=r-1$. At tick $t>0$ the mark is $A^t+2pA^{t-1}\bmod4$. Pick any odd coefficient of $A^{t-1}$, known from the date alone. Read just the second bit there and XOR with that bit of $A^t$. This gives the parity of $p$. Successive parities tell which step you took. One bit per step is sharp for $2^t$ possible histories. Miss one interior report and the two orders above can tie forever.

Replay `cargo test --locked --offline --features experimental --lib frame::wrapped`. The checks include all pairs of units modulo eight, both moving marks and the first count that wraps a byte.

## Can a golden gain hide a plastic sum?

**An unknown golden multiplier costs no bits of the plastic count. Forgetting which golden root you used can cost one.** Use [`mixed_sum_phase`](../../../src/experimental/frame/wrapped.rs) on the mark before and after. Subtract modulo four. For a gain made of plastic sums and differences and arbitrary golden units modulo eight, this is the number of plastic sums modulo four. The starting mark may itself be mixed.

The [six slots](../frames.md#keep-the-whole-state-two-commuting-integer-steps) represent one number $X=A+\phi B$ in the order $1,\rho,\rho^2,\phi,\phi\rho,\phi\rho^2$. To multiply two such marks keep the same two rows:

$$ (A,B)(C,D)=(AC+BD,\ AD+BC+BD). $$

The quadratic rule $\phi^2=1+\phi$ mixes the rows. The cubic rule $\rho^3=1+\rho$ reduces every row product. Modulo two, the cubic gives the eight-element field. The quadratic has no root there: a root would have order three in a group of order seven. So the six slots give a field of 64 elements modulo two. Every mark with an odd slot has $X^{63}=1\bmod2$ and is a unit modulo eight (square twice more to get one). Reject all-even marks.

Set $z=(X^{63}-1)/2\bmod4$. Read the $\rho^2$ slot of $z-z^2$, **not** the $\phi\rho^2$ slot. The same cross-term cancellation as above makes the result additive on products. Golden gains give zero because they never use $\rho$. On a plastic mark this reads $9J(X)=J(X)\bmod4$: apply the old rule to $X^9$. So for a separate product $X=gx$ of golden and plastic units the answer is $J(x)$ without finding either factor. But $1+2\phi\rho$ also reads one: its two rows have a minor of two, impossible for a separate product. A change of one is not evidence of which operation ran.

**Why not just multiply the two conjugates?** Send $\phi$ to $1-\phi$ and write the result as $\bar X$. The relative norm $X\bar X=A^2+AB-B^2$ is plastic. On $gx$ it reads $2J(x)$ since $g\bar g$ is scalar. Even the full norm cannot separate $1$ from $1+4\rho^2$ modulo eight: both square to one, but their readings are zero and two.

**What passes without an agreed root?** Compare the high bits of [`mixed_norm_phase`](../../../src/experimental/frame/wrapped.rs), which returns $J(X\bar X)$. From any starting unit, each sum adds two, each difference or golden gain adds zero. The high bit therefore reports parity by itself. One cannot recover more of the count in general. For $Y=1+4\phi\rho^2$,

$$\bar Y=(1+4\rho^2)Y=\rho^{14}Y\pmod8.$$

Two sums instead of two differences multiply by precisely this ratio. If a reader cannot tell the roots apart, the two endings agree. Conversely **every** additive extension of $J$ must give $Y$ and $\bar Y$ readings two apart.

**One bit to compare, two to compose.** If the receiver must also form the report for a product from the reports of its factors, keep both bits. Put $H=1+2\phi(\rho^2-\rho)$. Then $H^4=1$ and $H\bar H=\rho^7$ modulo eight. A root-independent report gives $H$ and $\bar H$ the same value, so $H^2$ reports like $\rho^7$, one sum instead of one difference. This must differ from the report of one. The four powers $1,H,H^2,H^3$ must therefore have four distinct reports: any earlier repeat would give period one or two. This lower bound needs arbitrary mixed inputs, not just separate products. Replay `cargo test --locked --offline --features experimental --lib frame::wrapped::tests::mixed_phase`.

## How much of the frame must survive the next exchange?

**Two bits report the change. They can cost nine bits per crossing to keep answering.** Take an invertible square matrix $A$ of any size over the same plastic coefficients modulo eight. Read $J(\det A)$. In one dimension this is the mark above. If all you will do is compose frames, add their two-bit readings. A shear is invisible. But it can change the answer to the very next question.

Start with the identity in two dimensions. Put a one in the lower left. The determinant is still one. Now put $\rho$ in the upper right. Without the first change the determinant stays one; with it the determinant is $1-\rho$, whose phase is zero too. Put **one** there instead and only the sheared frame loses its inverse. To separate them without losing either inverse, put $-\rho$ there: the sheared determinant becomes $1+\rho$, advancing by one.

**Keep only the crossings you may use.** The host picks write columns $u_j$ and read rows $v_i^T$. Solve $Ay_j=u_j$ once per write and keep the returns $B_{ij}=v_i^Ty_j$. They survive a change of coordinates: replace $(A,u,v^T)$ by $(LAR,Lu,v^TR)$ with invertible $L,R$. The same $B$ works and the two extra determinant phases cancel when comparing before and after in the same coordinates.

An exchange adds $c u_j v_i^T$ to $A$. Factor out $A$ and expand the determinant by columns. Terms using the new column twice vanish, leaving the factor $f=1+cB_{ij}$. If all three coefficients of $f$ are even, refuse the change. Otherwise add $J(f)$ to the reading and replace

$$B_{kl}\gets B_{kl}-c B_{kj} B_{il}/f.$$

Indeed $y_l-c y_j B_{il}/f$ solves the changed equation for $u_l$. [`plastic_exchange`](../../../src/experimental/frame/wrapped.rs) divides row $i$ by $f$ first, then subtracts multiples of that row. No second table is needed. Every unit has $f^{28}=1$ because $f^7$ is one modulo two and two squarings bring it to one modulo eight. The host applies the accepted edit. Negate $c$ to undo it before any intervening change. For one known edit, compute just its one return instead of keeping a table.

**Which bits can I drop?** If every future $c$ is divisible by $2^s$ for $s=2,1,0$, keep just the low $3-s$ bits of each coefficient of $B$: **3, 6 or 9 bits** per entry. This is a checkpoint size, not the byte layout of the working table. Zero-fill missing bits to resume. The factor is exact modulo eight and the updated table agrees at the retained precision, so the rule repeats even when the next choice depends on the last answer. Tighten the restriction at any time. Relax it and the missing bits may already matter.

Here is why no smaller checkpoint works in general. Every rectangular table $B$ can occur at the same determinant one: use the block frame with identity diagonal, upper right $-B$ and lower left zero. Write into the second block and read from the first. Its inverse has upper right $B$.

Suppose two tables disagree at one retained entry, $x-y=2^k w$ with $w$ nonzero modulo two and $k<3-s$. Try $c=2^{2-k}d$, lifting $d$ from the eight-element field. Avoid a zero denominator there. The two determinant factors are units and their ratio is

$$1+4w\,d/(1+cy).$$

For any $h$, $J(1+4h)$ is twice the $\rho^2$ coefficient of $h$ modulo four. As $d$ varies, $d/(1+cy)$ modulo two runs through the field except at most one value: it is either the identity or the invertible fractional map $d/(1+dy)$ away from its pole. Multiplying by $w$ permutes the field. Four values have the required coefficient odd, so some legal exchange separates the two readings by two. This prices the right to answer **any** next edit, not the cost of finding the entry by probing.

Replay `cargo test --locked --offline --features experimental --lib frame::wrapped`. The byte triples are coefficients, not successive samples. The tests compare all 512 single returns at each precision and follow a second edit through a three-axis frame, including refusal and undo.

### What if the next site has no inverse?

**Keep the last two determinants.** On a path with unit edges, append a site of diagonal $a$. Expanding along the new edge gives

$$ (D_{n-1},D_n)\longmapsto (D_n,aD_n-D_{n-1}),\qquad (D_{-1},D_0)=(0,1). $$

[`plastic_path_step`](../../../src/experimental/frame/wrapped.rs) runs this rule modulo eight. Swap the coordinates, take the same step, swap back: that removes the site. The pair generates the same ideal in both directions. This is reversible even where the [tip return](../ladder/growth.md#when-does-a-marked-hub-first-detect-the-new-tip) $x=D_{n-1}/D_n$ is undefined.

**One step, three views.** On the ratio, extension is $x\mapsto1/(a-x)$. Choose $a=\rho^4+\rho^{-4}=\rho^2+2\rho-1$ so the two fixed returns are $\rho^{\pm4}$. At the smaller one the derivative is $\rho^{-8}$, a real contraction. In a complex embedding $\rho\mapsto\beta$ it becomes $\beta^{-8}$: a [loxodromic map](../../research/phase/salem/exchange.md#two-spirals-with-separate-centres), with both stretch and turn. Indeed $|\beta|=\rho^{-1/2}$ and $\beta^8$ cannot be real: otherwise two embeddings agree on $\rho^8$, which generates the cubic field since it is not rational. A single fixed-port exchange $x\mapsto x/(1+cx)$ instead has just one fixed point for $c\ne0$.

Modulo eight the transfer has period **seven**. Its eigenvalues $\rho^{\pm4}$ have order seven by the word period above. Their difference is odd in at least one coefficient, so the two eigenvectors $(1,\rho^{\pm4})$ still form a basis. Thus $(D_6,D_7)=(0,1)$ and $D_5=-1$.

**Which site can you still reach?** At six the inverse fails. Put *any* diagonal $h$ at seven and get the very same pair $(0,1)$. No further sequence of tip extensions can distinguish those 512 choices. But change the sixth diagonal by $c$: now $D_6=-c$ and $D_7=1-ch$. The return one site back is $-h$. For $h=0$ and $h=\rho$, subtracting one at six gives phases zero and one. If you might revisit that joint with any weight, all nine bits matter by the crossing argument. If you will only extend, forget them.

## What must survive a change of sample rate?

**Keep three readings: now, next, and the one after.** A logger reading a plastic byte every seven ticks can halve its reporting rate. Both rows below then give the same three coordinates $(0,8,176)$ and the same slow reports forever. Resume at tick 14: the next fast report must be **60 or 92**. Keeping three extra bits at the split distinguishes all eight possible fast histories for this slow one.

| Tick | 0 | 7 | 14 | 21 | 28 | 35 | 42 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Fast A | 0 | 4 | 8 | 60 | 176 | 20 | 120 |
| Fast B | 0 | 36 | 8 | 92 | 176 | 52 | 120 |
| Slow | 0 | | 8 | | 176 | | 120 |

Use [`Lap::pack`](../../../src/experimental/frame/lap.rs) on the three fast readings. `split` returns a slower code and the high bits of the skipped reading. Run `advance` on the doubled clock. To resume, `join` at the **original** checkpoint and advance twice per slow step. Attaching old bits to the current time can silently select another history: A’s detail changes from 0 to 1. If an immediate switch is required, just keep advancing the fast code. Splitting saves storage only while detail can be dropped or kept elsewhere. The codes count payload bits, not the size of a Rust `u32` or the cost of remembering the law, phase and elapsed steps.

If plastic reports arrive out of order or skip dates on the same
seven-tick phase, [retain up to three dated readings](../recurrences/totals.md#when-can-i-overwrite-a-word-without-losing-a-checksum)
instead. The gaps tell how many high bits of the next word are still open.

**Why the same split works again.** Use either plastic $T(a,b,c)=(b,c,a+b)$ or heptagon (crystal) $T(a,b,c)=(b,c,a+2b-c)$ modulo $2^w$. Read the oldest coordinate $u=(1,0,0)$ every $7\cdot2^{r-1}$ ticks, $r\ge1$. The [squaring identity above](#reading-gain-and-lag-on-a-wrapping-clock) gives the sampled step $L=I+2^rD$. Modulo two, $D$ is a nonscalar in the field of eight: initially $T+T^2$, then $D+D^2$ at the first doubling (neither 0 nor 1, since there is no element of order three), then unchanged. Thus $I,D,D^2$ span the field. The rows $u,uD,uD^2$ are independent mod two, since any nonzero combination of the matrices is invertible. Their determinant is odd, so they also give coordinates modulo $2^w$.

For three sampled readings $(x_0,x_1,x_2)$ take the first value and its first and second forward differences. These rows are exactly $u,2^ruD,2^{2r}uD^2$. Removing guaranteed zero bits therefore costs
$$B(r)=w+\max(w-r,0)+\max(w-2r,0)$$
bits. Every code occurs. Any two differ within three reports. And those reports suffice forever: with $t=\operatorname{tr}L$, $s=\operatorname{tr}L^{-1}$ and $\det L=1$, Cayley–Hamilton gives $x_3=t x_2-s x_1+x_0$. Doubling replaces $(t,s)$ by $(t^2-2s,s^2-2t)$. Thus the minimum widths on bytes are **21, 18, 15, 12, 11, 10, 9, 8**, then 8 forever. They describe sampled futures, not recovery of the unsampled seed.

**Which bits to keep.** Taking even reports is a surjective group map onto the next level: every slow record comes from some seed. Each fiber has $2^{B(r)-B(r+1)}$ elements. Only $x_1$ is missing from the fast triple, so its possibilities form a coset of the subgroup of that size in the cyclic word. Its high $B(r)-B(r+1)$ bits select the exact lift. On bytes, for $r\ge4$ the second difference vanishes, giving $2x_1=x_0+x_2$; at $r\ge8$ all readings agree. Otherwise
$$x_4=(t^2-s)x_2+t x_0+(1-ts)x_1.$$
The last coefficient has exactly three factors of two: $ts-1=\det(tI-L)$, and $(tI-L)/2=I+2^{r-1}(\operatorname{tr}(D)I-D)$ is invertible modulo two even at $r=1$ because $D$ is nonscalar. Divide by eight and solve for the low five bits modulo 32.

Alternatively keep both even and odd forecasts and interleave them. [Combining two readings](../../atlas/sense.md#sensefiber--is-the-reading-enough-to-decide) at one clock works because both see the same updates. Replay the byte stack with `cargo test --locked --offline --features experimental --doc frame::lap` and the independent finite machines with `cargo test --locked --offline --features experimental --example round_trip transducer`.

### What if the logger threw the detail away?

**Read tick 21 to decide an alarm at tick 35.** At tick 14 the slow forecast above allows both 20 and 52 at tick 35. For a threshold of 32 the answer is unknown. Another slow reading cannot help. But a live byte of 60 at tick 21 selects A, and 92 selects B. A reading of 62 contradicts the slow forecast. This is too late to *predict* tick 21.

Start at a shared checkpoint of the same uninterrupted clock. Number the desired fast reports from zero there. [`Lap::restart`](../../../src/experimental/frame/lap.rs) takes the retained slow code and returns a fast forecast at the **last new reading**, without replaying the past.

| Desired gap in ticks | Halvings from desired to retained rate | Fresh reports needed |
|---|---|---|
| Any | none | None |
| At least 896 | one or more | None |
| 7, 14 or 28 | one | Report 1 |
| 7, 14 or 28 | two or more | Reports 1 and 2 |
| 56 through 448 | one or more | Report 1 |

Only the doubled gaps above are in scope. The slow code supplies $x_0$. After one halving it also supplies $x_2$; from gap 56 onward the second difference vanishes, so $x_2=2x_1-x_0$. Otherwise read both missing bytes. Check the reconstructed triple by slowing it back down: agreement tests compatibility, not source identity.

**Why not one byte every time?** Both sampled traces are odd. On multiples of 128 the recurrence reduces to addition modulo two in the top bit. The repeating difference $0,128,0,128$ is possible at every nonconstant rate and invisible to every slower one. At gaps 7, 14 and 28, all four differences
$$0,b,c,b\mathbin{\mathrm{xor}}c,\quad b,c\in\{0,128\}$$
repeat with period dividing four: their triples meet both divisibility conditions. Two halvings hide all four. One fast reading at any index sees at most two values, even if chosen using the slow history.

Even an intervening raw counter tick cannot do better. On seeds with zero slow forecast, a single tick is an additive map into the cyclic byte group. If it determined the fast forecast, that forecast would factor through its image and hence also have cyclic image. But the four differences above form a noncyclic subgroup. This lower bound concerns a counter reading, not a custom message computed from the seed.

Replay both clocks with `cargo test --locked --offline --features experimental --lib frame::lap` and the alarm with `cargo test --locked --offline --features experimental --doc frame::lap`.

## Two readings tell whether the split needs fractions

For a **known, uninterrupted plastic clock**, the growth and spiral split integrally exactly when $s_{n+22}\equiv s_n\pmod{23}$. Perrin starts at 3 and reaches 486 at tick 22: the integers differ, but both give residue 3. From $(1,0,0)$ the endpoints are 1 and 86, with different residues. This replaces three consecutive counts with two counts **22 ticks apart**; it does not establish which law ran between them. A forecast of the second count is not another observation.

**The missing residue moves.** Write $g(X)=(X-3)(X-10)$ and $r_n=(g(E)s)_n\equiv 7s_n+10s_{n+1}+s_{n+2}\pmod{23}$. The row $(7,10,1)$ times [the trace matrix](modes.md#growth-and-spiral-in-plastic-number-coordinates) is $(23,23,46)$, so every integral split has $r_n=0$. Conversely the kernel of this one nonzero row has index 23, the same as the trace lattice: they are equal. Modulo 23 the clock polynomial is $(X-3)(X-10)^2$, so $r_{n+1}=10r_n$. The polynomial $X^{22}-1+g(X)$ vanishes at 3 and 10, and its derivative at 10 is $22/10+7=0$ in the field. Hence
$$s_{n+22}-s_n\equiv-r_n\pmod{23}.$$
The signed difference recovers the whole residue, not just a pass/fail flag.

**Which gaps work with one digit?** If $r=0$, the residue history is $A3^n+B10^n$. The two rates have orders 11 and 22 (their eleventh powers are $1,-1$, and neither squares to 1). For a gap $k$ not divisible by 22 their endpoint pairs span *all* of $\mathbb F_{23}^2$, since $3/10=-2$ has order 22. Thus every off-lattice pair can also come from an on-lattice seed: even a nonlinear decision on those two residues cannot work. At $k=22m$, $r$ is back at its original value every 22 ticks, so the difference is $-mr_n$. It distinguishes the classes unless $23\mid m$. In particular a nonzero $r$ forces period **506** for the residue triple: returning $r$ requires a multiple of 22, and returning the first count then requires a multiple of 23 such blocks. After 506 ticks all three counts return. On the lattice the periods are 1 (zero), 11 (only the rate 3), or 22 (any rate-10 component). None of these is a period claim about the unwrapped counts.

**What if the only available gap is 506?** For seed $(0,0,1)$ both endpoints are 0 modulo 23, exactly like the zero history. Modulo $23^2=529$ they are 0 and 506: the difference divided by 23 is $22\equiv-1$, exposing $r_0=1$. In general, write the gap as $22\cdot23^v u$ with $23\nmid u$. Exactly $v+1$ base-23 digits per endpoint suffice with unknown seed and a common word width: all differences vanish on the first $v$ digits, and the next digit is $-u r_n\bmod23$. To see the lift, set $D=T^{22}-I$ for the integer state step $T$. Modulo 23, $D=-g(T)$ and $D^2=0$. Binomial expansion gives $(I+D)^{23}\equiv I+23D\bmod23^2$ (the intermediate coefficients are divisible by 23 and $D^{23}$ by $23^{11}$). Each further 23rd power gains one digit, retaining $D$ as its leading coefficient. Raising to $u$ multiplies that coefficient by $u$; for $v=0$ use $D^2=0\bmod23$ directly. Read actual residues or exact counts: reducing an already wrapped **byte** modulo 23 does not recover the missing digit. [Exact split and modular orbit checks](../../../examples/frame_rulers/symmetry.rs)

## When can rank nine carry a plastic restart?

With $d\ge1$ base-23 digits per word, **sample every $22\cdot23^{d-1}$ ticks or a multiple thereof**. Exactly then a linear injection of the plastic triple into nine consecutive [rank-nine counts](../ladder/growth.md#what-do-the-first-shear-and-boost-move) can preserve both the sampled step and the oldest count. The first working gap is 22 modulo 23, but 506 modulo 529. This is a change of stored state, not a way to infer that state from the [pooled readings](../recurrences/separation.md).

**What to store.** Use the same coefficients $a,b,c$ in both columns:

| Plastic seed, oldest first | Rank-nine count at tick $n$ |
|---|---|
| $a(1,3,9)+b(1,10,100)+c(0,10,200)$ | $a(-1)^n+b+cn$ |

The two bases have determinants $490$ and $4$ on their first three counts, both units. The right column obeys $E_9=(X-1)^2(X+1)\Phi_3\Phi_5$. Both start at $a+b$. Modulo 23 the left history is $a3^n+(b+cn)10^n$, so a 22-tick step adds $22c$ to $b$ on both sides. At higher precision that formula for the left history need not hold. But for $k=22\cdot23^v u$, $23\nmid u$, the [endpoint lift](#two-readings-tell-whether-the-split-needs-fractions) gives $T^k-I\equiv23^vuD\bmod23^{v+1}$, $D=T^{22}-I$. Thus both steps add $kc$ to $b$ modulo $23^d$ whenever $v\ge d-1$. The stored counts distinguish $a$ from $b$ even when all the sampled readings merge them.

**Why no other gap works.** An injection stays injective modulo 23 (multiply a putative kernel vector by $23^{d-1}$). The plastic eigenvalue $10^k$ must then have order dividing 30, forcing $11\mid k$. An odd multiple puts two roots at $-1$ counting multiplicity; rank nine has only one. Hence $22\mid k$.

Suppose $v<d-1$. Compare **15 sampled steps** so that even the order-three and order-five parts return. For the rank-nine shift $S$, $(S^{30}-I)^2=0$ over the integers by its law. Thus $(S^{15k}-I)/23^v=11u(S^{30}-I)$ has square zero. A restart must still intertwine the divided displacements modulo $23^{d-v}$, hence modulo 529.

On plastic the divided displacement is $DU$ for a matrix $U$ invertible modulo 529 and commuting with $D$. Start with $H=D$. Raising $I+H$ to power $15u$ factors the displacement as $H$ times a matrix congruent to $15uI+\binom{15u}{2}H$ modulo 23, invertible since $H^2=0\bmod23$. Now take $v$ successive 23rd powers, each time writing $H$ for the current displacement. Each new displacement factors as $23H$ times $I+\binom{23}{2}H/23+\cdots+H^{22}/23$, again integral and invertible modulo 23 since $H^2$ stays divisible by 23. The remaining factors commute with $D$ because they are polynomials in it over the rationals. But for $w=(1,10,8)$, two 22-tick differences give
$$D^2w\equiv-46w\not\equiv0\pmod{529}.$$
So $(DU)^2$ is not zero either. The extra digit rules out **every** linear restart, even one allowed to change the reading.

[Replay both clocks](../../../examples/frame_rulers/symmetry.rs): `cargo test --locked --offline --features experimental --example frame_rulers rank_nine_restart`.

## Which factor did the counts see?

Work modulo 23 on an uninterrupted plastic clock. For initial triple $(a,b,c)$ put $y(X)=c-a+bX+aX^2$. Write $p=y(10)=7a+10b+c$ and $q=y(3)=8a+3b+c$. [Since $F=-N(y)$](modes.md#the-step-as-a-screw-about-the-growth-pole), the repeated root contributes twice: $F=-p^2q$. Both evaluations can be read without retaining the initial triple:
$$p=s_0-s_{22},\qquad q=s_0-7s_{23}\pmod{23}.$$
The first is [the trace echo](#two-readings-tell-whether-the-split-needs-fractions). For the second, write $s_n=A3^n+(B+Cn)10^n$; these three independent histories span the cubic. Substitution gives $q=3A$ and $p=C$ (the latter because $10(10-3)=1\bmod23$). At tick 23 the shear term vanishes, leaving $s_{23}=3A+10B$. Thus equal readings at 0 and 22 already certify $23\mid F$; unequal readings rule out only the repeated-root factor. For Perrin, $(p,q)=(0,3)$; for $(2,2,1)$ it is $(12,0)$; $(1,10,8)$ loses both. The three *consecutive* readings determine both factors by tick 2 if they are available: the sparse schedule saves no readings over that option.

**Why a second reading cannot always settle it.** Conditional on the first residue $s_0=0$, write $B=-A$. At gap $k$ the second residue is $(3^k-10^k)A+k10^k C$. It determines the simple-root factor $q$ exactly when $23\mid k$ and $22\nmid k$: the $C$ term must vanish and $3/10$ has order 22. The same criterion works for any given $s_0$, by subtracting $10^k s_0$. The earliest gap is 23. To decide whether *either* factor vanishes, the accepting set on $s_0=0$ is the union of the two coordinate axes $AC=0$, of size 45. Each fiber of any nonzero second reading on this plane has 23 points (a zero reading has one fiber of 529). No union of fibers has size 45. Even choosing the gap after seeing the first residue cannot guarantee a decision; on this first residue the choice is fixed. This limit concerns two raw scalar residues, not two independently selectable linear probes.

**Can one digit predict the next?** When $p=0$, the same three readings modulo 23 determine $F$ modulo $529$. Write $s_n=A3^n+B10^n$ as above, so $A=q/3$ and $B=s_0-A$. Then
$$D:=F/23\equiv17AB^2\pmod{23}.$$
Keep $s_0$ as well as the factors: Perrin and $(1,3,9)$ both give $(p,q)=(0,3)$, but their next digits are $-1$ and $0$.

Indeed, changing an integer representative $s$ by $23u$ changes $F$ by $23\nabla F(s)\cdot u$ modulo 529. The [gradient vanishes](../recurrences/rulers.md#three-inputs-inside-the-split-six) on $p=0$. Substitute $s=A(1,3,9)+B(1,10,100)$ in $F$: the coefficients vanish modulo 23 by $F=-p^2q$, so division by 23 gives a homogeneous cubic in $A,B$. A tick preserves $D$ and multiplies $A^3,A^2B,AB^2,B^3$ by $4,21,1,11$ respectively modulo 23. Only $AB^2$ survives. Perrin has $(A,B)=(1,2)$ and $F=-23$, fixing the coefficient at $-1/4=17$.

Thus all lifts of the $2\cdot23-1=45$ residues on the two pure lines have $529\mid F$; none of the $22^2=484$ mixtures do. Conversely, given just $D$ and the adjacent minor $m=ac-b^2=3AB$ modulo 23, recover a mixture by $B=-D/(2m)$ and $A=m/(3B)$. Both readings vanish on either pure line.

On the other $23\cdot22=506$ zeros ($q=0$, $p\ne0$), changing $c$ by $23t$ changes $D$ by $-p^2t$. Every next digit is possible with **the same entire residue tape**: $(2,2,1)$ gives $F=-23$, but $(2,2,1-4\cdot23)$ gives $529\mid F$.

[Replay the factor probes](../../../examples/frame_rulers/symmetry.rs): `cargo test --locked --offline --features experimental --example frame_rulers prime_factors`.

## How long a wrapping counter takes to repeat

Keep the plastic clock modulo $m$. If $F(s)$ is prime to $m$, then $s,Ts,T^2s$ form [a basis modulo $m$](../recurrences/rulers.md#a-ruler-read-from-the-current-state), and a power of $T$ that returns $s$ fixes all three. So the period of $s$ is the order of $T$ modulo $m$, and every other state's period divides it. The seed $(1,0,0)$ has $F=-1$ and always has the full period. Powers of two are worked out [on the wrapping clock](#reading-gain-and-lag-on-a-wrapping-clock): $7\cdot2^{h-1}$, so 896 on bytes.

Modulo a prime $p\ne23$, the discriminant $-23$ is nonzero, so the three roots of $x^3-x-1$ are distinct and $T$ is diagonal over the field they generate. Their product is 1, so none is zero. The order of $T$ is the least common multiple of the orders of the roots, read from the root count of [which volumes occur](volumes.md#which-volumes-occur):

- **Three roots** lie in $\mathbb F_p^\times$, so the order divides $p-1$: 58 at 59.
- **One root** $r$, with the other two in $\mathbb F_{p^2}^\times$: the order divides $p^2-1$. It is 24 at 5, 48 at 7 and 120 at 11, but only 180 of 360 at 19 and 231 of 1848 at 43.
- **No root**: a root $\alpha$ lies in $\mathbb F_{p^3}$ with conjugates $\alpha^p,\alpha^{p^2}$, so $\alpha^{1+p+p^2}=1$ and the order divides $p^2+p+1$. It is 7 at 2, 13 at 3 and 183 at 13.
- **At 23** the law is $(x-3)(x-10)^2$. On the double root $T$ acts as $10(I+N)$ with $N^2=0$, so $T^n$ acts there as $10^n(I+nN)$: the identity only when $22\mid n$ and $23\mid n$. Since 3 has order 11, the order is $\operatorname{lcm}(11,506)=506$. Perrin has $y(10)=0$, so its history has no shear term $n10^n$ and repeats after 22.

**GA card · when does one orbit fill a volume level?** Over the reals the nonzero levels of $F$ are horns, and the tick [screws along them](modes.md#the-step-as-a-screw-about-the-growth-pole). Modulo a prime $p\ne23$, [the unimodular map $C$](modes.md#the-step-as-a-screw-about-the-growth-pole) identifies the states with nonzero $F$ with the units of $\mathbb F_p[x]/(x^3-x-1)$, and $F$ is minus the norm. On the factor fields the norm is $abc$, $a\,N(b)$ or $N(a)$, and each maps the units onto $\mathbb F_p^\times$. So every nonzero level has the same size: $p^2+p+1$ with no root, $p^2-1$ with one root and $(p-1)^2$ with three. The tick multiplies by $\rho$, a unit of norm 1, so it keeps each level. For a unit $c$, $\rho^kc=c$ forces $\rho^k=1$, so every orbit on a level has exactly the period's length.

At 2, 3, 5, 7, 11 and 13 the period equals the level size (7, 13, 24, 48, 120, 183). There, two states of equal nonzero volume always differ by a pure lag. Where the period is shorter, the level splits: two orbits of 180 at 19, and 58 orbits of 58 at 59. The [byte reader](#reading-gain-and-lag-on-a-wrapping-clock) answers a different question: allowing both a lag and an odd gain, a fixed primitive base reaches one in 128 of all primitive target triples.

If $T^n=I+p^kD$ with $k\ge1$, the binomial expansion gives $T^{np}\equiv I\pmod{p^{k+1}}$. Hence the order modulo $p^b$ divides $p^{b-1}$ times the order modulo $p$. For every prime below 50 at $b=2,3$ it is exactly that. Coprime moduli combine by least common multiple. So a plastic counter with one, two or three decimal digits repeats after $\operatorname{lcm}(7,24)=168$, $\operatorname{lcm}(14,120)=840$ and $\operatorname{lcm}(28,600)=4200$ ticks. [Period witness](../../../examples/frame_rulers/symmetry.rs)

**Choosing the wrap.** An inert prime gives a period *dividing* $p^2+p+1$, not necessarily close to it: at $p=151$ the order is $(151^2+151+1)/21=1093$. The unique longest order among moduli 2 through 256 is at $246=2\cdot3\cdot41$. Here all three inert primes attain their bounds. Coprime moduli combine by least common multiple; their orders $7,13,1723$ are themselves coprime, so the period is their product, **156,793 ticks**, about $2.6$ times $246^2$. The prime 251 gives $251^2-1=63{,}000$; native byte wrap at 256 gives 896.

**Reading the lag.** Take a reference whose three successive state vectors form a basis modulo 246, for example the start $(1,0,0)$. Its orbit has the full period, and its volume is invertible. For a capture on that orbit up to a unit gain $g$, the volume ratio $g^3$ determines $g$ because the unit group has order 80, coprime to three. Divide out the gain. Instead of the [byte reader's bit lifts](#reading-gain-and-lag-on-a-wrapping-clock), reduce both triples modulo 2, 3 and 41, find the three local discrete logarithms, then combine them by the Chinese remainder theorem. A direct baby-step giant-step table has 396 entries; the largest local group has order 1723, needing only $\lceil\sqrt{1723}\rceil=42$ table entries. If a local orbit does not contain the capture, no lag fits; if the reference vanishes in a component, that component supplies no timing information.

## Can periodic points tell which way the clock runs?

Run $T(a,b,c)=(b,c,a+b)$ on the torus $\mathbb R^3/\mathbb Z^3$: coordinates wrap at one, but are not restricted to a finite grid. For every $n\ge1$, $T^nx=x$ if and only if $T^{-n}x=x$. The two clocks therefore have the **same points**, even if we ask for their *least* periods. This part holds for any invertible clock; observing the points in tick order is a different measurement.

**What changes sign.** Put $B=T^n-I$. Its determinant is $(\rho^n-1)|w^n-1|^2>0$: the real plastic root $\rho$ exceeds one and its complex partner $w$ lies inside the unit circle. The fixed points are $B^{-1}\mathbb Z^3/\mathbb Z^3$. Multiplication by $B$ identifies this group with $\mathbb Z^3/B\mathbb Z^3$, so there are $F_n=\det B$ points on the **whole torus**. At each point the local fixed-point index is $\operatorname{sgn}\det(I-T^n)=-1$. For the backward clock it is $+1$, since $I-T^{-n}=T^{-n}B$ and $\det T=1$. This sign reads the displacement $x-T^nx$ near a fixed point, not the point alone. It is not the [volume sign of the ordered reciprocal roots](../pump/unified.md#why-plastics-turn-is-not-rational).

**Counting all periods.** The three eigenvalues of $T^n$ multiply to one. Expanding $\det(T^n-I)$ cancels the constant against their product; the pairwise products are the inverse eigenvalues. Hence $F_n=\operatorname{tr}(T^n)-\operatorname{tr}(T^{-n})$. Using $-\log(1-u)=\sum_{n\ge1}u^n/n$ for each eigenvalue gives the unsigned periodic-point zeta function as a formal series:

$$\exp\!\left(\sum_{n\ge1} F_n\,t^n/n\right)
=\frac{\det(I-tT^{-1})}{\det(I-tT)}
=\frac{1+t-t^3}{1-t^2-t^3}.$$

For $n=4,7$ the forward traces are $2,7$ and the backward traces are $-3,-1$ (from the two cubic laws). Thus $F_4=5$ and $F_7=8$. On the fifths grid the origin and one four-cycle account for all five; on the halves grid the origin and one seven-cycle account for all eight. The [integer replay](../../../examples/station_primes/plastic.rs) visits each grid point in both directions and checks its first return. The determinant count rules out further points off those grids.

The nonsingular hypothesis matters. On the two-torus the shear $S(x,y)=(x+y,y)$ has $\det(I-S)=0$, but it fixes exactly the circle $y=0\bmod 1$, not zero points. There is no finite census from that determinant.

[All recurrence and plastic-number proofs](../algebra.md).
