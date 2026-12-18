# What changes when the surface or the bulk uses reciprocal odds?

All 81 ordered pairs of Morph's nine distinct factors can divide the same solid ball into three labeled pieces with the requested exterior areas and volumes. **The original straight cut cannot do it for 36 of the pairs.** Among golden surface and plastic bulk, reversing both works with the original profile; reversing only one does not. It is the profile that fails, not the partition.

## Keep the labels fixed

Use the [original convention](ring/ball.md#give-every-physical-piece-its-golden-exterior-and-plastic-bulk). For positive odds $m$, let $x=1/(1+m)$. Give $A$ the $x$ side. Split the remainder at the same odds, giving $C$ the $x$ side and $B$ its complement. In physical order the triple is

$$T(x)=(x,\ (1-x)^2,\ x(1-x)).$$

Inverting the odds at both binary decisions in **one** layer replaces $x$ by $1-x$. This always preserves the mass of $C$, whose path uses one choice of each kind; it transfers $1-2x$ from $B$ to $A$. It is not a permutation in general. Mirroring a finished line would reverse $A,B,C$ without changing their widths; reciprocating each finished width and renormalizing defines yet another rule. Interchanging the surface and bulk families just interchanges which triple area or volume sampling sees. None of these operations is the inverse map that decodes a label and its within-cell coordinate.

| Factor at either layer | A | B | C |
|---|---:|---:|---:|
| Golden | .381966 | .381966 | .236068 |
| Reciprocal golden | .618034 | .145898 | .236068 |
| Plastic | .430160 | .324718 | .245122 |
| Reciprocal plastic | .569840 | .185037 | .245122 |
| Unity at both cuts | .500000 | .250000 | .250000 |

The golden equality is specific: $A=B$ requires $x=(1-x)^2$, with only the golden smaller share in $(0,1)$. $B=C$ requires $x=1/2$; $A=C$ is impossible there or at any other interior $x$. Thus the [three-port contact](heartbeat.md#what-a-third-ball-reveals) that swaps $A,B$ without changing area is still possible with golden surface and **either** plastic bulk. With reciprocal golden surface it is still an invertible exchange, but no longer area-preserving. With plastic surface all three patches have different areas in either orientation. With unity one can swap $B,C$ invisibly to an area-only observer. True equal thirds need a different first split: take $1/3$ first, then halve the remainder.

For any positive triples, mapping the label and its relative position from chart to chart is reversible. It scales length on label $i$ by $T(u)_i/T(v)_i$ going from bulk rank to surface rank. The factors cancel around a loop of consistent charts; changing a seam permutation need not cancel. Reversibility alone promises neither unchanged label probabilities nor a return period for repeatedly restacking pieces against fixed cuts.

On a [fixed rim](../phase/reciprocal-rims.md), forward and reciprocal golden have the same mean rank travel under reversal of the three pieces, but only the reciprocal has an exact two- or three-lap clock.

## Can the legs supply the flip?

**Yes, if the two ends each offer the other the same fraction.**
Give a link any of the [nine named odds](../handbook/scales.md#kernel)
$m$. From endpoints $A,B$ mark a fraction $x=1/(1+m)$ of the way
toward the other end, **keeping the labels**:

$$
A'=A+x(B-A),\quad B'=B+x(A-B),\qquad
B'-A'=\frac{m-1}{m+1}(B-A).
$$

No origin enters. The midpoint stays put and the directed gap scales by
the existing [split margin](../../proofs/split.md) $g(m)$. For plastic
this is exactly the [middle subedge](heartbeat.md#can-two-neighbors-split-an-edge-without-choosing-a-first-end):
$g(\rho)=\rho^{-2}-\rho^{-3}=\rho^{-7}$. No power identity is required
for the other legs. Use the rule recursively on any child. With a fixed
nonunity factor the three unoriented widths are
$\min(x,1-x), |g(m)|, \min(x,1-x)$; at unity the cuts coincide,
leaving two equal halves and zero central span.

**A clock without a separate phase counter.** Take the labeled gap as
the input to the next link. Around three fixed links let
$G=g(m_1)g(m_2)g(m_3)$. The directed span after each lap satisfies
$D_{n+1}=G D_n$. For $G<0$ the labeled ends alternate sides of their
midpoint, so the same end cannot lead on consecutive laps. The size
shrinks: only the **order** repeats. For $G>0$ it never switches.
Any unity link erases the direction. If the host sorts the marks after
every link, it also loses the sign.

Reciprocating one leg swaps its marks, not its unordered pieces.
Thus for nonzero $G$ two loops can give identical widths forever and
opposite first returns. At a fixed sign both predict
$D_{n+2}=G^2D_n$; flip one leg only on the second lap and the answer
changes sign. Reciprocating the odds does **not** undo a contraction.
This is a rule for passing an interval between contacts, not evidence
that the contacts move by themselves.

[Replay](../../../viz/src/scene/tree/exchange.rs) all ordered triples of
the ten station labels (unity twice), comparing the two actual cuts with
the margin forecast:
`cargo test --locked --offline -p morph-viz --lib scene::tree::exchange`.

## How many marks settle the order?

**Follow one end, not the width.** Suppose each leg has a known integer
charge from $-2$ to $2$ but an independently chosen, hidden orientation.
You can run any contiguous block on a fresh unit interval, paying once
to read where its tagged start $A$ finishes toward $B$. The choices must
stay fixed across trials. This reads net displacement, not path length.
Without a trial you already know the width and whether the ends coincide.

```sh
cargo run --locked --offline --example oriented_shells -- --handoff .005 1,1,1
cargo run --locked --offline --example oriented_shells -- --handoff .005 1,1,1 .49 .57
cargo run --locked --offline --example oriented_shells -- --handoff .005 1,1,1 0,2,3,1.975 .57
```

The first command plans. The next two read the same order, **B then A**.
The first two plastic legs together keep the order; the last swaps it.
For block width $w=\prod |g(m_i)|$, the midpoint stays fixed, so the
two possible readings are $(1-w)/2$ and $(1+w)/2$. With absolute error
at most $e$ they separate exactly when $w>2e$. At equality both can report
one half. Here $\rho^{-14}>.01$ but $\rho^{-21}<.01$: one long trial
can fail and three single-leg trials cost one too many. The command also
requires disjoint bands after binary64 rounding. It rejects readings
outside both bands; a missing trial leaves the order open.

**Why the longest reliable prefix wins.** Repeat it on the remaining
legs. Any shorter subblock of a reliable block is reliable. Even if
overlapping or adaptive trials are allowed, every leg must be covered
by a reliable block in the worst case: let every unreliable trial report
one half. Flipping an uncovered leg preserves all those answers but
changes the final order. The longest prefix reaches at least as far as
any first covering block. At each new frontier, trim any overlap from
the next covering block; again the greedy choice reaches at least as far.
The resulting disjoint blocks suffice by counting swaps modulo two.
If one leg alone fails, no block can resolve it at that precision.
Unity is different: the two ends actually merge, regardless of other legs.

## Can I switch lenses mid-trial?

**With the original edge and its midpoint still marked, yes.** In the
[viewer](../../../viz/docs/views.md#camera-panel-and-labels), switch **Ortho**
to **Persp** and back without refitting. The scene keeps depth. At eye
depth $d>0$ and target distance $D$, multiply both orthographic coordinates
relative to the canvas centre by $D/d$; undo with $d/D$. A pixel alone
cannot do this: two points along the same sight line agree in Persp but
can split in Ortho. A finite point represented by the homogeneous line
$[p:1]$ still has all its coordinates; projecting to a pixel throws one away.

For an image alone, take one varying screen coordinate along a visible
straight edge. Read **A,M,B,P**: original ends with their original midpoint
between them, then the tagged end after the block, all through the same
lens. **M is a projected mark, not the average of the image ends.**
For any nonsingular projective chart $h$ finite along the edge,
$h(t)-h(s)$ is proportional to $(t-s)/[(ct+d)(cs+d)]$ with the same
constant throughout. Taking a cross-ratio cancels these factors:

$$
\frac{t}{1-t}=\frac{P-A}{B-P}\frac{B-M}{M-A}.
$$

This recovers the ordinary fraction $t$ in either screen orientation.
The third command uses $h(t)=6t/(1+t)$: raw $1.975/3$ suggests a swap,
but calibration gives $1.975/(6-1.975)$, a keep. The error budget applies
**after** conversion, including measurement and rounding, not in pixels.
End-on images with coincident marks cannot calibrate. Even fixing both
ends leaves $t\mapsto kt/(1-t+kt)$ free for $k>0$ without the third mark.

On this calibrated line each leg acts by $f_g(t)=1/2+g(t-1/2)$.
Apply $h f_g h^{-1}$ in the image and adjacent chart changes cancel.
Thus every intermediate read agrees, not just the final one. The midpoint
and cross-ratio survive; raw lengths and uniform screen density need not.
For $g=0$ the physical step has no inverse even with a perfect camera.

### What if I saved only one endpoint depth?

**For a non-end-on straight edge, one positive eye-depth stamp suffices.**
Keep the two calibrated image rays and the projected physical midpoint.
Write $r_A=(u_A,v_A,1)$ and $r_B=(u_B,v_B,1)$ in the same camera frame.
The endpoints are $z_A r_A,z_B r_B$. Perspective divides the midpoint by
its depth, so its projected position is
$(z_A r_A+z_B r_B)/(z_A+z_B)$. On either varying screen axis its
fraction from $A$ toward $B$ is therefore $q=z_B/(z_A+z_B)$.
Recover $z_B=z_A q/(1-q)$, then project both reconstructed endpoints
through the orthographic lens. The camera calibration and the identity
of the marked physical midpoint must still be known.

Scaling the edge about the eye leaves all three image marks unchanged
but can change the orthographic length, so the marks alone do not fix
the scale. In an end-on image the endpoint rays coincide; even knowing
$z_A$ leaves $z_B$ free. If the caller only needs to tell which side of
the midpoint a mark is on, the [image-only comparison](#which-end-leads-if-i-only-have-pixels)
already answers that question without the stamp.

With exact $z_A$ and an admitted interval for $q$, intersect that
interval with $(0,1)$ and map its surviving endpoints. The depth map has
derivative $z_A/(1-q)^2>0$. A band reaching $q=0$ has infimum zero,
not a zero-depth point; a band reaching $q=1$ gives no finite upper
depth. A band disjoint from $(0,1)$ is inconsistent. This treats
uncertainty in the fraction, not independent pixel error or a
misidentified midpoint.

The [camera check](../../../viz/src/camera.rs) compares recovered edges
and depth limits with direct projection:
`cargo test --locked --offline -p morph-viz --lib camera::tests::changing_lenses`.

#### Settle a signed clearance from the transported marks

**Pass if every compatible signed clearance is at or below the limit.**
For an oriented orthographic gauge $g=(g_x,g_y)$ in the image plane,
project the difference of the reconstructed endpoints onto $g$:
$z_B(g\cdot r_{B,xy})-z_A(g\cdot r_{A,xy})$. Map both depth bounds, swapping
them when the coefficient of $z_B$ is negative. If it is zero, the gauge
is constant even when the depth is unbounded. A lower bound equal to the
limit rejects only when the bound is open. Otherwise a band allowing
both pass and reject is unresolved. An unbounded interval can still lie
wholly on one side of the limit.

```text
marks 7 3 1 2 2 4 4 4 1 2 3 4
depth 7 3 2
gauge 1 0 1 3
```

After exposure and calibration version, `marks` lists the two rays as
integer triples `(u,v,w)` standing for `(u/w,v/w,1)`, then the inclusive
lower and upper midpoint fractions as numerator/denominator pairs.
`depth` repeats the stamps and gives $z_A$ in integer millimetres.
`gauge` gives the oriented unit axis as `(gx,gy,gden)` with a common
denominator and an integer limit in millimetres. Ray and axis triples
and fractions use signed 16-bit fields with positive divisors;
depth and limit use signed 32-bit fields. Stamps are unsigned 64-bit
integers. The supplied marks and depth must share one held exposure and
calibration. The sender certifies the actual physical midpoint fraction
band; the example does not infer one from uncalibrated pixels.

The sample spans 1 to 5 mm and is unresolved at 3 mm. Replacing the
fraction band by the exact $2/3$ gives 3 mm, a pass. Doubling both
physical endpoints leaves all image marks intact but doubles the depth
stamp and gives 6 mm, a rejection. Inconsistent stamps, invalid geometry
and an end-on edge do not become a wide but valid fraction band.

Run `cargo run --locked --offline --example clearance_gauge -- marks.txt`
or pass `-` for stdin. Omit the path to replay the table above.
`cargo test --locked --offline --example clearance_gauge` checks against
direct 3D projection, including signed and unbounded cases.

## Which end leads if I only have pixels?

**Compare the tag with the projected midpoint.** No depth, endpoint
positions or conversion to travel fractions required. Pixels are just
one example: use any number of channels that are strictly monotone or
constant along the edge and unchanged during the trial. Give the charges,
then for each channel give the initial direction from $A$ to $B$
(`+` increasing, `-` decreasing, `0` constant) and independent closed
ranges for the midpoint $M$ and moved $A$ called $P$. Include rounding
in the bounds. Use the image of the original midpoint, not the average
of the two screen positions.

```sh
cargo run --locked --offline --example oriented_shells -- --order 1,1,1 + 99,101 101,103
cargo run --locked --offline --example oriented_shells -- --order 1,1,1 + 99,101 100,103
cargo run --locked --offline --example oriented_shells -- --order 1,1,1 + 99,101 100,103 - 4,4 3,3
```

The first gives **B then A**. The ranges touch at 101, but $P=M$ is
impossible: none of the three legs has zero margin and this axis varies
strictly along the edge. So $P>M$: the tag crossed. A unity leg (charge
`0`) really merges the ends; an end-on view only merges their images.

The second leaves **both orders possible**. Take $M=100.5$ and
$P=100.5\pm0.25$. Both fit. An orthographic edge of initial screen
width $\rho^{21}/2$ produces exactly these two offsets after three
plastic legs if one orientation is reversed between trials.

The third adds a decreasing axis. Here $P<M$ forces **B then A**.
Each varying axis needs just two comparisons: $P>M$ is possible iff
$P_{hi}>M_{lo}$, and similarly for $P<M$. Keep only orders allowed
on every axis; disagreement rejects the readings. Two ambiguous axes
cannot rescue each other with these inputs. For either allowed order
pick compatible offsets on each axis, then use an orthographic edge
with component magnitudes $2|P-M|/|G|$. A known slope, scale or
correlated errors would be extra information. The shortcut skips
calibration for **order**, not for distance or identifying the marks.

**For a noncollapsed edge carry two bits per group:** can keep, can swap.
Combine readings of the *same trial* by AND on each bit, in any order.
Both bits set means undecided; neither means inconsistent. All four
answers occur, so a single bit cannot report them. In an orthographic
view a leg along the depth axis has constant horizontal and vertical
coordinates. Keep the third coordinate and the same comparison can
decide it. This saves reconstructing the scene; it does
not establish a runtime speedup.

**Two reports of a swap mean swap. Two successive swaps mean keep.**
The same record $(k,s)$ can filter evidence about this trial or move an
incoming order $(a,b)$ through it. For the latter, keep each possible
incoming order if $k$ and reverse each if $s$. The outgoing possibilities
are $((k\land a)\lor(s\land b), (k\land b)\lor(s\land a))$.

```sh
cargo run --locked --offline --example oriented_shells -- --order 1 + 0,0 1,1 + 0,0 1,1
cargo run --locked --offline --example oriented_shells -- --order 1 + 0,0 1,1 then 1 + 0,0 1,1
```

Use `then` for independently measured blocks, each tested on a fresh
edge in its own starting order. A collapse anywhere erases order.
The transfer assumes any surviving choices across blocks can occur
together. Two independent unknown choices still leave both orders open.
But **repeating the same unknown choice twice forces a keep.** Prefix
the charges with `2x` to apply the block twice using the same hidden
orientations. Supply readings for **one pass**, not the result of two.

```sh
cargo run --locked --offline --example oriented_shells -- --order 1 + 0,1 0,1 then 1 + 0,1 0,1
cargo run --locked --offline --example oriented_shells -- --order 2x1 + 0,1 0,1
```

Any positive even count preserves order if a noncollapsed pass is
possible; an odd count gives the one-pass answer. The width still
shrinks. Reuse is a fact the host supplies, not something two identical
readings prove.

## Which interfaces can the ball actually hold?

Let $u$ be the first exterior share and $v$ the first bulk share. At the root let $X=r^3$, uniform under volume sampling; inside a child use its own cumulative radial volume rank instead. The old shell fraction $c(X)=u+4(v-u)(1-X^{1/3})$ is monotone. Its endpoints are $4v-3u$ at the center and $u$ at the exterior. Consequently it is a legal fraction everywhere **if and only if** $0\le4v-3u\le1$. An endpoint outside the interval also fails on positive-volume shells near the center. Clamping without refitting changes the integral and misses the requested volume.

`cargo run --locked --offline --example oriented_shells` prints $4v-3u$ for all 81 ordered pairs of the nine first shares and marks the 36 that fail. Golden surface with reciprocal plastic bulk needs $1.1335$ at the center. `cargo test --locked --offline --example oriented_shells` checks that count and that figure. It also checks that reversing both layers keeps the golden/plastic pair legal while reversing one does not, and that the quadratic profile below has $0.123<a<0.877$ for every pair.

For the failure cases use a member of the [existing power-profile family](../cameras/optimal-profile.md#maximum-information-under-monotone-coverage):

$$c(X)=a+(u-a)X^2,\qquad a=(3v-u)/2.$$

It ends at $u$ and integrates to $a+(u-a)/3=v$. All nine first shares lie between .3119 and .6881, so $0.123<a<0.877$ for **every** ordered pair. Both children stay present throughout the interior. This is a witness of feasibility, not a claim that a quadratic minimizes steepness. More generally $X^k$ with $a=v+(v-u)/k$ works for any interior shares for sufficiently large $k$.

For either profile write $G(X)=\int_0^X c(t)\,dt$. The child's new rank is $G(X)/v$ on the first side and $(X-G(X))/(1-v)$ on the other. Resetting the rank makes the next integral the same in each parent; the exterior still has rank one. Take the second cut in the remainder, putting its opposite side first. Induction now gives bulk and exterior word masses equal to products of their respective triple entries, at every complete depth. Merely flipping labels at every node of an existing tree need not produce the new three-piece geometry: the child that is subdivided has also changed.

## What does one letter tell an observer?

Draw a point uniformly by volume and record its letter. Predicting the letter from exterior area instead of bulk mass changes the expected log loss. Asking whether the point is inside the inner half of the ball by volume is a different question: the answer also depends on the internal surface.

The excess log loss is the divergence $\sum_i q_i\log_2(q_i/p_i)$ for true bulk probabilities $q$ and predicted surface probabilities $p$. It is zero exactly when the distributions agree (on their support). An observed letter’s information about radius requires the joint distribution with radius, not just these two marginal vectors.
