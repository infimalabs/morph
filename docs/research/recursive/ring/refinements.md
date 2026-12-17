# Repeating the two readings of the plastic rings

[Finish both cuts](#completing-both-cuts-inside-every-child) and the two readings agree at every generation. [Repeat only the first cut](#repeating-only-the-first-binary-instruction) and agreement depends on direction: every finite pale-first partition has a finite orange-first refinement, but the first orange cut never appears in the pale tree.

To move a point instead of recoding its location, [keep its turns and move the cut](#what-moves-a-point-when-the-same-cut-changes-everywhere).
To let every branch change its own cut, [carry the clock into the child](#when-can-i-stop-adjusting-the-cut).
To keep the marks apart, [choose which leg to advance](#which-leg-should-advance-next).

## Geometry and conventions

Set $t=1/\rho$ where $\rho>1$ solves $\rho^3=\rho+1$. Then $t^2+t^3=1$ and $t+t^5=1$. In the [face-on projection](../../cameras/paired-turns.md#the-two-rings-repeat-the-plastic-split-in-area) let $u=r^2$ be the fraction of disk area inside radius $r$. The reference and scaled orbits lie at $u=t^3$ and $u=t$. From center to edge the three masses are

$$
A=t^3,\qquad B=t^4,\qquad C=t^5,\qquad
A+B=t,\qquad B+C=t^2.
$$

Draw the interval in order of increasing $u$. In every parent interval $[v,v+h]$ use its local coordinate $(u-v)/h$. In a partition assign a cut point to the child on its right, and include $u=1$ separately as the outer endpoint. The interval calculations are exact in area. Their physical circle radii follow by taking square roots. [Origin of the three masses](../../cameras/paired-turns.md#the-two-rings-repeat-the-plastic-split-in-area)

## Completing both cuts inside every child

In a parent of mass $h$ the pale-first reading cuts off $Ah$ at the inner edge. Its remaining mass is $(B+C)h$ and the fraction $B/(B+C)=t^2$ of that remainder belongs to the middle child. The orange-first reading first cuts at $(A+B)h$. Within the inner parent the first child takes the fraction $A/(A+B)=t^2$. Both produce the same ordered interval maps

$$
f_A(x)=Ax,\qquad f_B(x)=A+Bx,\qquad f_C(x)=A+B+Cx.
$$

At depth $n$ a word $w=w_1\ldots w_n$ selects the interval $f_{w_1}\circ\cdots\circ f_{w_n}([0,1])$. Thus both readings agree on all $3^n+1$ boundaries, their order, the mass of each cell, and the physical circle at each boundary. The largest cell has mass $A^n$. Infinite nested intervals specify one area coordinate, with the endpoint convention resolving ties. A point exactly at $u=1$ can also be represented by the all-$C$ limiting path. The order and local coordinate are inputs to this result. Child masses alone permit permutations and many nonradial placements.

The binary encodings make the different clocks visible.

| Child | Pale-first bits | Orange-first bits |
| --- | --- | --- |
| $A$ | 0 | 00 |
| $B$ | 10 | 01 |
| $C$ | 11 | 1 |

Emit one completed child symbol at a time and these two instantaneous codes translate exactly. At a checkpoint the decoder may have read the first bit of an unfinished symbol and must retain that state. For a point chosen uniformly in area the mean bits per completed symbol are $2-A=1.569840291\ldots$ and $2-C=1.754877666\ldots$. In this order the pale-first tree puts the shortest binary word on the largest child. Both carry the same symbol entropy $-\sum_i p_i\ln p_i$. An unrecorded choice of how the author bracketed a completed triple cannot be recovered from the three boundary locations.

### Which child should I read before going deeper?

**Read after the first child.** Keep the same area mark $u=i+j\rho+l\rho^2$. Suppose the reader reports only $(j,l)$ modulo $M>1$. Neither the address nor the two reported coefficients give the constant $i$: every residue triple occurs inside every open cell. Indeed, add integer multiples of $Mt^k$ to a representative. This preserves its residues and the spacing tends to zero.

In a known cell with left end $a$ and width $t^n$, read the local coordinate $\rho^n(u-a)$. The costs $3,4,5$ of $A,B,C$ add to $n$. Subtract the predicted reading with $i=0$. If $\rho^n=p+q\rho+r\rho^2$, the two residuals are $(qi,ri)$. A genuine reading leaves exactly

$$\gcd(M,q,r)$$

possible constants: the differences that vanish are precisely the multiples of $M/\gcd(M,q,r)$. This uses a **fixed** pair of coefficient slots in each new frame. Carry the original reader along instead, applying it to $a+t^nx$ in the child, and it repeats the original answer forever.

For costs $3,4,5,6$ the pairs are $(1,0),(1,1),(1,1),(2,1)$. At $AB$ or $BA$ the cost is seven and $\rho^7=1+2\rho+2\rho^2$: parity reveals nothing about $i$. In $AB$ take the left endpoint $t^6$ and $t^6+t^{14}$, less than one cell width $t^7$ away. Their difference reduces to $1$ modulo two both outside and inside $AB$, but to $\rho^3=1+\rho$ inside $A$. Read there instead of waiting. The [binary period](../../../math/plastic/counters.md#reading-gain-and-lag-on-a-wrapping-clock) explains the repeat.

The [complex multiplier and ideal calculation](#does-the-point-come-back-when-the-stretch-does) still applies: even this blind change turns and scales in the conjugate plane. The gain is a unit, so no ideal has changed. For a mark on **both** rulers, [the first blind stride is different](../../../math/frames.md#when-does-a-mixed-step-hide-a-coefficient).

Replay `cargo test --locked --offline --example cost_cut moving_cut_reads_the_intermediate_child`.

### Move the cuts while a mark is traveling

**Choosing a plastic split is not the same as moving a boundary.** The native cuts $u=t^3$ and $v=t$ offer two ways to split one input: $A\mid BC$ puts about 43.02% on the left, while $AB\mid C$ puts about 75.49% there. Complete the other cut and both trees give exactly the same three outputs. For this experiment only, let the caller move either cut, keeping $0<u<v<1$. The displaced widths need not be plastic powers.

The cuts are fractions of *area*, not radii. Let 32 units of divisible material arrive uniformly per tick. The three branch flows are $32(u,v-u,1-v)$ units per tick. Moving the inner cut up by $1/32$ transfers one unit per tick from B to A; moving the outer cut up by the same amount transfers one from C to B. Move both and B reports no change, even though A gains what C loses. In geometric algebra the responses $(1,-1,0)$ and $(0,1,-1)$ span a plane of conserved total flow; summing the outputs erases both directions.

**Does the order of the two cut moves matter?** Start with equal thirds on 96 ranks. Move either cut by three ranks (1/32), reverse the three pieces without reversing the offsets inside them, and carry the mark to the next tick. Compare inner only → both → outer only → neither with the reverse order of the two single moves. Both visit the same cuts and have identical total branch flow. Starting at rank 69 gives final ranks 63 and 60; starting at 48 gives 36 in both. A mark can distinguish the schedules even though the flow totals cannot.

Run `cargo test --locked --offline --features experimental --example rim_return carried_mark_distinguishes_cut_order`.

**What could “local pressure” mean to a caller?** Let $p_A,p_B,p_C$ be the value of the next delivered unit in credits per unit. The value of shifting one unit per tick across the inner cut is then $p_A-p_B$ credits per tick; across the outer cut it is $p_B-p_C$. The caller supplies those values; the cuts reveal neither unmet demand nor a physical pressure.

## Repeating only the first binary instruction

Define the **pale rule** to give every parent first a left child of mass $t^3$ and then a right child of mass $t^2$. Define the **orange rule** to give left and right masses $t$ and $t^5$. Cutting at the reference orbit and then the scaled orbit gives the residual parent the *larger* local child on the left. That is an orientation choice. Here both stationary rules always put their specified left child first.

| Completed binary levels | Pale rule | Orange rule |
| --- | --- | --- |
| 1 | $0,t^3,1$ | $0,t,1$ |
| 2 | $0,t^6,t^3,t^3+t^5,1$ | $0,t^2,t,t+t^6,1$ |

They already disagree in the first generation and share only the two exterior endpoints through generation two. At any equal positive depth $n$ the first interior boundaries are $t^{3n}$ and $t^n$. Thus the equal-depth boundary lists always differ. The maximum interval widths $t^{2n}$ and $t^n$ both tend to zero. Each union of finite boundary sets is dense, so density alone cannot decide if they contain the same exact points.

### An orange cut that never appears in the pale tree

The pale decoder takes a point to its normalized coordinate inside the selected child:

$$
P(x)=
\begin{cases}
x/t^3 & 0\le x<t^3,\\
(x-t^3)/t^2 & t^3\le x<1.
\end{cases}
$$

The first orange cut is $t$. The plastic identities give the exact orbit

$$
P(t)=t^2,\qquad P(t^2)=t^5,\qquad P(t^5)=t^2.
$$

All three points belong to child interiors. The pale address of $t$ is $1(10)^\infty$ and never reaches an endpoint. In the opposite direction, $t^3$ is the upper endpoint of the leftmost orange cell at depth three. It is the only shared interior boundary at that depth.

**Check the circles without rounding radii.** Store each area $a+bt+ct^2$ as $(a,b,c)$. Multiplication by $t$ sends it to $(c,a,b-c)$ since $t^3=1-t^2$. Starting with $[0,1]$, split each interval at its left end plus $t^3$ or $t$ times its width. Compare the two lists by triples: the cubic has no rational root, so distinct triples cannot denote the same area.

### Every finite pale partition has a finite orange refinement

Let $E_P,E_O$ be the unions of all finite endpoints for the two trees, including 0 and 1. Then

$$
E_P\ \subsetneq\ E_O=\mathbb Z[\rho]\cap[0,1].
$$

**Proof.** Both pairs of interval maps have coefficients in $\mathbb Z[\rho]$ because $t=\rho^2-1$. Composing maps puts all endpoints in the same ring. To prove the converse for orange, consider the greedy base-$\rho$ map $T(x)=\rho x-\lfloor\rho x\rfloor$ on $[0,1)$. If $x<t$, its leading digit is 0 and the next state is $x/t$. If $t\le x<1$, the leading digit is 1 and the next state is less than $\rho-1=t^4$. Its next four digits are therefore zero. After these five steps the state is $(x-t)/t^5$. Thus the orange inverse branches $x\mapsto tx$ and $x\mapsto t+t^5x$ group greedy digits into the blocks 0 and 10000. A terminating greedy expansion gives a finite orange boundary, padding its tail with zeros to finish the last block. Akiyama and Sadahiro prove that every nonnegative element of $\mathbb Z[\rho]$ has a terminating greedy expansion. The displayed strict inclusion follows from the periodic pale orbit of $t$. [Akiyama and Sadahiro, *A self-similar tiling generated by the minimal Pisot number*, Lemma 4](https://math.tsukuba.ac.jp/~akiyama/papers/Min_pisot.pdf)

A fixed finite pale partition has finitely many endpoints. Taking the largest orange depth needed for any one of them yields an orange partition refining the entire pale partition. Any nontrivial complete orange level includes $t$ and has no finite complete pale refinement. In particular, a receiver requiring exact finite cell boundaries has different capabilities in the two directions. An arbitrary real chosen uniformly can still be transferred to any fixed receiving precision almost surely in either direction.

### Which masses can whole pale leaves supply?

The first orange **boundary** never appears in the pale tree. Its **mass** takes just five ticks. Charge three ticks for a left edge and two for a right edge, so a path of cost $k$ weighs $t^k$. Split the root, then its right child. The leaves in order weigh $(t^3,t^5,t^4)$. Give the first and last to one owner: $t^3+t^4=t$. By tick four only the root can split, and neither child weighs $t$.

**Test a deadline of $H$ whole ticks.** Take $N\ge1$ roots of mass one and any finite list of target shares $x_i\ge0$ summing to one. Allow nonadjacent leaves to have the same owner. A division with every path costing at most $H$ exists exactly when each
$$N x_i\rho^H=a_i\rho^2+b_i\rho+c_i$$
has **nonnegative integer** coefficients. Split every leaf of cost at most $H-3$, keeping its owner if already assigned. Only costs $H-2,H-1,H$ remain. Multiplication by $\rho^H$ turns their masses into the three basis elements, so the coefficients count leaves of each cost. They are unique by irreducibility. Conversely, summing the requested triples gives the unique inventory of the fully split forest, so every owner can take its counts simultaneously.

In [`ring::Plastic`](../../../../src/ring.rs), start with $N x_i$ and call `checked_mul_rho` once per tick. The slots are in **ascending** powers: $[c_i,b_i,a_i]$ count leaves at costs $H,H-1,H-2$. Use `checked_div_rho` to move the deadline back. `None` means a coefficient overflowed, not that the assignment is impossible.

**Without a deadline** the condition is just $N x_i\in\mathbb Z[\rho]$ for each owner. Necessity follows from the leaf masses. For sufficiency, line up the requested amounts $N x_i$ across the $N$ roots. Inside each root all cuts are in $\mathbb Z[\rho]$, so the preceding result supplies a finite orange refinement. Replace each orange split by the five-tick grouping above on every contributing pale leaf. This preserves amounts, not locations.

A reduced rational share $a/b$ is possible exactly when $b\mid N$, since $\mathbb Z[\rho]\cap\mathbb Q=\mathbb Z$.

**Finer ticks buy no new leaf masses.** Suppose finitely many positive leaves $t^{k/q}$ sum to $N$, with common denominator $q>0$. Group them by writing $k=jq+s$, $0\le s<q$. By inversion $t^{1/q}$ has [degree $q$ over $\mathbb Q(\rho)$](../../../math/frames.md#how-much-space-does-a-step-halfway-between-the-two-need), so the coefficient of each $t^{s/q}$ with $s>0$ must vanish. Yet any nonempty group has coefficient $\sum t^j>0$. Only whole powers remain. Every owner share lies in $\mathbb Q(\rho)$, excluding $t^{p/q}$ in lowest terms with $q>1$ for any number of roots. A **radius** can still be $t^{5/2}$. So can a mass if we allow an arbitrary complement $1-t^{5/2}$ instead of requiring pure-power leaves.

### Can one tree supply all three readings of a ball?

**Only at plastic, if the setting itself must fit three signed integers.** Write $m=a+b\rho+c\rho^2>0$ with $a,b,c\in\mathbb Z$. Cut a uniform unit ball by a cylinder about its axis with squared radius $1/(1+m)$. The [fractions outside](ball.md#lift-the-projected-circles) of the skin, projected disk and bulk are $h,h^2,h^3$, with $h^2=m/(1+m)$. Any positive setting gives a cut. Which lets us mark whole leaves of one finite pale tree for each fraction?

Even the skin requires $h\in\mathbb Z[\rho]$. Then $(1+m)(1-h)(1+h)=1$, so every factor is a unit. By the [positive-unit rule](../../../math/plastic/volumes.md#which-volumes-occur), $1<1+h<2$ leaves only $\rho$ and $\rho^2$. The first would make $1-h=2-\rho$ a unit, but its norm is $2^3-2-1=5$. The second gives $h=\rho^2-1=t$ and $m=\rho$. This is the inner circle at squared radius $t^3$. At the outer circle, squared radius $t$, the outside skin is $\sqrt{1-t}=t^{5/2}$, impossible even with finitely many equal roots.

**Five ticks for separate answers, seven to keep every yes.** On the [five-tick leaves](#which-masses-can-whole-pale-leaves-supply) $(t^3,t^5,t^4)$, mark the first for bulk, the last two for disk and the first and last for skin. The skin alone needs five ticks. But the first leaf changes from yes to no to yes.

If a yes must stay yes from bulk to disk to skin, the disk must add $t^2-t^3=t^7$, less than any leaf available by tick six. Split $t^4$ into $t^7,t^6$. Start with $t^3$, add $t^7$ for disk, then $t^6$ for skin, leaving $t^5$ unmarked. This couples answers on one tree address; it does not preserve contiguous rings or sample one physical point uniformly under three measures.

Replay the deadlines and prefix distinction: `cargo test --locked --offline --example cost_cut whole_plastic_leaves`.

### Measured delay in an exact streaming transfer

Suppose a sender reports one stationary child choice at a time and the receiver wants to decide which side of its first cut contains the **same point**. The receiver may emit the decision as soon as the sender interval lies wholly on one side. With the half-open convention this handles ties consistently whenever they can be resolved. For area-uniform input the probability of an ambiguous sender prefix equals its interval length.

For pale input and an orange receiver, only the pale cell containing $t$ remains undecided after depth $n$. Its address starts $1101010\ldots$ and its lengths are

$$
\Pr(D>0)=1,\qquad
\Pr(D>2j+1)=t^{2+5j},\qquad
\Pr(D>2j+2)=t^{4+5j}\quad(j\ge0).
$$

For orange input and a pale receiver, the ambiguous orange prefixes have lengths $1,t,t^2$ before the third decision resolves the cut at $t^3$.

| Input to receiver | Worst case for first receiver bit | Mean number of input bits for uniform area |
| --- | --- | --- |
| Pale to orange | Unbounded | $1+(t^2+t^4)/(1-t^5)=1+t+t^3=2.185037375\ldots$ |
| Orange to pale | 3 | $1+t+t^2=2.324717957\ldots$ |

These means describe decisions from exact containment of a sender interval under a uniform area prior. A system that knows the coordinate separately, has a different prior, or can tolerate errors implements a different observer.

### Keeping the point versus copying its bits

Exact re-expression of a coordinate changes the stationary bit stream. Copying that stream unchanged implements a different map. Under uniform area, the pale choices are independent with zero frequency tending almost surely to $t^3$. In the uniform orange partition the zero frequency tends to $t$. The set of orange addresses with limiting zero frequency $t^3$ has uniform orange measure zero. Thus the exact bit-copy map sends a uniform input to an output measure singular with respect to uniform area, even though the same symbols can be copied back perfectly. The children span positive widths, so every open target interval still has positive output probability. An exchange must specify whether the invariant is the area coordinate, the exact digit history, the distribution, or an explicit record carrying several of them.

### What moves a point when the same cut changes everywhere?

**Follow right, left, right, left, forever.** Start with the pale rule and change it to orange. Watch for the mark to pass the *fixed* orange circle at area $t$. Halfway by the clock below, even the first six turns put it outside. Blending its starting and ending areas puts it inside.

Keep the turns, not the area. If the left fraction is $c$, a point at local area $y$ in the chosen child has parent area

$$
f_0(y)=cy,\qquad f_1(y)=c+(1-c)y.
$$

Use the same cut in every child. A prefix with $l$ lefts and $r$ rights confines the mark to an interval of width $c^l(1-c)^r$. On the whole trip this is at most $t^{l+r}$. Thus the ends converge uniformly to the same continuous track. Carrying the turns through an intermediate cut or going straight to the final one gives the same interval at every depth. It does **not** keep a uniform population [uniform](#keeping-the-point-versus-copying-its-bits).

**Could a different clock make every boundary move evenly?** The first two left boundaries trace $(c,c^2)$, a parabola. If the first moves evenly from $a$ to $b$, the second at halfway falls short of its endpoint average by $(b-a)^2/4$. No common clock removes that gap for distinct cuts.

The host chooses a clock. Here [carry the cut](../../../../src/cut.rs) by raising its remaining fraction to a power. That fraction goes from $t^2$ to $t^5$, so the full power is $5/2$. Two equal steps must each use $\sqrt{5/2}$ since powers compose by multiplication. At elapsed fraction $s$, $c=1-t^{2(5/2)^s}$. The inverse power runs it back. Intermediate cuts need not be whole plastic powers.

For the repeating pair the tail after two turns is the original address. Solve once:

$$
x=f_1(f_0(x))=c+c(1-c)x,\qquad x=\frac{c}{1-c(1-c)}.
$$

So $x$ rises from $t^2$ to $t/(1-t+t^2)$. No infinite calculation is needed. At half time `1010` still straddles the circle; `101010` clears it even with the remaining tail set to zero. To check without trusting a rounded point, bracket $.754<t<.755$ by the cubic. Then $.58<c=1-t^{\sqrt{10}}<.60$ by $3.1<\sqrt{10}<3.2$. Both child maps increase weakly in the cut and the tail. Put $q=c(1-c)$: the four-turn ends are $c(1+q)$ and $c(1+q)+q^2$; the six-turn lower end is $c(1+q+q^2)$. Substituting the extreme cuts bounds the first below $.754$ and the other two above $.755$.

**Who owns a tie?** Separate the owned cell from a bound on an unknown location:

- A gate at $g$ divides $[0,1)$ into $[0,g)$ and $[g,1)$. The left cell ends at $g$ but never owns it. $1$ is separate. Two limiting addresses can meet at a cut (left then all rights, right then all lefts); use the latter for ownership.
- For closed evidence $[a,b]$ within $[0,1)$, decide left if $b<g$, right if $a\ge g$. Otherwise both owners remain possible, **even at $b=g$**. For a nonempty half-open prefix $[a,b)$, $b=g$ settles left. In contrast to following the turns, holding the **area** $t$ fixed and asking for its first orange bit [can defeat every finite pale prefix](#an-orange-cut-that-never-appears-in-the-pale-tree).

**How far does this reach?** Write a real as its floor plus a fractional address: $-1/4=-1+3/4$. Refine once per component per round. For a complex number use independent real and imaginary addresses. After $n$ rounds the rectangle has diagonal at most $\sqrt2\,t^n$, so even the lower corners form a dense set. At stage $n$ visit all depth-$n$ cells in unit boxes with integer parts between $-n$ and $n$. This is a coordinate construction, not two readings of a single algebraic integer. A finite prefix gives a region; shrinking its diameter need not decide exact equality. The bound assumes exact arithmetic: a fixed machine word can run out of distinct endpoints.

Replay the gate and return: `cargo test --locked --offline --example cost_cut moving_cut -- --nocapture`.

### When can I stop adjusting the cut?

**Keep the first three levels.** Start with halves and [copy the surviving cut](../../../math/partitions.md#what-if-you-start-with-nothing-but-halves) once per level. The longer shares start $1/2,3/4,9/16,193/256,\ldots$. From the fourth level use $t,t^2,t,t^2,\ldots$ with $t=1/\rho$. If the host allows a factor $1.01$ in either direction on every distance in the unit interval, three initial levels suffice at *any* depth. Two don't. This is a choice about distances in area coordinates, not a promise about radii or rounded ranks.

**What travels?** Keep a mark's left and right turns and its fraction of the last cell. Map that cell linearly onto its namesake. At a seam use the right cell in both trees. This preserves order, composes through a third tree and runs backward. It moves the point, not necessarily a uniform population. The trees must agree on which end gets the longer child for the bound above; the choice can depend on the turns so far. At a half, name one side. Lose that choice and even the image of the halfway mark can be $t^2$ or $1-t^2$ when switching immediately.

**Move every mark in a straight line.** Start at time $s$ between the two trees. At each fork blend the cuts with the current local time. If the chosen child takes shares $p$ before and $q$ after, pass down

$$s'=\frac{sq}{(1-s)p+sq}.$$

The target supplies $sq$ of the blended child width in parent units. Thus child endpoints, and by induction every marked coordinate, move by linear interpolation in the original time. For $0<s<1$ just multiply the time odds by $q/p$: compose [`split::from_weights(q,p)`](../../../../src/split.rs) with the carried `LogScale`, read the first of `split::shares`. The host supplies both cuts along the path, not the rest of either tree. Moving every left share from $1/2$ to $3/4$, halfway inside the left child means $3/5$. The second left boundary reaches $26/64$, past a gate at $2/5$. Reset the clock to halfway and it reaches only $25/64$.

**How much stretch?** The very same product $\prod q/p$ is the final width divided by the initial width. A factor $K$ in both directions is possible exactly when every path's running sum of $\log(q/p)$ stays in $[-\log K,\log K]$. Test the two ends of one cell for necessity. Add lengths across cells for sufficiency, including intermediate times. If the largest cells shrink to zero this extends to infinite addresses by continuity.

If long shares $a_j,b_j$ depend only on level, with both children bounded away from zero and facings matched, **some finite $K$ works exactly when** $\sum_j |a_j-b_j|<\infty$. Indeed each log change is at most the mismatch divided by the smaller child share across the two trees. Conversely always take the child that grew: its log gain is at least the mismatch. Convergence alone fails. Against halves take $b_j=(1+1/(j+1))/2$ starting at $j=1$. The growing path stretches by $(n+2)/2$ after $n$ levels.

**Price the switch.** Write $a$ for a long share on the lower phase, $h=1-a(1-a)$ for the next one and $d=t^2-a$. Starting at $a=1/2$,

$$0\le t-h=d(t^2+a-1)<d/7,\qquad t^2-h^2=(t+h)(t-h)<d/4.$$

Here $.7548<t<.75488$ by $t^2+t^3=1$, so $t^2<4/7$. Per pair the absolute log changes sum to at most $d/(1-t^2)+(d/7)/(1-t)<3d$. Thus the whole remaining log bill is below $4d$. After three levels the next share is $h=193/256$. Pay for that one and start the pair bound at $h^2$:

$$\frac{t-h}{1-t}+4(t^2-h^2)<.0099<\log(1.01).$$

Switch one level sooner and the short child alone costs $(7/16)/(1-t^2)>1.01$ in reverse. Switching still earlier includes that same factor on the path always choosing short: each actual long share is below its limit.

Apply the exchange independently to the real coordinates of an array, two per complex entry. The same distance factor holds for the whole array by summing squared differences. **Volume pays per coordinate.** A box can stretch by $K^m$ in $m$ coordinates. Already the short fourth child in three coordinates gives a reverse volume factor $((63/256)/(1-t))^3>1.01$.

### Does the point come back when the stretch does?

**No.** Copy left and right turns from the split $(t^2,t^3)$ to $(t,t^5)$, longer side always left. Two cells give the same width before and after, yet move by different amounts:

| Turns | Width in both | Old left end | New left end | Shift |
| --- | --- | --- | --- | --- |
| LLR | $t^7$ | $t^6$ | $t^3$ | $t^5$ |
| RLL | $t^7$ | $t^2$ | $t$ | $t^6$ |

Keep the two left ends $a,b$ as well as the accumulated gain. One left contributes $\rho$, one right $\rho^{-2}$. With $k$ lefts minus twice the rights, the exchange **on that cell** is

$$x\longmapsto b+\rho^k(x-a).$$

Two rights give $1+t^4(x-1)$. Even the single point $x=1$ cannot reveal this change of scale. These are local affine maps, not one Möbius map on the full interval.

The ends and gain lie in $\mathbb Z[\rho]$. On [three integer coefficients](../../../../src/ring.rs) multiplication by $\rho$ sends $(i,j,l)$ to $(l,i+l,j)$, with an integer inverse. In the [complex embedding](../../../math/plastic/modes.md#the-step-as-a-screw-about-the-growth-pole) the multiplier is $\lambda^k$ for the nonreal root $\lambda$. For $k\ne0$ this is a loxodromic action: it turns and scales by $\rho^{-k/2}$. If the two conjugate powers coincided, $\rho^k$ could not generate the cubic field and so would be rational. Its norm is one, forcing $k=0$.

The unit preserves every ideal $I$ and the lattice rank. The affine extension sends $I$ to the coset $b-\rho^ka+I$. In the table the turn and stretch both cancel, but the shifts differ by $t^{10}$, itself a unit. **Every proper ideal distinguishes the shifts**: none contains a unit. A reader tracking only differences between points in the same cell can drop the shift; a reader tracking a mark against a fixed origin cannot.

**One sensor, three readings.** Read just the constant coefficient modulo two. Both shifts start even: $t^5=2-\rho^2$ and $t^6=-2-\rho+2\rho^2$. Change the frame for differences by the two-rights gain $t^4=\rho-1$. Now the first shift reads odd and the second even. Zeroing the unmeasured coefficients would have predicted even for both.

In fact, start with any triple modulo $M>1$. Keep $(i,?,?)$ after the first reading, with both missing entries free. Under that same gain the three successive readings are

$$i,\qquad l-i,\qquad j-2l+i.$$

They recover $i$, then $l$, then $j$ by addition and subtraction alone. After each reading the numbers of possible starting triples are $M^2,M,1$. Three readings are necessary even with adaptive choices if each returns one residue. Repeating a scale that already returned to one leaves $M^2$ choices forever. This prices an observation of the cubic coordinates, not a new source of information in the complex image.

Replay the mark, local clocks, switch and sensor: `cargo test --locked --offline --example cost_cut moving_cut`.

### How fast should the cuts move together?

**Move more slowly where one change of cut moves the family farther.** Keep every turn as above. Start at the pale cut $a=t^3$, visit the equal split $b=1/2$ and finish at orange $e=t$. Give the trip one unit of time. Here the host charges squared speed in **area coordinates**, not radius, giving every depth-$d$ cell's left end equal weight and taking the limit. Equal counts need not mean equal material.

How much state does that take? Only $c$ is free. For **fixed linear** readings of all boundaries at depth $d$, including 1, exactly $d+1$ features suffice and are necessary as $c$ varies over the trip:

- Start with 1. Each split multiplies a width by $c$ or $1-c$. Reuse the $d+1$ products $c^j(1-c)^{d-j}$ by number $j$ of left turns. Sum preceding widths to place any boundary. No new measurements.
- The boundaries include $1,c,c^2,\ldots,c^d$ by taking successive left children. No nonzero polynomial of degree at most $d$ vanishes throughout an interval. Thus no fixed finite list works linearly at every depth. With a free constant offset subtract one feature. For one path, just nest the child maps; the recurring pair above even has a single rational formula.

The collective cost needs no growing list either. Give the two cuts $c,h$ the **same** fair infinite turns and call the resulting locations $X_c,X_h$. They have means $c,h$ by conditioning on the first turn. The remaining turns have the original law. Applying the same two child maps to their product gives

$$
K(c,h)=\mathbb E[X_c X_h]
=\frac{ch(3-c-h)}{1+c+h-2ch},\qquad
G(c)=\left.\partial_c\partial_h K(c,h)\right|_{h=c}
=\frac{3+2q+4q^2}{(1+2q)^3},\quad q=c(1-c).
$$

Indeed the coefficient of the remaining product is $(ch+(1-c)(1-h))/2$. Differentiation commutes with the limit: the increment at level $j$ is zero or a product of $j$ factors bounded by $t$, with derivative bounded by $jt^{j-1}$. Thus $G$ is the mean squared speed per unit cut speed.

Measure distance by $L(c)=\int_a^c\sqrt{G(v)}\,dv$. The cost is $\int_0^1 (dL/ds)^2\,ds$. By Cauchy–Schwarz its minimum through $b$ is
$(|L(b)-L(a)|+|L(e)-L(b)|)^2$: keep **absolute** speed in $L$ constant, turning around at $b$ if required. Spend the first leg's fraction of the distance getting there. If both legs vanish, stay still. This allows an instant reversal, not an acceleration limit. With a fixed appointment instead, use constant speed separately on each leg. Only charging the first cut would make constant cut speed optimal.

**Without an origin**, place two marks on a directed edge from $P$ to $Q$ by independent addresses. Each has the form $P+X_c(Q-P)$. Keep the edge vector fixed but allow any common drift. Charge half the mean squared speed of their **difference**, in edge lengths. Replace $G$ by $G-1$: half the mean square of the difference of independent speeds is their variance, and the mean derivative of $X_c$ is 1. The same clock construction now reaches the equal split earlier on the way to orange. Near that split more of the motion was common drift. This removes a translation, not the choice of edge, split or price; it is not a force law.

The replay groups turns by finite prefix. The conditional mean within a cell of width $w$ starting at $p$ is $p+wc$ since the remaining turns have mean location $c$. Differentiating this includes the mean motion inside each cell. Averaging those squared speeds misses only the variance within cells, which vanishes in the limit by the uniform derivative bound.

### Can three marks tell which way the cut went?

**Together, not always.** All signed differences between labeled marks determine their positions up to one translation: subtract the first mark from every other. An anchor would fix that translation. But watch only the three interior marks at depth two, not the endpoints:

$$
(c^2,c,2c-c^2)=(c-q,c,c+q).
$$

Even all three gaps together give just $q=c(1-c)$. Cuts $c$ and $1-c$ agree. Except at $1/2$ there are two possibilities if both cuts are allowed. Split the first gap again: its left part $cq$ reveals $c$ by division. Or apply a known power 2 to the remaining fraction as above. The next gap divided by this one is $(1-c)(2-c)$, strictly decreasing. Both tests require $0<c<1$.

**Can we predict the next gap without learning the side?** On a leg of the least-cost clock, yes. In either metric the signed distance $D(c)=L(c)-L(1/2)$ reverses sign under $c\mapsto1-c$. Thus $H=D^2$ can be read from $q$ using either root and determines $q$ in return. Sample at equal times with known distance per step $\delta$. Squaring $D_{i+1}=D_i\pm\delta$ with a constant choice of sign gives

$$
H_{i+1}=2H_i-H_{i-1}+2\delta^2.
$$

One reading away from the middle need not say whether the gap is opening or closing. Two suffice for prediction; even the whole record can agree under reflection. If the **signed** direction of travel is also known and $\delta>0$, the last difference recovers $D_i$ since $H_i-H_{i-1}=2D_i(\pm\delta)-\delta^2$. At an unannounced turn, starting at the middle and returning gives $0,\delta^2,0$ instead of $0,\delta^2,4\delta^2$.

**At the middle a turn can go unnoticed.** Start with unequal positive gains $U,V$ on the two legs. Use the [nine cubic gains](../../../../src/cubic.rs) in either slot, including reciprocals. Normalize by [splitting the odds](../../../../src/split.rs) $U/V$: $c=U/(U+V)$. Inverting **both** gains exchanges the shares. This uses their scalar actions, not their full registers.

Move the odds to unity, on to their reciprocal, then retrace. Compare returning to the original odds instead of crossing unity, then retracing. Use opposite log odds on the differing excursion. The start and finish agree, and **every** gap between the three marks agrees at every instant. No faster sampling of those gaps can tell a crossing from a bounce. One extra split inside a gap can. The record does not imply a mechanism forcing switches.

On this trip choose equal **log odds** steps, not the least-cost clock. For odds $r=c/(1-c)$ the gap gives $Y=1/q-2=r+1/r$. With a constant step factor $k$ the two terms advance by $k$ and $1/k$, so

$$
Y_{i+1}=(k+1/k)Y_i-Y_{i-1}.
$$

Even the bounce at unity obeys this law: the two neighboring readings agree at $k+1/k$ around $Y_i=2$. For $k\ne1$, reversing one step away instead returns to 2 when continuation predicts $k^2+1/k^2>2$. The timing can reveal a reversal away from unity, not a switch of sides at unity.

More precisely, continuity fixes the side on each connected stretch with $q<1/4$ once one side is known there. If reflection is allowed independently on $m$ such stretches not fixed by the endpoints, there are $2^m$ possible tracks: keep one bit per stretch. A differentiable crossing with nonzero speed rules out a bounce there; a stop need not. The symmetry also depends on repeating the cut. For example, bisect just the left child instead and the first gap is $c/2$, revealing the side immediately.

### Which leg should advance next?

**Start with equal legs.** Someone multiplied one by the golden gain $\varphi$. You must multiply one leg by $\varphi$ again. Will both neighboring gaps between the three marks end up at least a fifth of the edge wide? **Yes, either move works.** Ask for even slightly more and you need to know which leg moved.

Switch legs and the odds return to 1, giving a gap of $1/4$. Repeat and the odds become $\varphi^2$ or its reciprocal. Since $\varphi^2+\varphi^{-2}=3$, the gap is exactly $1/5$.

For any known gain $k>0$ applied to one leg per tick, keep the last two gap readings in the form $Y=1/q-2$ above. You can predict **both** moves without finding the cuts:

$$
q_{\rm switch}=q_{\rm old},\qquad
q_{\rm repeat}=\frac1{2+(k+1/k)Y_{\rm now}-Y_{\rm old}}.
$$

Switching scales both legs alike over the two ticks. Repeating uses the recurrence, whose coefficient is unchanged for a right-leg step $1/k$. At or below the smaller forecast either leg works. Above the larger neither works. Between them, including the larger, only one works. Equal legs now or $k=1$ leave no such choice.

**Keep the last leg's label** to turn “switch” or “repeat” into “left” or “right”. Without it, exchanging the initial legs and every action preserves the entire gap record but swaps the required button. Reading the same gaps again cannot help. One finer split does: compare $cq$ with $q/2$. For $k>1$ multiply the smaller leg to maximize the gap; for $k<1$ multiply the larger. Either way brings the log odds closest to zero. After acting, save your own choice for next time.

If a miss is allowed, [price the extra reading](../../../../src/paid_read.rs). In the golden example require $21/100$, give the two histories equal weight and charge four units for a miss. Guessing costs two in expectation; an exact, timely side reading removes that loss. Buy below two, not on a tie. A hard guarantee instead requires the label or the reading, regardless of price.

**Lost the log, or changed the gain?** One exact gap $q$ still gives both possible outcomes, just not their labels. Try a known gain $k$ on the left. Put $a=\sqrt{1-4q}=|2c-1|$ and $b=|(k-1)/(k+1)|$, the absolute [margin](../../../../src/split.rs). The smaller and larger gaps after the move are

$$
q_-=\frac{q(1-b^2)}{(1+ab)^2},\qquad
q_+=\frac{q(1-b^2)}{(1-ab)^2}.
$$

Substitute either cut $(1\pm a)/2$ in the update below. For $k>1$ the smaller gap means the left leg was heavier; for $k<1$ reverse that answer. With equal legs there's no side to find; unity never tells them apart.

If another subdivision is unavailable, use the move as a **reversible trial**. Require $q_-$ at least the safety floor and $q_+-q_->2e$ for absolute error at most $e$ on the new gap. These conditions are sharp. Run the gain monotonically and undo it on the same leg: the gap is smallest farthest from even odds, so the whole trip is safe. At a separation of $2e$ both outcomes can report their midpoint. Among reliable named gains minimize $2|\log k|$, the round trip in log odds.

Try the golden handoff above with a floor of $.21$ throughout and $e=.01$. Another blind golden move risks $.20$. Of the nine gains, only plastic and its reciprocal pass. Try **plastic on the left**. A valid report below $.23$ identifies the left leg as heavier, above $.23$ the right. Undo the trial, then multiply the originally lighter leg by golden: the gap finishes at $1/4$ either way.

At $e=.016$ no single named trial works at this floor. Lower the floor to $.205$ and supergolden works. These choices assume a stable split, exact gain and inverse, and a report inside one of the predicted error bands. Reject a report outside both.

**From a quantized reading to an action.** Instead of a noisy gap, take three rounded positions along a calibrated axis. An affine image is one example: $N$ pixels per unit edge, unknown translation, nearest pixel with ties toward increasing coordinates. No need to locate the ends. At $N=23$ subtract the two outer positions:

| Span | After undoing the trial |
|---|---|
| 9 or 10 | Multiply the right leg by golden. |
| 11 or 12 | Multiply the left leg by golden. |
| Otherwise | Reject the image under this model. |

One adjacent gap can read 5 in either case. The full span before rounding is $D=2Nq$; subtracting rounded positions gives its floor or ceiling. These sets first separate at integer scale 23 but **overlap again at 24**. At 24 even the whole triple can read $(0,5,11)$: put the first mark at $.15$ for the smaller gap or $-.47$ for the larger. These grids are not nested.

If both spans can read $j$, even keeping the middle mark cannot guarantee a decision. Place the outer marks symmetrically about $j/2$. Since $|D-j|<1$, they round to 0 and $j$ and the middle is at $j/2$ in both cases. At every $N\ge33$ the spans differ by more than two pixels, so the ambiguity is gone.

**Align before rounding.** For a known edge vector $v$, reading along a unit axis $u$ gives $N=|u\cdot v|$ in grid units. Take 16 entries of $23/4$. If the first mark is at $.05$ in each coordinate, both histories round to $(0,1,3)$ on **all 16**. No processing of those integers can pick the leg. At $.10$ the middle marks happen to separate, but the translation is unknown.

Instead, sum each outer mark’s raw components and divide by four **before** rounding. This reads along the edge at $N=23$, so the table decides for every translation.

**Let the first reading choose the second.** Suppose only the edge length 23 is known. Subtract the two rounded outer vectors and normalize their difference. Use that row to project the outer marks again while the trial is held still. In 16 dimensions **a span of 10 no longer decides** if the two projected positions are rounded separately.

Write $L=46q$ for the true distance. The rounded difference is off by at most one per coordinate, so the error vector has length at most $\sqrt d$ in $d$ dimensions. For $L>\sqrt d$ the learned row points to the same side as the true difference. Its perpendicular error accounts for the entire perpendicular part of the true difference, so the projected distance before rounding lies in

$$
[\sqrt{L^2-d},\, L].
$$

In 16 dimensions these bounds lie strictly between 9 and 10 for $q_-$ and between 10.5 and 11.5 for $q_+$. What you can decide depends on **where you round**:

- **Two positions.** Their rounded difference is a floor or ceiling. After undoing the trial, 9 means advance the right leg, 11 or 12 the left. At 10 **do not guess**. Reject other spans.
- **One contrast.** If the sensor can subtract the projected positions before rounding once, the original table works. With both raw vectors in hand, skip projection and compare their squared distance with $10^2$.

The tie is real. For $q_-$ start at zero and put the full displacement on axis one. For $q_+$ start at $-.48$ in every coordinate. Give the last 15 coordinates displacement $.95$ each and the first $\sqrt{L^2-15(.95)^2}$. Both triples round to $0,5,10$ on axis one and zero elsewhere. Both select axis one and repeat the same span 10, yet the required actions are opposite.

**One more pass only on a tie.** If the sensor can shift the grid, reread both projected positions with $1/2$ subtracted before rounding. Add the new span to the first. Since $R(x)=\lfloor x+1/2\rfloor$ gives $R(x)+R(x-1/2)=\lfloor2x\rfloor$, the sum is a floor or ceiling of twice the projected distance. At most 20 means right, at least 21 left. This needs fresh readings, not a shift of saved integers.

Spread the same edge equally across 144 coordinates, starting the first mark at $-.49$ in each. Even the larger span contributes only $46q_+/12$ per coordinate. All three marks round to zero. There is no row to reuse.

### Can the same clock run in a projective view?

**A cut names a line of possible weight pairs.** For $U,V>0$ draw the line through zero and $(U,V)$. This is one projective point $[U:V]$. Where the line meets $U+V=1$ read $(c,1-c)$. Go back by taking $[c:1-c]$. To recover the original weights keep their total too. Adding one unit to the left of $(1,1)$ or $(2,2)$ gives different cuts, $2/3$ or $3/5$. Multiplying that leg by $k$ needs no total: in either view the new cut is $kc/(kc+1-c)$.

The zero pair defines no line; $[1:-1]$ misses the unit-total chart. Zero legs give endpoint cuts, not finite log odds. [Keep both shares](../../../../src/split.rs) in floating point: subtraction can lose the smaller tail.

What stays fixed during the move? In $z=\log(c/(1-c))$ a left tick translates by $\log k$. Thus it preserves interval lengths measured by $dz=dc/[c(1-c)]$, not ordinary area widths in general. For $k\ne1$ there is **no invariant probability inside**: translates of $[0,|\log k|)$ by whole ticks partition the log line and must have equal mass.

Preserving that measure alone does not choose a pace. Require continuous motion and the same gain for every equal time increment. Log gains then add, forcing $z(s)=z(0)+s\log k$ for a unit tick. In the ordinary view this says **the gap sets the speed**: $dc/ds=q\log k$. The same rule applies in the local coordinates of every child.

Even a different fixed projective chart can supply the coefficient. Watch four successive cuts while repeatedly advancing the same leg, $k\ne1$. The [four-point invariant](../../../math/pump/unified.md#read-a-fixed-tick-from-four-points) of the diagonal step is $J=(1+k)^2/k$. Use **$J-2$** in the gap forecast. A reading at infinity is fine in homogeneous coordinates. This recovers neither the leg label nor ordinary widths from an uncalibrated view; the two gap readings must still be in edge units.

Replay both clocks and the leg decision: `cargo test --locked --offline --example cost_cut collective_cut -- --nocapture`. Each route prints fixed-edge cost first, then relative cost.

## Moving these boundaries into a ball

For concentric shells of a uniform solid unit ball the fraction inside radius $r$ is $u=r^3$. Applying $r=u^{1/3}$ to either completed three-child construction preserves boundary equality at every level by monotonicity. Moving from projected unit disk to unit ball sends the two original radii to $t$ and $t^{1/3}$. These are shell boundaries. At the outer spherical surface every interior concentric shell has zero trace. Assigning golden areas to labeled parts of that external surface requires an angular or other geometric partition in addition to the radial quantile. A proof about one radial coordinate alone does not pick those boundaries. [Surface and volume measurements in the ball](../../cameras/extension-boundaries.md)
