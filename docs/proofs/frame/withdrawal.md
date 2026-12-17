# Can any actor withdraw without rewinding the others?

Use the [six integer coefficients](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/README.md#framereg--what-a-known-move-can-reveal) of one register, with checked arithmetic on every step.

**Check two plastic paths before the first post.** Fix an entry $x$ and a
roster: $g$ actors each contribute one multiplication by $\phi$, and $p$
each contribute one by $\rho$. Each actor can withdraw its own move once
after joining. With $i,j$ live moves the register is $\phi^i\rho^j x$.
Every pair $0\le i\le g,\ 0\le j\le p$ is reachable just by joining.
Thus every order is safe exactly when all six coefficients fit `i64` at
every pair: a join or withdrawal then has a representable destination,
including the inverse edges.

For a fixed roster, take $g$ golden steps from $x$. Take $p$ plastic steps
from **each** of $x$ and $\phi^g x$, checking every step. All visited
points must fit. They suffice because at each fixed $j$ the paths give both ends of
a golden run. Each column evolves by $(a,b)\mapsto(b,a+b)$. The first
sum outside the signed range requires two operands of the same sign.
Every later sum keeps that sign and grows in magnitude, so the far end
could not fit. This costs at most $g+2p$ checked steps; with $g=0$ the
paths coincide. Success also gives the all-present register.

**Changing the roster costs at most three steps.** Keep both golden ends
at plastic depths $0,\min(1,p),p$. Adding a golden actor advances the far
golden end at each distinct depth. Adding a plastic actor advances both
ends at depth $p$ (just one when $g=0$). Removing an actor uses the same
number of inverse steps on the old boundary. At $p=0$ or $1$ the middle
pair equals the last pair. A refusal leaves the old roster usable. The
[replay](https://github.com/infimalabs/morph/blob/HEAD/examples/unity_clock.rs) saves six registers (36 `i64`s)
and two `u32` counts. For one decision the two paths need no such cache.
This changes the proposed roster before publication, not a running race.

Why can we skip the middle? Reorder each row $(a,b,c)$ as
$(t_0,t_1,t_2)=(a,c,b)$. A plastic step shifts this window by one,
with $t_{n+3}=t_n+t_{n+1}$. Once the first step fits, a first overflow
$t_k$ has $k\ge4$. Neither $t_{k+1}=t_k+t_{k-4}$ nor
$t_{k+2}=t_k+t_{k-1}$ can have the opposite sign: both add an in-range
integer to $t_k$. Zero is possible ($2^{63}$ plus `i64::MIN`).
No later term can have the opposite sign either, so
$|t_{n+3}|\ge |t_n|$ for $n\ge k$. Every third term starting at $k$
stays outside. No later window can fit. Thus the saved depths certify
each plastic path, and the golden argument covers everything between.

Four corners alone fail. For $h=2^{62}$ start both rows at
$(h/2,-h,h/2)$. Four plastic steps fit. Adding one golden actor doubles
the second row: it fits at depths zero and four as $(h,-2h,h)$ and
$(-h,h,0)$ but hits $2h$ at depth one. This is why the first step matters.

**Keep two growing sets.** The host supplies a coherent snapshot of who
has joined and who has withdrawn since the fixed entry. Only the difference
is live. The replay starts at
$(2,-1,-3\mid1,0,-2)$ with golden actors 1 and 2 and plastic actor 4.
Joining 2 then 4 or 4 then 2 gives the same snapshot, but the total
trace after the first post is $-3$ or $-28$. The sets do not record order.

With 2 and 4 live, actor 1 might have withdrawn or never joined. The
registers agree. After restart, a post from 1 is a retry in the first
case and new in the second. Withdrawing 4 then gives total traces $-3$
and $-4$. The arithmetic neither elects a winner nor predicts later
arrivals. Withdrawing a move cannot retract a reading already delivered.

Run `cargo test --locked --offline --features experimental --example unity_clock`
for the signed limits, roster changes, all join and withdrawal orders of
this roster and the restart comparison.
