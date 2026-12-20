# Change the tree without reopening the sensors

Can a receiver switch from `((A B) C)` to `(A (B C))` after the three sensor blocks have gone offline? Yes, given the two integer details, the masses and the parent’s rounding phase. Without that phase, identical details can require different answers. Unlike the [real weighted Haar basis](../handbook/transport.md#a-reversible-exchange-of-neighboring-values), the integer predictor rounds at each split. The rotation is reversible, not orthogonal.

## Ask another question of the same ball

Suppose a spherical tank holds material at constant heat capacity per
volume. Read the mean temperature rise of each shell, centre out. Use
$u=(r/R)^3$ so that widths count volume, not radius. Split each interval
into $A,B,C$ with fractions $t^3,t^4,t^5$ where $t=1/\rho$. Repeat
inside each child. The following filters ask for the heat in the inner
two regions, the middle region alone, then just the fourth shell:

```sh
cargo run --locked --offline --example recouple -- --plastic \
  2,3,4,5,6,7,8,9,10 1,1,1,1,1,1,0,0,0 0,0,0,1,1,1,0,0,0 0,0,0,1,0,0,0,0,0
```

Multiply each `score` by total heat capacity. The first list is the
signal; each later list gives one signed weight per shell. Use a power
of three entries, all signed 16-bit integers. Each score is the sum of
volume fraction × signal × weight. The triple in $(1,\rho,\rho^2)$ is
exact; `approx` can lose digits to cancellation.

Start with the whole mean. The first request reads just the difference
of means `AB|C`. The next reads `A|B`. **The fourth shell now costs no
new reading**, even though neither filter singled it out. The two
differences and the whole mean determine the means of A, B and C. Inside
B the three integer readings $x,y,z$ are already in its exact mean:

$$M=t^3x+t^4y+t^5z \quad\Longrightarrow\quad \rho^5M=z+y\rho+x\rho^2.$$

Read the last coefficient for the innermost shell of B. This uses three
integer coordinates, not one rounded temperature. It cannot decode nine
shells from the whole mean: a unit pulse in AB (second shell) or BA
(fourth) contributes the same $t^7$ to the whole, but only BA heats B.

The [reader](../../../examples/recouple/plastic.rs) uses packets of the
form $\rho^5M$. A filter on the last three cells weights each
coefficient separately by its filter value and absolute volume fraction.
Pass these integer-linear maps up the tree. If $U$ is a parent packet,
$D$ the left packet minus the right and $p$ the left fraction, the child
maps $L,R$ contribute

$$L(U+(1-p)D)+R(U-pD)=(L+R)(U)+L(D)-(L+R)(pD).$$

Pass up $L+R$ and request the gap only if its map is nonzero on some
basis vector. The order matters: selecting one coefficient after scaling
by $p$ need not give $p$ times the selected coefficient.

At each remaining triple, let $D,d$ be the packet gaps `A|BC`, `B|C`. The alternative
gaps `A|B`, `AB|C` are $e=D-t^3d$ and $E=d+t^2e$. These two subtractions
and additions implement the [weighted Haar turn](../handbook/transport.md#a-reversible-exchange-of-neighboring-values)
without square roots. In unit-length coordinates the squared rotation
entries are themselves the plastic split $t,t^5$. The reader chooses
the grouping that needs fewer gap replies at first use, then sticks to
it locally and reuses each reply for this frozen signal.

This counts requested packets, not work or bytes. For $N\ge3$ the producer
scans all shells once and stores $N/3$ triples: the root and $N/3-1$
differences. That is still $N$ integer coordinates, potentially wider
than the input. The reader scans each filter; dense filters can request
every difference. For one known filter, sum the products directly. Unlike
the rounded predictor below, the shells here have ideal plastic masses.

## A rounded prediction with an exact inverse

A frozen block has positive integer mass $w$ (sample count) and signed integer moment $S$ (sum of readings). For a left child of mass $a$ and sum $X$, store

$$P(S,a,w)=\left\lfloor Sa/w\right\rfloor,\qquad e=X-P(S,a,w).$$

The parent stores its **sum**, not a mean rounded to the sample type. Recover the left sum as $P+e$ and the right as $S-P-e$. Given masses and shape, the root sum and one detail per split are in bijection with all leaf sums. This is an integer prediction/residual construction; [integer lifting transforms precede it](https://www.sciencedirect.com/science/article/pii/S1063520397902384). Here the question is which state must travel through a **change of tree**, not who invented reversible prediction.

For masses $a,b,c$ and $W=a+b+c$, write $S=kW+r$, $0\le r<W$. Adding a common integer level $k$ to each sample translates every block moment by its mass times $k$. Its predicted left sum translates by exactly $ka$, so **each detail is invariant under this translation**. To rotate `((A B) C)` to `(A (B C))`, take the old details $e_{AB|C},e_{A|B}$ and work entirely at phase $r$:

$$u=P(r,a+b,W)+e_{AB|C},\quad x=P(u,a,a+b)+e_{A|B},$$
$$e_{A|BC}=x-P(r,a,W),\qquad e_{B|C}=u-x-P(r-x,b,b+c).$$

Here $u,x$ are the translated sums of $AB,A$. All other details, including descendants of $A,B,C$, stay untouched. The reverse recovers $x$ from the new root detail and $u-x$ from its right child. Each step is a bijection on the same labeled sums. Consequently **any two sequences of rotations that end in the same tree give identical registers**. Computing the local sum for a deep rotation costs a path from the nearest cached ancestor; the rotation itself has constant cost. Replacing the root residue by zero everywhere is not valid.

For example, `(((AB)C)D)` reaches `(A(B(CD)))` in two rotations through `((AB)(CD))` or in three through `((A(BC))D)` and `(A((BC)D))`.

## Compare two voltage windows after the sender closes

Send one frame of simultaneous V1, V2, V3 readings at 10 µs intervals.
The [sender](../../../examples/recouple/voltage.rs) groups each channel
into consecutive blocks A, B, C, D of 28, 20, 10, 6 rows. The receiver
asks for **mean B minus mean C**, not an absolute voltage or a fault
classification. If B and C denote sums in counts, the answer in volts
is $(B-2C)/(20\cdot100000)$.

```sh
cargo build --locked --offline --example recouple
v=target/debug/examples/recouple
for kind in relative moments samples; do
  "$v" --voltage send "$kind" 7 -32 > target/window.bin
  for query in contrast mean first; do
    "$v" --voltage read "$query" 7 -32 < target/window.bin
  done
done
```

Without a file, row $i$ is generated from $t=i-32$ as
$(t,3-t^2,7(t\mathbin{\%}5)+2t)$ counts, using signed remainder.
For a measured slice use [Pierre Haessig's grid voltages](https://github.com/pierre-haessig/grid-voltage)
([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)), converted
to 100,000 counts/V and summed by window. Set `dir` with the
[verified Rennes recipe](../../../README.md#recorded-inputs). Pick a
fresh epoch, here 8. Tick −2500 is −0.02500 seconds.

```sh
"$v" --voltage send relative 8 -2500 "$dir/Grid_volt_3ph_2025-10-08.csv" > target/window.bin
"$v" --voltage read contrast 8 -2500 < target/window.bin
```

| Packet | Bytes | Contrast | Absolute B mean | First sample |
|---|---:|---|---|---|
| Three details and one phase byte per channel | 60 | yes | no | no |
| Four sums per channel | 69 | yes | yes | no |
| All 64 samples per channel | 789 | yes | yes | yes |

All include the eight bytes `V1,V2,V3`, eight-byte epoch, four-byte
first tick and one-byte format. Values other than phase are signed
32-bit words; multibyte fields are little-endian. Use an arm only when
its transmitted values fit. These are fixed layouts, not a measured
compression rate. The host binds epoch and tick to the same immutable
window; the reader rejects a mismatched address or incomplete frame.

The relative reader uses the [inner split's numerator](#what-if-the-receiver-asks-for-the-inner-split-later)
at $S\bmod32$. Move one count from A to B in each signed window
`(-1,0,0,0)` and `(6,5,2,2)`: the numerators are now 1 and 2. Both
rounded details are 1, but only the second numerator reaches 2.
Adding one count to **every** sample gives identical relative bytes but
raises each absolute mean by one count. `cargo test --locked --offline
--example recouple voltage::` checks all phases against direct row sums.

### When should the receiver request an absolute level?

Run `cargo run --locked --offline --example recouple -- --voltage-link`.
For the [recorded slice above](#compare-two-voltage-windows-after-the-sender-closes),
append `8 -2500 "$dir/Grid_volt_3ph_2025-10-08.csv"`.
The [replay](../../../examples/recouple/voltage_link.rs) commits a packet
before learning whether an absolute query will follow. The opening and
return compare each contrast numerator with −300, inclusively. At tick
100 the receiver can also be asked whether each B sum is at least 110.
All three comparisons use the same denominator $20\cdot100000$ in volts.
Generated V1 meets both thresholds exactly. Subtracting one count from
every reading reverses the absolute answer without changing any relative
byte.

The link serves one encoded byte per tick, starting behind a two-byte
background payload of escape and end markers. Both directions use the
same FIFO link, one frame per packet, not competing scheduling policies. The
[ordered receiver](../../../examples/support/ordered_receiver.rs) is
private checkout support shared with [budget serial](budget.md#who-pays-for-escaping-binary-data).
It advances the input cursor and returns a stream ID and new offset
only after appending a complete in-order frame. If decode fails
mid-frame, it restores the old output length and leaves the cursor
unchanged. This is not authentication. Each frame adds an ID, two offset bytes and a terminator, plus
stuffing. The generated epoch 126 itself needs escaping. `late` counts
wire bytes served past each packet's first deadline, `after_return` those
past tick 200, and `drained` includes idle ticks. A missing verdict means
no timely evidence, not a negative answer.

The budget sender charges a write and waits for a matching receipt;
the voltage sender accounts for service ticks and interprets stamped
packets. Those rules and their independent test oracles stay with each
sender. Moving the receiver out of `budget` removes the example-to-example
source dependency with no extra allocation, copying or Cargo target.
Each example still compiles the module as before. A private checkout
library could compile it once per build configuration, but would add
a target and an interface for the example binaries to import; neither
caller needs that boundary.
[crop link](../../../examples/refine/crop_series/link.rs) shares only
byte stuffing: it times whole frames and has no ordered append receipt.

With contrast alone the 60-byte opening beats 69 bytes of moments.
Keeping a separate 33-byte addressed B packet at the source preserves
an option, not an absolute reading at the receiver. Exercising it adds
a 21-byte stamped request and that reply before framing. On the generated
input this succeeds by tick 190 but not 135; upfront moments meet both
deadlines for fewer transmitted bytes once the request is needed. Raw
samples are still draining at the return. The model assumes immutable
windows and trusted stamps, not a fault detector or a calibrated link rate.
Check permission, stale addresses, duplicates, equality and the last
usable byte with `cargo test --locked --offline --example recouple voltage_link`.

## How much of the total must travel?

For three or more leaves with **unrestricted integer sums**, keep $S\bmod (W/g)$, where $W$ is the total mass and $g$ the gcd of the leaf masses $w_i$. These $W/g$ labels are necessary and sufficient to recover the details in every ordered regrouping. The label depends only on the total; the receiver knows the masses, starting tree and exact details. This is not a bound on codes chosen *after* inspecting the details. One or two leaves admit no rotation, so need no label. Recovering absolute sums still requires the full total.

**Sufficiency.** Adding $w_i/g$ to each leaf sum raises the total by $W/g$. At every split the left sum and its prediction rise by the same integer. Use any representative of the residue to rotate.

**Necessity.** Suppose two totals share a label. Decode the same starting details at both totals. Every regrouping must give equal details. Put each proper prefix to the left of the root in turn: its sum shifts by the difference of two root predictions, independent of the starting details. Subtract consecutive prefix shifts to get fixed leaf shifts.

Make adjacent leaves of masses $a,b$ siblings. Write $u,v$ for their shifts and $m=a+b$. Their combined sum $t$ can be any integer because a third leaf can absorb the balance. Equality of their detail gives

$$P(t+u+v,a,m)-P(t,a,m)=u.$$

Iterate $m$ times: $m u=P(t+m(u+v),a,m)-P(t,a,m)=a(u+v)$, so $u/a=v/b$. The shift vector is integral and proportional to the masses, hence an integer multiple of the primitive vector $(w_i/g)_i$. The totals must agree modulo $W/g$.

**One more rotation costs one bit.** With masses $(28,20,10,6)$ the move `((AB)(CD))` → `(A(B(CD)))` treats $CD$ as one block. The three masses $(28,20,16)$ give $64/4=16$ labels: these are the only two three-block shapes, and the internal detail of $CD$ can be held fixed at any block sum.

Asking also for $B|C$ in `(A((BC)D))` [separates all 32 phases](#what-if-the-receiver-asks-for-the-inner-split-later).

### Read the extra phase at the new split

The sensor splitting $CD$ can send the missing bit without seeing the whole
total. Keep the coarse chart at $S_0=S\bmod 16$ and replay it to get $U_0$,
the moment of $CD$ at that representative. The actual $CD$ moment has the
form $U=U_0+4k$. The sensor sends whether $10U\bmod16$ is at least 8,
alongside its usual rounded $C|D$ detail. For the signed moments
`(-1,0,0,0)` and `(6,5,2,2)`, the coarse label is 15 and the child detail
is zero in both cases. The local labels are 0 and 1, giving fine phase 31
and 15 respectively and yielding different $B|C$ details (0 and 1).

```sh
cargo run --quiet --locked --offline --example recouple -- --refine
```

In general, let $g_0$ be the old leaf gcd and split mass $m$ into $a,m-a$.
Write $g_1=\gcd(g_0,a)$, $q=g_0/g_1$ and $L=m/q$. The old representative
determines $U$ up to $U=U_0+k\,m/g_0$. The remainder $aU\bmod m$ changes
by $k(a/g_1)L$ modulo $m$. Its low part modulo $L$ is already known.
Send just the bucket $\lfloor(aU\bmod m)/L\rfloor$; subtract the bucket
at $U_0$ and divide by the unit $a/g_1$ modulo $q$. The result is the
residue of $k$ modulo $q$. A sensor with $q=1$ sends only the rounded detail.

All $q$ possibilities occur with the same coarse chart and any fixed
rounded child detail: shift the old blocks by $k$ times their primitive
mass vector, then choose the new left moment by adding that detail to
its prediction. Their fine total residues differ, so any code recovering
the fine phase on unrestricted integer moments needs at least $q$ labels
on this family. This is not a lower bound for one chosen query.

Simultaneous splits on the same stamped snapshot constrain the **same**
$k$. Their compatible residues determine it modulo the lcm of their orders.
On `(12,12,12)`, left masses 6 and 4 give orders 2 and 3; together they
give six phases. Two left masses 6 give the same order 2, not four phases.
Rebuild the refined chart at the resulting representative and regroup
there. The chart still does not reveal the absolute total or the common
level, and receipts from different snapshots cannot be combined.

### Which local phase reads should the receiver buy?

Buy a cover of the **query's divisor**, not all available details. For
target $t$, keep a state $d$ for the part of the target already known.
Start at $\gcd(t,d_{\rm kept})$. A newly scheduled read of order $q$ moves
to $\operatorname{lcm}(d,\gcd(t,q))$ at the quoted fee. For each offer keep
the cheaper of buying and skipping it; at a tie prefer fewer reads.
State $t$ means the target is covered, not that the absolute total is
known. This prices independent, additive purchases on a frozen snapshot;
it does not price adaptive probes or qualify a sensor.

Run `cargo run --locked --offline --example recouple -- --phase-cover`.
The three blocks have mass 12, split as $(6,6),(4,8),(6,6)$. Their
orders are 2, 3 and 2. At fees 1, 4 and 2, full refinement buys the
first two reads for 5; buying cheapest-first without skipping duplicates
or buying all locals costs 7. Parity alone costs 1. If the direct
checkpoint is offered for 3 it wins; an already-delivered compatible
checkpoint answers at zero new fee. A missing order-3 reply cannot be
replaced by the second order-2 reply.

Quotes must match the snapshot epoch and domain and promise arrival
by the common deadline. A known late quote is excluded before purchase.
If a selected receipt actually arrives late it still costs its fee but
does not settle the earlier answer; the receiver must leave an uncovered
target unresolved. The replay reads the selected local sums from held
signed moments, then combines only eligible receipts. A retained order
of 2 settles parity but not the full order of 6. Even the full order
leaves an arbitrary common shift of the fine leaves. Replay with
`cargo test --locked --offline --example recouple phase_cover`.

### What if only the new root matters?

At masses $(1,2,2)$ the sender can label the total with **two bits
instead of three**. Group the residues modulo five as $\{0,1\}$,
$\{2,3\}$ and $\{4\}$, using Euclidean residues even for negative
totals. This buys the new root detail, not the child. The sender knows
the masses but not the old details; the receiver knows both.

Write $u=e_{AB|C}$ and $v=e_{A|B}$ for the old details, $m=a+b$,
$W=m+c$ and $r=S\bmod W$. Substitute the reconstructed $AB$ sum
$u+\lfloor mr/W\rfloor$ into the prediction for $A$, then subtract
the new root prediction. The answer is
$$
v+\left\lfloor\frac{au+h}{m}\right\rfloor,\qquad
h=a\lfloor mr/W\rfloor-m\lfloor ar/W\rfloor.
$$
Each distinct $h$ needs its own label. Given $h<h'$, choose
$au\equiv-h'\pmod m$, possible since $d=\gcd(a,m)$ divides $h'$.
The larger offset lands on a multiple of $m$ and the smaller falls
strictly below it. Unrestricted leaf sums admit this same $u,v$ at
either total.

**Count without scanning the totals.** Put $A=a/d$, $M=m/d$ and
$N=W/\gcd(W,d)$, the number of labels for both details. The fractional
part $x$ of $dr/W$ runs through the grid $i/N$, $0\le i<N$. Then
$h/d=A\lfloor Mx\rfloor-M\lfloor Ax\rfloor$. This names the floor
pair uniquely: reduce modulo $M$ to recover the first floor since
$A,M$ are coprime, then solve for the second. Both floors increase
by at most one per step since $N>M>A$. Start with $M$ labels. For
each $1\le j<A$, set $i=\lceil jN/A\rceil$ and add one exactly when
$\lfloor M(i-1)/N\rfloor=\lfloor Mi/N\rfloor$: the second floor
changed alone. This takes $A-1$ comparisons and constant space.

**Price the label.** A dense index needs an agreed ordering. One
option is to merge the two lists of jumps once, storing each run start
and its offset. The sender finds the predecessor of $(dS\bmod W)/\gcd(W,d)$
by binary search; the receiver looks up the offset and takes one floor.
Without a table, send $h/d$ shifted by $A-1$. It lies in $[0,M+A-2]$
because $h/d=M\{Ax\}-A\{Mx\}$ (braces denote fractional parts).
That costs at most one bit over the minimum since at least $M$ labels
are needed. The sender takes two floors, directly on $S$ since whole
periods cancel. Sending $S\bmod N$ instead takes one remainder and
leaves three floors for the root or four for both details. Keep that
residue if the child may be requested; even for the root, saving
labels need not save a whole bit or a machine word.

At $(1,1,5)$, testing both outputs on $-1\le u\le1$, $-1\le v\le2$
sees only six classes. Extending $v$ through four reveals all seven.
One disagreement rules out a merge; a short search cannot certify it.
Replay the signed leaf comparisons and jump count with
`cargo test --locked --offline --example recouple one_split`.

### What if the receiver asks for the inner split later?

**Price one opening against all admitted old charts.** The sender knows
the total and the stamped bounds, not the receiver's chart. Two totals
with no common chart never conflict. If a chart needs different roots,
they cannot share an opening. Within a root-compatible opening, join
two totals when a common chart needs different authorized suffix
answers. Color that graph with the available suffix symbols: each
color then leaves one answer at every admitted chart. One code must
work across charts, even if each chart alone admits a cheaper code.

When every chart is possible at every phase, root compatibility groups
equal functions of the chart. Within each root group $G$, the distinct
joint suffix responses form a clique. Pack its $n_G$ responses in
batches of $M$: the exact opening count is $\sum_G\lceil n_G/M\rceil$.
This is for one held refinement, not a new encoder chosen per query.

At $(28,20,10,6)$ write the balanced details as $(v,u,w)$ in boundary
order. Put $p=\lfloor3S/4\rfloor$, $q=\lfloor7S/16\rfloor$ and $j=7p-12q$.
The new root is $v+\lfloor(7u+j)/12\rfloor$. The threshold argument
above separates different offsets. Modulo 16, $j$ takes every value
from $-3$ to $9$, repeating only on $(0,1),(8,9),(12,13)$. Thus 32 phases
give ten pairs and three groups of four. The 13 groups are not a
[divisor cover](#which-local-phase-reads-should-the-receiver-buy).
Any sufficient modulus is a period of $j$, so its gcd with 16 is
also a period; no proper divisor of 16 can distinguish 13 groups.

**The inner detail breaks every tie.** At any signed representative set
$$U=p+u,\quad B=U-\lfloor7U/12\rfloor-v,\quad C=\lfloor5(S-U)/8\rfloor+w.$$
The voltage numerator $B-2C$ gives $e_{B|C}=\lceil(B-2C)/3\rceil$.
Adding 32 shifts $B,C$ by 10 and 5. For two increasing representatives
in $0,\ldots,31$ tied on $j$, $(\Delta p,\Delta q)=(12k,7k)$ with
$k=0$ or $1$. If $k=1$, $B$ changes by five, so the numerator changes
by an odd amount. Otherwise the totals are consecutive: choose $u$
so $S-U$ goes from one to two, raising $C$ by one at fixed $B$.
In either case vary $v$ to put the smaller numerator at zero. The
ceilings now differ.

With 13–15 initial labels some four-member group still needs two
follow-up bits. With 16, send $S\bmod16$ then the high bit: both this
residue and $j+3$ cost four packed bits. The offset moves two floors
to the sender, leaving one at the receiver. Five bits upfront need
no return trip. Separately aligned, each message costs one byte;
a paid but missing or late refinement leaves the inner query unanswered.

**Bounded charts can reverse the price.** Fix $(v,u)=(0,6)$ and allow
$A,B\in[0,60]$, $C\in[0,7]$, $D\in[0,2]$. For each total, $Q=S-U$
fixes the interval $\max(0,Q-2)\le C\le\min(7,Q)$, hence an interval
for $w=C-\lfloor5Q/8\rfloor$. The exact response is a constant minus
$2w$. In one root-compatible opening, join overlapping intervals of
equal constants into connected runs. The maximum number of different
active constants is a lower bound on the suffix count. Greedy interval
coloring of the runs achieves it: reuse a color only after its run
ends. Rounded answers need a separate check; equality can change
within an overlap.

For totals $24,26,35,53,57$, the respective chart intervals are
$[0,0],[0,1],[0,2],[1,2],[2,2]$ and roots are $4,3,3,3,4$.
Send one of $\{24,53\},\{26,57\},\{35\}$. Each pair has disjoint
charts, so the receiver recovers **the total** immediately: two packed
bits, one byte, no held state. Even a binary refinement cannot reduce
the exact opening to two labels. Chart 0 forces 26 and 35 opposite 24;
chart 2 forces 35 and 53 opposite 57. All three must then share at
chart 1, where their exact answers are $9,10,7$. Any single deletion
or disclosing the chart to the sender permits two labels with refinement.

For the rounded detail, open with the root and send whether $S=35$
later: 26 and 53 overlap only at chart 1, where both round to 3.
At chart 2 the three $(\text{root},e_{B|C})$ pairs are $(3,3),(3,2),(4,2)$,
so two opening labels alone fail. The one-bit opening needs a timely
second bit: still two packed bits, but two separately aligned bytes
before framing.

`cargo run --locked --offline --example recouple -- --staged-phase`
also replays totals −1 and 15: same zero details and root, inner 0
versus 1. Tests `staged_phase` and `requesting_the_inner` use signed
leaf sums to check the replies and prices independently.

### Can a separate receipt repair a damaged detail?

**Two trusted bits correct one replaced detail on a binary support.**
At total zero with four unit masses, let the old tree be `((AB)(CD))`
and write its three details in order $(AB|CD,A|B,C|D)=(u,v,w)$.
Authorize only the eight binary words: the moments
$(v,u-v,w-u,-w)$ realize them all. Independently keep
$(u\mathbin{\mathrm{xor}}v,\;u\mathbin{\mathrm{xor}}w)$ with the same
epoch, masses and tree. Each receipt admits two complementary words.
They differ in all three coordinates, so at most one is within one
replacement of the received word, even if the replacement is not
binary. Regroup that word as usual.

The four words with $u=0$ have distinct regrouped details, and every
pair can yield a common damaged word by replacing one coordinate in
each. They need four receipt labels. A trusted copy of the complete
word instead costs three payload bits and needs no old details.
Knowing the total alone does not suffice: for three unit masses,
moments $(0,0,0)$ and $(1,-1,0)$ have total zero and can both deliver
old details $(AB|C,A|B)=(0,0)$ after one replacement, but their new
root details are zero and one.

If both records share a failure domain, replacing the received word
`000` by `010` and the receipt `00` by `10` returns a valid **wrong**
regrouping. Matching metadata does not provide independent trust.
Run `cargo run --locked --offline --example recouple -- --guard` for
both decodes, or `cargo test --locked --offline --example recouple guard`
to compare all eight words and the replacement classes against direct
leaf sums. The bit counts exclude stamps and framing.

### Does one reply tell us how to code a batch?

**No. The same one-record conflicts can cost five or eight labels for
two records.** For the [same phase-only encoder](#what-if-the-receiver-asks-for-the-inner-split-later),
let $H$ mark pairs that share an old packet, and $G$ mark those that
require different roots at a shared packet. Include the diagonal in
$H$, not $G$. For independent records, a word pair conflicts exactly
when all coordinate pairs lie in $H$ and at least one lies in $G$.

Use masses $(1,4,1)$ and totals $1,\dots,5$ with conflicts along the
five-cycle in that order. Give each unordered pair a different old
inner detail $v$. For an edge $i<j$, admit the following leaf moments
at both totals $s=i,j$: set $AB=s-j$, $A=v+\lfloor AB/5\rfloor$,
$B=AB-A$ and $C=s-AB$. The old root is $1-j$ at both totals,
but the new root is $v-1$ at $i$ and $v$ at $j$. These edges alone
give the sparse support $H=G\cup\mathrm{diag}$. To make $H$ complete,
add two moments for each nonedge with its own $v$: use $AB=s-1$,
$A=v$, $B=AB-v$, $C=1$. The old packet $(AB|C,A|B)=(0,v)$
is shared and the new root is $v$ at both totals. For example,
$(1,-1,1)$ and $(1,1,1)$ add the neutral pair $(1,3)$ with $v=1$.
Distinct $v$ values prevent unintended packet sharing.

* **Sparse, five labels.** Number totals $0,\dots,4$ for coding. Use
  $i+2j\bmod 5$ on $(i,j)$. Conflicting pairs differ in each coordinate
  by $0$ or $\pm1$ modulo 5, not both zero, and therefore get distinct
  labels. The all-length lower bound below gives five at length two.
* **Dense, eight labels.** Each label class projects to an independent
  set in the cycle on each axis. Each row needs at least three labels,
  and a label meets at most two rows, giving at least
  $\lceil15/2\rceil=8$. Relabel by doubling the indices modulo five so
  the independent pairs are $E_k=\{k,k+1\bmod5\}$. In that order the
  eight rectangles $E_i\times E_j$ with
  $(i,j)=(0,0),(0,2),(1,3),(2,0),(2,2),(3,3),(4,4),(4,1)$
  cover the grid. Send the first covering rectangle's index. The
  receiver can look up the unique root pair consistent with its old
  packets and that rectangle.

The single cycle needs three labels (it is odd and three suffice), so
separate optimal coding uses nine label pairs. Packed as a fixed-width
joint index, five and eight labels both cost three bits versus four
for nine. Sending both phases instead lets the receiver regroup either
record arbitrarily. With totals restricted to $1,\dots,5$, a joint
index for the 25 admitted phase pairs costs five bits. Allow all six
residues modulo six in each record and the 36 pairs need six bits.
This counts payload bits, not framing, lookup cost or byte savings.

**Longer batches.** Let $M_r$ be the fewest labels for $r$ records.
The sparse bank has $M_r^{1/r}\to\sqrt5$; the dense bank has
$M_r^{1/r}\to5/2$. Even the exponential rates differ. Sending totals
directly takes $5^r$ labels, and separate one-record codes take $3^r$.

Treat $H,G$ as zero-one matrices. The conflict matrix is

$$H^{\otimes r}-(H-G)^{\otimes r}.$$

The first product admits a shared packet everywhere; subtract the cases
where none can change a root. Test a pair of words without building the
matrix: reject conflict on the first missing $H$, otherwise remember
whether any $G$ occurred. Using $G$ alone misses the dense conflict of
$(1,1)$ with $(3,2)$: the first coordinate is neutral, the second
changes the answer. This is a coloring problem, not tensor rank, a
spatial price or a running-time estimate.

* **Sparse (strong power).** Apply the
  [Lovász pentagon argument](https://doi.org/10.1109/TIT.1979.1055985).
  Here is an exact certificate without trigonometric rounding. Put
  $t=(\sqrt5-1)/2$. Let $K$ have the five cyclic shifts of
  $(2t,1-t,-1,-1,1-t)$ as rows. Using $t^2=1-t$ gives
  $KK^\mathsf{T}=5tK$. Thus the five vectors
  $(1,K_i/\sqrt{5t})$ have squared length $1+2t=\sqrt5$ and are
  orthogonal for nonneighbors. Normalize and take tensor products
  along a word. Distinct words in one label class have a nonneighbor
  somewhere, so their vectors are orthonormal. Each has squared
  projection $5^{-r/2}$ on the tensor of first axes. Bessel's
  inequality limits the class to $5^{r/2}$ words, hence at least
  $5^{r/2}$ labels. Repeat the two-record code on disjoint pairs:
  equality for even $r$, at most $3\cdot5^{(r-1)/2}$ for odd $r$.
* **Dense (OR power).** Every projection of a label class is independent,
  hence of size at most two. Each class covers at most $2^r$ words,
  requiring at least $(5/2)^r$ labels. Conversely every translate of
  $\{0,2\}^r$ modulo five is a legal class. Each word belongs to $2^r$
  translates. Among the $5^r$ translates some cover at least $(2/5)^r$
  of whatever remains. Repeatedly take the best, labeling only new
  words. After $m$ labels at most $5^r\exp(-m(2/5)^r)$ words remain,
  less than one for $m>(5/2)^r r\log 5$ with natural log.

The [batch replay](../../../tests/research_witnesses/recoupling.rs)
joins two old packets directly, checks the five inner products in
integer arithmetic, repeats the pair code on four records and covers
three-record words by translates. The bounds above cover arbitrary
lengths; the finite checks do not establish the limits.

**When the old packet admits an interval of totals.** At fixed details
and fixed positive masses, increase the total by one. At a split whose
sum increases, its floor prediction goes up by either zero or one,
so exactly one child gets the increment. Repeating this down the tree
increments one leaf and leaves all other leaves unchanged. Independent
consecutive integer intervals on the leaf moments therefore make every
packet's total fiber an interval. If $s<t<u$ and $s,u$ conflict at a
common packet, then $t$ admits that packet and its root must differ
from at least one endpoint's root. Hence increasing nonconflict is a
transitive order: its chains are valid label classes and its antichains
are conflict cliques. On a finite support, Dilworth's theorem matches
the minimum number of chains to the maximum clique size. The crafted
support above instead admits totals 1 and 5 at old packet $(-4,3)$
without admitting 3 there; nonconflict of $1,3$ and $3,5$ does not
imply nonconflict of $1,5$. Independent records do not imply integer
intervals within a record, and neither do arbitrary independent leaf
ranges with holes.

`cargo test --locked --offline --test research_witnesses batch_coding`
replays the old packets and new roots directly from leaf moments and
checks both batch decoders and a signed interval control.

## Run the comparison

```sh
cargo run --offline --release --example recouple -- 2 -1 3 5
```

The [Rust example](../../../examples/recouple.rs) uses the plastic area triple $(t^3,t^4,t^5)$, $t=1/\rho$, and splits the last block by the golden share. `Weights::ends` and `Partition::range` freeze the four ranges. The command supplies one integer level per block, so each sum is a multiple of its mass.

```text run=1 from="ends="
ends=[28, 48, 58, 64] levels=[2, -1, 3, 5] total=96 left=[35, -18, -21] right=[14, -42, -7]
```

**These levels need no phase to regroup the details.** Compare two inputs with the same left details. Each leaf shifts by an integer number of levels. If two children of masses $a,b$ shift uniformly by different integers, their unrounded contrast $(bX-aY)/(a+b)$ changes by at least $ab/(a+b)\ge1$ since both masses are at least two. Its ceiling, the stored detail, must change. Thus the shifts agree up the tree. A common shift preserves every detail but hides the absolute sums.

Raise just one sample in $D$: the sums $(56,-20,30,30)$ become $(56,-20,30,31)$. The left details stay the same, but after rotation the $C|D$ detail changes from $-7$ to $-8$.

**Which record should cross the gap?** Require every detail at each
stop on both paths above, in both directions, after the sensors close.
With unrestricted sums these paths visit all five ordered trees.
The total-only label therefore needs exactly **five bits**: save
$S\bmod32$, not the six bits of $S\bmod64$. The two totals here are
96 and 97. Clearing the label always gives $-7$, wrong for 97.
Adding $(14,10,5,3)$ changes the total by 32 without changing the
label or any detail. Keep the full total for absolute sums.

For a fixed-width comparison where all values fit signed 64-bit slots,
three details plus the label take 197 bits instead of 256 for the leaf
sums. Packed as one byte-aligned record that is 25 versus
32 bytes, excluding common masses and route. This saves no bytes if
the label still occupies a full slot. It also costs more arithmetic:
each turn uses four floor predictions, plus one to locate the child for
a nested turn. That is eight on the short path and fourteen on the long
one, each way. From leaf sums alone, computing all three details afresh
at each destination costs six and nine predictions respectively. If
the next stop allows only three predictions and no cached intermediate
values, keep the sums. These counts do not measure transfer time or latency.

**Even the sign matters.** With unit masses, $(1,-1,0)$ and $(1,-1,1)$
give the same root and inner details $(0,1)$ in `((A B) C)`. In
`(A (B C))` the new `B|C` detail is $-1-\lfloor(-1+S_C)/2\rfloor$,
respectively 0 and $-1$. Truncating toward zero loses the first answer;
using phase zero for both loses the second.

The [direct control](../../../examples/recouple/check.rs) checks both paths against the ceiling formula for the four-block pair and for masses 1–3 with signed moments −2 through 2. It also checks the extra bit at $S=-1$. Use floor, not truncation toward zero, for negative predictions. With unit masses, `(0,0,2)` and `(0,1,2)` already collide before rotation:

```text run=1 from="50625 signed"
50625 signed four-cell cases: both paths, reverse, and all direct shapes agree
same input details [0,-1]; at phases 2 and 0 the outputs are [0,-1] and [-1,0]
```

On complete 64-byte frames of the [generated field records](../../../examples/support/snapshot/field-records.txt), the example compares exact sums with rounding after each merge. With the same left-comb shape, root and mass metadata it measures three signed ZigZag/LEB128 details against three unsigned LEB128 left sums.

This encodes the four block sums losslessly, not the original readings inside them. Other positive masses work. Remove an empty cell from the rotation and retain its identity separately if needed. The proof is over mathematical integers; the bounded example’s products fit `i64`.

**Decision:** keep the local transform as an executable component for changing groupings of persistent measurements. If a consumer only needs totals and already keeps leaf prefix sums, use subtraction on those sums instead. If it discards the details, no rotation recovers them. Neither the arithmetic nor this one fixture warrants a generic tree type in Morph.

[Send the chosen tree to another process](summary-basis.md): an exact eight-cell packet, including the price of telling the receiver the grouping.

## Choosing a predictor at each layer

**What a layer knows.** A parent knows its total $S$ and reads its left child $L$; the right is $S-L$. Predict $L$ by $P_w(S)=\lfloor wS\rfloor$ and store the signed detail $d=L-P_w(S)$. Unity here means equal weights ($w=1/2$), not a left share of one. The other first-child shares are $1/\phi$, $\rho^{-2}$ or $\rho^{-1}$. Both ends use the same integers rounded in units of $1/65536$; the recovery is exact for those integers, not a claim of exact floating-point powers. In real coordinates before rounding, $(L,R)\mapsto(S,L-wS)$ preserves area magnitude and reverses orientation. Projecting to $S$ alone loses the contrast. On integers, changing just the predictor replaces $d$ by $d+P_{\rm old}(S)-P_{\rm new}(S)$. That is why descendants can keep their coordinates when a parent changes: their input **sums** have not changed.

To choose between a fixed predictor and local modes, encode the same sums with each. Charge the signed residuals **and** the mode or rational-parameter tags the decoder needs. A smaller residual does not guarantee a smaller decodable packet.

## What if a detail packet gets to split itself?

At each split a child predictor needs its parent sum, the same rounding rule and the selected mode. Recurse on a detail only if its code plus split and mode tags costs less than the flat code. Exact reconstruction does not pay for the tags.
