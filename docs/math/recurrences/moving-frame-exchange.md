# Can two moving rulers exchange a point without sending their moves?

**Yes. Each station makes one more sum or difference on the point.**
Agree once on the axes for the data. Start each private plastic ruler
anywhere on its own seven-cycle. Take equal numbers of moves, not
necessarily the same moves. Neither station needs to know the date.

Keep the net shift $h$ since alignment. Move a point by $T^h$ and a
reader by $(T^h)^{-\mathsf T}$. To send the point in common
coordinates, look at **your own** ruler:

| Current total compared to your starting total | Export | Import |
| --- | --- | --- |
| Larger | Difference $T-I$ | $T^4$ |
| Equal or smaller | Sum $T+I$ | $T^{-3}$ |

The receiver uses its own row to import. These are signed coordinates,
not new lengths. For example, start the rulers at $(1,1,1)$ and
$(2,3,4)$. One chooses $+3$, the other $-4$. The same point $(1,1,1)$
becomes $(2,2,3)$ and $(0,0,1)$. Both send **$(0,1,1)$**.

Why does this work? The local shift is the difference of two indices
in $0,\ldots,6$, so $-6\le h\le6$. Its sign follows from the total.
Export subtracts four if $h>0$, adds three otherwise. The result is
the unique exponent in $[-3,3]$ congruent to $3(t+1)$ modulo seven
after $t$ moves. **The common frame follows the very same rule:**
$3,-1,2,-2,1,-3,0,3,\ldots$ (cycle indices shifted down by three).
Only the local comparison matters. Instead of keeping a starting total
one can add the reported shifts in a signed four-bit counter.

**What does the extra operation buy?** If the sender must copy its
current coordinates unchanged, it must also tell which row it used,
unless the receiver already knows it or both shifts are zero. For a
fixed nonzero residue both shifts occur, seven apart. Any integer
triple could have arrived by either path since $T$ has an integer
inverse. At the first move a receiver at $+3$ must interpret the same
$(1,0,0)$ as itself or as $T^7(1,0,0)=(1,2,2)$. One bit per frame is
necessary in the worst case and sufficient. Before settling, even the
ending ruler may leave [five choices](rulers.md#can-the-ruler-tell-when-to-shrink-itself):
the same argument requires five labels for the seven-move rewind.

The common coordinates need no such bit but do require equal move
counts modulo seven. Miss the first move and the original $(1,0,0)$
exports as $(1,0,1)$ instead of $(-1,1,0)$. If the clocks can slip,
send in the original axes instead: undo up to six ordinary shifts at
each end. If neither side needs local axes, keep the data there and
pay nothing to exchange it.

**How far does one comparison reach?** For a vector map $M$, use
$M^{-\mathsf T}$ on readers. Apply these maps to every free vector
or reader index in the same frame. Matched indices inside an expression
need no change: $(M^{-\mathsf T}f)\cdot(Mx)=f\cdot x$. Contract them
first. This works for sums of products by linearity, including a fully
contracted scalar, which can go straight across.

Bounded shifts do **not** bound the cost independently of tensor order.
Going from $-4$ to $+3$ sends $(1,1,1)$ to $(5,7,9)$ and its reader
$(0,0,1)$ to $(2,0,-1)$. Their pairing is still one. Across twenty
copies the answer is still one, but the last entry of the expanded
vector product is $9^{20}$, already outside signed 64 bits.

The common frame is milder. From the original axes, both point and
reader entries grow by at most a factor of three in maximum norm:
the absolute row and column sums of $T^j$ for $-3\le j\le3$ are at
most three by substitution. This bound is attained on $(1,1,1)$ at
$j=3$. It applies once per free index, not once per move.

**Can the observer send what it doesn't know?** Suppose the first
two readings give $a,b$, leaving $(a,b,k)$ with $k$ unknown. Send
one point on the line and its direction, not a guess for $k$. From
local shift $-4$ the direction $(0,0,1)$ exports as $(0,1,1)$. The
first common coordinate is blind; the second is $b+k$. At a receiver
with shift $+3$ the direction becomes $(2,2,3)$. Working modulo six,
**no single receiver slot** can now finish the job: the first two
each give three possibilities and the last gives two. But carrying
the original third reader gives $(2,0,-1)$, so $2y_1-y_3=k$ in the
received coordinates $y$. One such reading on the actual point is
necessary and sufficient. Transforming the line itself learns nothing.

**Where is the spiral?** Write the triple as $a+c\rho+b\rho^2$.
The reader $(u,v,w)$ is $u+v\rho+w\rho^2$: the constant coefficient
of their product is exactly $au+bv+cw$. The two triples use **dual
orders** of one cubic basis. They are not a [mixed golden–plastic
number](../frames.md#can-the-midpoints-themselves-be-a-basis).
The point step $T$ multiplies by $\rho$ and the reader step divides
by it. At a [complex conjugate](../../research/phase/spiral.md#the-step-and-the-ring)
$\beta$, the difference move multiplies by $\beta^{-4}=\beta-1$:
it turns and stretches by $\rho^2$. This loxodromic action preserves
every ideal of $\mathbb Z[\rho]$ because the multiplier is a unit.
It is **subtracting the two descriptions** that changes the lattice:
$T^7-I=2T^4$ maps each ideal $J$ onto $2J$. Thus parity misses the
whole discrepancy. With exact integers, halve the difference and
undo four steps to recover the point on the $-4$ side.

[`PlasticExchange`](../../../src/experimental/frame.rs) checks each
triple on output. Replaying ordinary ticks can refuse sooner: on
$(-1,1,\mathrm{MAX})$ even $T^{-1}$ overflows, yet $T-I$ fits.
Replay both routes on all three axes over a full cycle from each phase:
`cargo test --locked --offline --features experimental --lib plastic_exchange`.
