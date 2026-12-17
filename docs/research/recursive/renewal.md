# A clock can realize the Morph cubic

A transmitter chooses its next symbol when the previous one ends. In one design its two symbols take one or two ticks. In a second design they take two or three ticks. Both designs offer exactly $2^n$ possible messages of $n$ symbols. Give the transmitter **20 ticks** instead. The first design has 10,946 messages that finish exactly on time, while the second has 114. Their growth factors per tick are the golden and plastic numbers. This example needs durations and distinguishable ordered symbols. A ball, an embedding, and a camera play no part in the count.

## Which clock does a recursion use?

Let $N(T)$ count messages finishing at integer time $T$, including the empty message at zero. Set $N(0)=1$ and $N(T)=0$ for negative $T$. If symbol $i$ lasts $d_i$ ticks, remove the last symbol to get

$$N(T)=\sum_i N(T-d_i),\qquad T>0.$$

Repeated entries in the duration list stand for distinguishable symbols. For instance, two different tones might both last two ticks. The message receiver can distinguish their labels and boundaries. An instrument observing only total duration reads the same $T$ for every message in a row of the count.

For the one- and two-tick design the recurrence is $N(T)=N(T-1)+N(T-2)$. It gives $F_{T+1}$ with $F_0=0,F_1=1$. For the two- and three-tick design it is $N(T)=N(T-2)+N(T-3)$ with initial terms $1,0,1$. These are Padovan-type counts with the initial values set by the empty message. A register of the most recent two or three counts suffices. The one-tick update acts on a column of counts, newest first, through the respective matrices

$$M_{12}=\begin{pmatrix}1&1\\1&0\end{pmatrix},\qquad
M_{23}=\begin{pmatrix}0&1&1\\1&0&0\\0&1&0\end{pmatrix}.$$

Their characteristic equations are $g^2=g+1$ and $g^3=g+1$. The dominant positive eigenvalues are $φ$ and $ρ$. A sequence with $n$ symbols and $k$ longer symbols takes $n+k$ ticks in the first design and $2n+k$ ticks in the second. This gives a clock interpretation of the exponents in the paired golden and plastic measures of one address. [Paired address measures](spectral.md)

### What if the gaps are between occupied sites instead of clock ticks?

On a ring of $N$ **labeled** sites, put at most one token at each site. Require every clockwise distance from a token to the next token to be $a$ or $b$ edges. Exclude the empty ring. A snapshot counts once, without choosing a starting token: distinct rotations count separately only when their occupied sites differ. With gaps $(2,3)$ these are exactly the maximal independent sets of the cycle: distance one violates exclusion, and a gap of four or more leaves room for another token.

The number of snapshots is $\operatorname{tr}(M^N)$, not the open-message count $N(T)$. The transfer state is the distance remaining to the next token. At zero choose $a-1$ or $b-1$ for the following site; otherwise decrement. Closing this walk fixes its state at labeled site zero, even if that site is empty. Its characteristic equation is $x^b=x^{b-a}+1$. The two coprime cycle lengths give a unique dominant root: the **number of arrangements as the ring grows** has golden, plastic (Perrin counts), or supergolden growth for $(1,2),(2,3),(1,3)$ respectively. No token multiplies.

To test a twist, transport a bit once around the ring, flipping it only on long gaps. An even number of flips closes at the starting bit; an odd number closes at its opposite. Giving the long transition weight $-1$ makes the trace count even minus odd snapshots. This is a boundary read, not another independent degree of freedom at fixed token count $K$: the number of long gaps is $(N-aK)/(b-a)$. For plastic its parity is just $N\bmod 2$, so this port cannot distinguish *any* two snapshots of the same ring size.

One move exchanges unequal gaps on either side of a token by moving only that token. The move is reversible and conserves $K$; equal gaps do not move. At eight sites the plastic rule admits eight three-token snapshots (gaps $2,3,3$) and two alternating four-token snapshots (all gaps $2$). The alternating snapshots are frozen. Under uniform sampling of all ten, site zero is occupied in four; conditional on $K=3$ its occupancy is $3/8$, and conditional on $K=4$ it is $1/2$. Rotation symmetry gives $K/N$ for every labeled site in each uniform sector. This is an ensemble fraction, not a fraction of a token or a promise about a time average.

Replay `cargo test --locked --offline --example clock_packet cyclic_gap -- --nocapture` for the eight-site sectors and the comparison of ordinary and signed traces with every occupancy mask at sizes 3 through 12, including swaps across the seam and a forbidden hop.

### How many insertion counts can be wrong?

Now **require site zero to be occupied** and allow any gap of length at least two. A gap of length $l$ leaves $\max(l-3,0)$ places where a token could be added individually. Two such places might be neighbors. Let $L_j(n)$ count arrangements with exactly $j$ places on a ring of length $n$. Cutting at the mark gives an ordered list of gaps summing to $n$. Removing the last gap gives

$$L_j(n)=\sum_{l=2}^n L_{j-\max(l-3,0)}(n-l),$$

with one empty list at $(n,j)=(0,0)$ and negative indices zero. For $j>0$ the first contribution is one at $n=j+3$, then zero at $j+4$, then positive forever. Indeed each gap with free places costs three beyond its contribution. Two such gaps cost at least six extra. A single such gap can be padded by twos and threes to add any length except one.

Suppose the counter reports $\sum_{j=1}^k L_j(n)$ for a fixed unknown cutoff $k$ in $0,\ldots,K$ or **unlimited**, with $K\ge1$. Time starts at zero. Through tick $H\ge K+4$ the minimum number of unequal readings between two candidates is **$H-K-3$**:

- Two finite cutoffs first differ by a layer $j\le K$. That alone distinguishes them from $j+3$ through $H$ except at $j+4$. Other layers cannot cancel it.
- Unlimited differs from cutoff $k$ on every tick from $k+4$ on: even at the missing tick of layer $k+1$, layer $k+2$ starts. Taking $k=K$ attains the bound.

With at most $b$ wrong counts and $e$ known missing ticks, the first guaranteed decision is therefore **$H=K+4+2b+e$**. Delete the missing positions and retain candidates with at most $b$ mismatches. Two survivors could differ in at most $2b+e$ places. One tick earlier, erase the first $e$ differences between $K$ and unlimited, report $K$ for the next $b$ and unlimited for the other $b$. Both fit. The next clean unlimited reading rules out $K$ without correcting any earlier count. For one error and no gaps this takes through $K+6$. This identifies a cutoff within the stated family, not the source of an arbitrary count sequence.

There is a price for deciding as early as possible. Even on a fixed sampling schedule, only ticks $K+3$ through $H$ are needed, and **every one is necessary** at this deadline. The last $2b+e+1$ ticks are forced by $K$ versus unlimited. Cutoffs $K-1$ and $K$ tie at $K+4$, so they also need $K+3$, their first difference. Every other pair differs throughout the last $2b+e+1$ ticks. Waiting one more tick instead lets the reader start at $K+5$: every count from there on separates all candidates if intact.

Replay `cargo test --locked --offline --example clock_packet marked_insertions` for a direct comparison with occupancy masks and the damaged prefixes.

A five-edge gap offers two sites but they are neighbors. [How many directions fit together?](ring/insertions.md) compares the two counts and proves the different allowances at which each recovers golden growth.

### What does one more delay slot buy?

Suppose two distinguishable routes must have distinct, coprime tick lengths $1\le a<b\le n$. To make the number of histories grow **as slowly as possible per tick**, choose $(n-1,n)$. At every $x>1$, $x^{-a}+x^{-b}\ge x^{-(n-1)}+x^{-n}$, strictly for every other pair. Each sum decreases from two to zero, so the last pair is the unique one that reaches one at the smallest $x$. Its growth factor $r_n$ solves $r_n^n=r_n+1$. It decreases strictly to one as the budget grows: $1<r_n\le 2^{1/(n-1)}$. One route can already give growth one, but then no symbol choice remains.

Slower growth need not mean the other modes settle. The comparison is between the *absolute* size of a mode after $T$ ticks and its size *relative* to $r_n^T$:

| Longest delay | Minimizing pair | What a mode other than the leading one does |
|---:|---|---|
| 2 | $(1,2)$ | The other golden root is $-1/\phi$; its alternating contribution decays. |
| 3 | $(2,3)$ | Plastic's nonreal conjugate pair has squared modulus $1/\rho$; it turns and decays. |
| 4 | $(3,4)$ | The nonreal pair grows in absolute size, even though it vanishes after division by $r_4^T$. |

For the last row, $f(x)=x^4-x-1$ has one negative root $-s$ and one positive root $r$: it decreases on the negative axis, is negative on $[0,1]$, and increases above one. Signs at $-3/4,0,1,5/4$ give $0<s<3/4$ and $1<r<5/4$. The other two roots are conjugate, and the product of all four is $-1$. Thus $|z|^2=1/(rs)>16/15$. All nonleading roots have modulus less than $r$: equality in the duration sum's triangle inequality would require both consecutive delays to have phase zero. The [five-slot $(1,5)$ clock](#switching-the-joining-rule-without-changing-the-next-part) is a different control: it has exactly the **same** leading root as $(2,3)$, but its extra six-beat mode neither decays nor grows.

**Which two-route clocks settle in every direction except the growing one?** Exactly those with $a+b<6$, for distinct coprime positive delays. There are four: $(1,2),(1,3),(1,4),(2,3)$. Plastic is the slowest of them. Lengthening the second delay makes $(1,4)$ slower than $(1,3)$ and $(1,2)$; even so, its polynomial $x^4-x^3-1$ is still negative at $\rho$, where it equals $\rho^2-2<0$ (the cubic gives $\rho<4/3$). Its positive root is therefore larger. Four slots can settle if used differently; the *minimum-rate* design stops settling after three.

To see the cutoff without estimating nearly unit roots, turn up $t$ from zero to one in $x^b=t(1+x^{b-a})$. All $b$ roots start at zero. At a unit-circle crossing, $x^{-a}+x^{-b}=1/t$ is real and positive. Two unit complex numbers with a positive real sum are conjugates, so $x^{a+b}=1$. Conversely, as $x$ ranges over those roots of unity, $x^a$ ranges over all of them because $\gcd(a,a+b)=1$. If $x^a$ has angle $2\pi j/(a+b)$, the required $t$ is $1/[2\cos(2\pi j/(a+b))]$. Taking the angle between $-\pi$ and $\pi$, this is positive and at most one exactly when $|j|\le(a+b)/6$.

Each crossing is simple and outward. Implicit differentiation gives
$$\frac{d\log x}{d\log t}=\left(b-(b-a)\frac{x^{b-a}}{1+x^{b-a}}\right)^{-1}.$$
On the circle the fraction in the denominator has real part $1/2$ (its own denominator cannot vanish at a root). Hence the real part of the outer denominator is $(a+b)/2>0$, and its inverse also has positive real part: the radius increases. At $t=1$ there is one growing root for $j=0$ plus two more for every positive integer $j<(a+b)/6$. Exactly two roots are **on** the circle if $6$ divides $a+b$; otherwise none are. For $(n-1,n)$ the outside count is $1+2\lfloor(2n-1)/6\rfloor$. The six-beat control sits exactly on the boundary; the fourth-slot minimizer has crossed it. Neither a prime gap nor a geometric dimension was used to count these modes.

`cargo test --locked --offline --features experimental --example joining_return delay_budget` checks rational bounds for the first three budgets and replays the surviving six-beat mode.

## The five charges as counting rules

For any of these alphabets the growth factor $g$ satisfies $\sum_i g^{-d_i}=1$. For $q>0$, the cubic $r^3=qr+1$ gives $1=q r^{-2}+r^{-3}$. For $q<0$, put $g=1/r$. The same cubic then gives $1=(-q)g^{-1}+g^{-3}$. The following table uses the forward factor for positive charges and its reciprocal for negative ones, so the counted factor is at least one. Shannon derived the general duration equation and its information capacity for discrete noiseless channels. [Shannon, *A Mathematical Theory of Communication*, Part I, §1, pp. 382–383](https://academicweb.nd.edu/~powers/ame.20231/shannon1948a.pdf)

| Charge $q$ | Symbol durations in ticks | Count growth $g$ | $N(12)$ | $N(20)$ | Capacity in nats/tick |
| ---: | --- | ---: | ---: | ---: | ---: |
| −2 | 1, 1, 3 | 2.205569430 | 11,169 | 6,254,320 | 0.790985721 |
| −1 | 1, 3 | 1.465571232 | 60 | 1,278 | 0.382245086 |
| 0 | 3 | 1 | 1 | 0 | 0 |
| +1 | 2, 3 | 1.324717957 | 12 | 114 | 0.281199574 |
| +2 | 2, 2, 3 | 1.618033989 | 145 | 6,766 | 0.481211825 |
| +2, binary encoding | 1, 2 | 1.618033989 | 233 | 10,946 | 0.481211825 |

At zero charge only multiples of three ticks are accessible, and there is one message at every such time. Its capacity along those times is zero. Fractional positive $q$ can weight transitions in a recurrence; a literal count of distinct symbols needs integer multiplicities.

For the other rows, $\gcd(d_i)=1$ and the exact asymptotic is $N(T)\sim g^T/μ$ with $μ=\sum_i d_i g^{-d_i}$. To see the prefactor, sum the recurrence to get $\sum_T N(T)z^T=1/(1-\sum_i z^{d_i})$. Its smallest positive pole is $z=1/g$. Equality in the triangle inequality at the same modulus requires all phases $d_i\arg z$ to be whole turns. Coprime durations leave the positive pole alone there. Its simple-pole coefficient in front of $1/(1-gz)$ is $1/μ$. Hence $\lim_{T\to\infty}\ln N(T)/T=\ln g$.

## A surplus root has a measurable effect

Take the binary golden clock and call its one-tick symbol S and its two-tick symbol L. Read the stream from its beginning using the dictionary **L, SS, SL**. An L completes a block immediately. An S takes one more symbol to complete a block. The three distinguishable block durations are 2, 2, and 3 ticks. Every infinite stream has one parsing, and a finite stream can end with one unmatched S. If $B_T$ counts unrestricted binary messages and $C_T$ counts messages made of complete blocks, then $B_T=C_T+C_{T-1}$.

This distinction at the last symbol explains the extra root $-1$ of the golden cubic. The denominator for complete blocks factors as $1-2z^2-z^3=(1+z)(1-z-z^2)$. With the empty-message initial conditions,

$$B_T=F_{T+1},\qquad C_T=F_T+(-1)^T.$$

The two clocks keep the same asymptotic capacity, yet the complete-block count lies exactly one above $F_T$ on even ticks and one below on odd ticks. A counter that records completion at every tick detects this alternating term. Storing only $\ln φ$ erases it.

## Why the Morph split gives the fastest source in this channel

Generate independent symbols with probabilities $p_i=g^{-d_i}$. They sum to one by the growth equation. Every complete message of duration $T$ then has probability $g^{-T}$ as a prefix. The event that a symbol ends at time $T$ has probability $N(T)g^{-T}$, which tends to $1/μ$ in the coprime cases. Conditional on that event, the $N(T)$ messages are exactly equiprobable. For an observer stopping at a fixed number of symbols, the long-symbol count instead has the binomial law of the earlier address experiment. At **12 ticks** the uniformly chosen complete plastic message begins with a two-tick symbol with probability $N(10)/N(12)=7/12$; an unconditioned first symbol has probability $ρ^{-2}=0.569840291\ldots$. An imposed end time changes the observable.

More precisely, let $u_i$ be any independent source distribution on the same alphabet and let $\bar d=\sum_i u_i d_i$. The relative entropy identity

$$D_{\rm KL}(u\Vert p)=\bar d\,\ln g-H(u)$$

gives $H(u)/\bar d\le\ln g$, with equality exactly at $u=p$. Entropy here is in nats per symbol and dividing by mean ticks per symbol yields nats per tick. Golden and plastic therefore have respective capacities $0.694241914$ and $0.405685231$ **bits per tick**. Doubling the physical duration of a tick halves capacity per second while preserving all symbol probabilities and tick counts.

For the two binary duration pairs, $d_L-d_S=1$ and $p_S/p_L=g$. Consequently passing $\ln g$ to Morph's binary share function returns the capacity-achieving law for this channel. The three-symbol golden recoding has probabilities $(φ^{-2},φ^{-2},φ^{-3})$; one extra binary split inside the S branch produces precisely these three masses. Word likelihood accumulates additively in log space. A host still owns the durations, encoding, stopping rule and observation model. If the only measurement is elapsed time and no symbols are recorded, the growth factor supplies no decoder for an individual history. [Rust binary split](../../../src/split.rs) · [Morphic closure under addition and subtraction](https://www.nieuwarchief.nl/serie5/pdf/naw5-2001-02-1-056.pdf)

### Can a dot change clocks without falling behind?

**Pay four ticks once, not per level.** Follow one point down the
[three-piece cut](../handbook/hosts.md#which-side-must-a-child-remember).
Both ends agree on the initial facing and restart at each complete triple.
Read from the wider end, so reflection changes no labels. At each level
the sender chooses *either* binary tree, without announcing which. A `1`
marks the end of an edge; `0` is an observed quiet tick.

| Piece | Short tree (2,3) | Long tree (1,5) | Finish |
| --- | --- | --- | ---: |
| A | `01` | `11` | 2 |
| B | `001001` | `100001` | 6 |
| C | `00101` | `00001` | 5 |

Start both clocks at the same boundary. **Sample only tick 2.** A pulse
finishes A. Otherwise keep both B and C possible until tick 5: a pulse
finishes C, silence means B finishes at 6. Restart there. Two yes/no
samples are necessary in the worst case to distinguish three pieces
without a separate end signal. They measure the piece, not the route.

* To emit short, copy the finishes and pulse at 3 whenever 2 was quiet.
  No delay if input is available before output on the same tick.
* To emit long, copy the finishes and also pulse at 1 for A and B.
  Decide that first tick by tick 5. No earlier deadline works: short B
  and C agree through tick 4 but need opposite first outputs.

The [experimental reader](../../../src/experimental/joining/address.rs)
offers both columns four ticks late. Choose one at each output boundary
and keep it until both pulse. Each piece takes the same time and covers
the same interval either way, so induction preserves every nested cell
and the offset within it. For a finite row stop before a piece disappears;
keep the final offset to distinguish points in that last cell. Save the
reader’s local tick and four pending slots across a pause, plus the host’s
current choice and policy state. If only the short stream is wanted, use
the immediate pulse. If the original stream is wanted, forward it instead:
each of $n$ pieces has two independent spellings with the same samples.
No future sample recovers those $n$ bits.

#### Can that same point reveal the ruler?

**Yes, with an extra instrument:** read the exact width of the current
cell at the start and each finish. Pulses alone carry no absolute scale.
Write the starting exclusive ends as $[x,y,z]$ and $Z_k$ for the last
end after $k$ applications of $[x,y,z]\mapsto[z-x,x,y]$. Thus
$Z_0=z$, and the first visit fixes $Z_2=x$, $Z_5=z-y$ or $Z_6=y-x$.
Leave the other coordinate unknown. At the next visit, how much does
its reading change per unit increase in that unknown?

| First drop | Free end | Then 2 | Then 5 | Then 6 |
| --- | --- | ---: | ---: | ---: |
| 2 | $y$ | 1 | 0 | −1 |
| 5 | $x$ | 2 | 1 | −3 |
| 6 | $x$ | −3 | −2 | 5 |

Pull the last-end reading $(0,0,1)$ back one tick at a time by
$(a,b,c)\mapsto(b-a,c,a)$, then substitute the known relation.
The nonzero slopes give the answer by exact division; their magnitudes
are the indices of the integer observation lattices. They need not be
units modulo a counter’s capacity.

**Only A then C misses.** $Z_7=2x-z$ repeats known information.
For instance `[1897,2513,3329]` and `[1897,2514,3329]` both read
`3329,1897,465`. Even the interval containing the point is identical.
Keep the free end: the next drops 2, 5, 6 give slopes $2,1,-3$ at
ticks 9, 12, 13. Any of them resolves it. Thus four widths suffice and
can be necessary if the descent lasts that long. If the host chooses
when to pay for a width, **skip tick 7** and pay for just three readings.
If it can inspect the initial cuts directly, read the ends instead.

**What turns?** For integer ends, use the ordered basis $(1,\rho^2,\rho)$
of $\mathbb Z[\rho]$, where $\rho^3=\rho+1$. The tick divides
$x+y\rho^2+z\rho$ by $\rho$ since $1/\rho=\rho^2-1$.
It is invertible over the integers. In the [complex reading](../phase/spiral.md#the-step-and-the-ring)
it divides by the nonreal conjugate $\beta$, turning and expanding by
$\sqrt\rho$. This is the loxodromic action. Exchanging the two spellings
of B does **nothing** to it: both apply six ticks. Observation can lose
a direction without the clock changing lattice rank.

#### Does a single reading at each visit suffice for six coordinates?

**Yes. Switch the reader three times.** The address needs no payload
measurements. Now let the point carry an independent
[six-register value](../../proofs/frame/README.md#framereg--what-a-known-move-can-reveal)
$R=X+\varphi Y$, each row on $(1,\rho,\rho^2)$. At each tick divide by
$\rho$. At the origin and five successive finishes, read just the
coefficient of $\rho$ (not $\varphi\rho$) in these settings:

```text
visit       0    1    2    3    4    5
setting     R    R   φR    R   φR   φR
row seen    X    X    Y    X    Y    Y
```

Here $R$ is the **current** value. Switch by multiplying or dividing by
$\varphi$ between acquisitions; charge those moves separately from the
address ticks. Since $\varphi^2=1+\varphi$, one multiplication puts $Y$
in the first row. No mixed product clock or half step is required.

Keep the five gaps. For either row, one interval between its reads is a
single gap in $\{2,5,6\}$ and the other a sum in $\{4,7,8,10,11,12\}$.
For each such ordered pair $(i,j)$ the three last-end readings at
$0,i,i+j$ are independent. A finite check: start with $v_0=(0,0)$,
$v_1=(0,1)$, $v_2=(1,0)$ and form $v_{k+3}=v_k-v_{k+2}$. These are the
coefficients of $x,y$ after removing the known $z$. In all 36 cases
$s=\det(v_i,v_{i+j})$ is nonzero. Solve each pair, then rewind the
second row to the common origin. `recover_register` does this exactly.

Six scalar linear measurements are necessary on unrestricted integer
inputs: fewer leave a nonzero integer difference invisible. With only
these two settings each must get three. With at most two switches, the
second setting must take its three consecutively. If future gaps are
unknown, choose `2,5` just after its first read. Switching back early
starves that setting; staying repeats information. This proves the
three-switch minimum even for a reader reacting to past measurements.
It is not a lower bound when the future path is known.

**What if the only port is the total trace?** Holding the first setting
forever loses every difference with $2X+Y=0$. The same switching pattern
recovers all six: the two rows now read $2X+Y$ and $X+3Y$, and the scalar
on each is $3x+2y$ instead of $z$. Its first three consecutive values,
in reverse order, are $(x+3y-z,3z-x,3x+2y)$, a change of determinant 23.
They obey the same recurrence. The two golden combinations have determinant
5 per column. Thus the coordinate port has index $|s_Xs_Y|$; the total
trace adds the [factor $5^3\,23^2$](../../proofs/unity.md#which-six-moves-expose-the-missing-residue).
Both recover exact compatible inputs. They need not recover residues.

Replay both ports on all six basis elements and all five-gap paths,
the sparse pulse reader and every rank of a reflected or unreflected row:
`cargo test --locked --offline --features experimental --lib joining::address`.

### Which symbol gets interrupted more often?

**Guess short at a launch, long at a tick.** Take all plastic messages
that fill eight ticks: `SSSS`, `SLL`, `LSL`, `LLS`. Pool their launches
and short wins 7 to 6. Pool their occupied ticks and long wins 18 to 14.
At six ticks `SSS` and `LL` give a 6 to 6 tie in time.

For a deadline $T$, mark one occurrence of a symbol of duration $d$.
The parts before and after it are complete messages. So that symbol
has $\sum_{j=0}^{T-d}N(j)N(T-d-j)$ launches and $d$ times as many
occupied ticks. This samples each launch equally, not each message
followed by one of its launches.

**What would you pay for the countdown?** Inspect one of the 32 ticks
uniformly, without seeing its date. Count the current tick in the time
left. At one or two ticks left, every launch contributes once to each
case, so guess short. At three only long is possible. Asking just
“three left?” gets $7+7+6=20$ right, as many as the whole countdown.
At one unit per miss the bit breaks even at $(20-18)/32=1/16$ per
inspection. If the symbol itself costs the same to read, ask for that.

**Can I change the timing after I save?** Suppose the source waits
for a request. On restart either finish the current symbol as planned
or give it three ticks in total, counting time already spent. Only
the current symbol can stretch. If the timer is all you keep, either
rule needs **two bits** to time the next request. To choose the rule
after restart takes **three**.

Use the [same lookup as for bytes](../../../README.md#which-record-owns-this-byte).
Before tick $t$, `schedule.locate(t)` gives the symbol index $i$
and the ticks $a$ already spent on it. Save `ends[i] - t` for the
original wait, or $3-a$ for the second rule. Each can be 1, 2 or 3.
To leave the choice open, save the original wait and whether the symbol
is short. Add one only if stretching a short symbol. The possible pairs
of waits are $(1,2),(2,3)$ for S and $(1,1),(2,2),(3,3)$ for L.
Any two differ on at least one request date.

Count from zero. At tick one `SLL` and `LSL` both answer no to “three
left?” but the next launch is at two or three. Now stop at **tick four**.
Their ends are `[2,5,8]` and `[3,5,8]`. Both have one tick left, then
the same final L. Even the entire remaining launch schedule misses
the difference: give the current symbol three ticks and the next
launch is at five in `SLL`, six in `LSL`.

**Which symbols can share a timer?** Keep the option to change nothing.
Let each other rule add a fixed nonnegative number of ticks per symbol.
Group symbols that get the same additions under every rule. Give each
group one [partition cell](../../../src/partition.rs) as wide as its
longest symbol. Save `rank((group, left - 1))`. Each ordinary tick
subtracts one from the rank until the offset is zero. That's the last
tick: don't count down into another group.

With every interruption possible, the **sum of the group maxima** is
exact. Each longest symbol visits every wait in its cell. Unequal waits
already differ without a change. Equal waits in different cells differ
under some rule. For durations 2, 3, 4, letting the first and last
stretch together by one tick needs $4+3=7$ states. Allow the first
to stretch alone too and you need all nine. A timer saved under the
first agreement can't tell those two jobs apart with two ticks left.

The [timer check](../../../examples/budgeted_view.rs#L36) confirms that two ticks left in the first and last jobs share an address, while the middle job has a different next wait. Run `cargo test --locked --offline --example budgeted_view partition_composition_timer_keeps_the_next_waits`.

**To start in equilibrium** on an unbounded independent source, give
each of symbol $i$'s $d_i$ countdown positions mass $p_i/\mu$,
where $\mu=\sum_i d_i p_i$. Each position passes its mass down one.
The finishing positions send total $1/\mu$ back through the launch
split $p$, restoring exactly the starting masses. Thus to convert
launch shares to time shares multiply by duration and normalize;
to undo it divide and normalize. At capacity, short leads launches
by $\rho:1$ and long leads time by $3:2\rho$. This preserves the
distribution at a tick, not the state of a particular interrupted job.

Replay `cargo test --locked --offline --example clock_packet interrupted_symbol`.

### Can a two- and three-tick clock give any rational split?

**Yes, by changing the number of symbols of each duration.** Keep the two return times of the [open plastic tree](../../math/ladder/star.md#what-happens-if-one-arm-never-sends-the-tip-back), but give the short return $m$ distinguishable labels and the long one $n$. Under the fastest source their total shares are
$$p=m/g^2,\qquad 1-p=n/g^3,\qquad g^3=mg+n.$$
These are shares of **choices**, not of elapsed time or of messages at a fixed deadline.

For a reduced target $p=A/B$ strictly between zero and one, the possible growth factors are exactly the **positive integers with $B\mid g^2$**. Indeed $g=(n/m)p/(1-p)$ is rational and satisfies a monic integer polynomial, so is integral. Then $m=Ag^2/B$ forces the divisibility. Conversely, read two independent uniform base-$g$ digits. Stop on $m$ of the $g^2$ prefixes; otherwise read a third such digit. This gives $n=g(g^2-m)$ long labels and exactly the requested split. For each prime factor $r$ of $B$ with exponent $e$, the least $g$ takes $r^{\lceil e/2\rceil}$.

For example, take the [grouped share](../../math/partitions.md#when-does-grouping-hide-rounding-or-movement) $125/512$. Its denominator is $2^9$, so the least digit base is 32: stop on 250 two-digit prefixes and extend the other 774 to 24,768 three-digit labels.

**What changed?** A change of bin units multiplies each edge gain by the destination scale divided by the source scale. These factors cancel around each return. A common gain $c>0$ per tick multiplies the two path products by $c^2,c^3$, preserving $m^3/n^2=p^3/(1-p)^2$ and hence the split. Neither operation changes plastic’s one-label-per-leg odds. The rational construction changes the counts: the newest-first update $(x,y,z)\mapsto(my+nz,x,y)$ has determinant $n\ge g>1$. Undoing it requires division by $n$; even $(1,0,0)$ has no integer predecessor.

A **rational power** is a different change. Subdivide each tick into $b$ stages. The factor per stage is $g^{1/b}$, so $a$ stages give $g^{a/b}$, but the durations are now $2b,3b$ and the shares stay put. Only multiples of $b$ can finish a message. [Regrouping leaves on the original clock](ring/refinements.md) changes neither its labels nor its tick.

### When does a more balanced split earn a longer clock?

Choose between binary clocks with durations $(n-1,n)$, $n\ge2$, keeping **each clock's capacity-achieving source**. Write $h_n=\ln r_n$ for its capacity in nats per tick. Its short-to-long log odds are also $h_n$, because the durations differ by one tick. Give the design a score $J_n=h_n-\lambda h_n^2$ with $\lambda\ge0$: throughput pays, squared log-odds imbalance costs. This compares clocks, not arbitrary source probabilities on a fixed clock.

The rates fall strictly to zero. At any fixed $h>0$, increasing $n$ multiplies $e^{-(n-1)h}+e^{-nh}$ by $e^{-h}<1$; restoring the sum to one needs a smaller $h$. Also $h_n\le\ln(2)/(n-1)$. For two candidates the score difference factors exactly:

$$J_i-J_j=(h_i-h_j)\,[1-\lambda(h_i+h_j)].$$

Thus the switch from $n$ to $n+1$ is at $\lambda_n=1/(h_n+h_{n+1})$. These thresholds increase strictly to infinity. Below $\lambda_2$ golden wins; between $\lambda_{n-1}$ and $\lambda_n$, rank $n$ beats both neighbors and every more distant rate by the same factored comparison. Only the adjacent two tie at a threshold. For example penalties $0,1.5,2.5,3$ choose ranks $2,3,4,5$. Every finite penalty admits some positive score, since small enough $h_n>0$ has $\lambda h_n<1$: the scale $r=1$ is a limit, not a winning finite clock.

Here rank is the degree of $r_n^n=r_n+1$ (its polynomial is irreducible), not the dimension of space. The [two-sided whole-power rule](../handbook/arithmetic.md#which-one-selects-the-pair) is a *different constraint*: requiring $r+1$ and $r-1$ both to be integer powers of $r>1$ keeps only golden and plastic. A squared-skew price instead leaves room for every longer clock. Replay the rate and threshold comparisons with `cargo test --locked --offline --example clock_packet split_skew`.

## Switching the joining rule without changing the next part

Here the next size is the sum of two old sizes, $S_n=S_{n-a}+S_{n-b}$. The rule specifies **lags, not a growth ratio**. For positive starts and coprime lags the adjacent ratio tends to the positive solution of $r^{-a}+r^{-b}=1$: the nonnegative companion matrix is irreducible with cycle lengths of gcd one. Noncoprime lags advance separate residue classes; they have the same exponential rate but adjacent sizes need not approach a single ratio. For example `(2,2)` doubles each parity class without reconciling their sizes.

For the two plastic lag pairs the factorization is exact:

$$X^5-X^4-1=(X^3-X-1)(X^2-X+1).$$

The factorization tells us more than the common limit. Once the necessary history was built by the short rule, the long rule gives **exactly the same next integer**, not just a nearby ratio. Indeed $S_{n-1}=S_{n-3}+S_{n-4}$ and $S_{n-2}=S_{n-4}+S_{n-5}$, so $S_{n-1}+S_{n-5}=S_{n-3}+S_{n-2}$. Keep the five-term history available: switching instructions without changing outputs does not mean that two more lagged values can be recovered from a ratio sensor.

The converse has a condition. On long-rule history, define $d_n=S_n-S_{n-2}-S_{n-3}$. The quadratic factor gives $d_n=d_{n-1}-d_{n-2}$ once the long recurrence applies. This discrepancy is bounded and repeats every six ticks; it can be zero throughout on a compatible history.

The [six-beat bridge](../../proofs/frame/README.md#frameclock--three-ways-to-read-one-beat) identifies this discrepancy with two labeled rim orbits and states what initial value the translation must keep.

### When one history port goes missing

**If the recent values are already published, the reader can lose any one of five ports and still give the exact next value with two reads and one addition.** The short join uses lags 2 and 3; the long join uses 1 and 5. The pairs are disjoint. This is a reason to keep the second rule even when it offers no improvement on a clean signal: the reader can change its inputs without changing its output. It relies on a source obeying the short recurrence, not merely growing at the plastic rate.

### Returning to the forecast you left

A long history and its backward short extension need not agree on their two oldest entries. The discrepancy is what a detour must retain.

**What to retain.** Write the original long window as $(u,v,a,b,c)$. Alongside the live triple and elapsed ticks, save the two discrepancies $d=b-v-u$ and $e=c-a-v$. A short triple has a unique five-term backward extension: its preceding values are $v_0=c-a$ and $u_0=b-v_0$. At entry, the actual long window differs from this extension by $(e-d,-e,0,0,0)$. The short extension follows the long law too. Advance only that difference by $k$ long transitions, then add it to the backward extension of the **current** triple: the sum is exactly the uninterrupted long state. A zero pair means no correction at any horizon. Merely rotating the discrepancies modulo six is not sufficient: the missing *size* can grow even while the short-law discrepancy cycles.

**Why two extra coordinates?** At a known time the live triple distinguishes three rational-linear coordinates of the original five. Both window transitions are invertible on integers (subtract the newest summand to recover the dropped oldest entry). Five successive future outputs therefore distinguish the entire original long state. Fewer than two additional rational-linear readings leave a rational kernel, hence two different integer histories with the same retained record and different futures. The pair above attains this bound; it is not unique. This is for resuming the *whole stream*, not predicting one specified scalar, and is not a bound on packing multiple signed integers into one variable.

### Undo a switch, then perturb the record

A long tick sends `(u,v,a,b,c)` to `(v,a,b,c,u+c)`; subtraction restores `u`. A short tick sends `(a,b,c)` to `(b,c,a+b)`. Undo transitions in reverse order. `cargo run --locked --offline --features experimental --example joining_return` exercises the checked-integer detour and restoration.

### Can one split choice keep a phase alive?

Keep the same five-word tape and choose which rule appends its next word. On the latest pair of short prediction errors $(d,e)=(b-v-u,c-a-v)$, appending $u+c$ gives a new error $u+c-b-a=e-d$. Appending $a+b$ gives zero. The long step is therefore $(e,e-d)$ and the short step $(e,0)$. Neither can create a beat from $(0,0)$: on that compatible tape every choice produces exactly the same integers.

On a nonzero pair the long step preserves $d^2-de+e^2$ and has period six. This is the same $x^2-x+1$ phase as the [signed-golden register](../../proofs/frame/README.md#frameclock--three-ways-to-read-one-beat) and the [upper golden Salem parent's private phase](../phase/salem/ladders.md#what-does-degree-seven-add-to-the-sign-clock), not a Fibonacci mode. After a short step with nonzero remainder $(a,0)$, a second short step erases the beat if the intervening number of long steps is divisible by three. At either other residue it keeps $|a|$. For example, repeating one long then one short preserves a nonzero beat without tuning any weights.

The two existing error reads can disagree about when the beat is visible. Starting at $(1,0)$, the latest error is zero on beats 0 and 3; the previous error is zero on beats 1 and 4. At beat 0 the live window $(1,1,1,3,2)$ passes the latest short prediction exactly, yet the next long value is 3 and the next short value is 4. If the entire emitted tape is compatible, no reader of that tape alone can detect a beat. The separate long forecast retained during a detour can still carry one, but it is not the trajectory of the live switched tape. Replay these cases with `cargo test --locked --offline --features experimental --example joining_return split_phase`.

### Can one rewrite leave a delayed signal on a golden receiver?

This is a separate experiment from changing the join on one live tape. Use a common tick and let $z$ stand for one tick of transit. Launch two unit pulses along the short pair of delays, $S=z^2+z^3$, or the long pair, $L=z+z^5$. Both evaluate to one at $z=1/\rho$, but their arrival tapes differ. With initially empty causal receivers, compare the responses to the signed difference $D=L-S$. The plastic receiver adds the new input to its outputs two and three ticks back; the Fibonacci receiver uses one and two ticks back. Put $P=1-z^2-z^3$ and $G=1-z-z^2$. Then

$$
D=z(1-z)P=zG+z^5,\qquad \frac{D}{P}=z-z^2,\qquad \frac{D}{G}=z+\frac{z^5}{G}.
$$

Both first differ at tick 1. On plastic nothing remains after tick 2; without any recurrence the last difference is at tick 5. On the Fibonacci side the isolated precursor at tick 1 is followed at tick 5 by $1,1,2,3,\ldots$. With $F_0=0,F_1=1$, the later difference at tick $t$ is $F_{t-4}$, and dividing by $\phi^t$ tends to $\phi^{-4}/\sqrt5$. Swapping launches negates the difference; identical launches give zero. Two fixed output paths of equal delay agree at every tick. Increasing one path's delay by three ticks shifts **both** arrivals by three and multiplies its absolute-clock normalized amplitude by $\phi^{-3}$. No release step is added to the receiver.

**Multiple rewrites can cancel.** Starting signed rewrites $(+1,-1,-1)$ on three consecutive ticks multiplies $D$ by $G$. Now the Fibonacci output is just $D$, with no tail after tick 5. Two unit rewrites at ticks $a<b$, of either sign, cannot do this: their normalized amplitude is $\phi^{-4}(\pm\phi^{-a}\pm\phi^{-b})/\sqrt5$, which is never zero. These are consequences of the stated receiver and causal delays, not spontaneous switching or equality of the full plastic tape. Replay the direct recurrences and path controls with `cargo test --locked --offline --features experimental --example joining_return rewrite_delay`.

### What does a late correction cost?

**The clock starts at the mistake.** In the [composite repair](../../math/recurrences/repair.md), erase tick 2, counting from zero. Both `000000` and `001000` fit. The first check gives the missing word weight zero. The shifted check gives it weight two: tick 6 is zero or $-2$ respectively. Until then the observed histories are identical.

Suppose a 1 calls for one long-minus-short rewrite $D$ and a 0 for none. Guess 1 at the hole. If right, leave it alone. Waiting instead would launch the same signal four ticks later. If wrong, waiting would have given silence. With no correction the plastic response is $1,-1$ at ticks 3 and 4, but the golden response has a 1 at tick 3 and a Fibonacci tail starting at tick 7. Neither is the six-beat mode of the long rule.

Allow a launch after reading the current tick. The earliest correction is at tick 6, delay $d=4$. Send $-5$ rewrites there and $-3$ at tick 7. Nothing already emitted changes, including tick 6. Starting at tick 7 the plastic output is now $-5,2,3$ and the golden output $-4,-2,2,3$, then both stay zero. Removing the golden tail costs a new plastic disturbance. These are signed integer multiples of a rewrite, not a claim that a physical source has that many pulses available.

**Price for any positive delay.** Set the mistaken launch to time zero. A finite correction schedule has multiplier $1+z^d A(z)$ with integer coefficients; charge the sum of their absolute values in $A$ only. Since $D=zG+z^5$ is coprime to $G=1-z-z^2$, the golden output ends exactly when $G$ divides the multiplier. Equivalently, at the irrational root $q=1/\phi$, $A(q)=-\phi^d$ (the other root follows by conjugacy).

* **Only ticks $d,d+1$.** With $F_0=0,F_1=1$, $\phi^d=F_{d+1}+qF_d$. Irrationality forces counts $-F_{d+1},-F_d$, costing $F_{d+2}$.
* **Any finite schedule.** Put $L_d=\phi^d+(-q)^d$, the integer Lucas number. Taking $A(z)=-L_d+(-z)^d$ costs $L_d+1$. This is minimal except at $d=2$, where the consecutive solution costs three.

**Lower bound.** Each unit contributes at most one in absolute value at $q$, so at least $\lceil\phi^d\rceil$ units are needed. This proves the odd cases and delay two. For even $d\ge4$ the ceiling is $L_d$. Using that many units all at the first tick gives an integer, while delaying even one reduces the maximum magnitude by at least $1-q>q^d$. Neither reaches $L_d-q^d$. Reversing the mistake reverses every sign.

**Time to silence.** If the last nonzero launch is at $h$, the last plastic output is at $h+2$ by $D/P=z-z^2$. For a cancelled golden tail, polynomial division by $G$ leaves degree $h+3$. Both last outputs equal the negative of the final launch count. At delay four both schedules cost eight, but the consecutive one finishes on the golden receiver at offset 8 instead of 11. At delay five the costs are 13 versus 12 and the last golden offsets are 9 versus 13. Replay both with `cargo test --locked --offline --features experimental --example frame_rulers --example joining_return rewrite_delay`.

### Does the cheapest correction have to take that long?

**Yes from delay five on.** At minimum cost the Lucas schedule is then unique. Its last launch is at $2d$, its last plastic output at $2d+2$, and its last golden output at $2d+3$. A deadline on the receiver must allow for those extra ticks.

**Proof.** Compare any minimum correction of a mistaken $+1$ with spending all $C$ corrective units negatively at tick $d$. At $q$, after taking out the delay, the difference must be $C-\phi^d$. Each negative unit moved $k>0$ ticks later contributes $1-q^k$ to this difference. Each positive unit at offset $k\ge0$ contributes $1+q^k$. All contributions are nonnegative.

For $d\ge5$ the required difference is $1+(-q)^d$, between $1-q^5$ and $1+q^6$. At most two units can contribute since $3(1-q)>1+q^6$. A positive unit leaves no room for another contribution. Two delayed negative units cannot work either: their sums jump from $2(1-q)$ to $1$ to $2-q-q^3$, at offsets $(1,1),(1,2),(1,3)$. All other pairs give at least the last value. The first and third lie strictly outside the interval, and the target is never exactly 1. Thus one unit contributes, necessarily at offset $d$, positive for even $d$ and negative for odd $d$.

**All short-delay exceptions.** The same differences enumerate the ties. At delays one and two the difference is $1-q$, forcing a single negative unit one tick later. At three it is $1-q^3=2(1-q)$; at four it is $1+q^4=2-q-q^3=3(1-q)$. These are the only ways to reach the target with one, two or three nonzero contributions at those delays. In particular the middle finish at four also costs eight.

| Delay | Corrections as tick:count | Cost | Last plastic | Last golden |
|---:|---|---:|---:|---:|
| 1 | `1:-1 2:-1` | 2 | 4 | 5 |
| 2 | `2:-2 3:-1` | 3 | 5 | 6 |
| 3 | `3:-3 4:-2` or `3:-4 6:-1` | 5 | 6 or 8 | 7 or 9 |
| 4 | `4:-5 5:-3` | 8 | 7 | 8 |
| 4 | `4:-6 5:-1 7:-1` | 8 | 9 | 10 |
| 4 | `4:-7 8:+1` | 8 | 10 | 11 |
| 5 | `5:-11 10:-1` | 12 | 12 | 13 |
| 5, earlier deadline | `5:-8 6:-5` | 13 | 8 | 9 |

So if the golden output must be zero from tick 10 onwards at delay five, 13 is both necessary and sufficient. The `rewrite_delay` replay above checks the costs and the final nonzero ticks on both receivers.
