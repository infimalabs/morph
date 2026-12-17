# A heartbeat between measured balls

Two balls can [exchange their leading letters](#one-exchange) while restoring both surfaces. A [third contact](#what-a-third-ball-reveals) can expose a disagreement about the meaning of a letter even when every link passes its own round trip.

[Follow an actual point through three balls, couple three depths into a new parent, and walk a finite root out and back](coupling.md).

A word that returns exactly on a constructed path proves a possible exchange. Even perfect returns are not convincing evidence of transmission reliability on a noisy link.

## What a ball exposes to its neighbor

Each ball has a core register and a surface register. A register contains a finite ordered word and its length. Its front is at the left. Letters $A,B,C$ name the three pieces from the completed ring split. In the examples below, “sender” and “neighbor” name the balls. A letter remains a piece label whichever ball holds it.

The plastic core reads its ordered cells with normalized bulk masses $p=(\rho^{-3},\rho^{-4},\rho^{-5})$. The golden surface uses normalized areas $q=(\phi^{-2},\phi^{-2},\phi^{-3})$. The exterior widths follow the earlier convention that assigns the smaller child to the smaller share on the first cut, then takes the larger subchild first in the remainder. Another exterior layout would require its own agreement between the two ports. The first two surface patches have equal area and distinct addresses. A sensor reading only patch area cannot tell them apart. [Construction of the corresponding exterior and bulk cells](ring/ball.md#give-every-physical-piece-its-golden-exterior-and-plastic-bulk)

The clock moves one leading label per stroke. An occupied destination keeps its old word as a suffix. Empty sources and full destinations reject the stroke before either register changes. The example needs room for three letters in a register and conserves the total number of letters. A word alone expresses ordering, identity, and which neighbors can read a letter. A later section assigns actual locations in a unit ball to the core words.

## One exchange

Initially the sender holds $BC$ in its core and $A$ on its skin. Its neighbor holds $C$ on the skin and $CA$ in the core. Trace the middle-ring letter $B$. The skins already contain data when it arrives.

| Clock | Operation | Sender core | Sender skin | Neighbor skin | Neighbor core |
| ---: | --- | --- | --- | --- | --- |
| 0 | Before contact | BC | A | C | CA |
| 1 | Present B at the sender’s skin | C | BA | C | CA |
| 2 | Cross the contact | C | A | BC | CA |
| 3 | Take B into the neighbor’s core | C | A | C | BCA |
| 4 | Neighbor chooses its own C as the reply | C | A | C | CBA |
| 5 | Present C at the neighbor’s skin | C | A | CC | BA |
| 6 | Cross the contact in reverse | C | CA | C | BA |
| 7 | Take C into the sender’s core | CC | A | C | BA |

At clock 3 the neighbor can read the incoming $B$ and its own earlier $CA$. Both skins are already back to their initial words. The local response at clock 4 exchanges the first two letters. At clock 7 the sender has learned $C$, its former tail $C$ is intact, the neighbor has learned $B$, and its former tail $A$ is intact. Repeating this exchange restores the original inputs, even if the two offered labels happen to be equal. A counter recording only the net *number* of crossings reads zero. Counters separated by label record one $B$ in the forward direction and one $C$ in the reverse direction.

For the separate [inventory problem](port-meter.md), run `cargo run --locked --offline --example port_meter -- 7`. Here `7` counts units circulating on a loop, not strokes. Inventory changes and two signed meters recover net transfers on this graph; omit one meter and a circulation can go undetected. Neither observation identifies the letters.

The [nine-stroke return experiment](../phase/salem/exchange.md#after-nine-scale-changes-does-a-phase-remain) checks which core labels and marked surface positions return when the scalar finishes a full reciprocal lap.

Let $U$ denote the three outward transfers. If the neighbor applies a reversible operation $W$ before the return, the end-to-end update is

$$
H=U^{-1}WU,\qquad H^{-1}=U^{-1}W^{-1}U .
$$

Three distinct memory experiments use the same physical ordering of the six transfers.

* **Echo.** Take $W$ to be the identity. The four registers all end at their initial words. An outside observer can still keep a trace.
* **Receipt.** The neighbor reads the incoming label $i=0,1,2$ and updates a separate trit $w\mapsto w+i\bmod3$. It returns the incoming letter. All four transport registers recover, while a receipt initialized at zero now identifies $i$. Subtracting $i$ uncomputes the receipt. An unknown, independent uniform initial trit masks the label. If delivery itself is optional, receiving the zero-valued letter requires a schedule or a valid bit to distinguish it from silence.
* **Reply.** Take $W$ to be the transposition at clock 4. The final cores have exchanged their leading labels, with no extra receipt storage. This operation is its own inverse.

The response and the memory included in the inverse determine what either party can learn. The coordinate change alone does not specify a response.

## What the golden surfaces actually do

For an ordered chart with widths $w_i>0$, set $L_i=\sum_{j<i}w_j$. Its cell $i$ encodes a local percentile $v$ at $L_i+w_i v$. Read cells as half-open intervals in $[0,1)$. A stroke between occupied registers with source widths $p$ and destination widths $q$ acts on their ranks by

$$
(P_i+p_i u,\ v)\longmapsto (u,\ Q_i+q_i v).
$$

The outgoing register now holds $u$. The incoming register carries both the label $i$ and its old state $v$. Reading its new position identifies $i$. Undoing the offset and scale then gives $v$. These are the two coordinates in a generalized baker transformation. The numbers governing the cell widths come from the chosen morphic splits. [Baker transformation background](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/1A09A014313051A6DCDE0D0A2EAF92B3/S0008414X00015418a.pdf/on-a-class-of-generalized-bakers-transformations.pdf)

For the finite words in the table, choose residual rank $1/2$ after the last letter to locate one representative point per register. Before contact, the ranks in table order are approximately $(0.715079855,0.190983006,0.881966011,0.807598542)$. The traveling $B$ is written as $0.454915028$ on the sender’s skin and $0.718847051$ on its neighbor’s skin. Both positions encode **the same label** on equal golden charts. They differ because the two surfaces had different prior contents. On arrival the neighbor’s plastic core reads $0.692401458$, and the sender retains $0.877438833$ as its conditional rank.

On a branch the determinant in the pair of register coordinates is $q_i/p_i$. The three outward steps from a plastic core to an identical plastic core give factors $q_i/p_i$, $1$, and $p_i/q_i$, whose product is one. Between the two cores the ternary strip transport therefore preserves joint uniform rank measure, leaving the skins unchanged on that three-step passage. If source ranks were uniform, the frequency of visits to a golden patch would be $p_i$ even though its geometric area is $q_i$. Physical area, sampled probability, and the information carried by a visit are distinct observables.

## What must travel to deliver a point?

There are two independent design choices: what must be reconstructed, and whether the receiver is writing on a free chart or into occupied memory.

| Receiver must recover | Sufficient transmitted or jointly retained data in this experiment |
| --- | --- |
| Which piece arrived | Ordered label $i$, or a surface rank that resolves its patch |
| Exact source bulk percentile | $i$ and the source’s within-piece percentile $u$ |
| Exact transverse location on a disk | Bulk percentile and azimuth in an agreed frame |
| Original ball point | Disk location and signed normalized chord depth $h$ |
| Finite communication word | Its letters and length or an equivalent framing convention |
| Whether a completed echo happened | A retained event record or an external measurement of the route |

For one point, put $t=x^2+y^2$, $X=1-(1-t)^{3/2}$, $\alpha=\arg(x+iy)$, and $h=z/\sqrt{1-t}$. To send its scalar rank to a **free** golden chart while preserving the label and the within-piece position, use $Y=Q_i+q_i u$ with $u=(X-P_i)/p_i$. A physical surface realization places $Y=(1-z_{\mathrm{skin}})/2$ at longitude $\alpha$. Reconstruct $X=P_i+p_i(Y-Q_i)/q_i$ and then

$$
t=1-(1-X)^{2/3},\qquad (x,y,z)=(\sqrt t\cos\alpha,\sqrt t\sin\alpha,h\sqrt{1-t}).
$$

Azimuth has no effect on the center line. At the equatorial rim every possible $h$ maps to $z=0$. A half-open register chart requires a convention for the upper endpoint and the poles of a surface chart. The example points are interior and both frames are aligned. In an occupied-register stroke the receiver uses its old rank $v$ within patch $i$, while the sender keeps $u$. Reconstructing the original point from the recipient alone therefore requires extra data.

For the same words $BC$ and $CA$, choose sender azimuth $0$ and $h=+1/2$, and neighbor azimuth $\pi/2$ and $h=-1/2$. The label exchange at clock 7 gives the following Cartesian positions.

| State | Sender | Neighbor |
| --- | --- | --- |
| Start | $(0.752998,0,+0.329011)$ | $(0,0.816531,-0.288651)$ |
| After exchanging only the leading labels | $(0.950452,0,+0.155435)$ | $(0,0.608309,-0.396850)$ |
| After exchanging complete original points instead | $(0,0.816531,-0.288651)$ | $(0.752998,0,+0.329011)$ |

In the middle row each host retains its own azimuth, signed depth fraction and within-cell rank. The same signed fraction applied to a different chord can give a different Cartesian height. The map preserves product volume on the two balls. In each ball $dV=\tfrac13\,dX\,d\alpha\,dh$. Exchanging labels $i,j$ scales the sender rank by $p_j/p_i$ and the neighbor rank by $p_i/p_j$. The determinants cancel. Each branch has an inverse, and together the branches cover the paired state space up to boundary conventions. This is an explicit six-dimensional conservation law.

### Can two readers continue the same point exchange?

Start from `BC` and `CA` with tail rank $1/2$, azimuths $0$ and
$\pi/2$ in radians, and depth fractions $+1/2$ and $-1/2$. The
balls have unit radius and the same oriented axes. First send the
sender's $(Y,\alpha,h)$ on a free chart. Keep $0\le Y<1$ and
$|h|\le1$; without a signed depth the point decoder refuses to choose
a height. Use $\alpha=0$ on the axis and exclude the transverse rim.
For the next exchange, send only the leading labels: each host keeps
its own local rank, azimuth, and depth fraction.

An interval decoder inverts $h$'s chord using the cube root of $1-X$.
A second decoder bisects $H^3=1-X$ for the chord half-height $H$;
for the next exchange, it moves the finite words first and then takes
their representatives in the bulk chart. The two routes agree within
$10^{-12}$ sphere radii on the first point and both points in the
label-only row above. Removing the sign gives the **same** surface
packet for the sender and its reflected twin, but opposite heights.
Neither route has evidence of delivery merely from decoding the point.
With an echo, the register words agree with an idle run; a separate
directed crossing record distinguishes them. Refusals leave both the
words and that record unchanged.

Replay `cargo test --locked --offline --test research_witnesses point_exchange_keeps_depth_and_receipt_separate`.
Use this as a check of the exchange rules, not a wire format or a
reason to add a shared transport layer.

A finite-memory surprise occurs at the neighbor’s final $BA$. Its chosen rank is **exactly $1/2$**, also the rank of the empty word with the stated tail. Put $t=1/\rho$. Then $\operatorname{rank}(BA)=t^3+\tfrac12t^7$, and $1-2t^3=t^2-t^3=t^2(1-t)=t^7$. Repeating $BA$ any number of times leaves this representative fixed. Even an infinitely precise spatial point need not reveal how many communication symbols were written. Keeping the finite word length resolves the collision.

More generally, let $E$ be what a representation exposes and $G$ what the receiver needs. A deterministic decoder of $G$ from $E$ exists exactly when $G$ is constant on every fiber of $E$. A residual $R$ is sufficient exactly when that condition holds for $(E,R)$. For a finite system, a fixed residual alphabet must have at least $\max_e |G(E^{-1}(e))|$ possible values, and this bound is achievable by numbering the distinct requested outputs within each fiber. For an interior ball column of half-height $H=\sqrt{1-t}$, storing signed depth in $N$ equally wide bins and decoding at their midpoints gives worst vertical error $H/N$. With transverse radius $0.6$ and exact disk coordinates, seven bits suffice to reconstruct height within $0.01$ sphere radii; six bits cannot cover that entire chord at that tolerance. At the rim the required count falls to one. Precision and the chosen observable give a concrete cost for sending “the same thing.”

## What a third ball reveals

With one undirected interface, any two-ball return uses the same edge both ways. Three balls connected in a triangle can route $A\to B\to C\to A$. In the aligned experiment the label visits each plastic core, and all six transport registers finish where they started. The signed counts on the directed interfaces $AB,BC,CA$ are $(1,1,1)$. The two-ball echo gives $(0,0,0)$. The counters belong to an observer or to a specified additional memory. With two independent interfaces between the same two balls, a circuit is possible there as well.

The triangle also compares **two routes for the same payload**. Change only the $CA$ skin contact so that it interchanges pieces $A$ and $B$, including their within-patch coordinates. Use the same transposition on the reversed contact. This preserves golden surface area because $q_A=q_B$. Every individual edge and its inverse pass a round-trip test. Yet the initial middle-ring $B$ comes home as $A$ after one lap and as $B$ after two. A sensor measuring only the width of the visited skin patch cannot detect the interchange. A plastic core can: its two corresponding intervals have widths in the ratio $p_A/p_B=\rho$. Bijection of the endpoint map and preservation of the original bulk distribution are separate claims.

Suppose links $T_{uv}$ are bijections on the agreed payload with $T_{vu}=T_{uv}^{-1}$. Globally compatible encodings $E_v$ imply $T_{uv}=E_v E_u^{-1}$ and the maps around every cycle compose to the identity. Conversely, choose a base ball and define $E_v$ by transport along a path to $v$. If every closed path acts as the identity, this is independent of path. A failing triangle identifies a disagreement around the loop. Identifying which port has the wrong convention requires a reference. This is the cycle-consistency condition studied in group synchronization. [Lerman and Shi on cycle consistency](https://link.springer.com/article/10.1007/s10208-021-09532-w)

For comparison, the passive slice descriptions already compose around a loop without a receiver response. Carry equal percentiles from bulk to skin, skin to disk, then disk to bulk. Their exponents $3,1/2,2/3$ multiply to one. The physical aperture $0.36$ passes through $0.737856$ and $0.488$ and returns to $0.36$. That proves agreement of three descriptions of an amount. The active exchange above also records what one host can learn about the other.

The models give each ball a surface register and a bidirectional port with a common label convention. A fluid realization would additionally need a physical opening, flow and timing. Two ideal tangent spheres share a point of zero surface area. A finite material flux at bounded density and speed calls for an aperture with positive area or another specified coupling. The symbolic heartbeat can be executed without those physical assumptions.

## Can two neighbors split an edge without choosing a first end?

**Yes for the pieces, not for an arrow.** On any nonzero segment $AB$,
lay down the [short and long cuts](../../../viz/docs/sources.md#which-plastic-leaf-owns-one-third)
from **both** ends. Write $r_k=\rho^{-k}$. From $A$ the cuts are at
$r_2,r_1$ of the displacement $B-A$; from $B$ they are at $r_3,r_5$
as measured from $A$, since $r_2+r_3=r_1+r_5=1$. In order:

$$
0,\quad r_5,\quad r_3,\quad r_2,\quad r_1,\quad 1
\qquad\Longrightarrow\qquad
\text{successive shares }(r_5,r_6,r_7,r_6,r_5).
$$

Indeed $r_3-r_5=r_6$ and $r_2-r_3=r_7$ by the plastic cubic.
Four distinct interior cuts force at least five contiguous pieces.
They cost no new split rule. Start with delays $(2,3)$. Split the
2 and the 3 each in reverse order, adding $(3,2)$ to each.
Split the resulting 4 by adding $(2,3)$. This gives **5,6,7,6,5**.
Or start with $(1,5)$, split the 1 into 3 and 4, then split the 3
forward and the 4 backward.

Repeat on each piece. Every mark is $A+s(B-A)$, so translating both
ends translates every mark. Swapping ends replaces every child number
$j$ by $4-j$ (number from zero), without reversing the order of levels.
The longest piece after $n$ levels is $r_{5n}$ times the original length.
Thus neighboring charts can refine indefinitely without a shared origin.
The segment and the decision to refine it are inputs, not a force law.

**Who owns the cut?** Two readers each using their own local
$[\text{start},\text{end})$ choose opposite pieces. Transport the brackets
with the direction, or, without a preferred end, assign every new interior
cut to its narrower neighbor. Adjacent widths always differ here. Keep
that assignment on further subdivision; the old owner passes the mark to
its touching child. Outer endpoints still need an agreement with any
other edges meeting there. This tie rule is for the shared edge, not a
change to Lab's ordered lookup.

**Three links, two laps.** A contact can preserve or reverse the address.
Each contact undoes itself, but one arrow per chart can satisfy all three
links of a triangle at once only for an even number of reversals: propagate
an arrow around the loop and check the last link. With odd parity an outer
child returns as its opposite. Its width never tells the difference.

For a clock that also changes scale, insert the returning interval into
the central child once per lap. Its map $s\mapsto r_3+r_7s$ commutes with
reflection. In centered coordinates $z=2s-1$, an interval $J$ therefore
obeys, with fixed seam product $\sigma=\pm1$ and reversed bounds reordered,

$$
J_{n+1}=\sigma r_7 J_n,\qquad J_{n+2}=r_{14}J_n .
$$

One known sign gives a first-order rule. With unknown fixed sign, the
same outer interval admits two next intervals. Two consecutive readings
forecast the rest without identifying a particular twisted link. A
centered symmetric interval cannot reveal the twist even then. Changing
one contact can reverse the prediction for an outer child. This clock
counts laps, not plastic ticks. [All nine leg odds](oriented-shells.md#can-the-legs-supply-the-flip)
can use the same two-ended construction; unity collapses the central gap.

[Exact replay](../../../viz/src/scene/tree/exchange.rs):
`cargo test --locked --offline -p morph-viz --lib scene::tree::exchange`.

## Relative gain with bounded error

Suppose each directed link measures the ratio between two positive channel gains. Let $x_v$ denote the logarithm of gain at node $v$, in a common unit such as cents ($1200\log_2$ of a frequency ratio). The input is an interval $l\le x_v-x_u\le h$ for each observation, **not** a confidence score. Use signed integer ticks supplied by the instrument or rounded *outward* from justified uncertainty bounds. All observations must describe the same state. A changing world can contradict that assumption without any sensor being broken.

For exact readings, checking a spanning tree plus one loop per non-tree link suffices: the tree determines every relative level. With intervals, each loop can pass by choosing a *different value for the same tree edge*. Consider a direct A→B reading of [−1,+1]. A→C and A→D are both exactly zero. C→B reads −1; D→B reads +1. Each indirect route separately agrees with the direct reading. They cannot both be right. Along A→C→B→D→A the upper bounds add to −2 ticks; the true differences must telescope to zero. Closing that gap requires relaxing the upper bounds on that loop by at least two ticks **in total**. It does not identify a guilty link.

For each link constraint $l\le x_v-x_u\le h$, draw an arc of weight $h$ from $u$ to $v$ and one of weight $-l$ back. Summing a negative-weight cycle gives an impossibility. In its absence, shortest path distances from a zero-weight super-source satisfy every constraint.

**What is observable:** adding a common offset to every level in a connected component changes no ratio. Changing a bridge reading can be absorbed by shifting the far component; without an anchor or another route it is not detectable. Passing all checks proves *compatibility*, not calibration, unique gains, or the most likely explanation. Morph can represent each scalar log change; the host owns link identity, orientation, uncertainty and timing. No graph, noise model or fault policy belongs in the scalar kernel on this evidence.
