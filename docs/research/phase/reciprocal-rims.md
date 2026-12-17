# Reversing the odds can close a three-piece orbit

**With forward golden odds no mark returns exactly. With reciprocal golden odds every mark returns in two or three laps.** Plastic never closes in either orientation. In all four cases each lap translates three pieces from `ABC` to `CBA` without stretching them. Reversing the order fixes the rearrangement; reciprocating the odds changes the cuts. Reversing the motion itself always undoes one exchange.

## What gets flipped

Use the [ordered ball convention](../recursive/ring/ball.md#give-every-physical-piece-its-golden-exterior-and-plastic-bulk). At odds $m>0$, write $x=1/(1+m)$ and $y=1-x$. Give A the first share $x$ and split its remainder $y$ into B and C in proportions $y:x$. Thus the widths are $(x,y^2,xy)$. Taking $1/m$ exchanges $x,y$ at both forks and yields $(y,x^2,xy)$. **C keeps its width exactly**; A and B exchange an amount $y-x$. This is generally not a permutation of the finished widths. Nor is it taking the reciprocals of three lengths: those would not sum to one. Reciprocal odds are at the *same charge*, not at negative charge.

| Chart | A | B | C | Turn on the circle inducing `CBA` |
|---|---:|---:|---:|---:|
| Golden | .381966011 | .381966011 | .236067977 | .447213595 |
| Reciprocal golden | .618033989 | .145898034 | .236067977 | **1/3** |
| Plastic | .430159709 | .324717957 | .245122334 | .430159709 |
| Reciprocal plastic | .569840291 | .185037375 | .245122334 | .362992525 |

The original equal-area A/B label swap is special: $x=y^2$ forces $m^2=m+1$. The original identity between the plastic inducing turn and the width of A is special too: $y/(1+y^2)=x$ forces $m^3=m+1$. Neither survives substituting the reciprocal odds. Conversely the two cyclic fixed-cut motions `BCA` and `CAB` turn by $-x$ and $+xy$ modulo one. Reciprocating **reverses the first motion and leaves the second exactly unchanged**. There is no single answer about phase without naming the permutation.

## Why an irrational cut has a rational clock

For any positive widths $(a,b,c)$ summing to one, [the `CBA` exchange](salem/exchange.md#three-pieces-do-the-cuts-follow-the-material) is first return to $[0,1)$ on a circle of length $L=1+b$, advancing $s=b+c$ each rotation step. A mark in B takes two steps before it reenters the interval; a mark in A or C takes one. For these triples $s=y$ and $L=1+y^2$, so the turn is $1/(y+1/y)$. Forward golden gives $1/\sqrt5$. For plastic in either orientation $y$ has degree three (one recovers $\rho$ by a rational fractional-linear expression). A rational turn would force $y$ to satisfy a quadratic over the rationals, impossible. An irrational circle rotation never returns exactly, so neither does its first return.

For reciprocal golden, $y=1/(1+\phi)=\phi^{-2}$ satisfies $y^2-3y+1=0$. Now $L=3s$: the larger circle returns in three steps. On the original rim let $r$ be position modulo $s$. The mark cycles through $r,r+s,r+2s$ if the last fits, and just $r,r+s$ otherwise. The half-open intervals $[c,c+b)$ and $[a,a+b)$ have period two, with total length $2b=2\phi^{-4}$ (**29.1796%**). The other **70.8204%** have period three. Six laps restore the entire rim; **no individual mark needs six**. There is no single nontrivial unit phase multiplier for a unit-modulus reading on almost every mark: it would have to satisfy both $z^2=1$ and $z^3=1$. This is a finite rhythm, not a Salem phase.

**Trace two marks.** Here $a=1-s$ and $c=1-2s$. Starting at zero gives $0\to s\to 2s\to 0$. Starting at $c$ gives $c\to a\to c$: the next circle step from $a$ lands at $1$, outside the half-open rim, so take one more step to $1+s-3s=c$. One lap counts a return to the rim, not a turn of the larger circle.

**Nearness does not buy the same rhythm.** If $y=n/d$ in lowest terms, measure lengths in units of $1/d^2$. The larger circle has $d^2+n^2$ cells and advances $nd$ each step. Those integers are coprime, so each orbit visits every cell before returning. Exactly $d^2$ of the cells are in the original interval, and translation preserves position within each cell, even at its included left edge. Thus **every mark has first-return period $d^2$**, not merely a period bounded by the denominator. Unity at both forks gives widths $(1/2,1/4,1/4)$ and period 4, *not* the equal-thirds control. Remainder shares $13/34$ and $21/55$ bracket the reciprocal golden $0.381966\ldots$; their periods are 1,156 and 3,025. A decimal approximation that looks indistinguishable on screen can give a very different long run.

**Closing sooner does not mean moving less.** Give each mark equal weight by length and charge the absolute difference between old and new *interval ranks* (not shortest-arc distance). A moves right by $y$; B and C move left because $c=xy<a=x$. The length-weighted signed change is zero for a measure-preserving exchange. Its mean absolute change is therefore twice the rightward contribution, $2xy=2c$, at *every* lap. It is exactly the same for each family and its reciprocal: about 0.472136 for golden and 0.490245 for plastic. The two golden orientations have radically different return times at identical mean travel. No temperature, mass, drag, or time law was specified; this is a movement cost, not a claim about minimum physical energy.

## One surface, a different bulk

A material mark is a label and a position within its piece. To carry it from bulk to skin, keep the label and relative position. Name the map in order `ABC` by $F_{ABC}$; after a restacking $P$, use $F_P$ on the reordered pieces. Then $F_P T_{bulk}=T_{skin} F_{ABC}$: both routes put the mark in the same labeled piece with the same residual. This holds for **all six orders and all four pairings**, also when swapping the roles of surface and bulk. It does *not* mean the two fixed-cut systems have the same clock: using $F_{ABC}$ again after the pieces move is a different operation. In particular, no bijection conjugates the periodic reciprocal golden `CBA` map to either aperiodic plastic one. Letting the cuts follow material instead restores every mark after the three cyclic orders, at *any* positive widths.

For a label of bulk width $p_i$ and skin width $q_i$, the forward chart stretch is $q_i/p_i$; the true inverse uses $p_i/q_i$. Here are the extrema across labels (equal charts give 1 throughout):

| Skin / core odds | Smallest stretch | Largest stretch |
|---|---:|---:|
| Golden / plastic | .887963 | 1.176301 |
| Golden / reciprocal plastic | .670304 | 2.064264 |
| Reciprocal golden / plastic | .449307 | 1.436755 |
| Reciprocal golden / reciprocal plastic | .788479 | 1.084574 |

Mixed charts remain invertible but can amplify absolute rank error. Stretch measures a change of coordinates, not heat or work. For the separate question of whether one ball can realize these two sets of shares, see [the 81 physical surface/bulk pairs](../recursive/oriented-shells.md#which-interfaces-can-the-ball-actually-hold). Mixed golden/plastic odds defeat the original straight profile, not the partition itself.

## Can the exact return save computation?

Use the integer rim to check cut points as well as interiors before timing the shortcut:

```sh
cargo test --locked --release --features experimental --example rim_return
cargo run --locked --release --features experimental --example rim_return
```

The [Rust final-mark query](../../../examples/rim_return.rs) checks the *actual integer endpoints* once, not whether the caller wrote “golden”. For a rim of $N$ slots with endpoints $e_1,e_2$, set $S=N-e_1$. If $e_2=2S$ and all widths are positive, the larger circle has exactly $3S$ slots. To jump $k$ laps, either replay $k\bmod 6$ steps, or split the mark into residue and level, advance the level modulo two or three, and reassemble. Both use constant work and storage independent of $k$. Validate again if either endpoint changes. Independent nearest rounding on 64 slots gives endpoints 40 and 49; the required second endpoint is 48. The shortcut refuses that rim, and six literal laps do not restore mark zero.

One release run on arm64, $2^{24}$ slots (second boundary intentionally placed one slot from nearest), 8,192 fixed marks, median of five batches; nanoseconds per **final** mark, excluding construction:

| Laps | Literal | Replay mod six | Direct residue/level |
|---:|---:|---:|---:|
| 1 | .41 | .41 | .74 |
| 8 | 3.54 | .77 | .74 |
| 127 | 107.90 | .39 | .66 |
| 4,097 | 3,742.36 | 1.70 | .65 |

For one lap take the ordinary step. At 127 laps (one modulo six) the simplest skip beat the direct formula. Long queries can save actual computation when repeated fixed cuts are the contract. No skipping is justified when intermediate contacts must emit events, when cut positions change unannounced, or when the caller wants literal distance traveled rather than a final mark. This measures a batched example, not a production latency guarantee. A short period makes exact resets cheap and exhaustive coverage poor; the caller, not the arithmetic, decides which matters.

When the cuts **do** change, restoring their positions does not generally restore the mark. The [moving plastic cuts replay](../recursive/ring/refinements.md#move-the-cuts-while-a-mark-is-traveling) compares two orders with identical final and cumulative branch flows.

## Can a late reader acquire the clock?

**Yes, relative to two known home marks; no, from repetition alone.** Park one mark at $c$ (period two) and another at zero (period three) at the agreed epoch. Give the reader the home labels, direction, and one observation opportunity per lap. It does not know the entry lap.

| Paid channels per frame | Can the reader name the entry lap modulo six? | Cost to acquire, in either direction |
|---|---|---|
| Period-two mark only | No: three candidates remain forever | Even unlimited frames cannot resolve them |
| Period-three mark only | No: two candidates remain forever | Same limit |
| Both orbit levels, labeled | Yes at all six entries | One frame, two mark reads, three fixed-field bits |
| Both “at home?” flags | Yes at all six entries | One frame at entries 0 and 3; two frames at the other four (2 or 4 bit reads) |

In forward motion, levels `(0,1)` mean an even lap that is 1 modulo 3: **lap 4**. The pair labels the whole clock even though neither mark travels a six-position orbit. When only home flags are available, a three-period mark away from home leaves two possibilities; its next flag separates them. The receiver needs the orbit identities and common epoch, and for this lower-bandwidth readout must keep the first flags until the next sample. An ordinary modulo-six counter exposing just the same residue or home channels matches **every** acquisition time. Counting laps in reverse changes the order of the labels, not their information content when direction is known.

Without a shared epoch, shift the two unknown home phases to compensate for any proposed entry lap: all six entries fit even a full cycle of labeled readings. A common tick is a permutation of phase labels and cannot merge distinct phases. Reading the phase does not move either clock.

The [six-beat bridge](../../proofs/frame/README.md#frameclock--three-ways-to-read-one-beat) translates these levels to the plastic discrepancy plane, not to the growing plastic size.

This clock **repeats without multiplying**. In the [plastic joining rule](../recursive/renewal.md#switching-the-joining-rule-without-changing-the-next-part), each arrival instead contributes two successors, one after two ticks and one after three. The resulting count grows at the plastic rate. Alternating waits of two ticks then three would repeat in five ticks, not implement either mechanism. Likewise a set of named [pump stations](pump/drive.md) needs an actual transition schedule and an observation rule before its labels could serve as a clock.
