# What one ball can build from another

Start with a signed reading from each of two pieces. Couple them by taking their mean under a named measure. The parent can supply that mean wherever a child could supply a reading. If we also keep their difference and the weights, we can take the parent apart again. The golden surface and plastic bulk give two specific ways of reading this same construction.

## Follow one piece home

Take the points $(0.6,0,\pm0.4)$. They share a vertical chord of half-height $H=\sqrt{1-0.6^2}=0.8$ and hence a bulk percentile $v=1-H^3=0.488$. In piece B their relative position is $u=(v-\rho^{-3})/\rho^{-4}$. On the golden surface the corresponding percentile is $s=\phi^{-2}(1+u)$. Both points therefore emerge at the same $(\sqrt{1-z_s^2},0,z_s)$, where $z_s=1-2s\approx0.1000$. Their chord depths $z/H=\pm1/2$ distinguish them.

Transmit the surface position and signed depth along its chord. Those two coordinates recover the point; one bit suffices only if the point is promised to be one of the two listed twins.

## Use the result as another child

Let $g=\phi^{-2}$ be the smaller inherited-surface share and $p=\rho^{-3}$ the smaller bulk share. Put the two depth readings $L=+1/2,R=-1/2$ on the corresponding children as constant scalar fields. Both have the same units. A curved partition of the 3-ball realizes these two simultaneously prescribed shares. The construction specifies how each exterior patch continues into the interior. [Shared physical interfaces](ring/ball.md#one-explicit-family-of-shared-interfaces)

| Operation | Reading |
| --- | ---: |
| Read the two children under the plastic bulk measure, $B=pL+(1-p)R$ | $-0.069840291$ |
| Read the same children on the golden exterior, $S=gL+(1-g)R$ | $-0.118033989$ |
| Take the first parent’s bulk reading as a child beside the third depth $+1/4$ | $+0.112417593$ |

The last row also comes from a single weighted sum on three leaves with masses $p^2,p(1-p),1-p$. Those masses sum to one. Keeping one contrast per merge lets the inverse recover all three depths. For a parent of weight $p$ on the left, mean $B$ and contrast $D=L-R$, recover $L=B+(1-p)D$ and $R=B-pD$.

**Cover has its own job.** Give one neighbor access to the first two leaves and another to the last two. Their shared middle leaf has mass $p(1-p)=0.245122334$ and moment $-0.122561167$. Adding the two reported moments gives $-0.010143573$. Subtract the shared moment once and the parent is $+0.112417593$. Losing the identity of the overlap changed even the sign of the result. These are moments computed with the same global weights. For locally normalized means, the receiver must also know each covered mass. Matching labels need a common source and calibration.

## Can two averages replace the contrast?

Keep the skin weight $g$ fixed and set the bulk weight $a$ to $p$ or
$1-p$. For the **same two constants** $L,R$,
$$
\widehat{L-R}=\frac{B-S}{a-g},\qquad
\operatorname{sd}(\widehat{L-R})=\frac{\sigma\sqrt{2(1-c)}}{|a-g|},
$$
where the two additive errors have standard deviation $\sigma$ and
correlation $c$. The table uses independent errors ($c=0$).

| Which child the bulk reader emphasizes | Absolute difference in weights | Condition number (2-norm) | Contrast noise |
| --- | ---: | ---: | ---: |
| Same as the skin reader | $0.048194$ | $21.48$ | $29.34\sigma$ |
| Opposite, with the skin reader held fixed | $0.187874$ | $5.34$ | $7.53\sigma$ |

Changing both labels only negates $a-g$. Changing **one measurement**
increases its magnitude: the signed imbalance for odds $m$ is
$c_m=(m-1)/(m+1)$, with $c_\phi=\phi^{-3}$ and $c_\rho=\rho^{-7}$.
The aligned gap is half their difference; the opposed gap is half
their sum.

**Keep the original reader if switching loses enough common noise.**
If the new errors are independent, the aligned pair does better when
$c>1-((p-g)/(1-p-g))^2$. A shared additive drift cancels exactly in
the contrast but shifts both recovered levels by the full drift.

**If the skin and bulk can differ**, leave the skin at zero and put
$(1-a,-a)$ in the bulk. Both readings still vanish, but the bulk
contrast is one. Measuring the unchanged bulk again with the other
weight recovers its two values, not the skin’s. Two more independent
scalar equations are necessary, and one contrast per measure suffices.

### Which paths disappear under recursion?

At depth two put $+1$ on leaf 01, $-1$ on 10, and zero elsewhere. With the same left share $a$ at both levels, both middle leaves have weight $a(1-a)$. The reading is zero for **every** $a$. Use plastic at the first split and golden at the second and it becomes $p-g$. Exchange the roles of the levels and it becomes $g-p$. Reading two fixed instruments in reverse chronological order leaves their outputs unchanged. The experiment changes their weights at different tree levels.

At depth $d$, every repeated-share reading groups paths by their number $k$ of left turns, with coefficient $a^k(1-a)^{d-k}$. Even sweeping the dial continuously gives at most $d+1$ independent class sums out of $2^d$ leaf values. The $d+1$ weight polynomials are independent, so the ideal sweep attains that bound. Independently choosing either instrument at *every level* supplies a square tensor product with $2^d$ readings. For the aligned parameters its condition number grows as $21.48^d$, already about $9{,}916$ at depth three. These results specify which measurements a programmable tree would have to make. Two fixed total sensors supply only two numbers.

### What distance do the two orders measure?

Let $T_{ab}(x)$ be the root reading with share $a$ at the root and $b$ in both children. Keep the **same four real leaf values**, labels, unit and sample for both reads. Subtracting the two orders cancels the endpoint leaves: they have weights $ab$ and $(1-a)(1-b)$ in both. The middle weights exchange places, leaving

$$C(x)=T_{ab}(x)-T_{ba}(x)=(a-b)(x_{01}-x_{10}).$$

This is interference in a concrete sense: equal contributions cancel, and the signed remainder measures one contrast. It is not motion followed by its inverse. On `(0, +1, −1, 0)` the two readings are $a-b$ and $b-a$; their difference is $2(a-b)$.

Compare two states by $d(x,y)=|C(x)-C(y)|$. Absolute difference gives symmetry and the triangle inequality. For $a\ne b$, the distance is zero exactly when the two states have the same middle-leaf contrast. Thus $d$ is a **metric on those observable classes**, and only a **pseudometric on four-leaf states**: for example, changing the first leaf alone costs zero distance. At $a=b$ all distances vanish. Expressing every leaf in hundredths multiplies distances by 100 without changing which pairs are distinguished. The [two-sided morphic-number theorem](../../atlas/frame.md#frameturn--two-sided-numbers-and-half-turns) singles out golden and plastic by a property of powers; it does not select the physical unit for $x$.

Keeping both mixed readings instead of their difference retains more, but still misses states. Compare zero with $((1-a)(1-b),0,0,-ab)$ for interior shares: the endpoint contributions cancel in **both** orders. With all four readings $T_{aa},T_{ab},T_{ba},T_{bb}$, take pairs with the same inner share and invert the two root means, then invert each pair of child means. Each two-reader matrix has determinant $a-b$. For unequal shares this separates every real four-leaf state: the largest absolute difference among the four readings is a metric on the leaves. It is one choice of distance, not a unique length or evidence of an advantage over direct leaf measurements.

Run `cargo run --locked --offline --example ordered_readers` ([Rust witness](../../../examples/ordered_readers.rs)). The first pair uses plastic and golden; the quarter-share control tests the same inverse without either named constant. The mixed readings of the blind endpoints cancel algebraically; the residual printed below is floating-point error. The full inverse checks each coordinate to $10^{-12}$ before rounding.

```text run=1 from="plastic/golden:"
plastic/golden: AB 0.048193698, BA -0.048193698; distance from zero 0.096387396, in hundredths 9.638739550
  blind endpoints vs zero: mixed max 6.939e-18; all four max 0.011813352
quarters: AB -0.500000000, BA 0.500000000; distance from zero 1.000000000, in hundredths 100.000000000
  blind endpoints vs zero: mixed max 0.000e0; all four max 0.093750000
625 four-leaf states recovered per pair before rounding; all four rounded named readings miss the unit impulse at 01.
```

A rounded unit impulse can disappear on every port. Full rank before rounding does not recover discarded precision.

### Exactly what is blind on the 8-, 13- and 21-leaf frontiers?

Extend the two orders by alternating golden and plastic by depth, on the **same labeled tree**. A left edge costs one frontier unit and a right edge costs two; stop a branch when the remaining budget first reaches zero or below. Budgets 4, 5 and 6 give 8, 13 and 21 leaves, numbered from 0 in left-to-right order. This fixes the tree, not a unique way to arrange that many leaves. Use unrounded readings and signed **integer** leaf edits.

Each exact reading belongs to the degree-six field \(\mathbb Q(\phi,\rho)\): the degree is divisible by 2 and 3 and at most their product. Expand the two readings in the six basis coordinates \(\phi^i\rho^j\) for \(0\le i<2,\ 0\le j<3\). The resulting twelve-row integer matrix tests equality of the two algebraic readings without pretending an ordinary scalar sensor supplies six independent measured words. Its integer kernel is:

| Leaves | Rank | Kernel rank | Leaf indices that can change invisibly | Minimum extra direct leaf reads (one choice) |
| ---: | ---: | ---: | --- | --- |
| 8 | 7 | 1 | 2, 5 | 5 |
| 13 | 9 | 4 | 2, 3, 4, 5, 7, 8, 9, 11 | 5, 8, 9, 11 |
| 21 | 11 | 10 | Every leaf | 5, 8, 9, 11, 13, 14, 15, 18, 19, 20 |

Write \(e_i\) for a unit edit at leaf \(i\). The basis for 8 leaves is \(e_5-e_2\); for 13 add \(e_8-e_3,\ e_9-e_4,\ e_{11}-e_7\). For 21 add \(e_{13}-e_2,\ e_{14}-e_6,\ e_{15}-e_7,\ e_{18}-e_7,\ e_{19}-e_{12}\), and the non-pair relation
\[
e_{20}+e_0+e_1+2e_2+e_3+e_4+e_6+e_7-e_{10}-e_{12}-e_{16}-2e_{17}.
\]
Thus endpoint-only blindness is false even on the smallest frontier; at 21 leaves the final relation also reaches both endpoints. The listed probes read the identity matrix on these basis vectors. Subtracting the basis vectors with the measured integer coefficients leaves an edit with zero in the augmented full-rank map. This proves the basis spans the **integer** kernel. Each additional direct leaf read (or rational linear scalar read) can remove at most one rank of ambiguity, so one is sufficient only at 8 leaves. At 13 and 21 the minimum is four and ten, respectively, on the same frozen leaf state. This is not a lower bound for arbitrary encoders or a guarantee after rounding.

Replay `cargo test --locked --offline --features experimental --example ordered_readers mixed_tree_integer_kernel_and_minimum_probes -- --nocapture` for exact columns, basis and the augmented Smith ranks.

### What does it cost to stay receptive to the other direction?

A deliberate look away can reveal a change the active port cannot see. A fixed period does this too. The question is whether the extra amplitude collected pays for the missed samples and port changes.

Run `cargo run --locked --offline --example reader_reserve` ([Rust caller](../../../examples/reader_reserve.rs)). The two reader rows are $r_g=(g,1-g)$ and $r_p=(p,1-p)$, using the smaller golden and plastic shares. Move the source by $h=(1-g,-g)$: $r_g\cdot h=0$ but $r_p\cdot h=p-g$, the signed coefficient of $r_p\wedge r_g$. One port can be perfectly steady while the other changes. Both return $t$ on $(t,t)$; nonzero readings at both ports need not mean motion in two independent directions.

The **whole-step scale ladders** have a different kind of independence. If $\phi^m=\rho^n$ for integers $m,n$, the common value lies in fields of degrees two and three. Its degree divides both, so it is rational. Both generators are algebraic units (their monic minimal polynomials have constant term $-1$), so their positive rational common power is a unit too: it must be 1. Thus ladders anchored at unity share only that rung. They lie on one log-scale line, not on perpendicular spatial axes. Rounding intervals to ticks or capping them at 64 can and does produce the same timer.

**Observation contract.** Each tick pays for exactly one signed, rounded projection of the current two-child sample; it keeps the absolute amplitude actually collected. The scorer knows both projections. To isolate a change invisible from one port, the fixture uses the two-row inverse above to synthesize sources with prescribed responses; it does not supply the desired port to the reader. Magnitudes go from $(1,0)$ to $(1,2)$ and back. Signs alternate on different binary digits of the tick. Within a long visit the source spans two directions; that fact comes from the construction, not from two readings of different samples. Repeat for both port labelings, both starting ports and 64 offsets of the change after tick 256. These are **256 designed cases**, not independent field trials. No reset on departure or return.

**Decision before reading.** Keep a primary port, the last magnitude of each port, a countdown and a real-valued gap. Start with a read of each port. A change on the primary brings the next look forward; a strictly stronger challenger becomes primary. After a confirming probe the named clock grows its gap by a golden step if either last magnitude is zero and a plastic step otherwise. Round up only when scheduling; cap at 64 ticks. Doubling and fixed periods use the same feedback, sensor and state budget. *No reserve* still takes the initial comparison and checks again on visible change. An unchanged port never probes. The clock sees no future sign, change time or hidden dimension.

For the long visit, the replay pools approach, visit and return. Loss is amplitude left uncollected relative to the best port at each tick. The loss triple gives those three phases separately. A probe is a read; a change is a physical switch, including the switch back. Lags concern alignment **before** choosing the read; compare them with the missed-visit counts.

```text run=2 from="Visit(192):"
Visit(192): 256 cases; reads probes port-changes | lost amplitude before/away/back | worst alignment lag among hits, misses (away/back)
  FixedPort 155520 0 0 | [36800, 24576, 16384] | [0, 0] [128, 128]
  NoReserve 155520 384 640 | [384, 49152, 0] | [0, 0] [256, 0]
  Period(2) 155520 77696 154624 | [36736, 24448, 16256] | [2, 3] [0, 0]
  Period(8) 155520 20096 39552 | [9376, 6976, 4352] | [8, 3] [0, 0]
  Period(64) 155520 3184 5728 | [1396, 8824, 768] | [64, 3] [0, 0]
  Doubling 155520 6272 11904 | [2428, 9856, 1792] | [64, 3] [0, 0]
  Named 155520 9204 17516 | [2948, 11504, 2556] | [64, 3] [0, 0]
  net saving vs no reserve = 32528 amplitude counts - 16876 * price per port change
```

The last line is the break-even test: divide amplitude saved by extra changes for the largest affordable price per change. Period 64 collects more amplitude and moves less than the named clock on this visit. A common signal can eliminate the amplitude benefit while leaving the switching bill:

```text run=2 from="Common:" rows=0,2,7-8
Common: 256 cases; reads probes port-changes | lost amplitude before/away/back | worst alignment lag among hits, misses (away/back)
  NoReserve 155520 256 512 | [0, 0, 0] | [0, 0] [0, 0]
  Named 155520 5280 10556 | [0, 0, 0] | [0, 0] [0, 0]
  net saving vs no reserve = 0 amplitude counts - 10044 * price per port change
```

**Steady cost is not transient cost.** Compare the final loss component under a stationary signal, then the `away` misses on a brief visit. Sampling the stronger port once is not the same as aligning before the visit ends.

```text run=2 from="Steady:" rows=0,2,5,7
Steady: 256 cases; reads probes port-changes | lost amplitude before/away/back | worst alignment lag among hits, misses (away/back)
  NoReserve 155520 384 640 | [384, 0, 0] | [0, 0] [0, 0]
  Period(64) 155520 2676 5220 | [1396, 768, 512] | [0, 0] [0, 0]
  Named 155520 4228 8324 | [2948, 768, 512] | [0, 0] [0, 0]
```

```text run=2 from="Visit(16):" rows=0,2,5,7
Visit(16): 256 cases; reads probes port-changes | lost amplitude before/away/back | worst alignment lag among hits, misses (away/back)
  NoReserve 110464 384 640 | [384, 4096, 0] | [0, 0] [256, 0]
  Period(64) 110464 2096 3936 | [1396, 3608, 576] | [15, 3] [196, 0]
  Named 110464 4220 8140 | [2948, 3736, 1004] | [15, 3] [196, 0]
```

```text run=2 from="Visit(1):" rows=0,2,5,7
Visit(1): 256 cases; reads probes port-changes | lost amplitude before/away/back | worst alignment lag among hits, misses (away/back)
  NoReserve 106624 384 640 | [384, 256, 0] | [0, 0] [256, 0]
  Period(64) 106624 1916 3696 | [1396, 252, 516] | [0, 2] [256, 0]
  Named 106624 3496 6852 | [2948, 252, 544] | [0, 2] [256, 0]
```

Nor can the next sign be forecast on an unrestricted stream: keep the same past and next incumbent reading $+1$, and let the alternate read $+2$ or $-2$. A reserve buys bounded delay to the **next inspection** while the change persists. It does not bound arbitrary lost amplitude.

### Which splits of one recognize themselves?

For three labeled counts $(a,b,c)$ totaling 16, two ordered ends give $a$ and $a+b$, hence all three counts. Alternatively, read only lane A, rotate the labels left and read A again: the two observations give $a$ and $b$, so $c=16-a-b$. Rotation buys a second observation only if the rotation is known and the counts stay fixed between reads. Rotating a total-only sensor never reveals the split.

For $(3,5,8)$, $(4,4,8)$ and $(5,3,8)$ the four-slot ends are all $(1,2)$. Sorted shares detect the deformation but not the relabel. To distinguish only the start from the swap takes **one bit** (is $a<b$?); zero cannot suffice. Given the sorted shape and *all six* permutations of three distinct shares, three extra bits are necessary and sufficient in the worst case. Multiplying $(3,5,8)$ by two changes the raw total to 32 but changes no normalized observation, even with exact fractions. Distinguishing those two alternatives requires retaining at least one scale bit. Exact recovery on this grid does not identify arbitrary real weights or the route by which the split arrived. [Same bill, different service paths](../handbook/scales.md#does-a-centered-tie-buy-anything-on-the-next-request)

## What rounding hides in neighboring bytes

Two rounded means need not distinguish the original bytes. For example, $(128,128)$ and $(127,129)$ both report $(128,128)$ at the two stated weights: each weighted value lies within half a unit of 128. If both assign the same rounded value to two different pairs, then no decoder of those means alone can recover both. A literal left byte and a signed difference modulo 256 recover the right byte by subtraction.

#### How many bits does a late question cost?

The rank within the set of compatible byte pairs uses [Cover’s enumerative coding](https://isl.stanford.edu/~cover/papers/transIT/0073cove.pdf).

Run `cargo run --release --offline --locked --example ordered_readers -- --residual`. The sender keeps the two original bytes. It first sends the rounded mean, **before** learning whether the receiver wants $L>R$ or $L+R\ge255$. Among all pairs giving that byte, order pairs lexicographically by $(L,R)$. If their answers agree, send STOP; otherwise send MORE. The sender replies whether its rank is in the upper half (lower half size $\lfloor n/2\rfloor$); repeat on that half. The reply bits never depend on which question was asked. Certifying the answer from the surviving set, rather than trying to reconstruct the original pair, permits an early stop.

The wire model has shared weights, rank order, question menu and reliable synchronized one-pair frames. With $d$ refinements the complete bill is $8+d+d+1$ bits: first byte, requests, replies, final STOP. No packet headers, padding or round-trip latency are charged. Both sides can enumerate the alphabet locally; tables and interval searches are not free CPU or on-wire data. In addition to its 16-bit stored pair, the responding sender needs only its rank and current interval (or can rebuild these from the transcript). Compare a literal pair sent once (16 bits), left byte then STOP or MORE plus the entire right byte (9 or 17), and a sender **told the question** (one menu bit and one answer bit, 10 total with the same initial byte, 2 if it was never required). The last sender has different rights.

The replay checks both direct predicates on all 65,536 pairs, including equality and threshold ties, and reports exact worst cases for each weight. It then counts modeled bits on consecutive, nonoverlapping horizontal pairs from the [three synthetic planes](boundary-refinement.md) and a seeded uniform control. Equal and unequal pairs are counted separately. The half-weight mean answers brightness without refinement: its byte is at least 128 exactly when $L+R\ge255$. It does not likewise determine the direction of contrast.

**Same first byte, different price for the next question.** Compare `coarse-stops` for the golden mean. Each layout has the same byte histogram. Rows give totals over unequal pairs; worst cases in the headers are per pair and include requests and STOP.

```text run=3 from="golden: same first byte" rows=0-1,3,5,7
golden: same first byte, different left>right: [0, 0] vs [1, 0]; repeating it cannot decide
golden left>right: worst 27 bits including requests and STOP; largest class 415
  diagonal left>right changed: n=2048 coarse-stops=0 bits progressive=36816 raw-first=34752 raw=32768 informed-after-coarse=20480
  ramp left>right changed: n=2048 coarse-stops=0 bits progressive=37280 raw-first=34688 raw=32768 informed-after-coarse=20480
  weave left>right changed: n=2048 coarse-stops=0 bits progressive=24064 raw-first=34688 raw=32768 informed-after-coarse=20480
```

```text run=3 from="golden sum>=255:" rows=0,2,4,6
golden sum>=255: worst 27 bits including requests and STOP; largest class 415
  diagonal sum>=255 changed: n=2048 coarse-stops=1536 bits progressive=19888 raw-first=34752 raw=32768 informed-after-coarse=20480
  ramp sum>=255 changed: n=2048 coarse-stops=1536 bits progressive=19456 raw-first=34816 raw=32768 informed-after-coarse=20480
  weave sum>=255 changed: n=2048 coarse-stops=1072 bits progressive=21344 raw-first=34816 raw=32768 informed-after-coarse=20480
```

No changed pair here settles direction from the coarse byte alone. Yet refining for direction beats sending both bytes on the weave and loses on the ramp. For brightness the order reverses: the ramp needs fewer bits than the weave. The ordinary half mean settles brightness on **every** pair, as its worst case shows.

```text run=3 from="half sum>=255:"
half sum>=255: worst 9 bits including requests and STOP; largest class 511
```

### Build a new value and still be able to take it apart

For integer inputs $L,R$, let $d=L-R$ and $S=R+\operatorname{round}(g d)$ with a fixed tie rule. Then $R=S-\operatorname{round}(g d)$ and $L=R+d$. This inverse is exact; rounding at intermediate tree nodes still changes the root value.

A parent that accepts a rounded reading commits to rounding at that node. For $(1,5,2)$ the golden pair rounds to 3 and the plastic parent rounds to **2**. Applying the identical leaf weights $pg,p(1-g),1-p$ and rounding just once gives **3**. A host that requires agreement under regrouping can propagate mass and unrounded moment, with a specified arithmetic precision, until the final read.

## One finite message through the same ports

Let $\omega=e^{2\pi i/3}$. Choose the physical root $(0,-\omega,1,-\omega^2)/\sqrt3$ and agree on a phase origin, a representative for each line and the order of the four two-bit slots. The first observer already knows the root is one of the 72 at the center of its disk. The [four bases](../cameras/center-roots.md) contain three lines each, each line three axes, each axis two signs. The remaining candidates in this worked frame are the product of the as-yet unspecified choices.

| Beat | Two bits just received | What C now knows | Candidates left |
| ---: | --- | --- | ---: |
| 0 | — | The first equator reads center | 72 |
| 1 | 01 | Basis 1 | 18 |
| 2 | 10 | Complex line 2 in that basis | 6 |
| 3 | 01 | Real axis on that line, phases $+\omega$ or $-\omega$ | 2 |
| 4 | 01 | Sign chooses $-\omega$ and the signed root | 1 |

C rebuilds the frame from the root. Popping the stack sends the slots back as 01, 01, 10, 01, undoing the transfers in reverse order. A separate receiver can add the decoded root index modulo 72 to an occupied receipt; subtracting the index then restores the old receipt. This assumes a noiseless framed link.

Four two-bit slots distinguish up to 256 words; three distinguish only 64, fewer than the 72 allowed roots. This is a bound on distinguishable labels, not evidence for a preferred slot width.

### How close did we get to a morphic origin?

There is a constructive link through the neutral cubic $T^3=1$. Let each of three channels carry an integer polynomial in $T$ modulo $T^3-1$. Couple them by requiring their evaluations at unity to be the **same integer** for that message. Allow the integer to vary across messages. Evaluate at $\omega$ instead, and give the three complex coordinates equal metric weights. The shortest nonzero patterns come in two kinds: one active coordinate, or three active coordinates linked by a shared residue. They tie in length exactly at three channels, producing 18 axial and 54 mixed roots. Drop the shared reading and the shortest shell has only 18. The phase triple determines the shared integer modulo three. Fixing its residue in advance selects just one sector: 18 axial roots for residue zero, or 27 mixed roots for either nonzero residue. Recovering the original polynomial addresses also needs the integer lift.

This builds the known $E_6$ shell from an explicit rule for coupling three channels. Integer addresses, a shared unity reading and the metric are choices in the derivation. Recording the A/B/C addresses of the same sample at three depths gives an operational source for the common count. Equal costs for the three depths and letters give the stated metric. The same support occurs under equal thirds. Reading only the two weighted totals loses even the mark count at depth five. [Common sample and its control](../cameras/center-roots.md#counting-the-same-points-at-three-depths) · [Different counts, identical readings](../cameras/center-roots.md#do-the-golden-and-plastic-totals-determine-the-unity-reading) The cubic compatibility rule appears in Weibel; Ohta and Sakurai give even the four triples of lines and six phases. What this project supplies is a checked passage between those readings, a receiver, and an inverse with a measured cost. [Derivation, control and prior work](../cameras/center-roots.md#what-the-neutral-cubic-can-generate) · [Weibel, III, Exercise 2.2](https://sites.math.rutgers.edu/~weibel/Kbook/Kbook.III.pdf#page=15) · [Ohta and Sakurai, §7.2](https://arxiv.org/pdf/2506.11725#page=19)

## Where to stop

For a proposed reading $E(x)$ and a requested result $G(x)$, take two source states with the same reading. If their requested results can differ, the inverse needs a residual that separates them. In a finite model, number the distinct requested results sharing each reading. The largest such group gives the smallest possible fixed residual alphabet. Coupling builds a coarser reading a neighbor can consume. Overlap identity prevents double counting. Together the reading, residual and calibration specify what can be reconstructed.

| Exposed reading | What completes this particular inverse |
| --- | --- |
| A golden surface position for a ball point | Its signed depth along the corresponding chord |
| A weighted mean on two given children | Their signed difference, or a rank among the allowed child pairs |
| A complex line of the 72-root shell | One of its six allowed phases relative to the agreed representative |
| Three phase coordinates from the shared-unity construction | The shared integer lift, if recovering the generating addresses is part of the promise |
| Two reports covering some of the same leaves | The common source IDs and the mass and moment of their overlap, to compute their union |
