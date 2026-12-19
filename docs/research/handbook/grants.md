# Grants under changing shares

[Host contracts](hosts.md#hosts) · [Mathematical handbook](../../morph.md)

Change shares on **uncommitted units only**. After an interruption,
[settle the pending grant](#did-b-get-paid) before splitting again.
For [many recipients](#many-recipients-the-limit-and-the-rule-that-meets-it)
check [the grid](#which-grids-never-refuse) before the first grant.
[Moving reservations](#can-moving-only-the-queued-grants-meet-a-target)
requires permission, not just a better split.

### Fair grants when priorities change midstream

**Twelve worker-minutes.** At odds 1:3, spend four (A gets one) and
irrevocably reserve two (A gets another, half a unit ahead). Now switch
to 3:1. A gets $6(3/4)-1/2=4$ of the free six. Final commitments: 6:6.
Even giving A all six cannot make that 9:3.

For two persistent recipients start [`Credit::grant`](../../proofs/credit/grant.md)
even. Carry entitlement minus grants: A gets the running sum of each
batch size times its represented share, rounded halves up. Error stays
within half a unit even for adaptive shares. Ties to even fail: targets
½ and 1½ would pay two from one new unit. Count equal-cost commitments,
not starts or completions; meter variable costs. [Occupancy](capacity.md)
is a separate limit.

Maximum absolute prefix error in 256 unit grants
(`cargo test --locked --offline --test credit_handbook interrupted_and_moving_cuts -- --nocapture`):

| Target A share | Round each grant afresh | Carry credit | Golden rotation, no credit |
| --- | ---: | ---: | ---: |
| Constant ¼ | 64 | ½ | 1½ |
| ¼ then ¾ after turn 128 | 32 | ½ | 1½ |
| ¼ if rotation phase is below ½, otherwise ½ | 32¼ | ½ | 31¾ |

The rotation pays A when $u_t=\{t/\varphi\}<p_t$. In the last row this
means $u_t<1/4$: grants approach ¼ per turn, entitlement ⅜. Coverage
of fixed intervals cannot guarantee fairness under moving cuts. A lottery
at fixed ¼ gives no grant in eight independent draws with probability
$(3/4)^8$; credit gives exactly two. See [fixed rhythms](../recursive/grant-words.md).

#### When does changing a child share cost the leaf?

**Opposite phases can starve a leaf without either splitter missing its
local target.** Give the parent half of one unit per turn starting even.
It gets the odd turns. The child asks for everything on even turns
and nothing on odd turns. After eight turns it has zero, not the two
units predicted by the product of the shares. Charge at the root if
the root must guarantee that product.

On turn $t$ offer $m_t$ units at parent share $p_t$. Offer the child only
the parent's actual grant $a_t$ at child share $q_t$. Write $c_t,r_t$
for the closing parent and child debts (entitlement minus grants).
The parent grants $a_t=m_tp_t+c_{t-1}-c_t$. The leaf grants
$a_tq_t+r_{t-1}-r_t$. Subtract the root target
$Y_T=\sum_{t=1}^T m_tp_tq_t$ from the issued leaf total $G_T$:

$$
G_T-Y_T
=r_0-r_T+\sum_{t=1}^T q_t(c_{t-1}-c_t)
=r_0-r_T+c_0q_1-c_Tq_T+
  \underbrace{\sum_{t=1}^{T-1}c_t(q_{t+1}-q_t)}_{\text{retuning term}}.
$$

The signed term charges a change at the debt **before** the next offer,
including turns on which nothing reaches the child. Keep its running
sum, the previous share, and the opening boundary contribution to
recover the prefix error without replaying old offers. The retuning
magnitude is at most half the total variation
$\sum_{t<T}|q_{t+1}-q_t|$; that bound need not track cancellation.
Including the boundary terms gives
$|G_T-Y_T|\le 1+(q_1+q_T+\sum_{t<T}|q_{t+1}-q_t|)/2$ for arbitrary
opening debts. Constant shares remove the retuning term, not the
boundary debts.

| Child gets a full share on | Leaf issued | Root product target | Retuning term |
| --- | ---: | ---: | ---: |
| Even turns | 0 | 2 | −2 |
| Odd turns | 4 | 2 | +2 |
| Turns 3–4 and 7–8 | 2 | 2 | 0 |

All three close with both debts zero. Repeat the first two schedules
and the error grows by one unit per pair, in opposite directions.
The third schedule applies the requests `0,1,1,0,0,1,1,0` only
when the parent debt is zero, holding the previous share otherwise.
The turn-two request for a full share waits until turn three.
This suppresses the retuning term against the **applied** target; it
does not promise to meet the original request on time.

Opposite phases can also cancel without waiting for neutral debt. Use the
even phase for four turns and the odd phase for four: the retuning term is
minus one at the midpoint and zero at the end, despite further switches.

**Down a fixed path.** For stage $i$ let $d_{i,t}$ be its closing debt
and $w_{i,t}$ the product of all shares strictly below it on that turn
(one at the leaf). Substituting each stage's grant into the next gives
the leaf's excess on a turn as $\sum_i w_{i,t}(d_{i,t-1}-d_{i,t})$.
Sum by parts at every stage: the boundary contribution is
$\sum_i(w_{i,1}d_{i,0}-w_{i,T}d_{i,T})$, and the retuning contribution
is $\sum_i\sum_{t<T}d_{i,t}(w_{i,t+1}-w_{i,t})$. The total magnitude
is bounded by half the sum of the endpoint weights and the variation
of all the downstream products, since every debt has magnitude at most
half a unit.

Run `cargo test --locked --offline --test credit_handbook nested_grant_retuning_meter`.
The replay uses quarter shares through three stages, with at most eight
turns of up to eight units: the leaf total needs at most 4,096 ticks
on the $4^3$ grid. It checks every prefix against actual grants and
independent accrued-entitlement rounding, including a restart after the
parent grant but before its child offer. Restore the issued parent
amount and pending shares, not just the two credit words. These are
represented shares and **issued** units, not a measurement of delivery,
a right to spend, or a claim that a deferred change was accepted.

#### How far behind can either child fall?

**Less than $5/4$ turns, even with arbitrary retuning, if both children
can accept old debt.** This requires changing who gets the next turn.
The error meter above can detect starvation but cannot prevent it.

Start the parent at `Credit::EVEN`. Let $Y,Z$ be cumulative nominal
entitlements from the root, increasing by $mpq,mp(1-q)$ respectively,
including on releases when neither child gets a turn. The actual
parent total is $P=\lfloor Y+Z+1/2\rfloor$. Assign all new turns
irrevocably. Pay A as many as possible without exceeding $Y+3/4$:

$$
A'=\min(A+\Delta P,\lfloor Y+3/4\rfloor),\qquad B'=P-A'.
$$

Here $A$ is the previous grant total and $Y,Z,P$ include this release.
Neither count decreases: the cap on A never falls, and A takes at most
the increase in $P$. If A takes all new turns, B stays under its old
cap and hence under $Z+3/4$. Otherwise $A'>Y-1/4$, so
$B'<Z+3/4$ since $P\le Y+Z+1/2$. Thus the chosen integer is also
above or on the required lower bound $P-Z-3/4$. Each child is at most
$3/4$ ahead. Their combined debt is less than $1/2$, so neither can
be $5/4$ behind.

**Sharp on each grid.** If parent increments are multiples of $1/D$,
with $D$ a power of two at least four, combined debt is at most
$1/2-1/D$. Hence the worst absolute error is at most $5/4-1/D$.
Give the parent half a turn, divided equally: one whole turn arrives.
Whichever child loses, direct the next $1-1/D$ entirely to it.
No further turn arrives, leaving that child exactly $5/4-1/D$ behind.
This defeats every causal split, including one that knows the horizon
is two. Thus $5/4$ is the supremum across grids; for represented
64-bit parent shares the sharp bound subtracts $2^{-64}$.

**Permission matters.** With the alternating full shares above, only
B has positive weight whenever a turn arrives. If zero weight forbids
service, every legal rule pays B every time and A falls arbitrarily far
behind. Exclude ineligible recipients, not just their new entitlements;
if nobody can accept a mandatory turn the contract is infeasible. Do
not apply this guarantee to that host. For fixed child share $q$,
ordinary nested `EVEN` grants already have error at most $(1+q)/2$
for A and $(2-q)/2$ for B. At a full parent turn and quarter A, the
local rule pays B (error $1/4$); the cap rule pays A (error $3/4$).

**Restart.** Keep parent credit and just one signed balance $Y-A$.
Add $mpq$ before testing the cap, then subtract the new A grant.
Two quarter-parent offers demonstrate why: if the first names A or
B exclusively, both deliver nothing and leave identical parent and
local credits. A second quarter naming B delivers one turn, which
goes to **A** only in the first history. The [replay](../../../tests/credit/nested_fairness.rs)
uses sixteenth shares, so the carried balance fits in `i16` in units
of $1/256$. It refuses unrepresentable `i64` offers or scaled
intermediates before installation. Full precision would need the
product grid, not a second rounded share. Test every two-offer
unit prefix on this grid and a separate two-release minimax game:
`cargo test --locked --offline --test credit_handbook nested_grant`.

#### Which promise fits the eligible turns?

On a **sealed** schedule, a pair of prefix times can certify that even
perfect foresight cannot keep both children within a promised error.
In the alternating example above, a tolerance of one turn suffices
through release four. At release five the third turn must go to B,
already owed only $3/2$ in total. The minimum tolerance has risen to
$3/2$. After eight releases it is two. By contrast, at a single full
turn with quarter share for A, paying B immediately is already optimal.

Keep the same $Y,Z,P$. At release $t$ the host permits between $l_t$
and $u_t$ inclusive of the new turns to go to A, with the rest to B.
An empty grant range is an immediate obstruction: if neither child
can accept a mandatory turn, no error budget repairs that. For
tolerance $E$, the two inequalities on $A_t$ and $P_t-A_t$ give

$$
L_t=\lceil\max(Y_t,P_t-Z_t)-E\rceil,\qquad
U_t=\lfloor\min(Y_t,P_t-Z_t)+E\rfloor.
$$

Begin at $L_0=U_0=0$. Shift the previous reachable interval by
$[l_t,u_t]$ (add the lower ends and the upper ends), then intersect
with $[L_t,U_t]$. This loses no assignments: sums of consecutive
integers have no gaps. An empty local interval fails even without a
lock. Otherwise, carry the time $s$ of the last binding endpoint on
each side. If the shifted lower end exceeds $U_t$, then
$L_s+\sum_{s<i\le t}l_i>U_t$; if the shifted upper end falls below
$L_t$, then $U_s+\sum_{s<i\le t}u_i<L_t$. Either inequality rules
out **every** assignment just from those endpoints and intervening
locks. For instance, if A is due all of turn one and B all of turn
two, locking the second to A rules out zero error between times one
and two, even though each time separately admits an integer total.

On success, start at the final maximum and walk backward. Take the
smaller of the previous reachable maximum and $A_t-l_t$; the forward
intersection ensures this predecessor is at least $A_t-u_t$ and still
reachable. The differences give the grants. Feasibility persists as
$E$ increases, so bisect in exact product ticks up to the final
parent issue plus half a turn, which bounds both nominal totals and
all payments. This prices a known schedule, not permission to consult
future locks or a promise of completed work.

The [replay](../../../tests/credit/corridor.rs) uses quarter shares
and sixteenth-turn ticks. It checks the actual parent grants against
cumulative rounding, the minimum against literal assignments, and
each reported conflict without imposing the intermediate error bounds.
Run `cargo test --locked --offline --test credit_handbook nested_grant_corridor`.

#### How early must a lock be announced?

**No fixed amount of preview suffices for a half-turn promise.** Pay
one turn due equally to A and B. Then issue $k\ge0$ turns, each owed
and locked to A. The last turn is again owed equally but locked to
one child. The public family consists of the two possible last locks.
All $k+2$ releases pay real turns.

On either sealed tape give the first turn to the child **not** locked
in at the end. Each intervening payment preserves the half-turn error
and the last clears it. The first split already costs half a turn, so
this is optimal. With $h$ future releases visible in addition to the
current one, the least sufficient $h$ is $k+1$. Any shorter preview
forces the same opening choice on both tapes. On one tape its recipient
gets both split turns and ends one whole turn ahead. One is also an
upper bound, whichever child starts. Extra time to watch the intervening
turns does not help once the opening grant is committed.

**Test a public family, not each tape separately.** Group together
all tapes with the same visible prefix at each release. For a proposed
tolerance, work backward. Start each group's safe cumulative A count
at the local integer interval $[L_t,U_t]$ above. For every possible
next observation, let $[a,b]$ be its safe count and $[l,u]$ its legal
grant to A. Intersect the current interval with

$$[a-u,b-l].$$

This is exact: a count $x$ can enter that child precisely when
$[x+l,x+u]$ meets $[a,b]$. The current count must work for **every**
next observation, but the next grant can differ **after** observing it.
Reject empty intervals or illegal splits. From zero each possible
opening group must be reachable. At issue time take the smallest legal
grant entering the observed group's safe interval. Bisect as for a
sealed tape. No warning rescues a mandatory turn with neither recipient
eligible.

**Price the bit, not hindsight.** The [restart](../../../tests/credit/preview_notice.rs)
prepends a forced A payment, then uses $k=1$. Keep the public policy,
epoch, observed prefix and cumulative A paid. A trusted bit naming the
last lock, stamped for this epoch and release, can select the corresponding
policy before the split. With the final turn locked to B, the resumed
A grants change from `0,1,0` to `1,1,0`. With A locked the same purchase
changes nothing. Price peak error at one per sixteenth of a turn. Across
the two tapes a guaranteed timely bit saves eight before fees; at eight
the buyer ties skipping. At fee one, the worst bill is nine versus
sixteen. Missing, stale or one-release-late notice still costs one,
giving seventeen. The late policy cannot undo the committed grant.

Run `cargo test --locked --offline --test credit_handbook nested_grant_preview -- --nocapture`.
The [policy check](../../../tests/credit/preview.rs) independently tries
all legal grants after each distinct observation on small branching tapes,
including zero issues. The unbounded preview claim follows from the
two-lock construction, not the sweep.

#### How many lock bits need to travel?

**One bit per hidden lock, not per release.** Concatenate independent
copies of the split, forced payments and last lock above. Block lengths
are public. A dispatcher sees $h$ releases ahead, plus one fixed-width
message sent before service by a host that knows the tape. A half-turn
promise forces exact payment at each block end: both ideal totals there
are integers. Thus each opening must pay the opposite of its last lock.
Send the locks at distances $k+1>h$ in block order. This suffices.
For necessity, fix every visible lock and vary the $r$ hidden ones.
At the first differing block the visible prefixes still match, including
the preview, but the grants must differ. So all $2^r$ labels are needed.
No advice permits a grant to an ineligible child.

For a general public finite family, first reject any tape infeasible on
its own, including a mandatory turn with neither recipient. Join two tapes
by an edge if they cannot share a causal policy at the proposed error.
**The fewest labels equal the fewest colors that separate adjacent
tapes.** Different colors can select different policies. Why can a whole
color class share one policy when only pairs were tested?

In the preview tree include a root with paid count fixed at zero. At
any node with feasible descendants, the safe interval is the intersection
of the intervals obtained along its individual tapes. Work up from the
leaves: pulling back a nonempty intersection through one observed grant
range $[l,u]$ subtracts $u$ from the largest lower bound and $l$ from the
smallest upper bound. This is exactly intersecting the separate pullbacks.
Intersect across observations and with the local error interval as before.
At a deepest failure two tapes therefore witness the crossing bounds.
Equal endpoints still permit their common integer. This argument needs
intervals; it fails for [chute choices](../../proofs/acquisition.md#what-if-the-next-shift-changes-the-chute-map).

The [small check](../../../tests/credit/notice_labels.rs) tries label
assignments against literal grant trees. That offline search and the
shared family are not sender bits. The [priced replay](../../../tests/credit/notice_blocks.rs)
uses distances one through nine, alternating final locks starting with A,
and a trusted four-byte epoch. Each epoch fixes the public schedule,
preview and message format. At $h=1$, eight bits take five bytes with
the stamp versus six for all nine. At $h=8$ the lone bit still takes
five bytes. Price one per byte, extra preview release and sixteenth-turn
of peak error. The compact, full, skip and nine-release preview bills
at the first comparison are 13, 14, 16 and 16. A late or stale compact
message misses the single admission cutoff and costs 21 with fallback.

Run `cargo test --locked --offline --test credit_handbook nested_grant_notice -- --nocapture`.

#### Can the reservation arrive before the split?

**Send the first lock separately for a split at byte 26. Wait for the
packed locks if the split is at 31.** In this [serial replay](../../../examples/budget/reservations.rs)
the other stream sends six escaped bytes first, spending 16 wire bytes.
The next ten buy either one complete stamped lock or just the first
frame of the bitmap. Its last byte needs another frame. At 30 the first
opening is still lost, but the next opening can use the same bitmap.
Changing just one competing escape to an ordinary byte brings the
bitmap in at 30. No later receipt can reverse a grant.

```sh
cargo run --locked --offline --example budget -- reservations
```

Append a file or `-` for standard input. For example:

```text
# epoch, future releases visible, chunk limit, total wire allowance
17 1 6 512
# competing bytes in hex
7e 7d 7e 7d 7e 7d 7e 7d 7e 7d 7e 7d
# opening tick, distance to the final lock, recipient of that lock
25 2 B
64 1 A
```

Here the one-byte compact and full bitmaps tie. Move the opening to 24
to miss both. Use 1–64 disjoint blocks; distance $d$ means $d-1$ forced
A turns. The trusted four-byte little-endian epoch binds the schedule
and format. Bitmaps use low bit first, A set. Individual notices instead
append the zero-based block number and a byte for its lock to each
stamp, in order, skipping visible locks. Neither purchase nor preview
alters eligibility.

The [same sender](../../../examples/budget/serial.rs) shares the line
by actual escaped bytes. One byte takes one tick. It must reserve a
worst-case frame before sending; unsent bytes at refusal are listed.
Only complete records confirmed by the opening tick count. Frame length,
arrival time and partial bytes are not inputs to the grant rule. With
no announced lock or timely notice, pay A if behind, otherwise B.
Report cumulative service and signed A error in half-turns after each
block, tracking the peak on every turn. This example prices wire bytes
and delay to the last competing receipt versus skip at one each,
unserved competing bytes at 16 each and peak error at 128 per half-turn.
The built-in 17 hidden locks cost 15 wire bytes packed versus 170
separately; once both arrive in time, the extra frames buy no service.
These are four policies at chosen prices, not a coding optimum.

#### What do I need to restart?

Keep the unit, ordered identities, exact credit, request position and
pending decision. A departed recipient's credit is not the replacement's.

- At half shares one bit predicts the winner but leaves [63 bits of position](checkpoints.md#where-did-the-requests-stop) among $2^{64}$ requests.
- [Restrict future offers](checkpoints.md#when-does-a-smaller-checkpoint-suffice) to shrink a checkpoint or [narrow uncertain credit](checkpoints.md#can-this-checkpoint-outlast-its-promise) with receipts. [Each probe costs a grant](../recursive/cost-cut.md#can-the-price-change-after-every-answer).
- With [multiple splitters](checkpoints.md#which-feedback-paths-can-run-in-any-order) or [disconnected writers](checkpoints.md#can-disconnected-writers-recover-the-next-split), check which reports determine the next grant.

**Three recipients.** In the [kernel example](../../../src/credit.rs)
balances `[0,3,−3]` in sevenths and ends `[2,2,7]` pick B despite zero
width. Exclude sleeping B and A wins a tie with C. After reserving for B,
confirmed zero cost restores the balances: the same offer picks B again.
If B used the unit it picks C. Three `i64`s (24 bytes) plus the denominator
avoid recomputing balances, not checking delivery. Net savings unmeasured.

#### Did B get paid?

Start even, offer one unit at `Share::of(1, 2)` and save the proposed
word. Stop either side of B's commitment, before the reply. Same word,
same request position. Skipping risks zero payments; retrying under a
fresh name risks two.

In the [local replay](../../../tests/credit/checkpoint.rs) the recipient's
ledger entry **is** delivery. Stage a file, attempt an atomic no-overwrite
hard link keyed by run and original offer number, then compare with the
stored entry. Delivery and cancellation race; first wins. Retry under
that key; a different recipient conflicts.

| Entry after reopening | Resume with | Next offer at the same third |
|---|---|---|
| B paid | Pending word | A |
| Cancelled | Opening word | B |

Use a new key for the next offer even when cancellation repeats the
arithmetic position. Keep cancellations: deleting `B-` lets a delayed
`B+` pay after rollback. Timeout settles nothing.

[Lee et al., §§3–4.1](https://web.stanford.edu/~ouster/cgi-bin/papers/rifl.pdf)
commit effect and result durably together in RIFL, move the record with
the object and reject stale retries even after collection. The replay
does none of that for external effects: a separate receipt leaves a gap
on either side of payment. It tests neither power loss nor failover.
Run `cargo test --locked --offline --test credit_handbook a_missing_reply`.

#### Which grids never refuse?

Check **before subtracting** the winning unit. Start $n\ge1$ identities
at zero. Each turn divide $T\ge1$ integer ticks. Add each width to its
owner's balance to get a score. Subtract $T$ from a highest eligible
score and carry balances by identity. Every valid sequence fits `i64`
exactly when

$$T+B\le M=2^{63}-1,$$

where $B$ is the largest attainable balance in ticks. Compute in wider integers.

**All compete, even at zero width.** Start $S_n=0$. For $j=n,\ldots,2$
set $x=S_j+T$, $S_{j-1}=x-\lceil x/j\rceil$. Take $B=S_1$.
Any $j-1$ balances sum to at most $S_{j-1}$ by induction: a set containing
the winner cannot gain. Otherwise include the winner. Of their combined
score $y\le x$, at most $y-\lceil y/j\rceil$ remains, nondecreasing in $y$.

Attain equality by giving each tick to a lowest-scoring unserved owner.
Their scores stay within one. A winner at $q$ falls to $q-T\le q-1$,
no higher than any survivor. Earlier winners get zero width; adding
the next $T$ ticks puts the maximum strictly above them. Each pick thus
removes exactly the ceiling of the mean, leaving the last owner $S_1$.

**Any nonempty set competes.** Divide all ticks among ready owners and
freeze sleepers. Then $B=\lceil(T-1)(n-1)/2\rceil$.
The [Freeze proof](../recursive/idle.md#guarantees-and-their-limits)
bounds both signs and drives every sorted gap to at least $T-1$:
repairing a smaller gap increases the bounded integer sum of squares.
The maximum exceeds or equals the zero mean plus the average of
$0,T-1,\ldots,(n-1)(T-1)$. Round up.

Both give zero for one owner or one tick. Adding a width cannot underflow.
After debit the winner stays above $-T$ with all competing (scores sum
to $T$), or at least $-B$ with sleep. Conversely, once at $B$, give
that owner all $T$ ticks. Even though payment restores the ledger, the
addition must fit. An earlier refusal already disproves universal safety.
Changing the grid, opening balances or debt ownership needs a new check.

- **Two owners.** Split as evenly as possible, extra tick to A. Give B
  everything next: its score is $T+\lfloor T/2\rfloor$. The last safe
  $T$ is $\lfloor(2M+1)/3\rfloor=6\,148\,914\,691\,236\,517\,205$.
  One more tick changes `Some(1)` to `None`; neither changes the balances.
- **Eight always ready.** At $T=\lceil2^{63}\cdot280/761\rceil$ the
  exact peak is $M$, but $\lfloor T H_8\rfloor=M+1$. The harmonic
  shortcut is sufficient, not necessary.
- **All ready.** Group denominators in $[2^j,2^{j+1})$; each group
  adds at most one to $H_n=\sum_{j=1}^n1/j$. Thus $T(1+\lfloor\log_2 n\rfloor)\le M$
  suffices. On up to 64-bit `usize`, $H_n\le1+64\ln2<46$, so $2^{57}$
  ticks fit. With sleep that grid is safe only through **127** identities.

```sh
cargo test --locked --offline --lib two_recipients_are_refused_only_above_the_safe_total
cargo test --locked --offline --test credit_handbook -- reachable eight_recipients_fit
cargo test --locked --offline --example idle -- frozen_subsets ready_pairs
```

#### Can moving only the queued grants meet a target?

Keep earned entitlements $E_i$, assignments $a_i$ and locked counts
$s_i\le a_i$ (spent or promised). Unlocked units may move anywhere or
retire. The host fixes final supply $N$.

Split one unit among ABCD, one among BCD, one among CD, each equally. Pay A, B, C.
Now $E=(3,7,13,13)/12$. At tolerance ¾, A and B can have zero or one,
C and D need one each. Keep supply at three.

| Which old grants are locked? | Can the host meet the same target? |
|---|---|
| None | Yes. Largest remainders gives $(0,1,1,1)$: move A's unit to D. |
| A and C | Yes. Keep A's unit and move B's to D instead, giving $(1,0,1,1)$. |
| A and B | No. Keeping both and granting one each to C and D would require four units. |

Same number unlocked, different answer. For tolerance $e\ge0$ set
$L_i=\max(s_i,\lceil E_i-e\rceil)$, $U_i=\lfloor E_i+e\rfloor$.
Feasibility is exactly $L_i\le U_i$ and $\sum L_i\le N\le\sum U_i$:
fill from the floors to capacity.

**Fewest transfers.** Write $A=\sum a_i$, $k=(N-A)_+$ new,
$r=(A-N)_+$ retired. Clamping $a_i$ into $[L_i,U_i]$ forces
$X=\sum(a_i-U_i)_+$ departures and $D=\sum(L_i-a_i)_+$ arrivals.
At least **$\max(0,X-r,D-k)$** old units must change owner.
If the clamped sum $A-X+D$ is low, add within bounds: clipped donors
are full, so departures stay $X$. If high, remove: clipped recipients
are at their floors, so arrivals stay $D$. Keep each owner's overlap
including locks. Departures minus retirements equal arrivals minus
issues, attaining the bound.

[`repair`](../../../src/experimental/grants.rs) takes integer bounds
before locks and a transfer budget. It returns the exact minimum even
if over budget; optional `u64` counts change only on success. Bad locks,
infeasibility and old supply above `u64::MAX` fail; a larger sum of
ceilings alone does not. No allocation. Revalidate before committing:
input order breaks ties, not host priorities. [`settle`](../../proofs/credit/settle.md)
reprices work without moving it.

**How many histories can rule out a common grant?** For $d\ge2$ owners
and at most $q$ truthful threshold questions, **$d\,2^q$ suffice and
sometimes all are needed**. Each history has a distinct ordered rank and
an integer interval per owner. The dispatcher knows this table but not
the rank. All cuts are available before commitment, with no travel cost.
Keep supply, opening assignments, locks and transfer authority fixed.
The host must permit any allocation obeying the surviving bounds, with
interchangeable unlocked units. This is not permission to undo service.

Intersect the bounds of a candidate block, raising floors to the locks.
A crossed coordinate needs at most two histories to exhibit it. If the
floors require too many units, keep one maximizing history per owner.
If the ceilings leave too little room, keep the minimizers instead.
Even a transfer cap preserves the bound: at unchanged supply the
minimum price above is $\max(X,D)$. Excess $X$ depends only on ceilings,
deficit $D$ only on floors. Keep the extrema for the sum that breaks
the cap. These are witnesses of at most $d$ histories in every case.
The replay uses `u64` counts and supply; `repair` accumulates bounds
in `u128`, so a sum of ceilings above `u64::MAX` need not disqualify a
grant.

As in [ordered search](lookup.md#how-many-histories-rule-out-every-search),
take longest feasible prefixes. A bad singleton already suffices.
Otherwise each failed extension forces a cut within its witness's rank
span. Successive spans can share an endpoint but no gap. With $k=2^q$,
the first $k$ failures therefore require more than $k$ leaves even on
just their witnesses. With at most $k$ blocks, bisect the list of blocks
by asking whether the rank precedes the first rank of the right half.
Run `repair` on the chosen block's common bounds, not on the hidden row.

For sharpness, take supply $k+d-2$ and allow all transfers. In each
block $i=1,\ldots,k$ give each owner one successive rank, imposing only
a lower bound for that owner. In owner order the demands are

$$k+1-i,\quad \underbrace{1,\ldots,1}_{d-2},\quad i.$$

Each block needs one more unit than exists, forcing its own internal
cut. Remove any rank in block $i$. Cut just before the last rank in
each **earlier** block and just after the first rank in each **later**
block. Ordinary pieces between cuts take their last-owner demand from
block $j$ and their first-owner demand from $j+1$, saving one unit.
The piece through $i$ loses a middle demand or replaces a missing
end demand by one smaller from its neighbor (zero at the edge).
Outer pieces missing an end also fit. Distribute any slack. This gives
$k$ leaves without changing rank names, including one leaf for $q=0$.
At $d=2$ there are no middle owners: fixing the first count determines
the second, recovering the scalar bound.

For example, A holds two units and either B or C needs one. Without
notice move one to each. Lock one A unit **before** the search or cap
transfers at one: the same supply now needs a comparison, followed by
one move to the named recipient. [Replay the transfers and compare with
literal vectors and trees](../../../tests/credit/owner_probe.rs):
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook owner_probe`.

#### When can randomized grant completions keep every posterior at most one half?

**Each group of notices needs at least as much conditional mass among its
neighbors as it has itself.** Condition on the entire public preview and
committed prefix. Give each possible private notice $i$ its resulting
positive mass $\mu_i$. After learning the notice, the issuer can privately
randomize over finitely many lawful completions. Connect two distinct notices
if they can produce the **same complete public trace**: all visible issues,
order, timing and receipts, not just the same allocation. For a notice set
$U$, let $N(U)$ be the union of its neighbors. A lawful policy with posterior
at most $1/2$ on every possible trace exists exactly when
$\mu(U)\le\mu(N(U))$ for every $U$.

To see necessity, put the joint masses of the notices reaching one trace on
consecutive arcs of a circle whose circumference is their total mass. Each
arc is at most half the circle. Pair opposite points: except at endpoints,
they belong to distinct notices. Splitting the column this way assigns an
equal mass to the two ends of each pair, and restores every notice's mass
when summed over traces. Conversely, given nonnegative edge weights summing
to $\mu_i$ around each notice $i$ (a weighted fractional perfect matching),
send each edge's weight from both endpoints to any one common trace.
For notice $i$, choose an incident edge with probability its weight divided
by $\mu_i$. Each pair contributes an equal split, and their mixtures keep
every posterior at most $1/2$.

To find the edge weights, make left and right copies of the notices, with
supply and demand $\mu_i$ on the two copies of $i$. Permit transport only to
neighbors. The max-flow min-cut theorem gives exactly the stated weighted
Hall inequalities: separating a left set $U$ from the sink also puts its
neighbors on the source side, so the cut has capacity at least total mass
exactly when $\mu(U)\le\mu(N(U))$. Average the resulting transport with its
transpose; each undirected edge then gets the mean of its two directed
amounts, and incident weights sum to $\mu_i$. If $U$ violates the inequality,
$U\setminus N(U)$ still violates it: subtract the shared mass and note that
its neighbors lie in $N(U)\setminus U$. It is independent, so a failing group
can be certified by notices that cannot share traces with one another and
whose combined outside partners have too little mass.

For example, use four owners capped at one, three total issues, and prefix
$\{1,4\}$. After a low preview ruling out owner 1 from the notice, the three
remaining notices are $\{2,4\},\{2,3\},\{3,4\}$. Each requires service to
every owner outside the notice. With one issue left, the outer notices force
omissions 2 and 3 respectively; the middle can choose either. Under uniform
conditional masses, sending the middle to omission 2 with probability $p$
leaves the larger of $1/(1+p)$ and $1/(2-p)$ as the peak posterior. A fair
split attains $2/3$, not $1/2$, even though every trace still has two possible
origins. At conditional weights $1:2:1$, send one unit of middle mass to
each omission to attain $1/2$. Any deterministic completion leaves one
outer notice alone. If the middle notice may omit 2 only by issuing a tick
later than the outer notice, the allocation is unchanged but those traces
no longer share mass; even the balanced weights fail.

The graph is specific to the half cap. Three notices with trace menus
$\{a,b\},\{b,c\},\{c,a\}$ form a triangle in it, but no trace can retain
all three. A cap of $1/3$ needs at least three origins on each trace that
occurs. This test does not choose the preview, or count a later release
of the same notice as part of this single completion.

The [replay](../../../tests/credit/prefix_posterior.rs) installs the grants
and independently enumerates assignments of mass to literal trace columns
on small menus. With integer masses, an integer bipartite flow exists
whenever a real one does, so half-units suffice after averaging in this
referee. Run `cargo test --locked --offline --features experimental-grants --test credit_handbook owner_prefix::posterior`.

#### How many demands defeat a grant made before notice?

**Failure can require all $\binom{d}{m}$ possible notices**, rather
than the $d$ histories for one common final owner box. Use $d$
owners, each capped at one, with final supply $d-1$. Install exactly
$m$ whole units irrevocably ($1\le m<d$) before notice. Each
nonempty notice set $S$ requires every owner outside $S$ to receive
one unit by the deadline. It need not disclose a preferred
allocation. The dispatcher knows the possible notice sets, not the
one that will arrive.

Write $T$ for the prefix owners. After a full notice, omit one owner
from $S\setminus T$ and install the rest. Thus $T$ is safe precisely
when that difference is nonempty for every possible $S$. If all
prefixes fail, one defeating notice per prefix certifies failure.
The family of all $m$-subsets is sharp: each $S$ defeats only $T=S$.
Delete a notice $S_0$ and prefix $S_0$ works on every remaining
notice. With four owners and two early units, all six demands are
necessary. With one early unit the bound falls to $d$. Private
randomization cannot guarantee success: any prefix selected with
positive probability loses on the matching notice.

No notice requires one final allocation on the entire menu:
the omitted owner must lie in every $S$. A partial notice after
the prefix has exactly the same intersection rule on its remaining
possibilities, except that a paid owner in $T$ cannot be omitted.
For prefix AB, notices AC and BD admit omissions C and D respectively,
but no common omission. Full notice before commitment instead lets
the dispatcher choose an omission first and put all $m$ early units
elsewhere. Even one truthful bit before commitment suffices on the
hard family if a full notice follows: ask whether A is in $S$ and
give A the opposite membership in $T$. A bit that can be arbitrarily
replaced provides no such guarantee: each report can reach the
prefix on its own defeating notice, and an accurate late notice
does not undo that commitment.

**The price of a repair.** Deferring one early unit gives a prefix
of size $m-1$, too small to contain an entire $m$-subset. It works
if the late window can install $d-m$ units instead of $d-1-m$.
Alternatively leave the prefix solely as movable reservations.
On $T=S$, move one queued unit from $S$ to its complement, then
omit its old owner. This needs one transfer before the final issue
deadline, not permission to move spent service. In the four-owner
fixture, either repair uses two late slots: two issues after
deferral, or one transfer and one issue. With only one late slot,
neither suffices on the hard input.

**A bit can arrive on time for service but too late for privacy.** Use
the six equally likely two-owner notices on four owners. The observer
sees the preview bit, when it arrives, and the ordered grants. The
controller sees the full notice privately only after the early grants;
before the bit it has no information about the notice. Delivery and
silence follow a fixed schedule, and private coins are not published.
Measure the largest conditional probability of any one notice over
all possible public traces, including completion.

| Preview right | Bit arrives | Early / late issues | Best worst posterior |
|---|---|---:|---:|
| Recodable | Before first grant | 2 / 1 | $1/3$ |
| Recodable | Between grants | 2 / 1 | $1/2$ |
| Either | After both grants | 2 / 1 | No exact policy |
| Native `A in S` | Before first grant | 2 / 1 | $2/3$ |
| Native `A in S` | Between grants | 2 / 1 | $2/3$ |
| Native `A in S` | Before first grant | 1 / 2 | $1/2$ |

An omitted owner $j$ belongs to only three notices, giving the
unconditional lower bound $1/3$. Before the first grant, split the
owners into AB and CD. The source samples a uniform member of $S$
and sends its group; install the other group in a fixed order. On
private notice omit a uniform member of $S$ in the named group.
Each $j\in S$ has probability $1/2$ of omission, and $j$ determines
the whole trace. Publishing the group draw does not mean publishing
the sampled member or the coin.

Between grants, condition on the first public owner, say D. This
owner is independent of $S$. The three notices AD, BD and CD each
force a different omission, so their total probability $1/2$ is
mass of three distinct notices on disjoint sets of traces. On these
sets a posterior cap below $1/2$ would require more than unit total
trace probability. To attain $1/2$, use omissions A for AB and AD,
B for BC and BD, and C for AC and CD. Send the group bit after D:
install C when the omission is A or B and A when it is C. Each full
trace has two equally likely notices. After two owners are installed
without a bit, the notice equal to the installed pair defeats every
second-stage decision.

For the native predicate, condition on the negative bit and any
public ordered prefix on that branch. The controller has only the
bit, so the triangle BC, BD, CD is still uniform. A viable prefix
includes A and one triangle owner; each of the latter owner's two
incident notices forces a different omission. Their mass $2/3$ on
disjoint outputs gives the $2/3$ lower bound even for a randomly
selected public prefix. Install AB on this branch and split the
remaining notice CD equally between C and D. On the positive
branch install BC and omit A. A deterministic split (or exposing the
split coin) leaves a singleton trace on the negative branch.
The same \(2/3\) remains attainable if the bit arrives between grants:
issue B first on both branches, then A or C as before.

Deferring a grant costs a second late issue slot. With the bit before
the first grant, install A for a negative bit, B otherwise. In the
negative triangle omit a uniform endpoint; each omission has two
equally likely notices. The positive branch still omits A. Two
notices per negative omission also bound any scheme below by $1/2$.
If the preview arrives only after the one early grant, that grant
must be independent of the notice. For first owner A, the positive
notices force three distinct omissions; for any other first owner
the negative triangle has two forced omissions and a split, again
costing $2/3$, which is attained with first owner B. One late slot
cannot finish a deferred grant, regardless of the bit. Order the
late recipients by a fixed rule conditional on the public prefix
and omission. After A with omission C, issue B then D on both BC
and CD. Issuing D then B only on CD reveals the notice without
changing the final allocation.

[Replay the locked restart, exact notice weights, slot failures, and
ordered output](../../../tests/credit/preview_slots.rs):
`cargo test --locked --offline --features experimental-grants --test credit_handbook preview_slots`.

**Divisible relaxation.** Let $0\le p_i\le1$ be installed amounts
with sum $m$. On the hard family, a history $S$ is feasible exactly when
$\sum_{i\notin S}p_i\ge1$. Otherwise filling the complement requires
more than the $d-1-m$ units still available. If it fits, remaining
supply can fill any unused room. Averaging over the hard family,
the complement sum is $m(d-m)/d$; the uniform prefix $p_i=m/d$
attains that average for every notice. So divisible feasibility is
exactly $m(d-m)\ge d$. Four half-units pass at $d=4,m=2$ but no
whole prefix does. Even division cannot help at $m=1$ or $m=d-1$.

The [replay](../../../tests/credit/owner_prefix.rs) compares the
omission rule with literal sequential installations and applies
[`repair`](../../../src/experimental/grants.rs) to each actual
issue or allowed queued transfer. Run
`cargo test --locked --offline --features experimental-grants --test credit_handbook owner_prefix`.

#### What does the preview deadline cost in disclosure?

One issue of delay can make a public grant more revealing even when
every notice can still be served. In the [unit-owner family](#how-many-demands-defeat-a-grant-made-before-notice),
let the notice $S$ be uniform on the $N=\binom{d}{m}$ sets of size $m$.
After $L$ of the $m$ early issues, $0\le L\le m$, an informed sender
publishes one of $b\ge1$ symbols. The dispatcher learns $S$ privately
only after issue $m$. Both can use independent private randomness, not
a shared secret. The observer sees the symbol and every recipient in
order, hence also the omitted owner $j$. Times and other metadata are
fixed: choosing between two arrival slots would itself send a bit.

Put $h=d-m$ and $r=\min(d-L,bh)$. **No policy serves every notice
if $r\le h$.** Otherwise the least possible maximum posterior probability
of any one notice on any public history is
$$
\frac{r}{N(r-h)}.
$$
For five owners and two early issues, one bit before the first issue
gives $1/4$, before the second $2/5$, and after both it is too late.

**Why more random prefixes cannot help.** Condition on any realized
first $L$ issues. They carry no information about $S$. For each used
symbol fix one supported ordered prefix through issue $m$. Given the
symbol, this choice was independent of $S$. Keep the original law of
completion **conditional on that prefix**, the symbol and the late
notice. Every resulting history has its old posterior: fixing the prefix
rescales all its notice likelihoods by the same factor.

Let $R$ be the union of the unserved owners at these prefixes.
Its size $a$ is at most $r$, and it must meet every $S$, so $a>h$.
A posterior cap $p$ on whole histories holds also on observing only $j$,
by averaging. Since $j$ must belong to $S\cap R$, Bayes' rule gives
$$
1=\sum_{j\in S\cap R} P(j\mid S)
\le pN\sum_{j\in S\cap R}P(j).
$$
Average over notices containing everyone outside $R$. Each member of
$R$ appears in fraction $(a-h)/a$ of them. Thus
$p\ge a/[N(a-h)]\ge r/[N(r-h)]$.

**How to attain it.** Choose $r$ owners outside the first $L$ and
partition them into at most $b$ groups of size at most $h$. The sender
samples uniformly from $S\cap R$ and names only its group. Complete
the early issues in a fixed order avoiding that group. Once $S$ arrives,
draw a fresh uniform member of its intersection with the group to omit.
Serve everyone else still owed, in fixed order. The two draws make
$j$ uniform on $S\cap R$, hence marginally uniform on $R$ by symmetry.
The whole history is a function of $j$. Its largest posterior occurs
when $|S\cap R|=r-h$, giving equality. Earlier observations are mixtures
of these final posteriors.

Order matters. In the five-owner example use groups `012` and `34`.
When omitting `0`, install `34` first, then `12`. Reversing the last
two issues exactly when `1` belongs to $S$ exposes `01` on the reverse
path without changing a single final count. The [replay](../../../tests/credit/owner_preview.rs)
searches legal prefixes and completions and counts exact public histories:
`cargo test --locked --offline --features experimental-grants --test credit_handbook owner_prefix::preview::`.

#### How much private scheduling state removes the preview penalty?

With the preview before all early issues and $b\ge2$ symbols, the
best possible worst posterior is $1/\binom{d-1}{m-1}$. Reaching that
bound takes exactly $\lceil m/((b-1)h)\rceil$ values of private shared
state, where $h=d-m$. Both actors know the shared draw before the
notice; it is independent of the notice and need not be uniform.
They can also use independent private coins. The observer still
sees the ordered issues and the symbol, not the draw or any timing
or traffic that reveals it.

**Why that many values?** A transcript omitting $j$ rules out any
notice not containing $j$. There are $\binom{d-1}{m-1}$ remaining
notices. To reach the bound, every positive-mass transcript omitting
$j$ must have identical likelihood on all of them. Write
$v=(\text{symbol},\text{ordered early prefix})$. Summing transcript
likelihoods gives
$$
P(v\mid S)=\sum_{j\in S}w_v(j)
$$
for a nonnegative row $w_v$ supported only on the $h$ unserved owners.
The map $w\mapsto(\sum_{j\in S}w(j))_S$ is injective: exchanging one
owner in a notice shows that every kernel vector has equal
coordinates, and any notice sum then makes their common value zero.
The sum of the $w_v$ is therefore the row with every coordinate
$1/m$, which maps to the constant likelihood one. A basis chosen from
the $w_v$ must cover all $d$ owners, so the row span has dimension at
least $\lceil d/h\rceil$.

On the other hand, conditional on a shared value and the symbol, the
dispatcher has no further information about $S$ before locking the
prefix. Each $P(v\mid S)$ is a linear combination of the symbol
likelihoods for the $q$ shared values, with coefficients independent
of $S$. At each shared value the $b$ likelihoods sum to the same
constant function one. Their span has dimension at most
$1+q(b-1)$, even if the dispatcher randomizes the public prefix.
Injectivity gives the same upper bound on the row span, so
$q\ge\lceil m/((b-1)h)\rceil$.

**How to attain it.** Reserve a common group $G$ of $h$ owners.
Partition the other $m$ owners into blocks of at most $(b-1)h$,
and each block into at most $b-1$ subgroups of size at most $h$.
Choose a block $B$ with probability $|B|/m$ as the shared value.
The source samples a uniform owner in $B$. If it belongs to $S$,
send its subgroup's symbol, otherwise send the common $G$ symbol.
Install the $m$ owners outside the named group padded to $h$ in a
fixed order. Padding does not add eligible omissions. After private
notice, omit a uniform member of $S$ in the named, unpadded group
and issue everyone else still owed in fixed order.

If $S$ avoids $G$, all outsiders belong to $S$ and fallback cannot
occur. Each $j\in S\setminus G$ is omitted with probability $1/m$:
the probability of selecting its subgroup is $|S\cap\text{subgroup}|/m$.
Fallback has probability $|S\cap G|/m$, so each $j\in S\cap G$ also
has probability $1/m$. The public trace is determined by $j$; in
particular fallback has the same symbol and ordered prefix in every
block. The posterior is uniform over the notices containing $j$.

For $d=5,m=3,b=2$, two shared values of probabilities $2/3$ and
$1/3$ reach $1/6$ instead of the independent $1/5$. Revealing the
shared value raises the worst posterior to $1/2$ on this schedule.
The bound counts possible shared values, not entropy. A fair shared
coin also works if the two blocks split a ticket.
The [replay](../../../tests/credit/shared_preview.rs) checks
the ordered prefixes, final obligations and exact public weights:
`cargo test --locked --offline --features experimental-grants --test credit_handbook shared_preview`.

#### Which biases work with a one-bit preview?

Keep the same grants, observation rights and independent private coins.
When $h<m\le 2h$, the two shared states are enough **exactly when**
their prescribed probabilities $p,1-p$ satisfy
$$
1-h/m\le p\le h/m.
$$
For five owners and three early issues the interval is $[1/3,2/3]$;
for six and four only a fair draw works. When $m\le h$ the one-bit
preview already suffices without a shared draw.

**Why the heavier state cannot do more.** At the absolute cap, the
prefix rows $w_v$ above have rank exactly three. Choose three of them
as a basis. They cover all $d>2h$ owners, so each has a coordinate
the other two miss. Reading those coordinates shows that every row
is a nonnegative combination of the basis. Any two basis supports
together cover more than $h$ owners (the third covers at most $h$).
Thus each nonzero row is proportional to just one basis row.

Fix one shared state. For each symbol list all directions of prefixes
the dispatcher may issue in that state, **including randomized
choices**. A direction can vanish: choose a notice disjoint from its
support. On that notice the sender cannot use any symbol listing
that direction, since the dispatcher could still choose its prefix
and give it positive likelihood. Consequently both symbols must be
used and their lists cannot intersect. With only three directions,
one symbol has a single direction. Force it by avoiding any direction
on the other list. All mass of this state now has to omit from one
support of size at most $h$. Each eligible owner gets only $1/m$
across *all* states by the row-sum identity. Hence this state has
probability at most $h/m$. Fixing the dispatcher's coins in advance
would not justify this argument: a public prefix can change the
observer's distribution on the shared state.

**Split the boundary ticket.** Give each outsider one unit of weight.
Cut this ordered strip at $mp$; each piece touches at most $h$ owners
since its length is at most $h$ and one end is integral. The shared
draw chooses the piece in proportion to length. Sample by weight
within it. On a hit, announce success, lock a prefix avoiding that
piece's owners, then resample by its weights restricted to $S$ after
private notice. On a miss use the same common group $G$, prefix and
uniform fallback as above, regardless of the piece.

For a piece assigning weight $a_j$ to $j\in S$, the joint probability
of choosing the piece, hitting and then omitting $j$ is $a_j/m$:
the total hit weight cancels in resampling. Each such path therefore
has constant likelihood on notices containing $j$, even if the two
pieces give different public paths for that omission. Fallback still
has total probability $|G\cap S|/m$. For example with $G$ equal to
`01`, a fair draw between `223` and `344` splits owner `3` equally.
The same [replay](../../../tests/credit/shared_preview.rs) checks
each full path and enumerates the capacity of the two symbol lists.

#### What if both sides must finish sampling on a fixed fair tape?

**At twelve owners with eight early issues, bounded private sampling
raises the minimum from one shared fair bit to two.** The public preview
is still one bit. The sender sees the notice before choosing that symbol;
the dispatcher sees only the symbol and the shared bits until all eight
early issues are locked. Local tapes are independent and only the notice
arrives at that point, not the sender's tape. Bound the number of bits
read on every path, not just the expected number.

**Why one shared bit fails.** At the absolute cap, the three basis
supports must cover all twelve owners, with at most four per support.
They are therefore disjoint four-owner blocks. Every positive prefix
row lies on one of those directions, and the total probability of
prefixes in block \(B\)'s direction is \(|S\cap B|/8\) by the row-sum
identity. Such a prefix serves precisely the complement of \(B\).

For each shared value, the two symbols have nonempty, disjoint lists
of directions, even if the dispatcher randomizes its prefix. If both
values use singleton lists only, some block occurs on just one arm
among the four. Otherwise one value has a mixed arm for blocks \(B,C\)
and a singleton arm for \(A\). At the notice missing \(B\), the mixed
arm is unusable. The forced \(A\) arm now supplies the full required
half of the probability on \(A\); the other shared value must use only
\(C\), so it needs a singleton \(C\) arm. Missing \(C\) similarly forces
a singleton \(B\) arm for that other value. Thus \(A\) occurs on just
one arm and that arm serves its complement in every possible order.

Choose a notice hitting exactly three owners of the isolated block.
Across **all** early orders, its arm has mass \(3/8\); each of the
three omissions has mass \(1/8\). Thus the dispatcher's conditional
output on that shared value and symbol must be uniform over three.
The arm was selected by the sender, independently of the dispatcher's
private tape given the shared value and notice. Presampling the tape
does not change that independence. Conditioning instead on an ordered
prefix could bias the tape, which is why the calculation sums over
prefixes first. A deterministic function of a fixed finite fair tape
has dyadic output probabilities, so it cannot produce \(1/3\).
With unbounded local draws, a one-bit choice between two four-owner
blocks works by the preceding construction: rejecting one of four
equiprobable outcomes can sample a third, but has no fixed bit limit.

**How two shared bits suffice.** Keep a common group \(G\) of four
owners and pair the eight outsiders. The shared bits choose a pair,
and the sender's private bit selects a member. It sends only whether
that member is in the notice. On a hit, lock a prefix avoiding the
pair; after the notice, the dispatcher's own bit selects uniformly
among its one or two hits. Each hit in a pair gets mass \(1/8\).
On a miss, lock the same fallback prefix avoiding \(G\) for every
pair. After the notice, resample uniformly among the one or two
misses in the selected pair. Match that miss by its rank among *all*
outsiders missing from the notice to the equally ranked member of
\(S\cap G\). These sets have equal size because there are eight
outsiders and the notice has size eight. Each miss has mass \(1/8\)
and the rank matching is a bijection. The public symbol and the
ordered issues are fixed by the omitted owner, and each full trace
has mass \(1/8\) on exactly the notices containing that owner.

At six owners and four issues, two outsider pairs require just one
shared bit and the same local draws. At twelve, three shared bits
can name a single outsider directly, replacing both local draws.
Conversely, if \(m\) is not a power of two (for example, three
early issues at five owners), the required marginal \(1/m\) for
each eligible omission is not dyadic: no number of bounded fair bits
reaches the absolute cap, regardless of how many are shared.
The [bounded-tape replay](../../../tests/credit/shared_preview_bits.rs)
installs the ordered grants on every notice, counts the full traces
with integer ticket masses, and checks the obstruction by enumerating
the possible direction lists for one shared bit. Use the same
`shared_preview` test filter.

**Which reservation should move?** Keep four units in their original slots,
with owners `AABC`, and demand final counts `(1,1,2)` at the same deadline.
Initially no unit is locked and every destination is eligible. Price movement
by the difference in **owner** indices `A=0, B=1, C=2`, not slot indices.

| Final owners | Units changing owner | Total index distance | Sum of squared jumps |
|---|---:|---:|---:|
| `ABCC` (contiguous, in owner order) | 2 | 2 | 2 |
| `ACBC` (one owner change) | 1 | 2 | 4 |

One unit must cross each of the two owner boundaries toward C. Counting
those crossings gives a distance lower bound of two, attained in both
rows. [Santambrogio, §2.2, Theorem 2.9](https://math.univ-lyon1.fr/~santambrogio/OTAM-cvgmt.pdf#page=81)
gives the ordered coupling of two line distributions for a finite
transport problem with convex cost $h(y-x)$; strict convexity makes the
coupling unique, not the assignment of labels at repeated coordinates.
For squared jumps, uncrossing $x<x'$ sent to $y>y'$ saves
$2(x'-x)(y-y')$. At slots 2 and 3 it saves two, but changes two owners
instead of one. If slot 3 is locked to B, or neither A unit is eligible
for B, that swap is illegal and the best squared cost rises to four.
With unrestricted moves, a fee per changed owner plus a fee per squared
jump favors two changes only when the former fee is less than twice
the latter. Name the host's permission and price before choosing;
`repair` cannot choose between placements with identical counts.

**Can a group forget its members?** For a price, yes. Keep one grant
between A and B. If A has it and may keep it, the price is zero. Require
B to have it instead and the price is one. Both groups start and end
with one. Even adding the two separate prices fails: retiring A's grant
and issuing B's each cost zero when priced alone.

[`Group::of`](../../../src/experimental/grants.rs) keeps five counts:
old total $A$, feasible interval $[L,U]$, $K=A-X$ and $D$. At total
$N$ the most units that can stay with their owners is
$\min(K,N-D)$ by the clamping argument above. Subtract that from
$\min(A,N)$ to get `minimum(N)`.

- `join` disjoint groups by adding the five counts. Each child keeps one
  more unit per extra slot up to $K+D$, then none extra. Fill those
  first slots in every child before using the rest. This attains the
  same formula with the sums.
- `restrict` the combined total by intersecting intervals. The new
  ceiling $U$ limits $K$ to $U-D$; the new floor $L$ raises $D$ to
  at least $L-K$. This clips the change of slope to the surviving
  interval without changing any price there. Now join again.

This works for nested groups with free choice of destination, not
overlapping quotas. **A new limit on the group can wait. A new limit
on a member cannot.** Swap A and B before summarizing: all five counts
stay the same. Now requiring B to have the grant costs zero instead of
one. Keep the children if their terms can change or you need to pay them.

**How much can I give one team without opening the other?** Keep both
child summaries. Check the parent's quota and price first. Then
`left.split(right, N)` returns the two targets. Pass either target down
the same way. A single joined summary no longer says where to split.

Let $c=K+D$ in each child. Leave the right at $c_r$ if possible: give
the left $N-c_r$ clipped to its bounds, the right the rest. Reverse the
order for the opposite choice. **Every split between these two is
optimal, and only those.** Below $c_l+c_r$ neither child should exceed
its $c$: shifting a slot from above one threshold to below the other
lets one more unit keep its owner. Above the sum neither child should
fall short, by the same exchange. At equality
both counts are forced. The two orders spend the whole adjustment on
one child until it hits a bound, giving exactly the two extremes.

Without extra group limits, $c$ is the sum of the clamped owner counts.
Adjusting the left first at every fork therefore reproduces `repair`
on contiguous slices, ties included. Change the order and the price
survives but the plan need not. Give three new units to empty A, B, C
with room for two each: A and B get them all in order. Visit A and C
as a team first and the third goes to C instead.

**Which grant changes if I find one more unit?** Freeze the snapshot
and tie order. Even with nested quotas, raising the total by one raises
exactly one leaf by one. And one leaf can see the whole range of root
supplies in at most **two runs**, however deep the tree.

Start at `root.path()` and call `path.split(left, right)` down the
branch of interest. On the resulting `SupplyPath`, `target(N)` gives
the leaf count. `rank(x)` gives the unique root total *before* the
leaf goes from $x$ to $x+1$, or `None` if no such step survives.
These are alternative plans, not a sequence of payments. Applying a
plan changes the opening counts.

To see the two runs, start at the floor. Up to $c$ each extra slot
restores a unit to its owner. This undoes removals, so the right
child goes first. Above $c$ each slot adds a new assignment, left
first. A quota trims the ends of this list without shuffling it.
Each child thus inherits a consecutive part of each run. Repeat.
Within a surviving run, `rank` changes coordinates by translation:
neighboring local steps are still one root step apart. The distance
can grow only across the gap between runs.

With two owners holding one each and room for two each, the steps
from zero go B, A, A, B. B needs both runs. Changing the order
changes the addresses, but regrouping adjacent leaves without
changing any quota does not.

Double that pair up to $2^{63}$ owners. The next-to-last owner's
steps are at totals $1$ and $2^{64}-2$. The last owner's first step
is at zero. Its second would require a supply of $2^{64}$, so `rank(1)`
returns `None` on the `u64` grid. The replay descends 63 forks without
building the tree.

**Does restoring supply restore the owners?** Not if you install each
plan. Give A and B room for two each, no floors, and start at `(0,2)`.
With A first, `repair` at supply one retires a B unit. Install `(0,1)`,
then return to two: A gets the new unit, leaving `(1,1)`. Neither step
transfers an old unit. Requiring `(1,1)` directly at unchanged supply
would cost one transfer. Counts don't say which B unit retired.
Going to three and back instead returns `(0,2)`, as does querying the
original `SupplyPath` at two without installing anything.

Start feasible. Keep the unit, order and individual bounds fixed, with
no group quotas. In each prefix let $X$ count units above the effective
floors $\max(\mathrm{min},\mathrm{locked})$ and let $C$ be the sum of
ceilings minus those floors. At a feasible supply change $s$, `repair`
adds or removes in input order, so the prefix absorbs as much of the
change as fits:

$$X'=\operatorname{clamp}(X+s,0,C).$$

Adjacent prefix differences recover the owner counts above their floors.
For a sequence of changes keep the net shift $S$ and the images $l,h$
of $0,C$. The result is $\operatorname{clamp}(X+S,l,h)$: translating
and clipping once more adds to $S$ and clips the two translated endpoints.
Use widened signed arithmetic before clipping. A closed supply sequence
therefore projects each prefix onto an interval. **A second lap leaves
the first lap's final counts unchanged.** Order still matters: with
capacity one each, `1 → 2 → 0 → 1` ends at `(1,0)` and
`1 → 0 → 2 → 1` at `(0,1)`, regardless of the opening.

A smaller reversal can preserve a peak even on the first lap. Rise by
$a$, drop by $b\le a$, then regain $b$. Each peak prefix holds at least
$\min(C,b)$, so the drop and regain restore it, even if $C<b$.
Apply the same argument to $C-X$ for a trough.

If the host can **fill from the left and drain from the right** and
starts packed that way, supply alone suffices. At supply $N$ with total
floor $L$, each prefix holds $\min(C,N-L)$ excess units: both moves
preserve that packing. This changes the removal tie, not the price.

[Replay](../../../tests/credit/resize.rs):
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook resize::`.

#### Can supply alone bring back a chosen assignment?

**Yes, if the allowed supply band contains the necessary turns.** From `(1,1)` above,
repeating `2 → 1 → 2` just returns `(1,1)`. To recover `(0,2)` use
`2 → 4 → 2`. A peak of three cannot work. This takes two issues and
two retirements, no transfers. If each operation costs one, a single
authorized direct transfer is cheaper. If only the total matters, do
nothing.

Retain a feasible target at the opening total. Keep the same flat bounds,
locks, unit and left-first order for **both** directions. Subtract all
effective floors from counts and supply. Work from the last owner toward
the first, leaving each finished suffix alone. Skip an owner already at
target. For owner $i$, write $C$ for the capacity strictly before it and
$Y$ for the target sum from $i$ onward.

- To raise $i$, go straight to total $C+Y$: fill the earlier owners,
  then raise $i$ to target.
- To lower $i$, go straight to $Y$: empty the earlier owners, then
  lower $i$ to target.

Each leg fits the box and leaves the earlier owners all full or all
empty. That tells us which count to compare next without simulating
individual issues. At most one leg per owner suffices. Add back the
total floor before requesting each repair.

**Why can't disturbing a later owner save a trip?** Expand any successful
schedule into unit steps. This preserves each installed endpoint since
successive changes in one direction combine. For the suffix starting at
$i$, subtract the clipped prefix from new total $T$ to get
$$R'=\operatorname{clamp}(R,T-C,T).$$
Reaching $Y$ from below for the first time therefore forces $T=C+Y$,
and reaching it from above forces $T=Y$. At that visit every earlier
owner matches the construction, and the suffix **sum** agrees, even if
individual later counts differ. Thus the next earlier cut starts with
the same sum in both schedules. Repeat the argument, skipping equal
counts. Every constructed total must occur in order on the expanded
walk. Straight legs minimize both issues and retirements separately.

An allowed band containing the opening works exactly when it contains
those totals. The allocator accepts totals only through `u64::MAX`;
compute the turns in a wider type before checking the band or converting
them. With capacities `(u64::MAX, 1)` and zero floors, both `(1,0)` and
`(0,1)` are feasible at total one, but the change requires a peak of
`u64::MAX + 1`. Decrease the first capacity by one and the turn fits:
issue to `u64::MAX`, then retire back to one.

Even two unit capacities require a peak of two to change `(1,0)` to
`(0,1)`, or a trough of zero for the reverse. With only one movable
owner there is no distinct equal-total target. Changing a lock changes
the problem; restoring counts cannot recover retired identities, undo
work or authorize any of these moves.

[Compare with shortest unit walks](../../../tests/credit/restore.rs):
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook restore_by_supply`.

**Can the rare openings set the price of the whole record?**

**Yes, even when dropping all of them costs vanishing relative error.**
Start two owners of capacity $C$ at $(x,C-x)$, with zero floors. Issue
$C-K$ units and retire as many, installing each repair, $0\le K\le C$.
The first count rises to $\min(C,x+C-K)$ and returns to $f(x)=\min(x,K)$.
Two sites distance $d>0$ apart record the opening; a third records the
return. Let $\Delta$ be the half-perimeter of their convex hull. This
prices a tensor, not a message, an instrument or an owner transfer.

For **any** deterministic return, group the opening bases at both sites
by $f$, and the last basis by its own label. A block of size
$s_y=|f^{-1}(y)|>0$ shares one index between the first two sites with
a fixed factor at the third. By [OpenAI, *Arithmetic tensor geometry*,
Theorem 1.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf),
its value is $d\log_2 s_y$. Every compatible planar functional adds
**before** the logarithm on these disjoint local blocks. Hence all agree:

$$T=\sum_{x=0}^C e_x\otimes e_x\otimes e_{f(x)},\qquad
P(T)=\Delta\log_2\sum_y s_y^{d/\Delta}.$$

Between the opening readers the third site adds nothing: $\Delta=d$.
Off the segment, strict concavity makes equal blocks most expensive
for a fixed number of labels when equal sizes are possible. For ten
openings, clipping at one gives sizes $(1,9)$ versus $(5,5)$ for parity.
Both have cut ranks $(10,10,2)$ by disjoint nonempty row supports.
At $d=2,\Delta=4$ the sums under the log square to 16 and 20.

For the clip the sum is $K+M^{d/\Delta}$ with $M=C+1-K$.
Take $K=\lfloor C^\gamma\rfloor$, $0<\gamma<1$. As $M\sim C$, the
larger summand sets the coefficient of $\log_2 C$, **$\max(\gamma\Delta,d)$**;
the price differs from its larger block-group price by at most $\Delta$.
For opening readers at $(\pm1,0)$ move the third to $(0,h)$:
$\Delta=1+\sqrt{1+h^2}$. With $\gamma=1/2$ the coefficient stays two
through $\Delta=4$, then rises. The finite comparison is $K^\Delta$
versus $M^2$; at four they tie exactly when $C=K^2+K-1$.

**How accurate must an approximation be?** Deleting the $K$ terms
with $x<K$ leaves just the wire of price $d\log_2 M$. The relative
Frobenius error is $\sqrt{K/(C+1)}$: each omitted opening loses its
entire entry. For a smaller error in the little-o sense, even a large
divisible correction cannot save any leading coefficient.

Indeed write $T=Z+G+L$ with $2^b Z,2^{-q}G$ integral entrywise for
integers $b\ge0,q\ge1$, $b/q\to0$. Project **all three terms** onto
the coordinates below $K$ at every site, or onto the remaining
coordinates at both opening sites and label $K$ at the last. Only then
renumber. These selectors preserve the arithmetic conditions, cannot
increase $\|L\|_F$, and cannot increase $P(Z)$. The selected targets
are diagonals of sizes $K$ (three sites) and $M$ (two sites).
For size $n$ the norm is $\sqrt n$ and there are at most $n^3$ entries.
Thus when $\|L\|_F=o(\sqrt n)$ the finite bound (1.1) applies:
$\log_2(1+3\|L\|_F/\sqrt n)+b/(b+q)=o(1)$, so the loss in the lower
bound is $o(\log n)$ at fixed placement. Vanishing relative error on
$T$ alone protects $d\log_2 M-o(\log C)$; $\|L\|_F=o(\sqrt K)$ also
protects $\Delta\log_2 K-o(\log C)$. Take the maximum, not the sum.
Neither bound guarantees an exact restart on any specified opening.

[Replay the installed counts and integer comparisons](../../../tests/credit/resize.rs):
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook clipped_reader_price`.

**Resize a crew while jobs are still running.**
`cargo run --locked --offline --features experimental-grants --example branch_capacity -- --resize`
replays two crews with two slots each at most, starting at `(0,2)` in
epoch 1. Append a trace file to use your own events, one per line:
`job ID A|B UNITS` releases a job, `resize EPOCH TOTAL` requests supply,
`done EPOCH ID` acknowledges a busy job, and `restart NEW_EPOCH` restores
installed slots and outstanding work. Use increasing job IDs and epochs;
blank lines and `#` comments do not advance the event clock. The host
must get a fresh current-epoch acknowledgment after a restart; an old
receipt cannot release a live slot.

An infeasible shrink leaves installed counts untouched and stops new
admissions until enough actual completions arrive or a new resize
supersedes it. The drain control instead waits for **all** busy jobs
before a shrink; both have the same slot limits and input tape. The
built-in shrink reaches equality after one completion and installs
while a job is still busy. Restoring supply installs `(1,1)` rather than
the frozen opening's `(0,2)`. Slot starts and stops are not owner
transfers. The bill counts release-to-start waits for started jobs,
time with a resize pending in trace events, and completed work units;
it lists busy and waiting jobs separately. Frozen queries do not issue
instructions. The trace is a host model, not measured crew throughput.

**Undo ownership without evicting a job.**
`cargo run --locked --offline --features experimental-grants --example branch_capacity -- --resize --undo`
saves a named `(0,2)` allocation, shrinks and regrows to `(1,1)`,
then asks for the saved allocation. Each arm receives the same job
releases and durations; a completion is due from the actual start in
that arm. A restart preserves starts and work in flight, but acknowledgments
must use the new epoch. The example injects an old reply and a duplicate.

At each decision, the busy counts are the effective floors. If either
saved count is below its floor, wait for a release. Otherwise, for a
target `(a,b)`, increasing B requires supply `max_A + b`; decreasing B
requires `locked_A + b`. At the first arrival of B at `b`, A must be
full or at its floor, respectively. Hold B there and go to total `a+b`
to finish. If B already has `b`, only `a+b` is needed. The opening,
intermediate turn if any, and target total must all fit the allowed band.
These tests are necessary and sufficient **while the locks stay fixed**.
Recompute before the next command; even a legal start on a borrowed
slot can pin it and prevent the second leg.

In the replay borrowing needs a peak of four; a cap of three cannot
replace that peak. Draining before the undo delays admissions without
altering the source releases. With explicit transfer authority the
saved owners can be restored at supply two for one transfer, once A's
job really releases. Reversing `(0,2)` to `(1,1)` at zero locks needs a
trough of one. The bill separates issues, retirements and transfers
during undo, ticks at temporary supply, job waits, completed IDs and
residual work. Equal owners recover neither retired slots nor work
already performed. The prices and elapsed ticks are replay inputs,
not estimates for a live crew.

**Can a borrowed seat finish one more job before it is due back?**
At `(2,2)` the operator can keep starting B jobs: both B seats
survive the return to `(0,2)`. Start the next A job at tick $s$ only
if its maximum busy time $b$ and maximum acknowledgment lag $l$ satisfy
$s+b+l\le D$, where $D$ is the promised return tick. Apply this test
to **every** A start. Completions post before the single install of
the tick; new starts come last, in release order within each crew.
Return on the first tick after borrowing with no A pinned.

This test is exact for this two-leg loan. The peak must fit and the
return needs a separate tick. Given those, all A seats will be free
at the latest by $D$ under the bounds. Conversely, if the two maxima
can occur together, a single failing start can keep A pinned past
$D$. Without either bound an arbitrarily late receipt is possible.
With correlated durations the relevant bound is on their sum.
A broken promise never counts as a release: even after restart the
current epoch must acknowledge the actual job ID.

```sh
cargo run --locked --offline --features experimental-grants --example branch_capacity -- --resize --undo --loan
```

Append a file or `-` for standard input to the [loan replay](../../../examples/branch_capacity/loan.rs).
Supply shrinks at tick 0 and regrows at 1, requests four seats at 2
and restarts at 3. Only the transfer control can instead move a seat
directly at 2. A cap of three refuses the loan and leaves `(1,1)` in
service. Try these rows, then change **only** the last lag from 0 to 1:

```text
return 4 4
# tick ID crew units busy-bound lag-bound actual-busy actual-lag
1 1 B 1 ? ? 5 0
2 2 A 3 2 1 2 0
```

Admit-all returns at 4 or 5. The dated arm cannot tell which at
issue, so it declines A on both tapes. Change the return date (first
number) to 5 to allow both. Replace either bound by `?` to withdraw
it, or promise lag 0 and deliver at lag 1 to see a breach. Use byte
ticks, positive service and units, up to 64 rows in release order
with increasing IDs, B from tick 1 and A from tick 2.

The bill charges one per issue, retirement, transfer, extra seat-tick,
dated check and tick waiting to start. Unstarted A jobs leave the
queue at return or release, whichever is later. Charge eight per
unit not acknowledged by the deadline and eight for a missed return.
All started work drains. The built-in dated arm commits two A jobs
that blocking A would forgo. Without A work, direct transfer saves
the loan cost, but requires that extra right. These are example
prices, not an optimal scheduling claim.

**How long can a nested quota remember a resize?** At depth $d\ge1$
(forks on the longest path), install every step of the same feasible
supply cycle. By $\lfloor d/2\rfloor+1$ completed laps, the entire
vector of counts repeats at that point of the cycle. This is sharp.
Keep the quotas and tie order fixed and rebuild the groups from the
installed leaves before each `split`. The claim is about counts, not
unit identities, changed limits or an optimal plan over time.

Even return to a previous peak can fail. Give A, B and C room for two
each, but cap their left group AB at two. From `(0,2,0)`, supplies
`3 → 2 → 3` give `(0,2,1) → (0,1,1) → (1,1,1)`. The first rise
bypasses AB; the fall does not. Each change still costs zero transfers.

At a fork let $S=L+R$ and let $[l,u]$ be the left child's feasible
interval. At a feasible opening each child can keep its old count, so
the split above gives

$$L'=\operatorname{clamp}(L+S'-S,l,u),\qquad
R'=\operatorname{clamp}(R,S'-u,S'-l).$$

Mark one global low $a$ and high $b$ per period of the parent. Starting
at the low, the next high has $R_b=\max(R_a,b-u)$, even on a winding
path. No intervening upper bound is below $R_a$, no lower bound exceeds
$b-u$, and the final lower bound is $b-u$. Similarly the next low has
$R'_a=\min(R_b,a-l)$. Another high therefore gives exactly $R_b$.
Starting high interchanges the argument. Both children repeat from
the second mark because all subsequent steps are deterministic.

In that repeating part, if $b-u\le a-l$, the right count stays in
the common intersection and never moves. Otherwise it travels between
$a-l$ and $b-u$ and the left reaches both its bounds. Either way both
children attain their own extrema at the same marks. This includes
constant children; ties need no extra marks. Starting at whichever mark
comes first, each level costs at most one more mark. Mark $d+1$ falls
within the stated lap bound. Constant root supply changes nothing.

**A family attaining the bound.** Give the left spine at levels
$j=0,\ldots,d$ counts $2(d-j)+x_j$ with $0\le x_j\le2$. Right leaves
hold $2+x_{j-1}-x_j$ in $[0,4]$. Start $x_0=1$; below it set odd
levels to zero and even levels to two. Drive the root by repeated
$F=(1,-2,1)$. Each child on the spine clips its parent's increments
against its own remaining room.

Write $A=(0,-1,1)$, $B=(0,-2,1)$ and $Z=(0,0,0)$. Level one emits
$(1,-1,1)$ then repeated $F$, so level two emits $A,B,F,F,\ldots$.
Every further pair of levels prepends one $Z$: the child starting at
zero turns $A,B,F,\ldots$ into $(0,0,1),A,F,\ldots$ and the next,
starting at two, turns that into $Z,A,B,F,\ldots$. Leading zero laps
pass unchanged. Thus level $2k$ first changes its lap-end count on
lap $k+1$ for $k\ge1$, forcing a leaf change. Depth one changes on
lap one. Use representable totals throughout.

Compare every step against a one-unit leaf scan checking all ancestor
quotas in the [tree replay](../../../tests/credit/quota.rs):
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook resize::quota`.

**What if the quota moves instead?** Raise a single floor or ceiling
by one. At a fixed supply feasible both ways, either nothing moves or
one unit enters that subtree from outside. Follow the edited branch
up: its floor, ceiling and $c$ each rise by zero or one. Each is a sum
of child values clipped by the node's own bounds. If one rises, the
plan at that particular value adds one unit inside the edited subtree:
at the edit this is the supply step above; higher up the unchanged
sibling stays at its corresponding value.

Now descend from the fixed root total. While the two targets agree,
keep going. At the first fork where they differ, the edited side can
only have risen by one: on the left its floor or ceiling moved in the
clipping rule, on the right its $c$ moved. So it is precisely at one
of the rising values just considered. The sibling loses one unit by
the ordinary supply rule. A larger change need not be so cheap.
Start empty in order D, A, B, C with room for two each, four units
and a floor of two on A+B+C. With no other quota D and A get two
each. Raising the floor on A+B from two to three sends one of D's
units to B. Jump straight from two to four and both move.

Run `cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook queued::` for the independent enumeration of legal per-unit transfers, the shrink control and the refusal edges.

**What can I lock before the next deadline?** From `(1,1)` check
every declared target, maximizing locks (A first on ties). Allow one
transfer. Stable demand permits both locks. For `(1,2)` or `(0,1)`
only B is safe: issue or retire one, no transfer. For `(2,0)` or `(0,2)`
neither is safe: either lock blocks the opposite target. Even unlocked,
a cap of zero fails.

The [two-cutoff replay](../../../examples/grant_hedge.rs) charges one
per movable unit, two per transfer, eight per unmet unit on refusal
(larger of deficit and excess). Keeping both movable costs four on
the last pair. Knowing the target before locking costs three: free only
the donor. That information is unavailable. Undeclared targets, stale
snapshots, conflicting locks and insufficient budgets are refused.
Run `cargo run --locked --offline --no-default-features --features experimental-grants --example grant_hedge`.

**Counts don't certify packing.** Two slots each hold five. First-fit
on known jobs `2,2,3,3` leaves spaces one and two before the last three.
Of 16 assignments four fit (pair a two and three in each). Shrink
either slot to four: total capacity nine cannot meet ten.

#### How many reservations must stay movable?

**Largest remainders:** spend the floors of cumulative entitlement;
nonnegative shares never lower them. Keep only the bonuses movable,
at most $n-1$ for $n$ owners since their count is the sum of the fractions.

**One new unit moves at most $\lfloor(n-1)/2\rfloor$ old ones.**
Fix tie order. A loser drops one bonus without crossing a floor, so
its remainder cannot fall. Gaining two requires crossing a floor and
winning a new bonus, so that remainder cannot rise. The two cannot
coexist: a former winner would have to fall behind a former nonwinner.
Thus $m>0$ losers require $m+1$ other winners.

**Sharp.** After $m=\lfloor(n-1)/2\rfloor$ equal splits, the first $m$
win. For $m>0$ split the next unit among $m+1$ others. Their remainders
$m/n+1/(m+1)<1$ displace every old winner. Use a grid admitting both
splits. One or two owners need no moves.

**No time limit.** Split one unit equally among ABC. A wins. Give B
all new shares arbitrarily long, then split equally between B and C: A loses
the bonus. [Small-grid checks](../../../tests/credit/queued.rs).

#### When can I promise a particular grant?

**Keep 62 grants movable even if you never move more than seven at once.** Take 64 owners, one issue per turn, arbitrary real shares and an error limit of 63 ticks in either direction, with 64 ticks to a grant. Use the [capped rule below](#can-seven-transfers-do-the-work-of-23). A promise makes a grant permanent at its current owner.

Split 62 issues equally. Each holder leads by two ticks. Promise even one of those grants and split the next issue equally among the other 63 owners. Each will have earned $62+64/63>63$ ticks. They all need a grant, and only 62 are free. In **whole** ticks instead, give one of those 63 owners who holds nothing two ticks and the remaining 62 one apiece. Demand repair leaves the second empty owner unpaid at exactly 63. Without the promise the capped rule still makes a transfer: the spread is 65.

For $n\ge2$ the same attack after $n-2$ issues gives the lower bound at error $1-1/n$. To see why that many movable grants suffice, [promise through](../../proofs/credit/serve.md#which-grants-can-i-make-permanent) $\lfloor E_i+1/n\rfloor$ wherever held. At most one grant per owner remains exposed, exactly when the lead exceeds $1/n$. If $r$ owners have such leads, $r/n<(n-r)(1-1/n)$ for $r>0$ by conservation, so $r\le n-2$.

These promises survive transfers from the furthest ahead to the most owed at spread greater than one grant. The donor leads by **more** than $1/n$: either the largest debt exceeds $1-1/n$ and conservation forces it, or the spread does. Its last grant is therefore above the promise line, which never falls. This covers both demand repair and the seven-transfer rule.

**Now give every grant an issue date that moves with it.** At turn $t>62$, settle the oldest of the last 63 grants after matching the capped totals. At least $t-62$ positions are safe, only $t-63$ already promised. If the due grant isn't safe where it sits, swap it into a free safe position. This costs at most **nine** old IDs changing owners: seven plus two. The 62 further issues are necessary in the worst case by the equal split. No elapsed time suffices: pause there without issuing.

[Waiting can cost all nine.](../../../tests/credit/dated.rs) Number owners from zero. Split 31 issues equally except for moving one tick from 31 to 0 on the last. Give owner 63 the next 31 whole issues. At turn 63 split equally among 31 through 62. The capped rule takes one grant each from 1 through 7. The oldest, still at 0, must go to 63, the only owner with safe positions. Its count stays unchanged, so another old ID must leave 63. Moving the oldest there at turn 32 and issuing to 0 instead costs one then and only seven now. This doesn't prove nine necessary for every policy.

**Even a steady share can cost moves.** Return to 62 equal splits. Give one empty owner the next $M\ge62$ issues' entire share. Counts alone need no transfers. Neither do IDs if that destination is guaranteed forever. But preserve the right to change again and the fewest old IDs moved, summed over turns, is

$$M-\left\lceil\frac{M-62}{62}\right\rceil.$$

After $s$ further issues all $s$ due IDs must be at the destination: nobody else can safely promise even one. It can hold at most $s+1$. All 62 originals must move. A later issue $j$ that stays there unmoved until due occupies the one spare place on $[j,j+62)$. Those intervals must be disjoint, giving the subtraction above among the $M-62$ later IDs already due.

Move the first due ID there and issue the new one there too. Then replace each due ID with the new one at its current owner, sending the due one to the destination. Issues 1, 63, 125, … stay there. Balances are always the original $-2$ and $62$ ticks in some order, so the capped rule can resume by relabelling. The first 62, 63 and 64 issues cost **62, 62 and 63** moves. The rate tends to $61/62$.

#### Find the input tick of a past grant

Issue one unit per tick to two fixed owners. For each constant-share
epoch the [example](../../../examples/grant_ticks.rs) keeps exclusive
ends for ticks and A's grants, starting credit bits $a$ and represented
share $P/Q$ ($Q=2^{64}$). One batch call per epoch builds both
`Partition`s in linear time and space in epoch count.

Locate a tick boundary, add preceding grants to the local count
$F(n)=\lfloor(a+nP)/Q\rfloor$ (at the terminal boundary return the
total). Conversely locate a grant by its **zero-based** rank. Its local
rank $0\le j<F(d)$ in an epoch of duration $d$ forces $P>0$. Since
increments are zero or one, $F(t)=j$, $F(t+1)=j+1$ uniquely at

$$t=\left\lfloor\frac{(j+1)Q-1-a}{P}\right\rfloor,\qquad 0\le t<d.$$

Add the epoch's starting tick. Subtracting one assigns an exact crossing
to the issuing tick. Both directions fit `u128`: $a<Q$, $j+1\le d<Q$,
$(Q-1)Q+(Q-1)=Q^2-1$. One logarithmic lookup and one division suffice.

**B uses the same inverse.** Its cumulative ends are the tick ends minus A's ends, so search their difference without storing another index. Use starting bits $Q-1-a$ and numerator $Q-P$:

$$\left\lfloor\frac{Q-1-a+n(Q-P)}Q\right\rfloor=n-F(n).$$

Each tick belongs to exactly one owner. Starting both at half would award the first half-share tie twice. Rounding the swapped weights separately can instead lose a grid unit: the two rounded thirds for weights $1:2$ and $2:1$ sum to $Q-1$ in numerator units.

Run `cargo run --offline --example grant_ticks -- 0,1,2,3,4 8@1:3 4@0:1 2@1:0`. A receives grants at ticks **1, 5, 12, 13**. Grant 4 does not exist. The four zero-share ticks occupy input ranks but no output ranks for A. `cargo test --offline --example grant_ticks` compares both owners and publication decisions against a labelled timeline for all $9^3$ small rate triples and checks the final grants of a `u64::MAX`-tick epoch without expanding it.

This recovers issue order, not completion times or unrecorded intra-batch decisions.

#### Can I resend a grant report without paying again?

**Seal once.** To report a batch, send its ordered allocations or replay
the original amounts on a private copy of its opening credit. The
[offline example](../../../examples/grant_ticks/receipts.rs) does both:

```sh
cargo run --locked --offline --example grant_ticks -- --receipts 7 3 1@1:3 0@1:1 1@3:1 8@1:1
```

Batch 7 uses weight tape 3 and starts even. Its four receipts, in
order, are `(0,1) (0,0) (1,0) (4,4)`. The zero offer still has an
ordinal. Reverse the first and third shares: both the total and final
credit stay fixed, but the two one-unit payments exchange recipients.
Neither a terminal checkpoint nor a balanced total proves the order.

The host fixes the recipients, units, channel format and immutable
batch and tape identities. Every field is a little-endian `u64`.
For $n$ grants compare the first complete report:

| Channel | Fields in order | Bytes here | Reader work |
|---|---|---:|---|
| Literal | batch, count, $n$ pairs of A and B amounts, closing bits | 88 | no grant arithmetic |
| Replay | batch, count, tape version, opening bits, $n$ amounts, closing bits | 72 | four scratch grants |
| Tape if absent | version, count, $n$ pairs of weights | 80 | four share conversions |

With verified shares already held, replay saves $8n-16$ bytes. Fetching
this uncompressed tape instead costs 152 bytes in all; send the literal
88. These prices exclude outer framing and authentication. A version
is a lookup key, not a way to verify untrusted content.

The receiver waits for a complete frame, checks the replay's version,
count and closing word, and keeps one answer per batch and ordinal.
A duplicate report adds no entries. No reporting operation can issue
a grant or prove [external delivery](#did-b-get-paid). Replay all byte
splits and truncated prefixes with
`cargo test --locked --offline --example grant_ticks receipts`.

#### When does drawing a fresh grant plan reveal the notice?

**For two-owner notices, two independent reports already erase any
advantage of randomization over a fixed rule.** Retaining the first
choice can do better. These are publications of feasible plans, not
new payments or different receipts for the same completed service.

Use the [irrevocable prefix](#how-many-demands-defeat-a-grant-made-before-notice)
with a fixed notice $S$ uniform among the $N=\binom{d}{m}$ sets of
size $m$. The source knows $S$ and may encode a public preview with
at least two available symbols. The issuer knows only that symbol
when assigning the first $m$ units, then learns $S$ privately.
The observer sees the symbol and all $d-1$ owners in issue order,
so learns the omitted $j\in S$. Timing is fixed, coins are private
and independent, and no other information travels.

The smallest upper bound on the posterior of any notice, over all
finite report words, is the same for deterministic plans and for
independent redraws from a fixed rule:

$$\frac{1}{\lfloor N/h\rfloor},\qquad h=d-m+1.$$

Indeed, group notices with [identical public trace laws](../../examples/session.md#when-does-refreshing-a-label-force-a-deterministic-alternative).
Any one trace of positive probability in a class omits an owner
common to the whole class. Pick one such owner per class. The picks
must meet every $m$-set, so at least $h$ classes are needed: otherwise
there are $m$ unpicked owners. Some class has at most $\lfloor N/h\rfloor$
notices. Independent repetitions can concentrate the posterior
arbitrarily closely on that class, not necessarily by any given deadline.

**Balance before issuing.** Fix $h$ owners and assign each notice
to any one of them that it contains. If $p$ has at least two more
notices than $q$, exchange names $p,q$ in every notice assigned to
$p$. The images are distinct, so some $S$ has image $S'$ not
assigned to $q$. When $S'=S$, assign $S$ to $q$. Otherwise the owner
assigned to $S'$ is in $S$ too: give that owner $S$ and give $q$
the notice $S'$. Either way just one net assignment moves from $p$
to $q$. The sum of squared loads decreases, so the final loads are
the floor and ceiling of $N/h$.

Split the $h$ owners into groups of $h-1$ and one. Announce the
assigned owner's group, issue the first $m$ owners outside it in
index order, then skip the assigned owner and finish in index order.
Each omission now determines the entire trace. For $d=4,m=2$ the
loads are $2,2,2$; for $d=5,m=2$ they are $2,2,3,3$ in some order.

**Two reports, $m=2$.** If any pair can omit either endpoint,
two independent draws can show both, in either order, identifying
the pair. Otherwise the omission is deterministic and the same
counting bound applies even if the rest of the report varies.
This argument does not settle every short horizon for larger $m$.

For $d\ge4$, split **all** owners into groups of two and $d-2$.
Announce the group of a uniform endpoint, issue two outside it,
then choose a uniform endpoint in the announced group from $S$.
Use fixed order as above. Each endpoint has probability $1/2$;
seeing the same omission twice still leaves $d-1$ equally likely
notices. Cache the chosen omission with its notice epoch and fixed
rule (or seal the whole trace). Repeating it adds no evidence:
the cap stays $1/(d-1)$, better than $1/\lfloor d/2\rfloor$.
A new notice or changed authority requires a new decision; a cached
description never authorizes a second issue.

[Replay the ordered plans and their exact weights](../../../tests/credit/refresh.rs):
`cargo test --locked --offline --features experimental-grants --test credit_handbook owner_prefix::refresh`.

**Exactly two fresh reports can beat a deterministic plan.** Let
\(h=d-m+1\) as above and suppose the preview has \(b\) symbols with
\(b(d-m)\ge d\). The optimal worst posterior at this horizon is

$$
\frac{1}{\max\bigl(\lfloor N/h\rfloor,\binom{d-2}{m-2}\bigr)}.
$$

If a notice can omit two distinct owners, independent draws can show
both. At most \(\binom{d-2}{m-2}\) notices then fit, even before
conditioning on the rest of the issue order. Otherwise each notice's
omission is fixed, at least \(h\) omissions are needed, and a smallest
omission class gives the deterministic bound. Both bounds are attainable:
use the balanced assignment above, or split all owners into \(b\) groups
of size at most \(d-m\), preview the group of a uniform member of \(S\),
and choose uniformly from its intersection with \(S\) after the private
notice. Each member has probability \(1/m\), and the omission determines
the entire issue word. Two distinct omissions leave
\(\binom{d-2}{m-2}\) equally likely notices; a repeated one leaves
\(\binom{d-1}{m-1}\). For \(m=3\),
\(\lfloor d(d-1)/6\rfloor\ge d-2\), so refresh cannot improve on
balance. At \(d=6,m=4\), the two counts are five and six: a third
symbol lets fresh reports attain \(1/6\) instead of \(1/5\).

**At \(d=6,m=4\), two symbols still force a worst posterior of \(1/5\).**
Fix any supported ordered prefix for each symbol. Prefix choice, given
the symbol, cannot depend on the still-private notice. The modified issuer
draws its suffix with the original law conditional on that prefix and
notice. For each retained report, this divides its likelihood by the
original probability of its prefix given the symbol, independently of
the notice. The two-report likelihood is multiplied by the two
corresponding constants, so the posterior on every remaining word is
unchanged. Thus a randomized prefix cannot beat the lower bound for
fixed prefixes. The two fixed prefixes, each of length four, allow at
most four distinct omissions. Observing only the two omissions cannot
increase the worst posterior compared with seeing both full report words.

Write \(w_i(S)\) for each omission's probability after fixing prefixes,
and \(M_i=\max_S w_i(S)\) in nonincreasing order. With four eligible
owners, every pair \(i,j\) is forced on the notice containing that pair
and the two ineligible owners. Thus \(M_i+M_j\ge1\); for \(i<j\) the
forced row has \(w_i\in[1-M_j,M_i]\subseteq[1-M_i,M_i]\).
In the matrix of maxima over notices of the ordered pair likelihoods
\(w_i(S)w_j(S)\), the first two diagonals plus their later pairs
counted in both orders each contribute at least
\(M_i^2+4M_i(1-M_i)\ge1\), since \(M_i\ge1/2\).
The last two owners contribute at least one from their forced row alone.
With only three eligible owners there is a notice forcing each singleton,
so the diagonal already sums to three; fewer than three cannot serve
every notice. In either feasible case the sum of column maxima across
ordered report pairs is at least three while the sum of all likelihoods
across notices and pairs is \(N=15\). Some column's posterior is therefore
at least \(3/15\), matched by the balanced deterministic rule.

On the [literal grant replay](../../../tests/credit/refresh_pair.rs),
uniform sampling among four eligible owners is *not* the two-symbol
fresh optimum: a mixed word gives \(36/109\), worse than balance.
Sealing one such draw gives \(2/15\) and sealing the three-symbol rule
gives \(1/10\), without another issue. This comparison uses fixed timing,
fresh private coins independent conditional on the same notice, and no
republication charge. A shared secret that correlates the two draws,
redrawing conditional on the first report, or disclosing different
timing is a different observation model.

**A third report can restore the deterministic limit.** Let \(h=d-m+1\)
and \(L=N/h\). If \(L\) is integral and every triple of distinct
omissions is contained in at most \(L\) notices, the best worst
posterior for three independent reports is \(1/L\). For \(m\ge3\) the count to compare
with \(L\) is \(\binom{d-3}{m-3}\); for \(m=2\) it is zero.
Two preview symbols suffice to match the bound by the balanced rule.

For the converse, project the entire ordered report onto its omission.
A posterior cap on full report words also bounds these coarser words,
by averaging. This permits any preview alphabet and any private shared
state freshly sampled within each report: the projection only needs the
conditional omission law on each notice, drawn independently across reports.
Suppose the cap is strictly below \(1/L\). No notice can use three
omissions: that three-distinct word has at most \(L\) possible origins.

Let \(P\) be the owners that are the sole omission on some notice.
For each \(j\in P\), the word \((j,j,j)\) has unit likelihood on
that notice. Under a uniform opening prior its summed likelihood over
all notices must exceed \(L\). These \(|P|\) columns together consume
more than \(L|P|\) total likelihood if \(P\) is nonempty, and at
most one unit from any notice. Now consider every used pair
\(\{i,j\}\) wholly outside \(P\). Its word \((i,i,j)\) needs more
than \(L\) origins. Each such origin uses exactly that pair, so it
contributes nothing to the \(P\) columns and cannot count for another
outside pair. Thus the notice count exceeds \(L\) times the number
of pure owners plus outside pairs. Yet the pure owners and one endpoint
of each outside pair meet every notice, requiring at least \(h\) picks.
This contradicts \(N=hL\). The equality with balance uses integral
\(L\); the counting argument does not establish a rounded optimum.

At \(d=6,m=4\), uniform omission with three preview symbols goes
from \(1/6\) after two reports to \(1/3\) after three. Balance instead
gives the sharp \(1/5\), and repeating one sealed uniform choice
stays at \(1/10\) without another payment. At \(d=14,m=8\) the
threshold fails: uniform omission at three gives \(1/462\), below
the deterministic \(1/429\). The
[three-report replay](../../../tests/credit/refresh_triple.rs)
uses complete installed issue words and integer likelihoods, and
enumerates the forced notice supports at six owners independently of
the weights. The same `owner_prefix::refresh` filter runs both horizons.

#### Can I publish my next grant?

**One peer count decides.** Freeze the schedule and give each owner one writer. Each writer publishes a grow-only count of its consecutive grants, starting at zero for this run. If mine is $j$, select my next grant. Its global tick $t$ has exactly $j$ of my grants before it, so it needs **$t-j$ from my peer**. I can prepare or undo private work independently. I can publish in order exactly when the peer count reaches that threshold. A single linearizable read decides at that instant; a yes stays yes. A no does not predict when the peer will progress.

At equal shares the first three ticks are A, B, A. B knows its first tick is 1 but cannot distinguish A's prefixes 0 and 1 locally. One completion at tick 2 with a hole at 0, one from a previous run, or a completion retracted after B's read would all falsely authorize B. Neither count may skip, reset or recede while a reader relies on it.

A stored label per tick answers ownership in constant time but needs space proportional to duration and a scan or another index to find a local grant. The epoch lookup trades that space for the search and division above. The decision needs no mutex, shared ticket dispenser or retry loop. It supplies neither payload visibility nor a scheduling or hardware progress guarantee.

### Many recipients: the limit, and the rule that meets it

For irrevocable units use [`serve`](../../proofs/credit/serve.md):
start at zero, add the shares, pay the most owed. With $N$ always
competing, the sharp maximum debt is $H_N-1$ and lead $1-1/N$
on grids admitting every equal split. From four owners even a full
unit of debt can be exceeded ($13/12$).

**Why no online rule can do better.** Split each unit equally among
the never-served. The last waits through at least one turn at each
size $N,\ldots,2$, or waits forever. Serving outsiders only adds debt.
The [integer recurrence](#which-grids-never-refuse) without ceilings
gives $S_j/j=T(H_N-H_j)$, the matching upper bound. The winning
score is at least the mean $T/N$, giving the lead bound (tight on
turn one). See [Coppersmith et al.](https://dl.acm.org/doi/10.1145/1978782.1978792)
on online optimality; [Tijdeman's smaller discrepancy](https://www.irif.fr/~steiner/tijdeman.pdf)
assumes fixed shares.

`cargo test --locked --offline --test credit_handbook -- reachable adaptive_shrinking fixed_shares redrawn --nocapture`
enumerates reachable balances up to relabelling on small grids and
prints these worst debts / leads and takebacks. Redraws use seed $N$
and exact common denominator $\operatorname{lcm}(1,\ldots,7N+1)$,
a test oracle, not a supported grid.

| Input | Owed most | Chain of two-way credits | Round running leading-group boundaries | Repair only outside the band | Largest remainder |
| --- | ---: | ---: | ---: | ---: | ---: |
| Shrinking support, 64 recipients, each rule drawing its own tape | 3.744 (the limit) / 0.984 | 3.744 / 0.984 | 0.414 / 0.984, 75 back | 0.968 / 0.984, 23 back | 0.243 / 0.984, 53 back |
| The owed-most tape of the row above, 63 turns, replayed into every rule | 3.744 / 0.984 | 1.053 / 0.984 | 0.968 / 0.984, 297 back | 0.968 / 0.984, 33 back | 0.685 / 0.984, 49 back |
| Fixed shares 5:3:1, 900 turns | 0.667 / 0.556 | 0.556 / 0.667 | 0.667 / 0.667, 100 back | 0.667 / 0.556, 0 back | 0.556 / 0.556, 100 back |
| Random weights redrawn every turn, 4 recipients, 20,000 turns | 0.992 / 0.733 | 33.514 / 28.235 | 0.994 / 0.996, 2,660 back | 0.750 / 0.733, 176 back | 0.732 / 0.733, 1,411 back |
| Same, 64 recipients | 0.675 / 0.911 | 14.048 / 26.666 | 0.999 / 0.999, 197,301 back | 0.675 / 0.911, 0 back | 0.672 / 0.911, 4,438 back |
| Shares in step with the chain, 3 recipients, 1,000 turns | 0.500 / 0.500 | 250.000 / 250.000 | 0.500 / 0.500, 250 back | 0.500 / 0.500, 0 back | 0.500 / 0.500, 250 back |

Only row one changes the input with the rule. In row two every rule
sees the same shrinking set. The chain balances each fork but loses
¼ per turn at a leaf on the last input. Rounding each leading group's
entitlement and differencing neighbours keeps error within one, but
can move far more units than largest remainders.

**Repair only on demand.** Pay the most owed. While any debt exceeds
$1-1/N$, transfer a movable unit from furthest ahead to most owed,
breaking ties by index. The initial winner cannot lead too far by
the mean bound. After payment debts sum to zero, so a violation forces
a donor ahead by more than $1/N$. It stays inside the band after
donating; so does the recipient, whose debt grew by at most one this
turn. Each transfer removes a violation. The shared shrinking input
costs 33 transfers, [23 on one turn](#can-seven-transfers-do-the-work-of-23).

Largest remainders minimize both worst debt and worst lead at each
prefix, **not** transfers. At 5:3:1 one takeback every nine turns is
forced for that optimum. On 64-owner redraws, 4,438 takebacks buy
only .003 less peak debt than irrevocable service at displayed precision.
The peak burst was four against the [possible 31](#how-many-reservations-must-stay-movable);
leading groups moved up to 19.

### Can seven transfers do the work of 23?

**Yes, if the host can act before a violation.** Start empty with 64 persistent owners, one new grant each turn and arbitrary nonnegative shares summing to one. Keep [bonuses above earned floors](#how-many-reservations-must-stay-movable) movable. Measure entitlement minus holdings in ticks of 1/64 grant, allowing fractional ticks. Keep every balance in $[-63,63]$ after every turn. The first equal split forces 63. These are experiments on interchangeable reservations, not changes to `serve`.

* **Seven are necessary.** After 56 equal splits nobody can hold two. Split the next grant equally among the eight empty owners. Each has now earned exactly one. One gets the new grant; seven must get old ones.
* **Seven suffice.** Add the shares, pay a maximum and subtract 64 there. While the spread exceeds 64, transfer one grant from a minimum to a maximum, adding 64 at the donor and subtracting 64 at the recipient. Stop after seven transfers **even if the spread still exceeds 64**. Optionally stop earlier whenever the guard below passes.

| Rule (first owner wins ties) | Shared shrinking, transfers / peak | Shared redraws, transfers / peak |
|---|---:|---:|
| Repair on demand | 33 / 23 | 0 / 0 |
| Largest remainder | 49 / 4 | 4,438 / 4 |
| Stop at seven or spread ≤ 64 | 49 / 4 | 4,438 / 4 |
| Also stop on the guard | 33 / 7 | 0 / 0 |

Stop the shrinking tape after **40** turns: the guard has spent 22 transfers, demand **zero**. Giving all future shares and issues to one owner can freeze those balances. A smaller worst burst need not save work. The guard also sorts up to seven times a turn and checks prefix sums. The [exact replay](../../../tests/credit/burst.rs) prints comparisons between owners separately from transfers, not elapsed time. Run `cargo test --locked --offline --release --features experimental-grants --test credit_handbook -- --nocapture` for both tapes, the certificate and refusal at six.

**The cap can stop mid-repair.** In the [31-transfer example](#how-many-reservations-must-stay-movable), split 31 grants equally among all 64, then one among 32 empty owners. After issuance, 31 balances are at $+33$ and 31 at $-33$. Largest remainder exchanges all 31 pairs. The capped rule exchanges seven and stops at spread 66; the guard stops without exchanging any. Give the empty owner outside the split all new shares for four turns. Each issue exactly cancels that turn's entitlement. The capped rule finishes the same exchanges in bursts of 7, 7, 7 and 3. The guard never needs them.

**Why waiting costs 23.** Divide equally among active owners and remove one after each turn, preferring anyone who gained a unit. After 40 turns each survivor has earned $64\sum_{j=25}^{64}1/j<62$ ticks. If transfers are forbidden whenever issuance alone suffices, every survivor is still empty: each turn could pay an empty active owner. Split equally again and all 24 exceed 63. With only seven transfers at least 16 survivors must already hold grants. This costs at least 16 earlier transfers: with $r$ transfers at most $1+r$ owners gain, and one such active owner leaves if possible.

Conversely, [the harmonic bound](#many-recipients-the-limit-and-the-rule-that-meets-it) survives each demand repair: moving both extremes inward cannot increase any top sum. Before issuance the largest 25 scores therefore average at most $64\sum_{j=25}^{64}1/j$. At most 24 violate; issuing once and repairing at most 23 times suffices.

**Exact worst burst next turn.** Let $S_k$ sum the largest $k$ balances in any legal snapshot. Find the largest $k$ satisfying

* $63k-S_k<64$ for arbitrary shares: close the $k$ smallest gaps to 63, then split the positive slack;
* $64k-S_k\le64$ if balances and shares are whole ticks: each crossing must reach 64.

No other $k$ owners cost less to push over the limit. One new grant and $k-1$ transfers suffice by demand repair, and all $k$ must be paid in the worst case. For example, let nine owners be owed 56 ticks each and everyone else be ahead. Splitting the next grant equally among the nine forces eight transfers. In whole ticks the worst is seven: eight owners take eight ticks each. Lower one of the nine balances to 55 and even fractional shares cannot push all nine **past** 63.

**One safe turn isn't enough.** So $S_9\le503$ buys one turn with seven transfers. Shrink as above for 37 turns, serving the most owed. Give everyone weight one except the next waiting owner, who gets five and wins. The other 26 waiting balances equal $x=64(\sum_{j=28}^{64}1/j+1/68)$. Now $9x<503$, but $x+128/17>63$. Split each of two turns among the same 17 of them: all need payment, and only 16 payments fit.

### Can I change the grid if I keep every balance?

**At 68 owners, seven transfers suffice on either of two grids. Switching between them can cost eight.** You can announce the switch in advance and carry every balance exactly. What changed is which shares the host can ask for next.

Keep the same rules, now counting 68 ticks to a grant and allowing 67 ticks of error in either direction. On the first grid a tick has 14 equal parts, on the second 16.

1. Split 58 grants equally among all 68 owners. Nobody can hold two. Ten owners are empty, each owed 58 ticks.
2. Divide grant 59 among those ten: two shares of 96 parts and eight of 95, totaling 952. Even with seven transfers, at least two of them stay empty. At least nine owners are empty in all.
3. Switch grids. Give those two **36 parts each** and seven other empty owners **145 each**. That costs 1,087 of 1,088 parts. Put the last part anywhere. The two reach at least $58+95/14+36/16=67+1/28$ ticks. The other seven reach at least $58+145/16>67$. All nine need payment, and only one grant is new.

What if we hadn't switched? The plain capped rule leaves two of the 95-part owners empty. Pushing the nine past 67 would cost $2(127-95)+7(127)=953$ parts: **one short instead of one to spare**. The [replay](../../../tests/credit/caps.rs) uses `serve` through grant 59 and asks `repair` for the minimum on grant 60. Both directions use 112 parts per tick on the ledger throughout. The reverse switch costs seven **on this history**.

**Which promise can I make from empty?** With arbitrary shares, seven is sharp for each fixed roster of 53 through 67 owners. At 68 the answer is eight. Restrict all inputs at 68 to a fixed integer $h$ parts per tick and the answer falls to seven for $1\le h\le14$ and $h=16$. At 15 and from 17 up it stays eight. A larger denominator need not admit the old splits: 1,020 divides into ten equal shares, 1,088 doesn't.

**Why fewer fail.** Count the issue among $g$ payments. After $n-(g+2)$ equal turns, divide the next grant equally among the $g+2$ empty owners. Two or more stay empty. Bringing $g+1$ empty owners including those two to the edge costs at most $(g+1)^2-2n/(g+2)$ ticks. If this is below $n$, split the slack among them. So

$$n>\frac{(g+1)^2(g+2)}{g+4}$$

defeats the cap. For $g=7$ that starts at 53, for $g=8$ at 68. On every fixed grid at 68, even eight empty owners after 60 equal turns can each get eight ticks next, forcing seven transfers. To force eight, split grant 59 as evenly as possible among the ten. The nine crossings fit if

$$9(9h+1)-2\lfloor68h/10\rfloor\le68h.$$

This holds at 15, 17 and 18, and from 19 up even losing two parts to the floors. At 16 this attack misses. To rule out *every* attack we need to account for six owners outside the nine.

#### Why the seven-transfer cap holds

The [integer checker](../../../tests/credit/caps.rs) proves the bounds below for the plain rule with $g=8$ payments, or $g=9$ at 68 for unrestricted shares. It also checks the optional early stop at 64. Only that stop needs a table at run time.

Write $S_k$ for the sum of the $k$ largest balances. At each cutoff require a minimum $l\ge1-n$ and $S_k\le B_k$. The checker gives the bounds through rank 36 for the plain rule. Above that use the [harmonic bound](#many-recipients-the-limit-and-the-rule-that-meets-it), rounded outward. For eight payments the plain rule also preserves:

* $S_r\le B_{r-1}+\max(14,n+l)$ for $11\le r\le15$;
* if $S_{10}>A=10(n-10)$, at least 16 balances reach $S_{10}/10-n$.

The **64-owner guard** uses neither extra condition. Use [its own table](../../../tests/credit/burst.rs) through rank 30, then $B_{64}=0$ and $B_k=\lceil k(B_{k+1}+64)/(k+1)\rceil$ down to rank 31. Permit at most seven balances below $-56$, none if the maximum exceeds 32. All conditions start true. Proving a full capped turn preserves them also allows stopping as soon as they hold.

**Count the crossings first.** Before issuance the scores sum to $n$, so paying a maximum leaves at least $1-n$. Exchanges move both extremes strictly inward, preserving the harmonic induction. A donor is negative and holds a bonus. It becomes positive and cannot receive later: the minimum never falls. A recipient cannot donate later since maxima never rise. It can be paid again.

At most $g$ scores can exceed $n-1$ since $B_{g+1}+n\le(g+1)(n-1)$. Each such score needs only one payment. While any violation remains the minimum is below $-1$ by zero sum, so a transfer is possible. The exception to the sum test is $n=68,g=8$: nine crossings cost at least $9(67h+1)$ parts. We need $hS_9\le535h+8$. The bound $B_9=535.6$ suffices through $h=14$ by integrality. For $h=16$ we maintain $16S_9\le8568$ separately.

**One calculation for the remaining ranks.** Spread at most $n$ gives $S_k\le k(n-k)$ by comparing group means. Otherwise all $g$ payments ran. Let $z$ be the final maximum, $a$ the number of distinct recipients. Each last payment started at least at $z$, each earlier one cost $n$, so

$$1<z\le(B_a+n-(g-a)n)/a.$$

For the guard, if $z\ge8$ no balance remains below $-56$: either spread is at most 64 or seven exchanges lifted any low balances, creating none. If $z<8$, eight below $-56$ contradict zero sum. A previous maximum at most 32 gives $az+64(8-a)\le32a+64$, hence $z\le40$ and $40k$ fits every small rank. Otherwise the previous minimum was at least $-56$.

Take any $k$ owners: $u$ recipients, $v$ donors and $m$ untouched. If $u>v$ their payments cover all new shares, so their sum cannot grow. Let $P$ sum the selected recipients and untouched balances after payment, $Q$ the selected donors. Write $r=a+m$, $H=(a-u)z+(g-a+u)n$. Given upper bound $U$ on the previous $S_r$ and lower bound $L$ on the previous minimum,

$$P\le\min(mz+C_u,(m+u)z,U+n-H),\qquad C_0=0,\quad C_u=B_u+n-un\quad(u>0).$$

The first bound debits each selected recipient once. For the last, restore all selected payments and count the last scores and earlier payments of excluded recipients. The $r$ starting scores totaled at least $P+H$.

Remove these $r$ owners and the $b=g-1-v$ outside donors. Of the remaining $D=n-r-b$ scores, the selected donors were the smallest $v$, since each was a minimum against every untouched owner. Bound their mean by the group mean and restore $n$ per donor:

$$Q\le\min(vz,vn+v(n-P-H-bL)/D).$$

Both bounds on $P+Q$ increase weakly with $P$ since $D\ge v$. Substitution gives six lines in $z$. The checker intersects the intervals where **all six** exceed the target, using integer cross products. With the refinements below, every intersection is empty. This checks whole intervals of real shares, not sample histories.

**Where the extra conditions enter.** If spread is at most $n$, every balance is at most $n+l$. A donor also finishes at most at $n+l$ even with wider spread. Thus if the top $r$ include a donor, bound the rest by $B_{r-1}$. With no donor and wide spread the checker proves $B_{r-1}+14$ directly, including $u>v$. To apply this condition at rank nine, split the previous $n+l$ into intervals $[x,y]$ covering $[1,n]$, each $y\ge14$. Use $L=x-n$ and $U=\min(B_r,B_{r-1}+y)$.

If $S_{10}>A$, spread was wide and $z>n-10$. At least seven distinct owners were paid: for $a\le6$, the table gives $B_a+n\le8n-10a$, too little. At most one recipient is among the top ten: two would sum to at most $B_2-n$, yet even the smallest pair sums to at least $S_{10}-B_8>B_2-n$. The ten are positive since $A>B_9$. Six more recipients therefore finished at least at $z-n\ge S_{10}/10-n$.

**The nine that need the other six.** At $k=9,r=10,v=7$ we have eight recipients and two selected untouched owners. Let their ten starting scores total $s+n$, so $s$ is at most the previous $S_{10}$. The two untouched are the smallest, hence $P\le(s+n)/5$. The remaining scores sum to $-s$.

* For $s\le A$, use $Q\le7n-7s/(n-10)$.
* For $s>A$, at least six remaining scores reach $s/10-n$ by the previous cutoff and nonnegative shares. Set aside the largest six. Now $Q\le7n+7(-s-6(s/10-n))/(n-16)$.

The bound on $P+Q$ rises to the join and then falls. Its peak $9(n-10)+n/5$ fits $8n-9$ through 67 and equals 535.6 at 68.

**One part at 1,088.** Let $t=16(s-A)$. In parts the two bounds are $8569.6+(1/5-7/58)t$ on the left and $8569.6-t/65$ on the right. Only $-8\le t\le39$ could reach 8,569. At fixed integer total, the sum of the smallest few is largest when entries differ by at most one: moving one part across a gap of two or more never decreases that sum.

Apply this to the smallest two of ten totaling $10368+t$. For $Q$ include the restored grant in each score. At $t\le0$ take the smallest seven of 58 totaling $58\cdot928-t$. At $t>0$ each of the six set aside has at least $928+\lceil t/10\rceil$ restored parts. Take seven of 52 totaling at most $52\cdot928-t-6\lceil t/10\rceil$. On the three ranges $[-8,0],[1,30],[31,39]$ the respective bounds on $(P,Q)$ are $(2072,6496),(2078,6489),(2080,6486)$. None exceeds 8,568 combined. The checker verifies every integer offset and uses 535.5 ticks for the other growing rank-nine cases. That last part is what keeps seven transfers enough.
