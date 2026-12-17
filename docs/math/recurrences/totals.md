# Interval totals from boundary states

Given the law and the states at both ends of an interval, when can you replace the whole sum by an integer difference? The answer depends on the law, the stride and any switches inside the interval.

## Which labelled slots are visible in three totals?

Take the forward plastic clock $T(a,b,c)=(b,c,a+b)$, and read the sum of the **current three slots** once per tick. These are not cumulative sums over time. From the starting window the first three reads are $S_0=a+b+c$, $S_1=S_0+b$, and $S_2=S_1+c$. Thus

$$ (a,b,c)=(2S_0-S_2,\ S_1-S_0,\ S_2-S_1). $$

There is a reason no division is needed. If the oldest count at tick $j$ is $x_j$, then $x_{j+5}=x_{j+2}+x_{j+1}+x_j=S_j$. The tape of three totals **is the three-slot state five ticks ahead**. Its observation matrix is $T^5$, of determinant $+1$: ordered integer volumes in state space are preserved, not just recoverable up to a sign. This is not conservation of $S_j$. The [Rust inverse](../../../src/experimental/joining.rs), `short_from_totals`, accepts widened sums and returns the original `i64` slots, or `None` if they do not fit.

For instance $(1,2,4)$ and $(4,2,1)$ both start with totals $7,9$. Their third readings, $13$ and $10$, resolve the labels. Even their **fourth** readings agree: $S_3=S_1+S_0=16$. A different fourth reading rejects the held model for that window. A matching one cannot certify the fifth. The labels mean oldest, middle and newest in this particular forward rule; assigning those positions to physical objects requires an external convention.

If all slots are positive and one tick leaves their proportions unchanged, $Tv=rv$ forces $v=a(1,r,r^2)$ and $r^3=r+1$. Hence the only positive similarity ray uses $r=\rho$, the plastic root. Its normalized volume shares are $(\rho^{-5},\rho^{-4},\rho^{-3})$, since $1+\rho+\rho^2=\rho^5$. For spheres with those volumes the **radii** are in the ratio $1:\rho^{1/3}:\rho^{2/3}$, not $1:\rho:\rho^2$. Scaling all volumes by $k>0$ scales all totals by $k$ and the radii by $k^{1/3}$; proportions alone lose that global scale. This is a geometric interpretation of nonnegative slots, not a physical transfer law. The integer reconstruction itself also works on signed slots.

## When is measuring the clock the same as waiting?

**At two slots, wait two ticks. At three, wait five. At four, even though you can still undo the reading, no fixed wait works.**

Take any width $d\ge2$. A tick $T$ drops the oldest slot and appends the sum of the oldest two. To measure a frame, write down its total now and at each of the next $d-1$ ticks. Call the resulting frame $s=Bx$. The meter can feed itself: $B=I+T+\cdots+T^{d-1}$ commutes with $T$, so the readings follow the same rule.

**Read the first total as a partition.** Each tick removes $x_i$ and puts back $x_i+x_{i+1}$. Therefore

$$x=(2s_0-s_{d-1},\ s_1-s_0,\ldots,\ s_{d-1}-s_{d-2}).$$

For whole counts, use ends $(s_1-s_0,\ldots,s_{d-1}-s_0,s_0)$ in [`Partition::from_ends`](../../../src/partition.rs) when they fit `u64`. The oldest slot comes **last** in this order. Readings `37,53,65` give ends `16,28,37` and widths `16,12,9`. You can [locate a unit without knowing which pieces were siblings](../../research/recursive/two/splits.md#which-rejoining-rule). The kernel accepts empty cells. A strictly positive frame exists exactly when

$$0<s_0<s_1<\cdots<s_{d-1}<2s_0.$$

Repeat on the recovered frame in its original order. For example `37,49,65` gives `9,12,16`, then `2,3,4`. Stop: another undo gives `0,1,1`. The experimental `short_from_totals` accepts this last answer. It checks integer fit, not the caller's positivity requirement or the history that produced the readings.

**Does a long past force a shape?** For every finite $k$, measuring the all-ones frame $k$ times gives exactly $k$ positive undos, not one more. It is the smallest such whole-count frame slot by slot: $B^k$ has nonnegative entries. No finite integer frame goes back forever, since each measurement multiplies the total by at least $d$.

For **real** slots, $k$ positive undos put every group’s share of the total within $2^{-k}$ of its limiting share. Normalize each column of $B^k$ by its sum $c_i$. Every possible present frame, normalized by its own total, is a mixture of those columns: weight column $i$ in proportion to $c_i$ times the corresponding starting slot. At the next level, column $j$ mixes the same columns with weights

$$\frac{c_i B_{ij}}{\sum_h c_h B_{hj}}\ \ge\ \frac{c_i}{2\sum_h c_h},$$

since the running totals use each slot once or twice. Half of every mixture is common. For any group of slots the range of possible shares therefore shrinks by at least half at each level, starting at width at most one.

Only one shape can have arbitrarily many positive predecessors. It exists: $(1,r,\ldots,r^{d-1})$ with $r>1$ and $r^d=r+1$ scales by $r$ under $T$, hence by a positive factor under $B$. This conclusion needs the mixing: merely rotating the slots admits every positive shape forever.

**What selects golden and plastic?** Ask for $B^k=T^m$ on every frame, even allowing $k$ measurements before comparing with $m$ ordinary ticks, both positive integers. On the geometric frame this requires

$$\left(\frac{r^d-1}{r-1}\right)^k=r^m,\qquad r-1=r^{1-m/k}.$$

Together with $r+1=r^d$, the [classification even for rational powers](../../research/handbook/arithmetic.md#can-finer-marks-add-a-third-scale) leaves just golden and plastic. Conversely $I+T=T^2$ at width two and $I+T+T^2=T^5$ at width three, on **all** inputs. Thus $n$ positive ordinary steps into the past give the share bound above with $k=\lfloor n/2\rfloor$ or $\lfloor n/5\rfloor$, respectively. At width four the totals of `1,1,1,1` are `4,5,6,7`. The only later frames starting at 4 are `4,4,5,7` and `4,5,7,8`.

## Where does one dot go as the clock grows?

The totals themselves can serve as the marks on a ruler. Put the $s_0$ dots at integer positions in $[s_0,2s_0)$, with cell starts $s_0,\ldots,s_{d-1}$. Write $a=s_0$, $b=s_1$. Keep the dots in their cells, in order, adding new dots only on the right of a growing cell. **Every old dot takes the same step as the marks**:

$$p\longmapsto\begin{cases}p+b & p<b,\\p & p\ge b.\end{cases}$$

Indeed the first cell goes to the back, sending its start $a$ to $a+b$. The other starts stay put. This is exactly $T$ on the starts. The old dots now cover $[b,2a)$ and $[a+b,2b)$. The gap $[2a,a+b)$ takes the $b-a$ arrivals. To undo, recover $a$ by subtracting the new first start from the last. Subtract $b$ on the moved piece, leave the stationary piece alone and report **no predecessor** in the gap.

For `37,53,65`, dot 52 moves to 105, dot 53 stays at 53 and positions 74 through 89 are new. In zero-based ranks the whole operation is just **append 16, rotate left 16**.

**Skip the intermediate layouts.** In cell coordinates one tick takes $(i,u)$ to $((i-1)\bmod d,u)$. After $n$ ticks subtract $n$ instead. Given the two partitions and the phase, use `locate` on the later one, add the phase back to the cell index modulo $d$, then call `rank` on the earlier one. An offset that no longer fits identifies an arrival since then. This works for a dot or an entire set of marked offsets without a log. It relies on that placement rule, not just the two totals.

A mark **inside** a cell need not drive the clock. Mark 60 on the same ruler. Make it a fourth start instead and even the first tick looks identical: `53,60,65,90`. But the next total is 60 instead of 65. In general an extra start strictly inside cell $i$ first changes the total at tick $i+1$: until then the two lists expose the same leading starts. To make a finer picture without changing the clock, keep track of which marks set the pace.

## Which dots return after a retreat?

**The same ruler can return with different occupants.** Start with marks
`9,12,16` (cell widths `3,4,2`). Grow four ticks and undo them: all nine
dots return. Retreat four ticks to `3,4,5` and grow back: only ranks
`0,3,7` are original. Each cell was down to its first dot. This assumes
retirement destroys a dot and regrowth supplies a fresh one. A host that
parks retired payloads can restore them instead.

On the three **marks**, the retreat is the difference $T-I=T^{-4}$.
Indeed $T^3=T+I$ gives $T^4(T-I)=I$. In the integer basis
$a+b\rho^2+c\rho$, $T$ multiplies by $\rho$, so retreat multiplies by the
unit $\rho^{-4}$. It takes every ideal onto itself. On the
[complex plane](rulers.md#plastics-cubic-cassini-identity) it multiplies
by $\beta^{-4}$, turning and stretching by $\rho^2$. This loxodromic
action is invertible. **Discarding payloads** is the irreversible part.
Require valid positive cell widths at every level; positive marks alone
do not suffice. The number $d$ of clock starts has not changed.

**Keep the low point.** Give growth level change $+1$, retreat $-1$.
For any realized path, including one chosen from earlier readings, a
cell followed through the rotations is widest at higher levels and
keeps a prefix of offsets at lower ones. All its original survivors
are therefore exactly the offsets present at the lowest level visited.
In particular the first total there counts the survivors. At fixed
endpoints each different attainable minimum gives a different answer:
the total strictly grows with level. Even the duration need not tell
them apart. Pad a shorter round trip with growth followed by retreat.

The experimental [`Excursion`](../../../src/experimental/joining.rs)
keeps distances $(p,q)$ down to that minimum and up from it. Joining
$(p,q)$ to $(r,s)$ gives $(p+r-k,q+s-k)$ with $k=\min(q,r)$.
Use the lower of the two minimum partitions. Reverse by swapping the
distances. From an initial `locate`, `carry` adds $p$ to the cell index
modulo $d$, checks the offset there, then subtracts $q$. Call `rank` on
the final partition. This uses two counters and one minimum view, not
one record per step.

**Lift only what survived.** For an array with $k$ ordered indices, apply
the same partial map on every index. Exactly $m^k$ entries survive when
$m$ dots do. With unrestricted fresh real entries, give each new address
one unknown, reused wherever that address occurs. A linear expression
is forced exactly when every fresh coefficient sums to zero: otherwise
vary that entry alone.

Even products with known outer indices can fail. On the nine-dot refill
let $S=\{0,3,7\}$. The block $Y_{S,S}$ survives, but $(Y^2)_{0,0}$ can
change through $Y_{0,1}Y_{1,0}$. Restrict the *summed* index to $S$ too
and the answer is exactly the product on the smaller frame. This changes
the question. Treating every new entry as zero would silently choose
one completion.

**Which six generators?** On the three surviving dots, $E_{ij}$ sends
dot $j$ to dot $i$ and kills the others. The three $E_{ii}$ and three
$E_{ij}+E_{ji}$ for $i<j$ span the symmetric matrices. A square stays
symmetric. An ordered product need not: multiplying the pair by
$E_{ii}$ on the left picks $E_{ij}$, on the right $E_{ji}$. Thus closure
under composition requires all nine matrix units. The midpoint
$(AB+BA)/2$ stays symmetric but this example needs halves even on integer
inputs. Inversion also distinguishes the two orders of operation:
$\left(\begin{smallmatrix}1&1\\1&2\end{smallmatrix}\right)$ on a surviving
and a fresh dot has inverse with first entry 2, but the surviving entry
alone has inverse 1.

By contrast the [six mixed powers](../../atlas/frame.md#framereg--a-six-slot-register-for-two-rulers)
$\varphi^i\rho^j$ for $0\le i<2$, $0\le j<3$ do multiply within their
integer span: reduce by $\varphi^2=1+\varphi$ and $\rho^3=1+\rho$.
That is a commutative scalar product law, not composition of maps on
the surviving dots.

## When can I overwrite a word without losing a checksum?

**A plastic byte clock can take 16 arbitrary overwrites while protecting
one additive byte, or 32 if the byte only labels states.** Use
$T(a,b,c)=(b,c,a+b)$ modulo 256. The host chooses among the 128 dates
on **one** seven-tick phase of a [period](../plastic/counters.md#reading-gain-and-lag-on-a-wrapping-clock).
At each chosen date discard $a$ and let someone else write anything
there. Keep no side record of values. The schedule and the reading to
protect are chosen together before launch.

Measure ages backwards from the last overwrite in seven-tick blocks.
Modulo eight, ages `0,1,4` protect $b\bmod2$ and $c-b\bmod8$; `0,3,4`
protect $b\bmod2$ and $c-3b\bmod8$. **Same capacity, different memories.**
An endpoint difference $(0,2,2)$ can be forged in the first case but not
the second. Three consecutive *ticks*, without the phase restriction,
can erase everything.

**Decode any schedule on a single phase.** For binary or ternary words
use $(p,L,q,z)=(2,7,b,c)$ or $(3,13,c,b)$, modulus $p^w$, ages in
$L$-tick blocks. Each replacement can add an arbitrary multiple of
$e=(1,0,0)$ to the state at that date.
Thus the possible endpoints are exactly the undisturbed endpoint plus
the span of $v(n)=T^{Ln}e$ over the chosen ages $n$, including zero.
Two such sets coincide or are disjoint. The coset is *all* the original
information available even to a nonlinear decoder. To read it from the
start, advance without overwrites and apply the same endpoint check.

Write $\nu$ for the power of $p$ dividing a number, $\nu(0)=\infty$,
and $\delta=1-\nu(2)$. For $n>0$ put $f(n)=z_n/q_n$ on $v(n)$, cancelling
common powers of $p$ before inverting. Choose an age $t>0$ minimizing
$j=\nu(t)$. The two surviving coordinates are

$$q\bmod p^{1+j},\qquad z-f(t)q\bmod p^{1+j+k+\delta},$$

where $k$ is the last level at which all ages still fit in the two
classes $0,t\bmod p^k$. Cap exponents at $w$; with just two dates
$k=\infty$, with only age zero retain both $q,z$ intact.

The reason is the exact slope law

$$\nu(q_n)=1+\nu(n),\qquad \nu(f(n)-f(t))=\delta+\nu(n-t).$$

After dropping the free $a$ direction, subtracting $f(t)q$ makes the
generator at $t$ horizontal. It clears every other $q_n$. The least
remaining vertical valuation is $1+\delta+\min_n\nu(n(n-t))$:
the smaller of $\nu(n),\nu(n-t)$ is always $j$, and the least of the
larger ones is $k$. Thus no log is needed: a new age changes the answer
only if it adds a generator outside this span.

**Why the slope is a clock.** Identify the triple with $a+c\rho+b\rho^2$,
so $T$ multiplies by $\rho$. For $s=1+h$ write
$\rho^{L p^h}=1+p^s B$. At $h=0$ the two $B$'s are $\rho+\rho^2$
and $2+4\rho+3\rho^2$. Raising to $p$ preserves $B\bmod p$ except on
the first binary squaring, which gives $\rho^2\bmod2$. In each case
$1,B,B^2$ are independent modulo $p$ (the cubic has no root), and the
$q$ coefficient of $B$ is a unit. This gives the first valuation.

For three distinct ages translate one to zero, dividing their columns
by a common unit. Take $h$ the minimum valuation of their gaps; choose
the origin so the other ages $p^h u,p^h v$ have $u\ne v\bmod p$.
Subtract the first column and divide the others by $p^s u,p^s v$.
For either signed index $d=u,v$ the new column is

$$B+\frac{p^s(d-1)}2 B^2+
\sum_{i\ge3}\binom{d-1}{i-1}\frac{p^{s(i-1)}}i B^i.$$

Only finitely many terms matter at any precision. Beyond the quadratic
term, $s(i-1)-\nu(i)>s-\nu(2)$ except at $(p,s,i)=(3,1,3)$, where
$B^3=1+B\bmod3$ contributes nothing transverse to $1,B$.
So the normalized determinant has valuation exactly $s-\nu(2)$.
Restoring the factors gives $2+\delta$ plus the sum of the three gap
valuations. For ages $0,n,t$ this determinant is, up to sign,
$q_n q_t(f(n)-f(t))$, proving the law. In particular **no** nonconstant
information survives three such overwrites with arbitrary real refills.

**Keep at most three dated reports.** The very same dates that let a
writer change a state let a reader distinguish states. Read the oldest
word on one uninterrupted clock at known dates in a single phase.
Take the first report as date zero; reduce signed offsets modulo the
block period. Keep zero, the pivot $t$ above, and a date $u$ minimizing
$\nu(u)+\nu(u-t)$. Omit a pivot if its exponent below reaches $w$:

$$h=\min(w,1+\nu(t)),\qquad
  d=\min(w,1+\delta+\nu(u)+\nu(u-t)).$$

Missing minima mean infinity. These are just the two exponents above:
$t$ supplies the horizontal generator and $u$ the vertical remainder.
On arrival, select again from the retained dates and the newcomer,
carrying their **actual values**. Their span equals that of the whole
history by induction, even when a late date displaces a pivot.

To see why this works for readings, let $J(a,b,c)=(a,c,b)$.
Then $JT=T^{\mathsf T}J$, $Je=e$, so the report row at $n$ is
$v(n)^{\mathsf T}J$. After subtracting $a_n$ times the first report,
the value is

$$q_n\bigl(z+f(t)q\bigr)+(z_n-f(t)q_n)q.$$

Solve at $t$ for the bracket modulo $p^{w-h}$, then at $u$ for $q$
modulo $p^{w-d}$. Divide out the indicated powers before inverting
units. Any lift of the bracket works since $p^h$ divides every retained
$q_n$. With no $t$ use $f=0$; a modulus of one constrains
nothing. Thus reports carry $3w-h-d$ base-$p$ digits including the
first word, exactly what the writer can erase. Dates are shared metadata.

If adding $n$ drops $h+d$ by $s$, its report has **exactly** $p^s$
possible values: evaluate on any compatible lift and keep the low
$w-s$ digits. Indeed differences on the old kernel form a subgroup of
the word, whose size is the growth factor of the report image. A
different low part contradicts the history. In particular the report
is forced precisely when the corresponding overwrite adds no reach.
Modulo 16, `0,1,4` and `0,3,4` carry equally many bits, but date 5 is
forced only by the first; the second leaves its top bit open.

For plastic bytes `0,4,8` give $(h,d)=(3,6)$. Late date 2 replaces 8,
then 1 replaces 4, each adding three bits. In general `0,m,2m` for
$m=2^{r-1}$ give $r,2r$ before capping, recovering the
[regular Lap price](../plastic/counters.md#what-must-survive-a-change-of-sample-rate).
Three witnesses can be necessary: at `0,1,2` on bytes even the best
pair gives only 15 of 21 bits.

**Price the schedule.** At binary width $w$ there are $2^{w-1}$ phase
dates. At three or more overwrites the ages occupy just two classes
modulo $2^{j+1}$. Hence $k>j$ and at most $2^{w-k}$ dates fit.
A surjective additive read needs a cyclic factor of
order $2^w$, hence $w\le1+j+k\le2k$. For arbitrary labels it suffices
and is necessary that $w\le2+2j+k\le3k$. In either case take the least
allowed $k$ and overwrite every $2^{k-1}$ blocks: this attains the
bound ($j=k-1$), with one or two dates handled directly. At eight bits,
spacing four preserves three bits in one coordinate and six in the
other; neither alone nor any sum can carry a full byte additively.

## What if the writer hides the date?

**With 8-bit coordinates and eligible ages `0,1,2`, a sender choosing
the starting triple can encode nine bits despite one overwrite. From
arbitrary starting triples, only three bits survive reliably. With two
overwrites, even a sender choosing the starting triple can encode only
three bits.**

The writer can replace the first coordinate at an unknown eligible step.
This is not a known erasure: the reader sees only the final triple, not
which step was used or whether a replacement changed the value. Agree on
the eligible steps in one phase, and undo any known ticks after the last
one (age zero). In the [coordinates above](#when-can-i-overwrite-a-word-without-losing-a-checksum),
write $m=p^w$, $H=p^{1+j}$ and $V=p^{1+j+k+\delta}$, capping each power
at $m$. With just one eligible step, $H=V=m$.

**Send $Hm$ messages.** In $(a,q,z)$ order choose the undisturbed endpoint
$(0,r,u)$ with $0\le r<H$ and any residue $u$ modulo $m$. Run the clock backwards to
get the launch triple. Normalize each $v(n)$ by its first entry (a unit)
to $(1,Q_n,Z_n)$. A substitution adds $(x,xQ_n,xZ_n)$, including $x=0$
for no write. Given $(x,y,z)$:

1. Take $r=y\bmod H$. Find **any** age with $xQ_n=y-r\bmod m$.
2. Return $(r,z-xZ_n\bmod m)$. You need not identify the writer's date.

Indeed, for $g=1+\nu(n-t)$, the difference $v(n)-v(t)$ is divisible
by $p^g$ and its $q$ entry by no higher power: factor out $T^{Lt}$,
which is the identity modulo $p$, and use the first valuation above.
Normalization preserves this leading digit since $q_t=0\bmod p$.
Thus $Q_n-Q_t$ has valuation $g$ and $Z_n-Z_t$ at least $g$.
Matching the middle entry forces the same last correction. Even a
larger menu works for this search once $H$ is known.

**Why no block code improves the rate.** For a minimizing $t$, any two
endpoints differing by a combination of $v(0),v(t)$ can give the same
receipt: write at one date on each path. This span has $m^2/H$ elements
($m$ for a singleton), leaving just $Hm$ cosets. Independent choices on
$N$ uses make each product of cosets equally ambiguous, so $(Hm)^N$ is
both the limit and attainable by separate codes.

On **all** starts a reliable label must be constant along each allowed
direction, hence on their whole span. That gives exactly $HV$ labels by
the checksum above. With **two** hidden writes the entire span already
gives pairwise collisions: zero, $t$ and an age attaining the least
vertical valuation generate it. Split those terms between the paths.
The first binary gap is at width three: modulo eight,
$v(2)+v(0)=(2,4,0)=(0,0,4)+2v(1)$. The second write confuses two
different messages of the one-write code.

**Check the literal collision graph.** Join undisturbed endpoints when
some pair of allowed schedules gives the same final triple. Include no
write and all eligible ages `0,1,2`. Components count labels readable
from *every* start. A launch code only needs its own endpoints to be
pairwise nonadjacent.

| Modulus | Components, either budget | One write: one / two uses | Two writes: one / two uses |
| ---: | ---: | ---: | ---: |
| 2 | 4 | 4 / 16 | 4 / 16 |
| 4 | 8 | 8 / 64 | 8 / 64 |
| 8 | 8 | 16 / 256 | 8 / 64 |

For one write the cosets of $\langle v(0),v(1)\rangle$ are cliques,
indexed by $q\bmod2$ and $(z-q)\bmod m$. The launch code above meets
each clique once. For two writes, replace the second modulus by
$\min(m,4)$; now each entire component is a clique. A product of two
cliques is still a clique when schedules at the two uses are independent.
The product code is independent because different messages disagree in
at least one use. No date is supplied or recovered.

Replay [all small schedules against literal overwrites](../../../examples/frame_rulers/interval/sums.rs)
with `cargo test --locked --offline --features experimental --example frame_rulers overwrite`.

## When do six coordinates suffice?

**On an eleven-site path either fixed rule needs six coordinates. Allow one switch and the same dot needs eleven.** Launch a unit pulse at the centre and read its signed amplitude there. Each tick add the two neighbours, with zero outside the path. Rule $B$ differs from $A$ only by reversing the sign across the link just left of centre, in both directions. These are linear steps, not a claim of damping or settling.

On $2r+1$ sites, flipping every left amplitude conjugates $A$ to $B$ and fixes the launch and the reader. The two fixed tapes agree forever. For $A$ keep the centre and the $r$ sums across mirrored pairs. For $B$ keep differences instead. **The two frames disagree about which amplitudes belong together.** Two equal steps return 2; switching between them returns 0.
Both switch orders give the same centre reading, but two sites left
of centre the amplitude is $+1$ after $A$ then $B$ and $-1$ after
$B$ then $A$. The read at the centre cannot certify commuting steps.

Write $e$ for the centre pulse. After $j$ steps the first arrivals at distance $j$ are $(1,1)$ for $A^je$ and $(-1,1)$ for $B^je$. Earlier pulses have not reached that far. Thus $e$ and the first $r$ positive powers of either rule applied to $e$ are independent. Keep both sets and they span all $2r+1$ sites. Their matrix of inner products has determinant $4^r$ by these successive two-by-two blocks. Every entry is a centre reading with **at most one switch**, since

$$(A^ie)^{\mathsf T}B^je=e^{\mathsf T}A^iB^je.$$

In any common linear state model these readings factor through the state at the join, so their rank is a lower bound even if the replacement steps are not symmetric. This charges for carrying one state, without restarting at a switch.

On eleven sites the replay compares all 121 join readings with a
literal enumeration of signed walks, then checks the determinant
$4^5=1024$. It also replays both fixed tapes using the six retained
coordinates: the centre and five mirrored pairs. Switching changes
which combination of the left and right amplitudes is needed;
restarting from the current centre reading would discard it.

The pickup matters too. Under $A$ alone, move from site 6 to site 5 (one-based). Orders 0 through 9 still agree. At 10 one walk out and back is lost at the left boundary. Now all eleven coordinates are necessary: the [standing modes](../ladder/observation.md#standing-modes-on-a-uniform-open-path) give $12-\gcd(12,5)=11$ distinct visible eigenvalues. Their powers are independent by the Vandermonde determinant. The replay compares `star::hidden_path_modes` with [`rank::certify`](../sensing.md#when-does-a-reading-demand-a-higher-rank) on actual return tapes.

**Test a proposed frame before enlarging it.** Let the columns of $Q$ be orthonormal launch directions, read back by $Q^{\mathsf T}$. For each real symmetric step $Y_i$ put $A_i=Q^{\mathsf T}Y_iQ$ and $L_i=(I-QQ^{\mathsf T})Y_iQ$. Compare two live ticks with two ticks on the smaller frame:

$$Q^{\mathsf T}Y_iY_jQ-A_iA_j=L_i^{\mathsf T}L_j.$$

For one launch direction and one repeated step the difference is the squared length missed. If every repeated-step block vanishes, all $L_i=0$, so $Y_iQ=QA_i$: **every ordered continuation passes through**. Symmetry matters. On the plastic tick $T$, launch and read the first slot. The first two returns are both zero, but the third is one.

The rank of the full block difference is exactly the number of extra directions needed through two ticks. It is the Gram matrix of the missing columns. Keep their span alongside $Q$ and project every step onto that enlarged space. No smaller model works, since subtracting the visible product factors the difference through the hidden coordinates.

**Continue until the rank stops growing.** From exact returns form the Gram matrix of all columns $WQ$ for words $W$ of length at most $h$, including the empty word. Each block is a return: reverse one word and concatenate. Its rank is the minimum state dimension through $2h$ ticks and also through $2h+1$. The join gives the lower bound. For the upper bound project every step onto the column span. Each half of length at most $h$ stays exact, and a single middle step between those halves has the same inner products. If the rank matches the preceding level, the span is invariant under every allowed step. Otherwise a short tape need not settle the dimension: the centres of paths of lengths 11 and 13 agree through tick 11, then two extra walks return on the longer path at tick 12.

Replay [the partitions, switched pulses and clock controls](../../../examples/frame_rulers/interval/sums.rs) with `cargo test --locked --offline --features experimental --example frame_rulers interval::sums`.

## Sum a history from two boundary states

On the half-open interval $[l,r)$ put $n=r-l$ and $S_s=\sum_{k=0}^{n-1}s^k x_{l+k}$, with $s=1$ for total and $s=-1$ for alternating total. For **forward plastic**, $E-1=E^{-4}$ and $E+1=E^3$, so both sums telescope:

$$S_+=x_{r+4}-x_{l+4},\qquad S_-=x_{l-3}-(-1)^n x_{r-3}.$$

Each shifted value is computable from the three-word state at its boundary **if the law holds**. Two isolated scalar endpoints need not suffice. The relative even and odd totals are $(S_++S_-)/2$ and $(S_+-S_-)/2$. On the first five Perrin counts $(3,0,2,3,2)$ the boundary triples $(3,0,2)$ and $(5,5,7)$ give $10$ and $4$, hence $7$ on even ticks and $3$ on odd ones. If the interior is already being read, a running sum needs no model.

**What every law permits.** Write $Q_s(z)=(P(z)-P(s))/(z-s)$. When $P(s)\ne0$, the potential $H=-sQ_s(E)x/P(s)$ gives $S_s=s^n H_r-H_l$. It uses no interior reads and, for the alternating sum, only the length parity. Its minimal denominator as a stationary linear read on arbitrary integer triples is $|P(s)|$: the reduced quadratic $Q_s$ is monic and multiplication by $E-s$ is invertible over the rationals. Full golden needs denominator 2 for $s=1$ even though the *difference* is integral. Since $|F_q(1)|=|R_q(1)|=|q|$ and $F_q(-1)=R_q(-1)=q-2$, only the two plastic orientations give integer coefficients for both reads. At resonance $P(s)=0$, a closed state path can carry mass: the unity tape $1,0,0$ repeats with ordinary mass 1 per cycle; the golden tape $1,-1$ repeats with alternating mass 2 per cycle. Endpoints and parity cannot count repeated cycles (take two unity cycles to preserve parity). Known duration or a ledger is extra information.

**Join, switch, or break the law.** Adjacent totals compose as $S_s[l,m)+s^{m-l}S_s[m,r)$. With one law, the shared boundary cancels. If a known switch changes the potential from $H$ to $K$, the outer boundaries alone omit $s^{m-l}(H_m-K_m)$. For one forward-plastic tick then one reciprocal-plastic tick from $(1,0,0)$ the ordinary total is 1: the outside difference is $-1$ and the junction contributes $2$. On arbitrary measurements let $d_t=P(E)x_t$ be the one-step defect. The same factorization gives

$$P(s)S_s-s\big[Q_s(E)x_l-s^n Q_s(E)x_r\big]=\sum_{k=0}^{n-1}s^k d_{l+k}.$$

Two opposite defects on ticks of the same parity evade **both** whole-interval balances. Agreement of totals is not validation of every step.

**Which sampled stripes have integer potentials?** For sums of $x_l,x_{l+m},\ldots,x_{l+(h-1)m}$, seek an integer row $w$ with $w(T^m-I)=(1,0,0)$. The rows $w,wT,wT^2$ would then give the entire inverse of $T^m-I$, since $(1,0,0)$ reads the first of three consecutive counts. Thus $|\det(T^m-I)|=1$ is necessary and sufficient; reversal preserves its magnitude. For $m=1,\ldots,5$ these indices, computed as $|\operatorname{tr}T^m-\operatorname{tr}T^{-m}|$, are:

| Charge (either orientation) | 1 | 2 | 3 | 4 | 5 | All admitted strides |
|---|---:|---:|---:|---:|---:|---|
| −2 | 2 | 8 | 8 | 16 | 62 | none |
| −1 | 1 | 3 | 1 | 3 | 11 | 1, 3 |
| 0 | 0 | 0 | 0 | 0 | 0 | none |
| 1 | 1 | 1 | 1 | 5 | 1 | 1, 2, 3, 5 |
| 2 | 2 | 0 | 8 | 0 | 22 | none |

This list is complete. $T^m-I=(T-I)(I+\cdots+T^{m-1})$ rules out $q=0,\pm2$ for every $m$. In the growing orientation for each remaining charge (plastic or direct supergolden), the real root $\alpha$ is at least $\rho$ and the other two roots have magnitude $\alpha^{-1/2}$. Since $\rho>5/4$ and $\rho^3=\rho+1$, $\rho^6>5$. For $m\ge6$ the index is at least $(\alpha^m-1)(1-\alpha^{-m/2})^2>4(1/2)^2=1$.

On the four admitted forward-plastic strides the inverse is even simpler: $E^m-1=E^{-j}$ for $(m,j)=(1,4),(2,1),(3,-1),(5,-4)$, by $\rho^3=\rho+1$ and $\rho^5=\rho^4+1$. Each stripe total is just $x_{l+hm+j}-x_{l+j}$. Stride 4 is the first failure: index 5, not another integral shift. [Boundary, junction and stripe replay](../../../examples/frame_rulers/interval/sums.rs).

[All recurrence and plastic-number proofs](../algebra.md).
