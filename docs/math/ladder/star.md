# Three-armed stars and the plastic ladder: one law, one determinant, three regimes

A **star** $T(a,b,c)$ is a centre node with three arms of $a\le b\le c$ further nodes, all at least one. Its simple roots $\alpha_i$ have square $2$ and pair to $-1$ along each edge; the Cartan matrix $A$ records those pairings. The Coxeter element $C=s_0s_1\cdots$ is the product of the simple reflections $s_i(v)=v-(\alpha_i\cdot v)\alpha_i$. On a tree every ordering gives a conjugate element, so the **Coxeter polynomial** $\chi_C(x)=\det(xI-C)$ depends only on the arms. Write $p=a+1$, $q=b+1$, $s=c+1$.

| arms | diagram | $\det A$ | regime |
|---|---|---|---|
| $1,1,c$ | $D_{c+3}$ | $4$ | spherical (finite) |
| $1,2,2$ / $1,2,3$ / $1,2,4$ | $E_6$ / $E_7$ / $E_8$ | $3$ / $2$ / $1$ | spherical (finite) |
| $2,2,2$ / $1,3,3$ / $1,2,5$ | $\tilde E_6$ / $\tilde E_7$ / $\tilde E_8$ | $0$ | affine |
| $1,2,6$ | $E_{10}$ | $-1$ | Lorentzian reflection action |
| $2,2,3$ | smallest Lorentzian star by rank | $-3$ | Lorentzian reflection action |
| $5,5,5$ | three arms of five | $-108$ | Lorentzian reflection action |

## The law

Let $P_{a,b}$ be the **short-arm law**, monic of degree $a+b$:

$$(x-1)^2P_{a,b}(x)=x^{a+b+2}-2x^{a+b+1}+x^a+x^b-1.$$

Then the Coxeter law of $T(a,b,c)$ is

$$(x-1)\,C_{a,b,c}(x)=x^{c+2}P_{a,b}(x)-x^{a+b}P_{a,b}(1/x),$$

at every regime, with no change of formula as the determinant passes through zero. At $(1,1)$ the short-arm law is $x^2-1$, and $C_{1,1,1}=x^4+x^3+x+1=(x+1)^2(x^2-x+1)$ is the $D_4$ law with period six. The arms $(1,2)$ give $P=x^3-x-1$, plastic's law, and [the $E_n$ ladder](#balance-the-dual-pair-rotation-unity-salem). This form of the Coxeter polynomial of a star is classical: McKee, Rowlinson and Smyth, *Pisot numbers from stars* (1999); McMullen, *Coxeter groups, Salem numbers and the Hilbert metric* (2002); Hironaka, *Salem–Boyd sequences and Hopf plumbing* (2006).

To read only the stretch, no coefficients are needed. Divide the star product identity by the positive factors $x^p-1$, $x^q-1$, $x^s-1$: for $x>1$ the sign of $C$ is the sign of
$$ (x-2)+(x-1)\left(\frac{1}{x^p-1}+\frac{1}{x^q-1}+\frac{1}{x^s-1}\right). $$
At $1^+$ the limit is $-1+1/p+1/q+1/s$, negative exactly on a growing rung; at 2 the expression is positive. Bisection finds the unique root between them. The same equation without the $s$ term gives the short-arm limit. `StarLadder::stretch` and `limit` evaluate each fraction as $x^{-j}/(1-x^{-j})$, using bounded powers even on the longest arm.

The short-arm law also carries a **ceiling**. Let $M_k=x^k-x^{k-1}-\dots-1$ be the $k$-nacci law. Then

$$(x-1)P_{a,b}=x^b\,M_{a+1}+(1+x+\dots+x^{a-1}).$$

As the middle arm grows, the root of $P_{a,b}$ above one climbs strictly toward the root of $M_{a+1}$. That is golden for $a=1$, tribonacci for $a=2$ and tetranacci for $a=3$. Holding $a,b$ and growing $c$ is the [star ladder](#other-stars-other-laws-goldens-ladder-holds-plastics), whose stretches climb to the root of $P_{a,b}$; growing $b$ then lifts that root to the ceiling.

**Growing the shortest arm lifts the ceiling to two.** Write $\beta_k$ for the root of $M_k$ above one, $k\ge2$. It is the unique base in which the first $k$ inverse powers sum to one: $\sum_{j=1}^k\beta_k^{-j}=1$. The sum decreases strictly with the base, from $k$ at 1 to $1-2^{-k}$ at 2. Adding one term therefore gives $\beta_k<\beta_{k+1}<2$. The identity

$$(x-1)M_k(x)=x^k(x-2)+1$$

gives the gap exactly: $2-\beta_k=\beta_k^{-k}\le\beta_2^{-k}\to0$. Thus the three successive arm limits are Salem stretches $\to$ short-arm Pisot roots $\to$ $k$-nacci ceilings $\to 2$. The same limit holds when all three arms grow together: adjacency radius is monotone under subtree inclusion, and any fixed finite star eventually fits. The limiting adjacency radius is $\sqrt{2}+1/\sqrt{2}=3/\sqrt{2}$, not the Coxeter stretch $2$. The replay `cargo test --locked --offline --features experimental --lib star_tower` compares the ceiling laws to power iteration of the actual reflection product on $T(a,150,150)$ for $a=1,2,3$ and on $T(100,100,100)$.

The distinct short-arm Pisot roots put each $\beta_k$ in the derived set $S'$ of the Pisot numbers, and their distinct ceilings put $2$ in $S''$; the finite Salem rungs witness accumulation at a Pisot number, not membership in $S'$. The classical results on both derived sets are on [the handbook's scales page](../../research/handbook/scales.md#how-many-times-can-a-pisot-limit-be-a-limit).

### What happens if one arm never sends the tip back?

The outgoing sweep gives a plastic **state update**, not an expanding subspace of the finite $E_8$ clock.

Use `Cartan::star([1,2,c])`, not the chain-first ladder labels. Write $z=(h,s,m,n)$ for nodes $0,1,2,3$: hub, short arm and the two middle sites. Label the long arm $y_1,\ldots,y_c$ outward, $y_0=h$. In $C=s_0s_1\cdots s_{c+3}$ the tip acts **first**. Each reflection replaces a coordinate by the sum of its neighbours minus itself. Starting at $y'_c=y_{c-1}-y_c$ and substituting the updated outer neighbour gives $y'_j=y_{j-1}-y_c$ all the way in. The other arms give $s'=h-s$, $n'=m-n$, $m'=h-n$. Finally,

$$z'=Pz-r y_c,\qquad Pz=(2h-s-n,h-s,h-n,m-n),\qquad r=(1,0,0,0).$$

An infinite ray with finitely supported initial data has no incoming term: take the tip beyond the support and the requested time horizon. Each finite step simply shifts the old hub and arm values outward. On a finite arm **initially empty**, a nonzero $h_0$ reaches the tip at tick $c$. The core agrees with $P$ through tick $c$, differs by $-r h_0$ at $c+1$, and the short-site count first differs by $-h_0$ at $c+2$. For $E_8$ these ticks are 4, 5 and 6. A loaded tip can change the first lap. This is not the [adjacency walk's round trip](growth.md#when-does-a-marked-hub-first-detect-the-new-tip).

**What the short site counts.** The image of $P$ has $h=s+m$. Write $(s,d,f)=(s,m-n,n)$ there. Now

$$(s,d,f)\longmapsto(d+f,s,d).$$

This map has determinant one, so the entire integer plane $h=s+m$ is reached. Start at $(h,s,m,n)=(1,1,0,0)$. A unit at $s$ goes to $d$, then either returns immediately or visits $f$ before returning. Concatenating first returns of length two or three gives the series $1/(1-z^2-z^3)$ in the time variable $z$. These are exactly the ordered gaps between occupied endpoints of a maximal nonadjacent pattern: a gap of one violates separation, and a gap of four or more permits an insertion. A different seed can give signed counts. This single hub is distinct from the [two-junction broom](trees.md).

Read the counts in reverse order: $(f,d,s)\mapsto(d,s,f+d)$ is the plastic step $T$ of the [split-octonion frame](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes). The counts move by $T$, their oriented faces by $T^{-\mathsf T}$. To split **one** instead, [weight the bins](../plastic/modes.md#a-conserved-three-bin-mixer-is-not-the-growing-clock) $(f,d,s)$ by $(1,\rho^2,\rho)$ and divide by $\rho$ each tick. Both paths start and end at $s$, so the bin weights cancel: $s\to d\to s$ carries $\rho^{-2}$ and $s\to d\to f\to s$ carries $\rho^{-3}$. They sum to one because $\rho^3=\rho+1$.

The [same return lengths](#when-does-one-bit-suffice-for-the-next-move)
count constrained choices if the two moves take different times.

On the tree, 2 and 3 are return times, not edge lengths. In the [right triangle with unit hypotenuse](../../research/phase/README.md#recover-a-real-plastic-split-from-a-phase), the same shares are the **squared** leg lengths.

The [two nonzero stationary areas on the six-sphere](../recurrences/steps.md#can-two-turning-triples-give-a-stationary-area) point along the bin weights in opposite directions. Neither comes from two integer triples: their cross product cannot have the irrational last-to-first ratio $\rho$.

Two [$A_4$ ends marked to leave arms $(1,2)$](../../research/phase/salem/ladders.md#which-law-does-a-marked-end-repeat) contribute $(x^3-x-1)^2$. As the joining path grows, two roots approach $\rho$; the stretch tends to $\rho$, not $\rho^2$.

**Why not just keep the golden pair?** On $h=s+m$ the pair $(s,m)$ advances to $(m,s+m-n)$. So $(1,0,1,0)$ and $(1,0,1,1)$ both read $(0,1)$ but next give $(1,1)$ and $(1,0)$. The correction $n$ is the old middle tip, just as in the long-arm sweep. [Open the middle arm too](arms.md#where-do-a-hubs-bulk-and-skin-sit) and nothing comes back: the pair now follows golden exactly.

**Can the outgoing history restart the clock?** Yes. On the open ray
$y_j(k)=h_{k-j}$ for $k\ge j$. Start with $h=s+m$. After three laps
the nearest three sites, read **oldest first**, give the live bins
$x=(f,d,s)$ two plastic steps ahead:

$$ (y_3,y_2,y_1)=(s,f+d,d+s)=T^2x,\qquad
   x=(y_2-y_1+y_3,\ y_1-y_3,\ y_3). $$

Thus three past hub values suffice even to run the bins backward:
$T^{-1}(a,b,c)=(c-a,a,b)$. The inverse does not drive the hub.
On the open ray each lap just writes another sample. For an arbitrary
core launch allow one extra lap to reach $h=s+m$.

The receiving clock can even skip the subtraction. Move the window
$r$ sites outward: for $k\ge r+3$ on a plane launch,
$(y_{r+3},y_{r+2},y_{r+1})=T^2x_{k-r}=T^{2-r}x_k$.
So **sites 5, 4, 3 are the current bins in order**. A fixed window
advances by $T$; moving it outward one site per tick keeps its reading
unchanged. This transfers the clock state to another reader, not the
hub to another vertex.

**What comes back?** For the native finite sweep put $e=h-s-m$.
Then $e'=-y_c$ and
$$ x'=Tx+e(0,1,1),\qquad y'_j=y_{j-1}+e'. $$
The same tip value is subtracted from the hub and every shifted sample.
This also gives the full inverse: recover $y_c=-e'$, then
$y_{j-1}=y'_j-e'$ down to $y_0=h$, and finally
$s=h-s'$, $n=h-m'$, $m=n+n'$. An echo is not a reversed lap.

For the first four sites set $b=(d+s,f+d,s,d)$. Since
$b'=(h,b_1,b_2,b_3)+e(1,1,1,1)$, subtracting and shifting gives
$$ y_j(k)-b_j(k)=e_k-e_{k-j},\qquad 1\le j\le\min(c,4),\quad k\ge j. $$
This proves the open read above and shows exactly when it fails:
the comparison sees **changes** in the return, not its level.

* With an empty arm, $h_0=s_0+m_0$ and $c\ge4$, at lap $c+1$ all four
  samples lose $q=h_0$. Recover $q=y_1-y_3-y_4$ and add it back before
  decoding. Yet the **next** bins need no repair:
  $x'=(y_1-y_3,y_3,y_2)$ because $e=-q$ cancels the common shift.
  At $c=4$ launch $x=(1,0,1)$ or $(0,1,0)$. At lap five both read
  $(y_1,y_2,y_3)=(3,2,1)$ but $y_4$ is zero or one. The current bins
  differ, the next bins agree, then the short counts at lap seven are
  $3$ or $2$: $s''=f'+d'-y_c=y_1-y_c$, and here $c=4$.
  The three nearest sites cannot restart both runs.
* With a loaded arm even agreement everywhere can mislead. Start at
  $(h,s,m,n)=(4,2,3,2)$ with $(y_1,\ldots,y_4)=(4,3,2,1)$.
  Through lap four $e=-1$. At that lap all bins and all arm samples
  vanish, just as on the zero run, but $h=-1$ and the next short
  count is $-1$, not zero. Keeping $e$ alongside the bins resolves
  that next step.

Replay `cargo test --locked --offline --features experimental --example pump_entry salem::open_arm`.

**What if only half the tip comes back?** Replace the core update by
$z'=Pz-g r y_c$ for a rational gain $g$. Leave every tail update
$y'_j=y_{j-1}-y_c$ alone. This changes one entry of the lap, not a
symmetric edge weight: a weight $w$ on the first edge would also send
$wh$ into the tail and change the hub coefficient from $2$ to $1+w^2$.

With an empty tail the first arrival is still $y_c(c)=h_0$. Against
the open core the first change is $-g h_0$ at the hub at tick $c+1$,
then $-g h_0$ at the short site at $c+2$ because $s'=h-s$. This is
sharp when $g h_0\ne0$; at zero gain the core never changes from the
open evolution. For the marked $E_8$ seed $(1,1,0,0)$ above, gains
$0,1/2,1$ give short-site readings **$2,3/2,1$** at tick 6. Half
feedback halves the first discrepancy, not the delay.

**The full law.** Put $Q_c=1+x+\cdots+x^c$. The tail alone has
companion polynomial $Q_c$. Eliminating from its equations
$y_{j-1}=x y_j+y_c$ gives $h=Q_c y_c$. In $xI-P$ the hub diagonal
therefore gains $g/Q_c$. Its cofactor is $(x+1)(x^2+x+1)$ from the
other two arms. Restoring the tail determinant gives

$$\chi_g=Q_c\,x(x^3-x-1)+g(x+1)(x^2+x+1)
         =(1-g)\chi_0+g\,C_{1,2,c}.$$

The elimination is over rational functions, so the polynomial identity
also holds at the zeros of $Q_c$. At zero gain the plastic core still
has its discarded zero mode and the finite tail keeps all $c$ modes of
$Q_c$; opening the return is not deleting the tail. At gain one the
native reciprocal law returns. No intermediate gain is reciprocal:
the polynomial is monic but its constant is $g$. The
[integer replay](../../../examples/pump_entry/salem/open_arm.rs)
clears denominators on the marked laps for $c=1,4,5,6$ and checks the
full polynomial and both signs of the first echo.

**When does the echo stop growth?** Only the marked eight-site arm
($c=4$) can damp **every** mode: it does so for $5/6<g<1$, then
returns to period 30 at full feedback. For any $c\ge1$ put $d=c+1$.
Throughout $0<g<1$ the complete count, with multiplicity, is:

- One simple growing root in $(1,\rho)$ if $6g<d$, none otherwise.
- On the circle keep $-1$ if $2\mid d$, both primitive third roots
  if $3\mid d$, and $1$ if $6g=d$. Each is simple.
- All remaining roots of the degree-$c+4$ law lie strictly inside.

Thus shorter arms retain a turn even after growth stops. Longer arms
still grow at every partial gain. This count concerns the full lap;
an individual seed need not excite every mode.

**Proof.** Write $F=x^3-x-1$, $R=x^3+x^2-1=-x^3 F(1/x)$. Then

$$(x-1)\chi_g=(x^d-(1-g))xF+gR.$$

On the unit circle $|F|=|R|\ne0$ and $|x^d-(1-g)|\ge g$.
Temporarily replace only the last term by $tgR$, $0\le t<1$.
By Rouché's theorem the sum has the same interior count as the first
term: all but one, since plastic's other two roots have modulus
$1/\sqrt\rho$. The missing root is real above one, by the negative
value at one and positive leading coefficient. As $t$ tends to one,
continuity leaves **at most one** exterior root, necessarily real above
one. This bound works even for $g=1$.

For strict partial gain equality of moduli forces $x^d=1$. Away from
one the tail factor $Q_c$ vanishes there, leaving only the zeros of
$(x+1)(x^2+x+1)$. At those surviving turns differentiation gives
$\chi_g'(-1)=d/2+g$ and $\chi_g'(\omega)=(\omega-1)(d/3+g)$ for
either primitive third root $\omega$.
At unity $\chi_g(1)=6g-d$, and when this vanishes
$\chi_g'(1)=d(6-d)/2>0$ for partial gain. Since $\chi_g(\rho)>0$,
the signs and the one-root bound give the count above. The growing
root decreases strictly with gain: there $\chi_g$ crosses upward in
$x$ and its gain derivative is positive.

At closure the equality of moduli holds everywhere. Reciprocity puts
all roots on the circle for $c\le4$, and for $c\ge6$ all but the
growing root and its inverse. At $c=5$ the [affine law](#balance-the-dual-pair-rotation-unity-salem)
has a **double** root at one and only turns otherwise. The replay
checks the signs and multiplicities on the marked laps for $c=1$
through $6$ at every twelfth of full gain.

Here the path stays fixed and the gain changes. For the opposite question,
[changing the return path at fixed phase delay](trees.md#does-the-same-delay-preserve-a-growth-limit)
can break a growth limit even when both returns are lossless.

**The same reset inside the closed eight.** Let $H$ insert the four core entries and zero the tail. On the labelled $E_8$ lap put $L=C^3+C^{-3}$ and $J=C^{10}$. The [golden and third-turn laws](../golden/fold.md#which-other-rungs-are-norms-from-a-quadratic-field) give $L^2=L+I$ and $J^2+J+I=0$. Applying the sweep above to the four columns gives

$$\det[H,LH]=1,\quad \det[H,JH]=-1,\quad
LH(1,1,0,0)^{\mathsf T}=e_0+e_4,\quad JH(1,1,1,0)^{\mathsf T}=e_4.$$

Thus each chart writes the full state uniquely as $Hx+LH y$ or $Hx+JH y$ over the integers. One closed step sends $Hz$ to $HPz+h e_4$. Keep only $x$ and restart at $Hx$ after each lap. The third-turn chart keeps $Pz$, just like clearing the outgoing tail. The golden chart keeps $Pz-rh$, the order-five lap on the cut path. These are additive projections, **not** evaluations at zero (neither ring relation allows zero), and neither is restriction to an invariant core. Without a reset the old tail returns and the lap has period 30.

There are seven connected four-site choices: six ways to distribute three sites along the arms from the hub, and the far path $4567$. Only six are paths. The fork $0124$ fails even the golden basis test: rows 6 and 7 of $L$ agree on those four columns. Replay the two integer charts, maximal patterns and first echoes with `cargo test --locked --offline --features experimental --example pump_entry salem::open_arm`.

**Two entries without a reset.** Keep both operators. They commute because both are powers or sums of powers of the same lap. Reduce any polynomial using $L^2=L+1$ and $J^2=-1-J$ to $a+bL+cJ+dJL$ with integer coefficients. For **every** simple root $e_i$, put $Y=[e_i,Ce_i]$. The replay gives

$$\det[Y,LY,JY,JLY]=-1\qquad(i=0,\ldots,7).$$

Thus even on $e_i$ the four operators are independent, so the reduction is unique. Every state has exactly one expression $x e_i+yCe_i$ with $x,y\in\mathbb Z[L,J]$. This makes the lattice a free module of rank two, not a ring of states. Fixing one complex third turn still leaves the two different golden values. Neither is the [affine splitting into periods five and six](lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends).

Set $U=C^6$. The finite lap has $C^{15}=-I$, so $C=-JU$. Squaring $L$ gives $U+U^{-1}=L-I$. Multiply by $U$ and substitute to get $C^2=(1-L)JC-J^2$. Hence a closed lap takes

$$(x,y)\longmapsto\big((1+J)y,\ x+(1-L)Jy\big).$$

For the hub seed, $(1,JL)$ becomes $(-L,2+J)$. In the original eight root labels this is $(8,4,5,3,6,5,4,2)\mapsto(7,4,5,2,6,4,3,2)$. No coefficient is discarded. The replay converts every simple root into each chart by integer minors and checks both the round trip and the step against the labelled reflections.

**Which laps can we skip?** For any root $e$ the pair $e,C^ke$ gives a basis over the joint ring **exactly when $5\nmid k$**. This tests a change of coordinates, not whether the skipped lap itself is invertible.

First, the eight simple roots meet only four orbits. Instead start with the eight sums along paths from the hub to each node, including both endpoints. Each is a root: extend a path by reflecting in the next node. The replay finds 30 distinct roots per path with no overlaps, exhausting the 240, and determinant $-1$ at skip one on each path. Moving the seed along its orbit applies the same determinant-one $C$ to all eight columns, since it commutes with the coefficients.

Put $t=L-1$, so $tL=1$. In $U^k=a_k+b_kU$ the second coefficient starts at $0,1$ and obeys $b_{k+2}=t b_{k+1}-b_k$. Since $U^5=1$, for $k$ modulo five it is

$$0,\quad 1,\quad t,\quad -t,\quad -1.$$

Thus the coefficient of $C$ in $C^k$ is $(-J)^{k-1}b_k$. A unit lets us subtract the first component and divide integrally. For instance $Ce=-LJe-LJ^2 C^2e$. Otherwise $C^k=(-J^2)^{k/5}$ is already a coefficient: the span has integer rank four and misses $Ce$. This covers zero and negative skips. The guarantee does not extend to arbitrary seeds: doubling a root doubles all eight columns.

**What if the two roots come from different orbits?** Give each root two digits. Start with the hub paths ending at nodes $0,\ldots,7$, in that order:

$$04,\quad41,\quad14,\quad01,\quad41,\quad10,\quad20,\quad12.$$

Each lap adds one to **both** digits modulo five. For example, the hub $04$ and path $01$ (ending at node 3) share the first digit. They span rationally but leave index four. Here is the complete test for $e,f$ over $R=\mathbb Z[L,J]$:

| Compared with the first root | Second roots | Integer rank | Index at full rank | Least multiplier for the inverse |
|---|---:|---:|---:|---:|
| Same digits in order | 12 | 4 | | |
| Exactly one digit in the same position | 72 | 8 | 4 | 2 |
| Reversed digits | 12 | 8 | 9 | 3 |
| Otherwise | 144 | 8 | 1 | 1 |

**Finite certificate.** Undo the first root's laps on both roots, then reduce the second offset modulo five since $C^5=-J^2$ is a unit. The replay checks the absolute determinant of $[e,Le,Je,JLe,f,Lf,Jf,JLf]$ in all $8\cdot8\cdot5$ cases. A zero means exactly rank four: over the field $\mathbb Q(\sqrt5,\sqrt{-3})$ the two columns are dependent, and either root already generates a free summand. The digits run through all twenty ordered pairs of distinct symbols, each twelve times. For each pair there are six others sharing a digit in place, one reverse and twelve others.

**Why two digits?** Modulo two, $L$ generates $\mathbb F_4$ and $J$ can equal $L$ or $L+1$, so $R/2R$ is a product of two copies of $\mathbb F_4$. A root gives a nonzero vector in each two-dimensional space since it belongs to a basis. Its direction has five possibilities in each. Sharing one direction costs at least a factor four in the index; sharing both costs at least sixteen. Conversely when neither agrees the matrix is invertible modulo two. Thus each index-four pair agrees in exactly one direction.

These are precisely the two digit tests, up to naming. Equal labels give identical directions because each root spans the whole lattice on its coefficient line. Among four labels with a fixed first digit, every pair agrees in one factor. That factor must be the same throughout: if two other labels matched a chosen one in different factors, they would not match each other. The same holds for a fixed second digit. At each label the two groups use opposite factors, since some cross-pairs share no digit in place. All first-digit groups therefore use the same factor, as any two meet a common second-digit group.

Modulo $J-1$ the ring is $\mathbb F_9$: $3=0$ and $L^2-L-1$ has no root modulo three. Reversal identifies the ten unordered pairs with the ten directions here. Indeed a determinant divisible by three vanishes in this field, since $(J-1)^2=-3J$ and a nonzero residue lifts to a unit modulo three. Conversely a shared direction costs at least nine. In each finite-index defect the missing field coordinate accounts for the **whole** index. Its additive group is killed by the prime, not just by its square.

### When does one bit suffice for the next move?

**At a price tie, remember whether the last move was B.** That tells
you which moves are legal next, not how you got here. AB and BA cost
the same, yet only BA permits another B. AA and BA permit exactly the
same continuations but are different histories.

**Where the tie comes from.** Start with integer columns
$(x,y,z)=(x_0,x_1,x_2)$ of determinant one. Shift to $(y,z,t)$, appending
$t=x+y$ for A or $t=x+2y-z$ for B. Both preserve the determinant.
Start a linear reader $\ell_0$ with values $(-1,-1,-2)$ on the basis.
Set $\ell_{j+1}=\ell_j+x_j\times x_{j+1}$, the cross acting by dot
product. After the addition the reader gives $(-1,-1,-1)$ on the old
basis. It cannot see the difference $y-z$ between moves, so it reads
$(-1,-1,-2)$ on either new basis.

Compare the old reader on the column four places ahead with the new
reader on the old column. Write $p,q$ for successive choices ($0$ for
A, $1$ for B), so $t=x+y+p(y-z)$ and $u=y+z+q(z-t)$. Then

$$r=1+\ell_j(u)=-2-pq,\qquad s=1+\ell_{j+4}(x)=(1+p)(1+q).$$

For $s$, the four added crosses read $0,1,-(1+p),(1+p)(1+q)+p$
on $x$, by taking determinants. Only the first two choices matter.
Require every adjacent pair to attain the least of the four prices
$(r-s)^2+\eta(r+s)^2$, for a fixed $\eta\ge1$:

| Pair | AA | AB or BA | BB |
|---|---:|---:|---:|
| Price | $9+\eta$ | $16$ | $49+\eta$ |

Below seven only AA qualifies. Above seven the moves alternate.
At seven only BB is forbidden. This is a local requirement, not a
minimum average cost or a prediction of which move the host will take.

**Charge for the question.** Start free. At the tie a valid prefix
ending in B forces A; otherwise either move is legal. This one bit
at a decision boundary does not store the basis, reader or clock.
For $n$ choices, splitting by an initial A or BA gives Fibonacci counts
with initial values $1,2$ (allow a final B). Exact fixed-width replay
for known $n$ therefore needs $\lceil\log_2 F_{n+2}\rceil$ bits in
the worst case: number the valid words, with $F_0=0,F_1=1$.
Off the tie, for $n\ge2$, the all-A word needs none and alternation
needs just the starting phase.

**Which clock?** First returns to free are A and BA. Counting letters
gives lengths one and two, hence growth factor $\varphi$ per letter.
If A takes two ticks and B one, the returns take two and three ticks:
exactly the [short-site graph](#what-happens-if-one-arm-never-sends-the-tip-back),
starting at $d$, via $s$ or via $f,s$. Complete returns have generating
function $1/(1-z^2-z^3)$ and growth factor $\rho$ per tick. In each
case the lengths are coprime, so the first positive pole is simple
and alone on its circle (equality in the triangle inequality). These
are rates for counting choices, not a uniform rescaling of time.

Stretch is different again. Repeating A has zero choice entropy but
the plastic recurrence grows exponentially: starting from the unit
axes, column sums are nondecreasing and at least double every three
steps. Repeating AB also has zero choice entropy. Its two-step
matrix has columns $(z,x+y,2z-x)$ in the starting basis. Subtract the
identity to get $N$; $N^2$ sends $y$ to $z-x$ and kills $x,z$, so
$N^3=0$. Thus $(I+N)^k=I+kN+\binom{k}{2}N^2$ grows only quadratically.

[Exact replay](../../../examples/pump_entry/salem/choices.rs):
`cargo test --locked --offline --features experimental --example pump_entry salem::open_arm::choices`.
It prices the four pairs by stepping the reader, enumerates words
through length twelve and compares both clocks and the two matrix actions.

## The determinant

The Cartan matrix of a path of $k$ nodes has determinant $k+1$. Expanding $\det A$ along the centre's row gives

$$\det A=2pqs-(p-1)qs-p(q-1)s-pq(s-1)=qs+ps+pq-pqs=pqs\Bigl(\frac1p+\frac1q+\frac1s-1\Bigr).$$

The signed Gram determinant equals the squared covolume in the positive-definite case. For either nondegenerate signature the metric volume of the basis cell is $\sqrt{|\det A|}$. For example, $T(1,2,6)$ has determinant $-1$ and cell volume $1$: the minus sign records a negative metric direction, not an orientation of the cell. At determinant zero the form supplies no nonzero full-dimensional volume density.

<a id="readout-card-rotate-lock-or-grow"></a>

## Which Coxeter regime is this star in?

- **Question.** Is this star spherical (finite), affine, or Lorentzian? What does that imply for a state at fixed rank?
- **Step.** One rung adds a node at the tip of the long arm, $T(a,b,c)\to T(a,b,c+1)$. Applying $C$ moves the state on the same diagram.
- **Recorded quantity.** Use $\chi_C(1)=\det(I-C)$, not $\det C$. The upper and lower unitriangular halves $A=U+L$ in the reflection order give $\chi_C(x)=\det(xU+L)$, hence $\chi_C(1)=\det A$ ([derivation](#unity-reads-the-lattice-determinant)). Reversing the order reverses the polynomial without changing its value at one; [`cartan::Cartan`](../../../src/experimental/cartan.rs) computes it.
- **Regime, from the sign (three-armed stars only).** The sign is that of $1/p+1/q+1/s-1$ (Coxeter, 1934; Bourbaki, *Lie groups and Lie algebras*, Ch. VI). On $(1,2,c)$ it gives $1,0,-1$ for $c=4,5,6$.
  - **Positive: spherical (finite).** The form is positive definite and all Coxeter eigenvalues are roots of unity.
  - **Zero: affine.** The form has a one-dimensional radical. The double root at one permits linear growth along the fixed null root; the state need not stand still. On $T(1,2,5)$, put one at the hub and zero elsewhere: a [tip-first sweep](#what-happens-if-one-arm-never-sends-the-tip-back) changes the hub to two and its three neighbours to one.
  - **Negative: Lorentzian reflection action.** The form has signature $(n-1,1)$ and $C$ stretches a null direction by a Salem number, the only Coxeter root above one (A'Campo, 1976; McMullen, 2002). It stays below the root of $P_{a,b}$. Here “hyperbolic” describes the action, not word hyperbolicity of the group. For example, deleting the last node on the long arm of $T(2,2,3)$ leaves the affine $T(2,2,2)$ subgroup with translations containing $\mathbb Z^2$.

  Outside this family the sign need not classify the form: two disjoint copies of $E_{10}$ have determinant $(-1)^2=1$ and two negative directions.
- **Which radius.** The stretch is the spectral radius of $C$. The adjacency matrix reads the graph instead; its growing-star limit is $3/\sqrt{2}$, not the Coxeter limit $2$.
- **Representation type.** On dimension vectors the source-first bipartite tick acts as [inverse Auslander–Reiten translation](trees.md#which-modules-does-the-tick-move). The three cases give finite (Gabriel), tame and wild representation type, respectively.
- **Rung, from the integer (E-series only).** On the plastic ladder $(1,2,c)$ the rank is $n=c+4$ and the value is $5-c=9-n$. The full integer identifies the rank, and so the stretch by lookup (`StarLadder::stretch`). The sign alone ties ranks ten and eleven.
- **What it confuses.** The three affine stars $T(2,2,2)$, $T(1,3,3)$ and $T(1,2,5)$ all read $0$. Off the E-series, nothing beyond the sign gives the growth rate. The value reads the rung, not the state on it.
- **Which sign.** Three signs stay distinct:
  - The determinant of a real invertible linear map tells whether it preserves orientation.
  - The determinant of a real nondegenerate symmetric Gram matrix has sign $(-1)^q$ for $q$ negative directions, unchanged by reorienting the basis. This is the sign read here; at degeneracy the Gram determinant vanishes.
  - The cubic's $L_{u,v}(1)=u+v$ gives the side of unity ([its readout](../pump/unified.md#read-the-rest-back-the-label-the-fold-forgets)).

  An integral form of determinant $\pm1$ is unimodular, as $E_8$ and $\mathrm{II}_{9,1}$ are; integral entries alone do not make it so.
- **Witness.** The [rotation-to-boost passage](../../atlas/harm.md#harmreflect--reflections-among-neighbors) draws the three regimes at ranks eight, nine and ten as one sandwich in the lattice's own frame. Tests: `pump_entry` filters `the_cartan_determinant_is_the_ladder_at_unity` and `up_or_down`, and `cargo test --locked --offline --features experimental --lib star`.

## Balance the dual pair: rotation, unity, Salem

The forward plastic law $F(x)=x^3-x-1$, rest $\rho$, and its reciprocal dual $R(x)=x^3+x^2-1$, rest $1/\rho$, combine with one delay into a palindromic polynomial:

$$x^{n-2}F(x)+R(x)=(x-1)\,E_n(x).$$

Here $E_n(x)=\det(xI-C)$ for a Coxeter element $C$ of the rank-$n$ diagram. This identity is classical: [Gross, Hironaka and McMullen, p. 2 (2008 manuscript)](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf) give these two cubics explicitly, citing McKee, Rowlinson and Smyth, *Pisot numbers from stars* (1999), Lemma 5. The finite diagrams also occur in the del Pezzo series (Manin, *Cubic Forms*): rank $n$ corresponds to surface degree $9-n$. The reading here is to use the two pump laws as forward and reciprocal **recurrence operators**, with the delay as the only dial.

- **$n=3$ to $8$: pure rotation.** Every root is a root of unity, and the map returns exactly after $h=6,5,8,12,18,30$ ticks. $E_8$ is the cyclotomic $\Phi_{30}$.
- **$n=7$ and $8$: a self-inverting tick.** $C^{h/2}=-I$ exactly, after 9 and 15 ticks, and for no $n$ from 3 to 6. The atlas draws the $n=8$ tick as [four plane rotors](../../atlas/harm.md#harmreflect--reflections-among-neighbors) that all reach odd half-turns at tick 15.
- **$n=9$: balance at unity.** $E_9$ has a double root at 1, so the state grows linearly, not exponentially.
- **$n\ge10$: one Salem pair.** Exactly two roots, $\lambda_n$ and $1/\lambda_n$, leave the unit circle; the rest turn on rotating planes. $E_{10}$ is Lehmer's polynomial, with $\lambda_{10}\approx1.176281$. From $n=10$ to $15$, $\lambda_n+1/\lambda_n$ lies in $(2.026,2.027)$, $(2.043,2.044)$, $(2.054,2.055)$, $(2.061,2.062)$, $(2.066,2.067)$ and $(2.070,2.071)$. Each stays below $\rho+1/\rho$; $\lambda_n$ rises toward $\rho$. No power of these maps is $\pm I$. A flip there must be supplied as a reciprocal involution $J$ with $JCJ=C^{-1}$.

The [Hermitian trace and pre-lift readout](observation.md#can-the-ninth-direction-be-a-hermitian-trace) distinguish linear drift from what the old pickups can observe.

**What is being permuted on the finite rungs?** Blow up the complex projective plane at $n$ points in general position, $3\le n\le8$. In the divisor basis $h,e_1,\ldots,e_n$ the intersection form is $\operatorname{diag}(1,-1,\ldots,-1)$ and the canonical class is $K=-3h+\sum e_i$. The classical exceptional curves are labelled by the classes $D$ with $D^2=D\cdot K=-1$ (Manin, *Cubic Forms*, on del Pezzo surfaces). The ladder acts on **classes**: reflection in a simple root $r$ of square $-2$ sends $D$ to $D+(D\cdot r)r$. Take $r=h-e_1-e_2-e_3$, then $e_i-e_{i+1}$ in increasing order. All fix $K$ and give the Coxeter lap on its orthogonal complement. This is not a claim that the lap acts by automorphisms of each surface.

| Rank | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|
| Surface degree | 6 | 5 | 4 | 3 | 2 | 1 |
| Exceptional classes | 6 | 10 | 16 | 27 | 56 | 240 |

The [integer enumeration](../../../examples/pump_entry/exceptional.rs) is exhaustive: for $D=ah+\sum b_i e_i$, the two equations give $\sum b_i=1-3a$ and $\sum b_i^2=a^2+1$. Hence $(1-3a)^2\le n(a^2+1)\le8(a^2+1)$, forcing $-1\le a\le7$. At rank eight the counts by plane degree $a=0,\ldots,6$ are $8,28,56,56,56,28,8$. At ranks six, seven and eight the orbit lengths are respectively $(3,12,12)$, $(2,18,18,18)$ and eight copies of $30$. Test: `pump_entry` filter `exceptional_classes`, which also covers the rank-nine counts below.

The cubic surface has 27 lines, as many as the [Hessian polyhedron](https://en.wikipedia.org/wiki/Hessian_polyhedron) has vertices. At rank eight $K^2=1$, so $D\mapsto D+K$ bijects the 240 classes with the square $-2$ roots of $K^\perp$, inverse $r\mapsto r-K$. It commutes with the tick, identifying labels, not incidence with the [Witting polytope's](lattice.md#one-third-turn-gives-four-complex-coordinates) complex faces.

At rank nine, $F=-K$ is null. With $u=e_1-e_2$, the classes $e_9+t u+t^2F$ have square $-1$, pair to $1$ with $F$, and have unbounded degree $3t^2$: use $u^2=-2$, $e_9\cdot F=1$ and $u\cdot F=u\cdot e_9=0$. The same enumeration finds $9,36,126,252$ classes at degrees $0,1,2,3$. These are lattice counts, **not** infinitely many irreducible sections on every rational elliptic surface. Blowing up the nine flex base points of the Hesse pencil gives a particular such surface; the nine degree-zero exceptional divisors are labelled by those points. The flexes and twelve lines form the Hesse configuration over $\mathbb Q(\sqrt{-3})$ ([Artebani–Dolgachev](https://ems.press/content/serial-article-files/44190)). Deleting one flex and its four incident lines leaves the Möbius–Kantor $8_3$ incidence configuration, not a choice of metric or of triangle phase.

The rank can grow without bound while its expanding multiplier approaches the fixed plastic root from below. [Computing an expanding rung's growth](growth.md) proves the finite-rank gap, the Newton descent from above (linear at the unity rung), and how long the two clocks stay within a chosen relative tolerance.

Which turns repeat **exactly**? For $n\ne9$ the cyclotomic factor is the lcm of $E_i$ for $3\le i\le8$ with $n\equiv i\bmod h_i$, $x+1$ for odd $n$, and $\Phi_3$ for $3\mid n$ (Gross–Hironaka–McMullen, Theorem 1.1). At a primitive $m$-th root $\zeta$, $m>1$, the blend gives $\Phi_m\mid E_n$ iff $\zeta^{n-2}=-R(\zeta)/F(\zeta)$. The listed periods divide 360; the factor repeats, not the whole law. `periodic_cyclotomic_factors_match_exact_division` checks all eight tests by monic division for $10\le n\le400$.

$\Phi_3$ and $\Phi_5=E_4$ both divide $E_n$ iff $n=9+15k$ ($3\mid n$, $n\equiv4\bmod5$), with Cartan determinant $-15k$; $E_9=\Phi_1^2\Phi_2\Phi_3\Phi_5$ covers $k=0$. [Two binary residues](../plastic/two-and-three.md#the-rung-law-on-the-two-binary-seven-clocks) exclude order $7\cdot2^k$ on every rung.

**Real-rootedness certificate, ranks 10–15.** Remove $x+1$ for odd $n$, leaving $x^mT(x+1/x)$ of degree $2m$. Deflating $0,\pm1$ where present and counting sign changes on a grid of thousandths gives $m$ simple real roots of $T$, one above 2. Replay: `cargo test --locked --offline --features experimental --example pump_entry salem`.

#### Can the fifth-root sector earn a separate clock?

At rank nine put $G=1+x+x^2+x^3+x^4$ and
$A=(x^2-1)(x^3-1)$. The forward and reciprocal plastic laws give
$E_9=AG$. On the $G$ sector let $Z=C^2+C^3$. Then $Z^2+Z=I$
and $A(C)=2I-Z$ there. Since $(2I-Z)(3I+Z)=5I$, the integer
operator $K=A(C)(3I+C^2+C^3)$ is five times the projector onto
the fifth-root sector; its complement is $5I-K$. Both commute with
the parent step. Their signed sum recovers the state. A plain integer
coefficient need not project to an integer. Carry a denominator of five
or carry the scaled integer amplitudes; do not round either part.
Rank ten and rank twelve lack this factor, so this projector is not a
way to extract a fifth-root clock there.

**Measured.** `cargo run --locked --offline --release --features experimental --example pump_entry -- --golden-clock` replays a scalar port on this sector against a whole-companion baseline. On that narrow fixture (90 ticks, phase seeds taken from the powers of $x$) all arms tie on forecasts; splitting off the phase child saves parent updates but adds readouts. It is not a speed claim.

The same cubic and delay also encode the [opposite-sign reflection sweep](../../research/phase/salem/ladders.md#which-end-flips-the-sign): a double edge at the far end changes the return term and approaches plastic from above instead of below.

### Can one pump charge hold the same stretch across ranks?

Yes, by changing two edges at the hub, not by changing the Newton tick. On $T(1,2,n-4)$, $n\ge5$, weight the first edge of the one-node arm by $\sqrt{2-q}$ and the first edge of the two-node arm by $\sqrt q$. Keep the other edges at weight one. For $0\le q\le2$ let $A_q$ be this weighted adjacency matrix, and use the real Gram matrix $2I-A_q$ for the simple reflections. At $q=1$ this is the ordinary ladder; at either endpoint one short arm disconnects. Fractional weights describe a real reflection product, not necessarily an integral lattice or a Coxeter group with the original edge orders.

For [drive](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q$, write $F_q=L_{0,-q}$ and $R_q=L_{q,0}$. The two-color reflection product has law

$$(x-1)E_{n,q}(x)=x^{n-2}F_q(x)+R_q(x).$$

To see why the weights give precisely this charge, put $x=z^2$ and $\mu=z+z^{-1}$. The two-color product has polynomial $z^n\det(\mu I-A_q)$: each adjacency pair $\pm\sigma$ contributes $x^2+(2-\sigma^2)x+1$, and each zero contributes $x+1$. With $m=n-4$, let $P_k(\mu)$ be the adjacency polynomial of the path on $k$ nodes, $P_0=1$. The weighted hub determinant is a sum of the unmatched hub term and one term per hub edge. Its $q$ derivative is $(P_2-P_1^2)P_m=-P_m$: matching the short leaf leaves the two-node arm intact, while matching the other short edge leaves two separate leaves. Since $z^mP_m(z+z^{-1})=1+x+\cdots+x^m$, both sides give $\partial_q E_{n,q}=-x^2(1+x+\cdots+x^m)$. At $q=1$ they are the same ordinary Coxeter law, so this proves the identity for all the stated weights.

The exact threshold is $E_{n,q}(1)=6-q(n-3)$. Deleting the hub leaves paths, all with top adjacency eigenvalue below $2$, so interlacing leaves at most one eigenvalue at or above $2$. Bipartiteness pairs it with its negative. A positive threshold puts all multipliers on the unit circle (not necessarily roots of unity); a zero threshold gives the single parabolic block at $1$; a negative threshold gives exactly one expanding/contracting pair. At the threshold the two-color block for $\sigma=2$ is $\begin{pmatrix}3&-2\\2&-1\end{pmatrix}$: its difference from the identity is nonzero and squares to zero.

**Two different rank moves.** At fixed $q$, removing the long tip recovers the old Gram matrix as a principal block, and $E_{n+1,q}=xE_{n,q}-R_q$. To keep a prescribed multiplier $u>1$ instead, solve the blend for the edge charge:

$$Q(u)=u^2-u^{-1},\qquad q_n(u)=Q(u)\frac{1+u^{2-n}}{1-u^{3-n}}.$$

This holds both $u$ and $u^{-1}$ and tends downward to $Q(u)$ as rank grows. $Q(u)$ is the hold charge for the forward cubic at $u$, not the charge required at finite rank. An up or down step is available exactly when its destination charge is at most $2$. For $u>1$, this requires $u<\phi$ and $u^{n-3}\ge (2+Q(u)/u)/(2-Q(u))$. For example, $u=6/5$ fits ranks seven and eight but cannot step down to six. At $u=1$ the limiting formula is $q_n(1)=6/(n-3)$, which first fits at rank six. Retuning changes the old hub weights; it is not principal-block inclusion.

**What can make the round trip?** Keep the two-dimensional adjacency mode for $\sigma=\sqrt u+1/\sqrt u$, including $\sigma=2$ at unity. Normalize its two color profiles so the hub profile reads one and the adjacency exchanges the profiles with factor $\sigma$. The hub is nonzero: deleting it leaves paths with all adjacency eigenvalues strictly below $2$. If $a,b$ are the hub and opposite color amplitudes, reflecting the opposite color first gives $b'=\sigma a-b$ and $a'=\sigma b'-a$. The two successive hub readings are $(h_0,h_1)=(a,(\sigma^2-1)a-\sigma b)$, a chart with determinant $-\sigma$. In these coordinates the lap is

$$(h_0,h_1)\longmapsto(h_1,(\sigma^2-2)h_1-h_0).$$

Carry the same two readings to a rank retuned to the same $\sigma$, and reconstruct the two amplitudes there. The move is reversible and commutes with the lap on this plane. For $u>1$ its two multipliers are $u,u^{-1}$, since $\sigma^2-2=u+u^{-1}$. At unity the eigenlines merge, but the reading chart still works: the difference $h_1-h_0$ is the drift per lap. Ranks seven and eight, retuned to charges $3/2$ and $6/5$, carry the nonconstant tape $60,300,540,\ldots$ through a rank change. A fixed state with first reading $60$ instead gives $60,60,\ldots$; the first reading alone cannot distinguish them.

This chart does not recover the rest of the state. An injective intertwiner on the **whole** old state is impossible: characteristic divisibility would force the quotient $x+1$ (monic with constant one), giving next-to-leading coefficient $2$, but it is $1$ at every rank and charge.

**When do two zero readings certify a quiet sum?** Retune three ranks to the same pair $u,u^{-1}$ on the same lap clock and prepare each inside its two-mode plane. Any fixed signed sum $s$ of their hub readings then satisfies $s_{t+2}=(u+u^{-1})s_{t+1}-s_t$. Two successive zeros force all later sums to vanish by induction, not because the individual states vanish. For $u=6/5$, use $q_7(u),q_8(u),q_9(u)$ and give the growing and contracting components amplitudes $(1,2),(3,-1),(4,1)$ respectively. The first two hubs add to the third at every lap. A change three edges from the last hub can preserve the first two readings but spoil the third: two zeros do **not** verify preparation, calibration, or clock alignment.

One can also leave a finite native rung at $q=1$ and retune two higher ranks to its Salem multiplier. Alternatively target plastic $\rho$: $Q(\rho)=1$ and $\rho^3<2+1/\rho<\rho^4$, so rank seven is the first admissible rank. At golden $\phi$, $Q(\phi)=2$ and every finite retuning costs strictly more than two. This cancels a declared **readout**, not three native spectra merely approaching a limit.

Exact replay: `cargo test --locked --offline --features experimental --example pump_entry weighted_rank` compares reflection coefficients at both disconnected endpoints and at interior weights, checks the fixed-charge and retuned moves, and replays the two-color unity shear on both ranks.

#### Fixed charge or a charge shrinking with rank?

**Proved.** At fixed $0<q\le2$, with $r>1$ the root of $F_q$, the expanding multiplier is unique once $q(n-3)>6$ and lies below $r$:
$$r-\lambda_n\sim\frac{q\,r(r+1)}{(3r^2-q)r^{n-2}}.$$
At $q=2$, $F_2=(x+1)(x^2-x-1)$, so the limit is golden. At equal long-arm length $c$, the weighted rung has law $(x+1)H_c$ and the ordinary star $T(2,2,c)$ has law $(x^2+x+1)H_c$, where $(x-1)H_c=x^{c+2}G-x^2G(1/x)$ and $G=x^2-x-1$. Only the reduced laws agree. With a shrinking charge $q=\kappa/m$, $m=n-3$, write $x=e^t$ in the exact charge formula
$$q=2\sinh(3t/2)\frac{\cosh((m+1)t/2)}{\sinh(mt/2)}.$$
For $\kappa>6$, $m\log\lambda_n\to s$ with $\kappa=3s\coth(s/2)$. For $0<\kappa<6$ the top adjacency mode is the unit pair $e^{\pm i\theta_m/m}$, $\theta_m\to\theta$, with $\kappa=3\theta\cot(\theta/2)$ and $0<\theta<\pi$. At $\kappa=6$ the unity block is the shear above. Both limiting functions are monotone on their stated branches, so each bracket isolates one root, and interlacing makes it the top adjacency mode.

#### What moves smoothly through a fractional rank?

**Proved.** Let $m=n-3\ge2$ be real in the same equation at fixed $q$. The charge rises strictly from $6/m$ on the real branch and falls strictly from $6/m$ to zero on the phase branch $0<\theta<\pi/(m+1)$. So one reciprocal trace $\tau$, either $2\cosh t$ or $2\cos\theta$, is defined at every real $m$. At unity $q=6/m+(m^2+3m+6)t^2/(2m)+O(t^4)$, so $\tau$ is analytic across $m_*=6/q$:
$$\tau-2\sim\frac{12(m-m_*)}{m_*(m_*^2+3m_*+6)}.$$
This interpolates one spectral pair, not a fractional-dimensional state. Replay: `cargo test --locked --offline --features experimental --example pump_entry weighted_rank_fractional_trace`.

**Reading the delay back.** On $1<x<r$ the equation $x^sF_q(x)+R_q(x)=0$ has exactly one real delay, $s=\log(-R_q/F_q)/\log x$, increasing from $1+6/q$ to infinity. Refuse a reading interval that reaches $x=1$, where every delay fits, or $x=r$, where none is finite. Near $r$ successive integer delays are exponentially close, so one interval may admit several. A non-integral $s$ gives no polynomial law. Replay: `cargo test --locked --offline --features experimental --example pump_entry fractional_delay`.

**One leaf weight.** For the leaf rule $b=-a+gx$, $0\le g\le1$, with interval bounds $A,B,X$ and $[L,U]=A+B$, the feasible weights are $[0,1]$ cut by $gX_{\rm lo}\le U$ and $gX_{\rm hi}\ge L$. `cargo run --locked --offline --features experimental --example pump_entry -- --leaf-weight 0 1 2 2 -2 4` returns the exact $[1/2,1]$. It is a local calibration, not a fractional rank.

The blend weights $[x^{n-2}:1]$ select the forward law outside the unit circle and its reversal inside. This limit is not uniform at unity: $x=e^{s/(n-2)}$ gives $[e^s:1]$ exactly. These are weights of laws, not coordinates transporting states between ranks.

**Three near-plastic rungs are not quiet together.** Prepare the growing line on three adjacent fixed-charge rungs, with hub reads one at tick zero, and divide the reading at tick $t$ by $r^t$. At fixed $t$ the $(1,-2,1)$ sum tends to zero. At $t=\lfloor\tau/h_n\rfloor$, $h_n=(r-\lambda_n)/r$, it tends to $e^{-\tau}-2e^{-\tau/r}+e^{-\tau/r^2}$, whose slope at zero is $-(1-1/r)^2\ne0$. By Vandermonde no nonzero fixed gains keep the read quiet on that scale ([native replay](../../../examples/pump_entry/salem/weights.rs)). Rungs retuned to exactly one multiplier are not covered.

### Does adding a dimension increase the stretch per reflection?

Not indefinitely. A rank-$n$ Coxeter lap uses $n$ simple reflections. If its expanding eigenline grows by $\lambda_n$ per lap, the equivalent compounded factor per letter is $g_n=\lambda_n^{1/n}$. The two clocks give different limits: $\lambda_n\to\rho$, but $1<g_n<\rho^{1/n}\to1$. This is a normalization of the **product**; each individual reflection has spectral radius one. It is neither a timing measurement nor the growth rate of the group.

**The unique maximum for $n\ge10$ occurs at rank 12**, with $\lambda_{12}\approx1.261231$ and $g_{12}\approx1.019529$. One rational threshold $h=105/103$ certifies the comparison. Each interval below contains the only root of $E_n$ above one: direct integer evaluation gives a negative sign at its left end and a positive sign at its right end.

| $n$ | Isolating interval for $\lambda_n$ | Comparison |
|---|---|---|
| 10 | $(7/6,6/5)$ | $6/5<h^{10}$ |
| 11 | $(11/9,37/30)$ | $37/30<h^{11}$ |
| 12 | $(63/50,19/15)$ | $h^{12}<63/50$ |
| 13 | $(32/25,41/32)$ | $41/32<h^{13}$ |
| 14 | $(9/7,13/10)$ | $13/10<h^{14}$ |

For the entire tail $n\ge15$, $\lambda_n<\rho<4/3<h^{15}\le h^n$: the plastic cubic is increasing above one and positive at $4/3$, and $4\cdot103^{15}<3\cdot105^{15}$. Thus only $g_{12}$ exceeds $h$. [`rank_twelve_maximizes_stretch_per_reflection`](../../../examples/pump_entry/salem/weights.rs) checks the signs and cross-products without floating-point roots. As a rank-only control, the $A_n$ path has Coxeter law $(x^{n+1}-1)/(x-1)$, so both factors stay exactly one at arbitrarily large rank. Expansion here depends on how the added node joins the lattice.

### Unity reads the lattice determinant

Both ends of the blend take value $\mp1$ at unity: $F(1)=-1$ and $R(1)=1$. So $x-1$ divides $x^{n-2}F+R$, and differentiating $(x-1)E_n=x^{n-2}F+R$ at $x=1$ gives

$$E_n(1)=(n-2)F(1)+F'(1)+R'(1)=-(n-2)+2+5=9-n.$$

At $x=-1$ both laws take $-1$, so $-2E_n(-1)=(-1)^{n-1}-1$ and

$$E_n(-1)=\frac{1+(-1)^n}{2}.$$

Thus $x+1$ divides $E_n$ exactly when $n$ is odd, the $\Phi_2$ clause of Gross–Hironaka–McMullen, Theorem 1.1.

The value at unity is the determinant of the Cartan matrix $A$. Order the simple roots so that $C=s_0s_1\cdots s_{n-1}$ and let $U$ be the upper triangle of $A$ with ones on the diagonal, so that $A=U+U^{\mathsf T}$. On simple-root coordinates $UC=-U^{\mathsf T}$ (Howlett, *Coxeter groups and M-matrices*, Bull. London Math. Soc. 14, 1982). Hence $I-C=U^{-1}A$, and since $\det U=1$,

$$E_n(1)=\det(I-C)=\det A=9-n.$$

For $n=3,\dots,7$ this gives the classical determinants $6,5,4,3,2$ of $A_2\times A_1$, $A_4$, $D_5$, $E_6$ and $E_7$. Then come $1$, $0$ and $-1$: the even unimodular definite $E_8$ lattice, the degenerate affine $\tilde E_8$, and the even unimodular Lorentzian lattice at rank ten. The section below reads the signature from those signs. The pivots of $A$ along the chain are $(k+2)/(k+1)$, followed by $(9-n)/n$ at the branch node. In a frame where every pivot becomes a basis vector, that last vector has square $+1$, $0$ or $-1$; the [rank-eight to rank-ten passage](../../atlas/harm.md#harmreflect--reflections-among-neighbors) builds that frame.

The opposite-sign recipe $x^nF-R$ takes $F(1)-R(1)=-2$ at unity for every $n$, so it has no root at $1$. At $-1$ it takes $1-(-1)^n$, so $x+1$ divides it exactly when $n$ is even. These two values alone do not identify a Cartan matrix. For positive delay $n$ the [weighted reflection sweep](../../research/phase/salem/ladders.md#which-end-flips-the-sign) realizes this law at rank $n+3$, not rank $n$.

[`the_cartan_determinant_is_the_ladder_at_unity`](../../../examples/pump_entry/salem.rs) checks these identities and both signs at ranks 3–16.

### Does the plastic delay generate the whole reflection group?

At rank four the delay identity gives $(x-1)E_4=x^2(x^3-x-1)+(x^3+x^2-1)=x^5-1$. The same law appears on the $A_4$ lattice of five integer coordinates with sum zero: cyclically shift the labels by $C=(0\,1\,2\,3\,4)$. The full permutation matrix has characteristic polynomial $x^5-1$; the quotient by the sum-zero lattice is the sum coordinate, fixed by $C$. Thus the lattice action has characteristic polynomial $\Phi_5=1+x+x^2+x^3+x^4$.

Now keep that very same tick and vary which other moves are allowed. Its powers give **5** rotations. Also allowing the pentagon mirror $i\mapsto-i\bmod5$ gives **10** actions; that mirror fixes one vertex, so it is not a nonidentity rotation. Allowing the four adjacent swaps gives **120** actions, all of $S_5=W(A_4)$. The single swap $(0\,1)$ is not a pentagon symmetry: it sends the edge $\{1,2\}$ to the nonedge $\{0,2\}$. Those adjacent swaps are reflections in the roots $e_i-e_{i+1}$ of the $A_4$ chain; their ordered product is $C$. These are not three identifications of the rung. The delay specifies a recurrence, and iterating its marked tick generates just the cyclic subgroup. The other moves require extra generators. Exact permutation check: [`one_five_cycle_does_not_determine_its_group`](../../../examples/pump_entry/salem/spectrum.rs).

### Why three regimes: the lattice the blend keeps

Let $A$ be the Cartan matrix of a chain of $n-1$ nodes and one extra node. For $4\le n\le15$ the extra node joins the third node of the chain, giving $T_{2,3,n-3}$. For $n=3$ it stands alone, giving $A_2\times A_1$. Let $C=s_1\cdots s_n$ be the product of the simple reflections on the root lattice. The test `the_blend_is_the_weyl_coxeter_element_on_a_lattice_whose_signature_decides` finds a simple root $v$ for each $4\le n\le15$, and uses the sum of the three simple roots at $n=3$. In each case $v,Cv,\dots,C^{n-1}v$ has determinant $\pm1$. In this integer basis $C$ acts as multiplication by $x$ modulo $E_n$: the blend and the Coxeter element are conjugate over the integers, not only over the rationals.

**One tick is not a group generator for the whole diagram.** At $E_8$, powers of $C$ give just 30 transformations. To recover the Weyl group, keep the marked simple roots $\alpha_i$ of norm squared two: their separate reflections $s_i(v)=v-\langle v,\alpha_i\rangle\alpha_i$ generate it. Their product is the tick. Neither the characteristic polynomial nor an unmarked invariant form supplies that list of generators. The unimodular orbit and lag-form calculations below are the repo's finite-range witnesses.

$C$ keeps the Cartan form, so the blend keeps an integral form on $\mathbb Z[x]/(E_n)$:

$$\langle x^i,x^j\rangle=c_{|i-j|},\qquad c_k=(v,C^kv).$$

The form depends only on the lag and is even, with $c_0=2$ for a root. Its determinant is $\det A=E_n(1)=9-n$. The leading minors of $A$ along the chain are $2,3,\dots,n$, so the sign of $9-n$ fixes the signature:

- **$n\le8$: positive definite.** An isometry of a definite lattice has finite order, so the blend is pure rotation. At $n=8$ the form is even and unimodular: the lattice is $E_8$ itself.
- **$n=9$: semidefinite with a one-dimensional radical.** This is the affine $\tilde E_8$. The signature permits drift; the double root at $1$ in the companion's minimal polynomial gives the linear growth.
- **$n\ge10$: signature $(n-1,1)$.** A Lorentzian isometry has at most one eigenvalue pair off the unit circle, which here is the one Salem pair. At $n=10$ the form is even and unimodular: the lattice $\mathrm{II}_{9,1}$. Being unimodular, that block splits off every later rung: $E_n\cong\mathrm{II}_{9,1}\oplus A_{n-10}$. The eleventh node minus its integral shadow in the first ten is a root orthogonal to them, and the remaining tail nodes continue its chain. So $9-n=-\det A_{n-10}$; rank 24 reads $-15$ from $A_{14}$. The split is of the form, not of the tick: $E_{24}=\Phi_3\Phi_5S$ with $S$ of Salem degree 18, so the tick's $15=\Phi_3(1)\Phi_5(1)$, while $A_{14}$'s own $\Phi_{15}$ is absent. Test: `pump_entry` filter `every_salem_rung_splits_off`.

The same $9-n$ is unity's sign on the compact chart below. Plastic alone keeps no nonzero quadratic form ([rulers](../recurrences/rulers.md#which-clock-steps-are-versors)); its blend with its reciprocal keeps this one. This is the coefficient side, not the Newton tick.

The lattice at rank ten also has a [route to Leech through a marked null line](lattice.md). The lattice extends by classification; the marked tick does not extend by that argument.

The period-30 rung has a [golden fold](../golden/fold.md): its two conjugate factors separate four modes each. The fold sheet derives the two 600-cell shells, compares norms on other rungs, and shows what phase measurements keep or lose.

### Where is the first hyperbolic cusp?

At rank ten use the **marked** reflections of \(T_{2,3,7}\), not
just the powers of the Coxeter tick. Its ten normals span a space of
signature \((9,1)\). Number the chain \(0,\ldots,8\) and attach
the branch \(9\) at node \(2\). Deleting each node in that order gives
the nine-normal Cartan determinants

$$4,\quad18,\quad42,\quad30,\quad20,\quad12,\quad6,\quad2,\quad0,\quad10.$$

In each deletion the first eight leading minors are positive. Hence
nine deletions are positive definite and the remaining one has eight
positive directions and a one-dimensional radical. It leaves
\(T_{2,3,6}=\widetilde E_8\) by deleting the long tip, node \(8\).
The full diagram is quasi-Lannér: it is indefinite, and every proper
diagram is finite or affine. The simplex criterion and ideal-vertex
correspondence in [Felikson and Tumarkin, §2.1](https://arxiv.org/html/math/0604248v3#S2)
(following Vinberg) give a finite-volume chamber in \(\mathbb H^9\).
An ideal vertex of this simplex is incident with nine facets whose
Gram matrix is parabolic of **matrix rank eight**. There is just one,
so the quotient by the full reflection group has one cusp.

The integer witness names the ideal ray, not only its signature:

$$\delta=(2,4,6,5,4,3,2,1,0,3)^\mathsf T,\qquad A\delta=-e_8.$$

Thus \(\delta\) is null and lies on the nine retained facets; the long-tip
inequality is strict there. On the horosphere \((x,\delta)=-1\), the
finite \(E_8\) roots (omit \(7\) and \(8\)) act linearly. The remaining
affine root is \(\alpha_7=\delta-\theta\), where \(\theta\) is the highest
\(E_8\) root. Its affine reflection is the linear reflection in \(\theta\)
followed by translation by \(-\theta\). Multiplying by the linear
reflection and conjugating by the finite Weyl group produces translations
by the \(E_8\) roots, which generate the root lattice. No other translations
are needed: every generator has translation part in \(E_8\).
The translation lattice has Gram determinant one in this normalization.
The unit-covolume \(E_8\) torus is the cross-section **of the translation
cover**; the full reflection quotient has the finite Weyl group quotient
of that torus as its cross-section. Moving the horosphere rescales the
metric, not the lattice type.

At rank nine, \(\delta\) is instead the radical of the **entire** form,
and the double root at unity governs the marked tick's shear. At rank
ten it pairs nontrivially with the new tip; its ray marks a vertex of
the reflection chamber at infinity.

**The cusp is a one-point compactification.** The ideal boundary of
\(\mathbb H^9\) is the sphere \(S^8\). Put the cusp at infinity in the
upper half-space model: the boundary becomes \(\mathbb R^8\cup\{\delta\}\),
and each horosphere about the cusp is a flat \(\mathbb R^8\) on which the
\(E_8\) translations act. So the one extra direction of rank nine, the
radical \(\delta\), becomes at rank ten the single point that compactifies
flat \(E_8\) space. The
[golden tone](../golden/fold.md) does not turn it. Let \(C_8\) be the
product of the marked reflections in nodes \(0,\ldots,6,9\). Each of their
roots is orthogonal to \(\delta\), since \(A\delta=-e_8\), so
\(C_8\delta=\delta\). The ten-beat tone \(L=C_8^3+C_8^{-3}\) satisfies
\(L^2=L+I\) on the \(E_8\) face, with eigenvalues \(\phi\) and \(-1/\phi\).
On the cusp ray it reads \(L\delta=2\delta\), the unity value of the
parabolic wall. Run `cargo test --locked --offline --features experimental --example pump_entry the_golden_tone_reads_unity_on_the_rank_ten_cusp`
for the exact integer check.

**From rank nine the same point closes up the roots.** The limit points
of an infinite Coxeter group's height-normalized positive roots lie on
the isotropic cone of its form
([Hohlweg, Labbé and Ripoll](https://arxiv.org/abs/1112.5415)). At rank
nine the form is positive semidefinite with radical \(\delta\), and it is
positive definite on the \(E_8\) sheet, so that cone is the line through
\(\delta\). Every positive real root is \(\alpha+k\delta\) with \(\alpha\)
one of the 240 roots of \(E_8\). Since \(\delta\) has height 30, the
normalized roots tend to \(\delta/30\), within \(1/k\) in every coordinate,
and that is their only limit point. The discrete set of root directions
together with \(\delta/30\) is therefore a one-point compactification, and
the point it adds is the [cusp](#where-is-the-first-hyperbolic-cusp) that
rank ten reads at infinity. Rank eight has 240 roots and no limit point.
Rank ten has at least two: the normalized roots \(C^k\alpha\) and
\(C^{-k}\alpha\) approach the null eigenvectors of Lehmer's number and of
its reciprocal, which are distinct. Run `cargo test --locked --offline --features experimental --example pump_entry -- the_unity_rung_isotropic the_unity_rung_roots_close the_first_salem_rung_roots`
for the radical and the definite sheet, every root up to height 329 with
its exact distance bound, and the two rank-ten directions.

Run `cargo test --locked --offline --features experimental --example pump_entry rank_ten_has_one_ideal_vertex`
to enumerate the ten principal subdiagrams, check the ideal ray and read
the determinant of the integral \(E_8\) link.

### When do two lattice spheres touch?

At squared gap eight two translated tip mirrors share exactly one
boundary point. Its null line is fixed even while other points move.

Use the [integral split](growth.md#what-do-the-first-shear-and-boost-move)
with \(m=\delta+\alpha_8\), so \(m^2=\delta^2=0\), \((m,\delta)=-1\).
The finite boundary point \(x\) lifts to \(Z(x)=m+x+|x|^2\delta/2\);
\(\delta\) marks infinity. For \(c\in E_8\), translate the new tip
\(m-\delta\) by \(c\): \(m\) goes to \(Z(c)\) and \(\delta\) stays
fixed. The resulting root \(r_c=Z(c)-\delta\) has square two.
The reflection \(X\mapsto X-(X,r_c)r_c\) exchanges \(\delta,Z(c)\).
Since \((Z(x),r_c)=1-|x-c|^2/2\), dividing the reflected lift by its
new \(m\) coefficient gives

\[
 I_c(x)=c+\frac{2(x-c)}{|x-c|^2}.
\]

Thus a **site** gives a sphere of radius \(\sqrt2\) in this chart;
a **pair** gives a motion. Put \(D=|c-d|^2\) and \(p=(c+d)/2\).
The mirrors pair to \(2-D/2\), so at \(D=8\) the mirror plane has radical
\(\mathbb R(r_c+r_d)=\mathbb R Z(p)\), since \(r_c+r_d=2Z(p)\).
Only that line is null, not the whole plane. Its primitive generator is
\(Z(p)\) for \(p\in E_8\), otherwise \(2Z(p)\): the \(m\) coefficient
rules out any other divisor. The [two-mirror clock](points.md#when-do-the-mirrors-return-a-point)
distinguishes a translation at contact from a finite rotation or a boost.

### When does a fractional projection still fit the full lattice?

**Proved.** Compare the marked tails $A_{k-1}\subset A_k$ beside the common $\mathrm{II}_{9,1}$ block. An integer state $v=(u,-s)$ of coordinate sum zero splits as $v=(p,0)+\tfrac sk h$, $h=(1,\ldots,1,-k)$, with $v^2=p^2+\tfrac{k+1}{k}s^2$. The projection $p$ lies in $A_{k-1}^*$ in the class $s[\omega]$, where $\omega=e_1-\mathbf 1/k$ has order $k$. A pair $(p,s)$ recombines to an integer state exactly when $p-s\omega\in A_{k-1}$. So $A_{k-1}\oplus\mathbb Zh$ has index $k$ in $A_k$: unless $k\mid s$, neither part is integral alone, and their fractions cancel in the sum. At $11\to12$ one tip reflection carries the old tail root $\alpha$ to $\alpha+\beta$ through the half projection $\alpha/2$ and the normal $h/2$, whose squares $1/2+3/2$ keep $2$. Counting the integer states of $A_2$ by $q^{v^2/2}$ splits the triangular theta series by parity, $\theta_3(q)\theta_3(q^3)+\theta_2(q)\theta_2(q^3)$ (cited: [Borwein, Borwein and Garvan, Lemma 2.1(i)(a)](https://qseries.org/fgarvan/papers/cubic.pdf)). The parity test comes from the index two of the orthogonal sublattice, not the order three of $A_2^*/A_2$. Replay: `cargo test --locked --offline --features experimental --example pump_entry salem::tail_gluing`. The [shell counts from prime factors](../../research/recursive/gamma-and-places.md#one-triangular-lattice-seen-at-every-prime) give the prime-by-prime reading.

### Can two stretches make a three-lap return?

**Proved, on a chosen switching clock, not the ladder's native sweep.** A [single real boost plane](../frames.md#can-a-closed-ring-converge-without-settling) cannot turn by a third; one added positive direction can. On $E_8\oplus U$ pick a root $r$. With the two null vectors of $U$ it gives the form $-2\det S$ on symmetric $S=\left(\begin{smallmatrix}x&y\\y&z\end{smallmatrix}\right)$, kept by $S\mapsto gSg^{\mathsf T}$ when $\det g=1$. The stretches $A=\left(\begin{smallmatrix}2&1\\1&1\end{smallmatrix}\right)$ and $B=\left(\begin{smallmatrix}2&-9\\-1&5\end{smallmatrix}\right)$, $B$ first, give $AB$ of trace $-1$, so $(AB)^3=I$. From $S=I$ the $x$ tap reads $1,178,185,1$, and the whole state returns. The control $B\to A^2$ has the same eigenvalues and stretches along the same axes, and does not return. The move is integral on the whole lattice, even for roots pairing oddly with $r$.

In the $(x,y,z)$ chart the lap fixes $w=(26,7,2)$ and turns its perpendicular $A_2$ plane by the [rank-twelve three-beat update](#which-higher-rank-can-carry-the-rank-eight-clock-unchanged). Line plus plane has index three, so a reader of the plane that commutes with the lap needs gain three, against four on the native rank-twelve carrier. Modulo 3 the lap minus identity is one nilpotent chain of length three; modulo 2 the native $E_{12}$ carries $\Phi_3^2$. Replay: `cargo test --locked --offline --features experimental --example frame_rulers switching_boosts`.

#### Can a three-beat packet reach the next center instead?

**Proved.** Identify the clean packets of the switched and native rank-twelve clocks with $O=\mathbb Z[\omega]$. A relay commuting with both ticks kills the source complement and multiplies the packet by one element of $\mathbb Q(\omega)$. The integral multipliers are exactly $\pi O$ from switched to native, $\pi=1-\omega$, and $4O$ back, so the least two-hop index is $|N(4\pi)|=48$; ordinary integer gains need a product divisible by 12. On a switched–native–switched chain each write is a reversible addition. Relabelling local clock zeroes multiplies the gains by units that cancel around a loop. Replay: `cargo test --locked --offline --features experimental --example pump_entry three_beat_packet`.

### The unity rung steps; the first Salem rung trades with a boost plane

The [marked clock formulas and rank-nine exchange replay](growth.md#what-do-the-first-shear-and-boost-move) give the exact affine displacement, the five-beat read, and the rank-ten lattice decomposition. The spectral readings below use those same clocks.

At ten **no fixed positive stride** makes a nonzero proper rational linear subspace invariant. Let \(\lambda\) be the expanding root of the irreducible degree-ten Lehmer polynomial. Its ten conjugates have distinct \(k\)-th powers for every \(k>0\): if two powers agreed, a Galois automorphism of the splitting field could send the first root to \(\lambda\). The other would go to a different root of the same modulus as \(\lambda\), but only \(\lambda\) lies outside the unit circle. Thus \(\lambda^k\) still has degree ten, and the characteristic polynomial of \(C^k\) is irreducible. An invariant rational sheet would factor that polynomial. A **single trajectory crossing** a marked sheet is not the whole sheet returning; neither an external switching rule nor a real invariant plane contradicts the result. The [`pump_entry` stride witness](../../../examples/pump_entry/salem/lattice.rs) checks ten independent samples of one native root at strides 1, 2, 3 and 30; the all-strides conclusion comes from the conjugate argument.

Over the reals, eigenspaces for different eigenvalue pairs are orthogonal under the form. The spectral projectors of $S=C+C^{-1}$ at the five roots of the trace quintic therefore split each state into four rotating planes and the Salem plane, each with its own conserved energy. Write the Salem component as $U+D$ with $CU=\lambda U$, $CD=D/\lambda$ and $\lambda\approx1.17628$. Both are null, so the plane's energy is $2(U,D)$, written $2\,u\cdot d$. Its sign is a conserved up/down label: up and down here mean the growing and shrinking null directions, not the dimension reading $E_N(1)=9-N$. The clock $\ln|u/d|$ advances by exactly $2\ln\lambda\approx0.3249$ per tick.

**One reading cannot give both.** The sign of $(U,D)$ is constant and does not date the signal. The log-ratio uses a fixed normalization of the two null axes, is defined only if both components are nonzero, and does not give the sign. The real zero-product set is the union of the two subspaces $U=0$ and $D=0$, **with arbitrary rotating components**. A rotating-only state has both null components zero and can keep moving. No nonzero rational state lies in either subspace: its rational orbit span is the whole space by irreducibility, whereas either vanishing projection would annihilate its entire orbit.

**Measured.** On 20 seeded integer starts over 200 ticks, `the_first_salem_rung_keeps_an_up_down_label_and_its_planes_but_not_the_e8_block` checks each rotating energy against its initial value with absolute tolerance $b_k=1000\,\varepsilon\,|v_k|_\infty|v_0|_\infty$. It computes the Salem energy as the exact integer norm minus all four rotating energies and checks it within $4b_k$; directly multiplying projected growing and shrinking amplitudes is ill-conditioned late in the run. The log-ratio increment agrees with $2\ln\lambda$ within $10^{-12}$ on the **first step** of each start. The integral $E_8$-block energy is not kept: from $\alpha_0$ its values at ticks 0–12 are 2, then $4,4,4,4,6,10,10,\dots$. Its ratio at ticks 101 and 100 agrees with $\lambda^2$ within $10^{-6}$; the other block keeps the sum at 2.

**Higher rungs.** By [Gross–Hironaka–McMullen](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf), Corollary 1.4, $E_n$ with $n\ge10$ is irreducible exactly when $n\equiv2,10,16,20,22,26,28\pmod{30}$. On those rungs no invariant rational split exists. Every other rung carries a cyclotomic block that splits off. `periodic_cyclotomic_factors_match_exact_division` checks this residue rule against the exact divisions for $10\le n\le400$. No use for the label or the exchange is claimed here; that stays open.

**GA card · Euclidean, projective, conformal: the metric at $9-n=1,0,-1$.** The rungs keep three different metrics:
- **Rank eight.** The kept form is positive definite, $\mathbb R^{8,0}$. There the tick is [four plane rotors](../../atlas/harm.md#harmreflect--reflections-among-neighbors).
- **Rank nine.** The form is semidefinite with radical $\mathbb R\delta$: signature $(8,0,1)$, the metric of projective geometric algebra, with $\delta$ as its null $e_0$. Because $\delta$ is orthogonal to every vector and $\delta^2=0$, the translator $T=1+\tfrac12\delta w$ acts on vectors as $TvT^\sim=v+(v,w)\delta$. That is exactly $C^{30}$. The thirtieth tick is a translator by $w$, of squared norm 30, acting on vectors read as hyperplanes.
- **Rank ten.** The form is $E_8\oplus U$, where the plane $U$ is spanned by the null vectors $\delta$ and $\delta+\alpha_8$, which pair to $-1$. That is signature $(9,1)$, the conformal metric with $e_0\cdot e_\infty=-1$. Every isometry of $\mathbb R^{9,1}$ acts on the projectivized null cone, an 8-sphere, as a Möbius map. The Salem tick is a loxodromic one: it fixes the null lines $U$ and $D$ above and stretches by $\lambda$ between them. The tick moves $\delta$, and by irreducibility its boost plane is not the rational plane $U$.

These identify metrics over the reals. The integer lattice and the marked roots are extra structure.

### Which rungs turn, drift, or boost with a twist?

Use the Herglotz names for the **type of motion**, not as a claim that each discrete tick lies on a one-parameter flow. Below nine the form is definite: elliptic means a finite-order orthogonal tick. At nine the affine clock fixes a null line in $E_8\oplus U$ and is parabolic. Above nine there is one time direction. The two null eigenlines give a boost of rapidity $\log\lambda$; the orthogonal complement is positive definite. We call it a *pure hyperbolic* tick if that complement is fixed pointwise, and *loxodromic* if it also turns. Odd ranks include a reflection on a line.

| Rank | Type | Stretch $\lambda$ | Unit-circle angles (degrees) |
|---:|---|---:|---|
| 3 | elliptic | 1 | 120, 180 |
| 4 | elliptic | 1 | 72, 144 |
| 5 | elliptic | 1 | 45, 135, 180 |
| 6 | elliptic | 1 | 30, 120, 150 |
| 7 | elliptic | 1 | 20, 100, 140, 180 |
| 8 | elliptic | 1 | 12, 84, 132, 156 |
| 9 | parabolic | 1 | 0 (double), 72, 120, 144, 180 |
| 10 | loxodromic | 1.1762808 | 62.815, 106.998, 137.260, 160.614 |
| 11 | loxodromic | 1.2303914 | 55.593, 95.737, 129.674, 148.022, 180 |
| 12 | loxodromic | 1.2612310 | 49.778, 86.373, 120, 140.829, 163.904 |
| 13 | loxodromic | 1.2806382 | 45, 78.570, 110.299, 135, 151.885, 180 |
| 14 | loxodromic | 1.2934860 | 41.007, 72, 101.604, 127.972, 144, 166.288 |
| 15 | loxodromic | 1.3022688 | 37.623, 66.404, 94.012, 120, 138.528, 155.250, 180 |
| 16 | loxodromic | 1.3084090 | 34.719, 61.587, 87.399, 112.241, 133.092, 147.079, 168.075 |

Each angle strictly between 0 and 180 names one conjugate pair, without choosing the plane's orientation; 180 is a single sign flip. The table includes the cyclotomic turns as well as the Salem turns. To reproduce the angles, bracket the zeros of $e^{-in\theta/2}E_n(e^{i\theta})$ on $0<\theta<\pi$; this is real because $E_n$ is palindromic. For **every** $n\ge10$ the Salem factor has degree at least four. Besides $\lambda$ and $1/\lambda$ it has a nonreal unit pair that cannot be roots of unity (the factor is irreducible and has a root above one). Not even a positive power removes that twist.

At nine distinguish the native clock from its lift. Apply only the nine affine mirrors in the ten-dimensional Lorentz lattice, and call their thirtieth power $T$. The exact basis replay `pump_entry a_frozen_tip_runs_the_lower_lap` gives $(T-I)^2v=30v_8\delta$ and $(T-I)^3=0$, where $v_8$ is the coefficient of the omitted tip. Thus the square vanishes on the native face but not on the full lattice: the same null rotation gives linear drift on one and quadratic drift on the transverse tip. This is **not** the thirtieth power of the ten-mirror Salem clock.

The stretching backward plastic rungs instead have a nonreal *expanding* pair. Its real plane is totally isotropic for any preserved nondegenerate symmetric form, so it needs at least two negative directions. This is not a Lorentz boost with a transverse Euclidean turn. The [backward direction count](trees.md#how-many-directions-expand-at-the-backward-end) distinguishes such planes from flipped expanding lines on other ladders.

**What ties the turns above unity?** The tick preserves each real eigenspace: the Salem plane, $d-1$ Salem turn planes for a Salem factor of degree $2d$, and the cyclotomic planes. Nothing flows between them; the energy in each is conserved, as above. What ties them is arithmetic. For every $k\ge1$ the norm of $1-\lambda^k$ is a nonzero integer, a product over the Salem conjugates only. It keeps every Salem turn $\omega$ away from resonance, $1/\lvert1-\omega^k\rvert\le2^{d-2}(\lambda^{k/2}-\lambda^{-k/2})$, which yields the [horizon-free discrepancy ceiling](../../research/phase/salem/exchange.md#how-far-from-baseline-can-an-arc-get-before-the-mean-settles) $B=2^{d-2}\frac4\pi\log\frac{1-|a|/\sqrt\lambda}{1-|a|\sqrt\lambda}$. Cyclotomic turns get no such tie: $1-\zeta^k$ vanishes at their period, and they split off as rational invariant subspaces. This is the whole sense of "exchange" here: a constraint on resonance, **not** a transfer of energy between modes.

The table reads each rung at its own matched warp $a=(\lambda-1)/(\lambda+1)$. The hypothesis $|a|\sqrt\lambda<1$ **never fails** on this ladder: $\lambda<\rho$ keeps $|a|\sqrt\lambda<0.161$, and failure would need $|a|\ge\lambda^{-1/2}>0.86$. The ceiling is below one unit only on rungs 10–15 and 18. From rung 16 the factor $2^{d-2}$ makes it valid but larger than a unit, and at rung 40 it reaches about 15315. It tracks the Salem degree, not the rank: rung 13, of Salem degree 8, has a lower ceiling than rung 12.

| $n$ | Salem degree $2d$ | Salem turn pairs | Cyclotomic factors $\Phi_m$ | Ceiling $B$ |
|---:|---:|---:|---|---:|
| 10 | 10 | 4 | none | 0.1460 |
| 11 | 10 | 4 | 2 | 0.2439 |
| 12 | 10 | 4 | 3 | 0.3098 |
| 13 | 8 | 3 | 2, 8 | 0.1774 |
| 14 | 10 | 4 | 5 | 0.3862 |
| 15 | 12 | 5 | 2, 3 | 0.8167 |
| 16 | 16 | 7 | none | 3.3932 |
| 17 | 16 | 7 | 2 | 3.4843 |
| 18 | 12 | 5 | 3, 12 | 0.8876 |
| 19 | 14 | 6 | 2, 5 | 1.7996 |
| 20 | 20 | 9 | none | 14.5393 |
| 21 | 14 | 6 | 2, 3, 8 | 1.8306 |
| 22 | 22 | 10 | none | 29.4468 |
| 23 | 22 | 10 | 2 | 29.5637 |
| 24 | 18 | 8 | 3, 5 | 7.4128 |
| 25 | 18 | 8 | 2, 18 | 7.4291 |
| 26 | 26 | 12 | none | 119.0614 |
| 27 | 24 | 11 | 2, 3 | 59.6042 |
| 28 | 28 | 13 | none | 238.6380 |
| 29 | 20 | 9 | 2, 5, 8 | 14.9253 |
| 30 | 24 | 11 | 3, 12 | 59.7324 |
| 31 | 30 | 14 | 2 | 478.0474 |
| 32 | 32 | 15 | none | 956.3790 |
| 33 | 30 | 14 | 2, 3 | 478.2966 |
| 34 | 30 | 14 | 5 | 478.3773 |
| 35 | 34 | 16 | 2 | 1913.7530 |
| 36 | 34 | 16 | 3 | 1913.9367 |
| 37 | 32 | 15 | 2, 8 | 957.0377 |
| 38 | 30 | 14 | 30 | 478.5450 |
| 39 | 32 | 15 | 2, 3, 5 | 957.1295 |
| 40 | 40 | 19 | none | 15314.5484 |

The cyclotomic column is exact and exhaustive. Since $\varphi(m)\ge\sqrt{m/2}$, every $\Phi_m$ of degree at most 40 has $m\le3200$; the largest such $m$ is 150. Each is divided out of $E_n$ by exact long division. The remainder is irreducible:
- The minimal polynomial of $\lambda$ contains $1/\lambda$. Otherwise its other roots would all lie on the circle, and the product of its roots, a unit, would have modulus $\lambda$.
- Every remaining factor has all its roots on the circle, so it is cyclotomic by Kronecker's theorem, and none remain.

So the column independently matches Gross–Hironaka–McMullen, Theorem 1.1 and Corollary 1.4, for $10\le n\le40$. $\lambda$ exists and is unique because $E_n(1)=9-n<0<E_n(2)$ and the signature is Lorentzian.

The ceilings are binary64 evaluations at a binary64 bisection root. At $n=10$ the value matches the certified $0.1459682$ of the exchange sheet to $10^{-7}$; the others are not certified to rational bounds. No use is claimed. Tests: `cargo test --locked --offline --features experimental --example pump_entry unity_lock` (add `-- --nocapture` to print the table).

### Which higher rank can carry the rank-eight clock unchanged?

**Whole-history return at the same tick.** For native unit-charge ranks $n>m\ge4$, every $E_m$ history is an $E_n$ history exactly when $E_m\mid E_n$: the monic companion has minimal polynomial $E_m$. If divisible, extend the first $m$ readings to $n$ with the original law; this intertwines the ticks and the prefix recovers the promised history. It does not embed a marked metric.

Write $F=x^3-x-1$, $R=x^3+x^2-1$. Subtract the blends $(x-1)E_j=x^{j-2}F+R$. At a root $z\ne1$ of $E_m$ this gives $(z-1)E_n(z)=z^{m-2}F(z)(z^{n-m}-1)$. The prefactor cannot vanish: $E_m(0)=1$, and a shared root of $F,R$ would annihilate $R-F=x(x+1)$, impossible. Thus a mode returns iff its order divides $n-m$.

| Lower rank $m$ | Exact factorization of $E_m$ | Return period $L$ in rank |
|---:|---|---:|
| 4 | $\Phi_5$ | 5 |
| 5 | $\Phi_2\Phi_8$ | 8 |
| 6 | $\Phi_3\Phi_{12}$ | 12 |
| 7 | $\Phi_2\Phi_{18}$ | 18 |
| 8 | $\Phi_{30}$ | 30 |

Substitution in the blend gives the squarefree products above: **all** factors recur iff $n=m+kL$. Rank nine cannot return because $E_n(1)=9-n$; every lower rank $m\ge10$ has a stretch $z>1$, which cannot return. Shared factors need not carry the whole clock. For $B_k=E_{m+kL}/E_m$ the same subtraction gives $B_k-1=(B_1-1)\sum_{i=0}^{k-1}x^{iL}$. Since $x^L=1\bmod E_m$, the cofactor controlling the readback below is affine: $B_k\equiv1+k(B_1-1)\bmod E_m$.

At rank 12 the exact factors are $\Phi_3$ and a degree-ten Salem law. Since $E_8$ and $E_{12}$ are coprime, $E_8(C_{12})$ is invertible by Bézout, whereas $E_8(C_8)=0$. Any one-tick encoding must therefore vanish, in either direction. Nor do the four extra coordinates specify quaternion multiplication: a complex structure commuting with $C_{12}$ would preserve its simple real expanding eigenline, and no real scalar on a line squares to $-1$. This excludes a commuting complex or quaternion structure on the **whole** clock, not quaternion coordinates on selected planes or an explicitly coupled pair of clocks.

**A three-beat packet does cross at a different cadence.** Use coefficient states: a tick multiplies by $x$ modulo the rung's monic law. In $R_8=\mathbb Z[x]/E_8$, $y=x^{10}=x^5-1$ satisfies $1+y+y^2=0$ (reduce modulo $\Phi_{30}$). Encode two signed words as $a+by$. At rank twelve write $E_{12}=(1+x+x^2)S$, where $S=x^{10}-x^8-x^5-x^2+1$, and encode them as $S(a+bx)$. **Ten source ticks and one target tick both send $(a,b)$ to $(-b,a-b)$.** The packet $(1,0)$ visits $(0,1)$ and $(-1,-1)$ before returning. Its ratio $a/b$ visits $\infty,0,1$; it is the chart that reaches infinity, not the state. This same rule rotates the two contrasts $(p_0-p_2,p_1-p_2)$ of three cyclically relabelled site populations. That is an identity of coordinates, not molecular dynamics.

The packet uses all the directions available at that cadence, not all eight source directions: $\Phi_3(C_8^{10})=0$, so any compatible image lies in $\ker\Phi_3(C_{12})$. In $R_{12}$ this kernel is exactly the multiples of $S$ by cancellation in $\mathbb Z[x]$, hence has rank two. The encodings specify a prepared handoff, not a common metric or a signal between disconnected objects.

**Reading the packet is easier than separating it from arbitrary background.** On a promised clean target, exact division by $S$ recovers $(a,b)$. But any additive reader from *all* of $R_{12}$ to $\mathbb Z[\omega]$, $\omega^2+\omega+1=0$, that commutes with every tick must send $p$ to $c\,p(\omega)$: $c$ is its reading of $1$, and each further power of $x$ forces another factor $\omega$. Here $S(\omega)=4(1+\omega)$, with $(1+\omega)^{-1}=-\omega$. Thus a reader returning $g(a+b\omega)$ on clean packets needs $4\mid g$ for integral gain $g$; $c=-\omega$ attains four. There is no clock-compatible integral reader of gain one on arbitrary inputs. Replay both controls with `cargo test --locked --offline --features experimental --example pump_entry unity_lock::a_three_beat_packet`.

Adjacent rungs have no common mode; their unit resultant even gives an [integer split](../recurrences/separation.md#did-the-observed-motion-come-from-the-lower-or-higher-delay). The five-beat law returns at ranks $4,9,14,\ldots$, but rank nine's fixed null line and shear do not return rank eight's clock. Nor does $C_8^6$ having order five identify one tick with six.

For two *matched* rank-eight clocks the [two-path gate](../golden/fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell) does commute with their common tick. Each output contains a four-dimensional mode from each input. That is half the **dimension**, not half an arbitrary signal's amplitude or energy: a pure mode goes wholly to one path. The [rank-interface test](../../../examples/pump_entry/unity_lock.rs) checks the negative rank-twelve case on its reflection matrix and the positive rank-38 encoding on all eight basis histories.

**Can we come back down after an arbitrary upper lap?** Reading the first eight words works on a *promised* rank-eight history at rank 38. It is not a reader that commutes with the tick on every rank-38 input. In coefficient coordinates write $A=E_m$, $AB=E_n$ and $R_A=\mathbb Z[x]/A$. Multiplication by $B$ embeds $R_A$ in $R_{AB}$; reduction modulo $A$ goes back down, but their composition multiplies by $B\bmod A$, not by one. Every additive reader commuting with the tick has the form $p\mapsto c\,p\bmod A$: its value $c$ on $1$ fixes its value on every $x^j$. A gain-one return therefore exists exactly when $B$ is a unit modulo $A$.

When $A,B$ are coprime over $\mathbb Q$, the rational inverse $1/B\bmod A$ exists. Its least common denominator is the **least integer gain** for a reader on arbitrary upper inputs. The **index** of the two integral packet lattices $(B)+(A)$ in $R_{AB}$ instead equals $|\det(B:R_A\to R_A)|$: the quotient is $R_A/(B)$. These prices differ:

| Native excursion | Least gain $g$ | Index | Coefficients of $c=g/B\bmod A$, constant first |
|---|---:|---:|---|
| $4\to9\to4$ | 5 | 25 | $3,0,1,1$ |
| $8\to38\to8$ | 1711 | 2,927,521 | $349,-150,-90,-52,-74,38,112,14$ |

In each row $cB-g$ is divisible by $A$, and the coefficients of $c$ have no common factor with $g$. This certifies the gain and rules out every smaller positive one. On histories the stencil $c(E)B(E)$ recovers $g$ times the lower history and kills any added $B$-history. The test `a_native_rank_return_costs_more_than_reading_a_clean_prefix` checks both rows on every basis seed. This separates *clock signals*, not marked lattice metrics; for adjacent coprime rungs there is no nonzero same-tick encoding to invert in the first place.

For a different clock, the same packet carries a [signed path or loop read](../readouts.md#can-three-live-routes-sound-exactly-like-a-cut-wire). This uses reciprocal neighbor sums, not the Coxeter tick.

### Plastic's quintic adds only a sixth turn

Plastic's cubic $F=x^3-x-1$ divides exactly two trinomials of the form $x^a\pm x^b\pm1$, $1\le b<a$, **in all degrees**: $F$ itself and $x^5-x^4-1$. An overall change of sign gives the same law.

**Gap proof.** Evaluate at $\rho>1$, the positive root of $F$. Because $\rho^a>\rho^b>1$, only the sign choice $\rho^a-\rho^b-1$ can vanish. Write $d=a-b$. The condition becomes $\rho^b(\rho^d-1)=1$. For $d\ge3$, even $\rho^d-1\ge\rho^3-1=\rho>1$. For each remaining gap the left side strictly increases with $b$, so one witness finishes the search: $(d,b)=(2,1)$ gives $\rho^3-\rho=1$, and $(1,4)$ gives $\rho^5-\rho^4=1$. The cubic is irreducible (neither possible rational root $\pm1$ works), so vanishing at $\rho$ is equivalent to divisibility by $F$. Dividing a carry by $\rho^a$ gives the same two [partitions of one](../../research/identities/numbers.md#the-rule-has-an-adding-half-and-a-subtracting-half). `plastic_reaches_the_quintic_and_its_blend_adds_only_the_sixth_turn` searches through degree 60; the gap argument rules out all higher degrees.

The quintic $P$ and its monic reciprocal $-x^5P(1/x)$ factor through the two cubic laws:

$$x^5-x^4-1=(x^2-x+1)(x^3-x-1),\qquad x^5+x-1=(x^2-x+1)(x^3+x^2-1).$$

Blending them with the same delay gives the same ladder times the sixth turn $\Phi_6=x^2-x+1$, the Coxeter polynomial of $G_2$:

$$x^{n-2}(x^5-x^4-1)+(x^5+x-1)=(x-1)(x^2-x+1)E_n(x).$$

The higher law adds a fixed sixth turn to every rung; it creates no new rung.

This factorization is not always an integer direct sum: the [two-residual test](../recurrences/separation.md#separate-the-sixth-turn-from-a-coxeter-rung) gives the index by rank modulo six and recovers both histories when the clock numerators divide exactly.

### Other stars, other laws: golden's ladder holds plastic's

The rungs are the stars $T(1,2,r)$. The [short-arm blend](#the-law) has the same dependence on $r$ in every three-armed family: the leaf recursion $C_{r+1}=(x+1)C_r-xC_{r-1}$ has two modes, $1$ and $x^r$.

| arms $a,b$ | $P_{a,b}$ | dominant root | family |
|---|---|---|---|
| $1,1$ | $(x-1)(x+1)$ | $1$ | $D_n$: never grows |
| $1,2$ | $x^3-x-1$ | $1.32472$ | $E_n$: plastic |
| $1,3$ | $(x+1)(x^3-x^2-1)$ | $1.46557$ | contains affine $E_7$ at $r=3$ |
| $2,2$ | $(x^2-x-1)(x^2+x+1)$ | $1.61803$ | golden times a third turn; affine $E_6$ at $r=2$ |
| $1,4$ | $x^5-x^3-x^2-x-1$ | $1.53416$ | |
| $2,3$ | $x^5-x^3-2x^2-2x-1$ | $1.73469$ | |
| $1,5$ | $x^6-x^4-x^3-x^2-x-1$ | $1.57015$ | |
| $3,3$ | $(x^3-x^2-x-1)(x+1)(x^2+1)$ | $1.83929$ | tribonacci times a half and a quarter turn |

So the ladder has two levels. Along $r$ each star family climbs toward the dominant root of $P_{a,b}$ (Salem's construction; [the `star` tests](#in-rust) check the climb through $r=24$ for short arms up to three). Along $b$ the laws $P_{a,b}$ are themselves a ladder of $M_{a+1}$ against a fixed rotation. Their roots climb toward the root of $M_{a+1}$: golden for $a=1$, tribonacci $1.83929$ for $a=2$. Plastic is the second rung of golden's ladder:

$$(x-1)(x^3-x-1)=x^2(x^2-x-1)+1.$$

Golden's law, delayed and closed by a unit, gives plastic's law. Plastic's law, delayed and closed by its reversal, gives the $E_n$ rungs. Every level grows by one node per step and saturates at the law of the level above; with both short arms long the ceiling is $2$.

**Where each family first stretches.** The [sign test](#which-coxeter-regime-is-this-star-in) vanishes at long arms $5,3,2$ for short arms $(1,2),(1,3),(2,2)$, respectively (affine $E_8,E_7,E_6$, ranks $9,8,7$). Above the floor the Coxeter isometry stretches one null direction by $\lambda$ and contracts another by $1/\lambda$: a vector of nonzero squared length cannot scale by either factor.

#### What does a third turn of the affine three-arm star fold to?

Give the three arms equal length two **excluding** the hub, or three **including** it. This is the seven-node affine \(E_6^{(1)}\), written \(T(2,2,2)\) in this sheet's convention. The order-three diagram automorphism fixes the hub and cycles the arms. On the fixed integer lattice let \(c\) be the hub, \(u\) the sum of the three nearer nodes, and \(v\) the sum of the three tips. The reflections within each orbit commute. Their product restricts to reflection in the orbit sum, since a fixed vector pairs equally with every root in the orbit.

$$
B=\begin{pmatrix}2&-3&0\\-3&6&-3\\0&-3&6\end{pmatrix},\qquad
A_{ij}=\frac{2B_{ij}}{B_{ii}},\qquad
A=\begin{pmatrix}2&-3&0\\-1&2&-1\\0&-1&2\end{pmatrix}.
$$

The null root is \(3c+2u+v\). With \(v\) as affine node, \(c\) short and \(u\) long, the **orbit-sum** Cartan type is untwisted \(G_2^{(1)}\), as in the [Sage affine diagram](https://doc.sagemath.org/html/en/reference/combinat/sage/combinat/root_system/type_G_affine.html) and [Kac's classification](https://doc.sagemath.org/html/en/thematic_tutorials/lie/affine.html#twisted-types). Using orbit averages \(c,u/3,v/3\) instead transposes the matrix and names the dual \(D_4^{(3)}\). The reflection maps on the real fixed space do not change; the chosen simple vectors and integral lattice do. Do not identify the fold with a third of the original lap.

Drop \(v\) to read the finite roots. Set \(c=1,\ u=\zeta-2\) with \(\zeta=e^{i\pi/3}\), using twice the Euclidean form. The two simple reflections compose to multiplication by \(\zeta\), the sixth-turn law of [LOCAL.PARK](../../atlas/local.md#localpark--parking-what-the-short-rule-does-not-carry). Their two root orbits are the six \(\zeta^k\) and the six \((\zeta-2)\zeta^k\); the hexagons differ by \(30^\circ\) modulo \(60^\circ\), with squared lengths in ratio 3. Extending just one arm to length three (excluding the hub) destroys the symmetry: the three nodes at depth two no longer have equal degree.

Replay `cargo test --locked --offline --features experimental --example pump_entry affine_star_fold` for the generator actions on the fixed lattice, the exact finite root orbits and the unequal-arm control.

**The triangle the test belongs to.** For the arm lengths plus one, $p=a+1$, $q=b+1$, $s=r+1$, the signed angle excess $\varepsilon=\pi/p+\pi/q+\pi/s-\pi$ gives $\det A=pqs\,\varepsilon/\pi$. By Gauss–Bonnet it is the spherical area, zero in the Euclidean case, and minus the hyperbolic area. Thus $E_{10}$ corresponds to the $(2,3,7)$ triangle of area $\pi/42$, giving $\det A=-1$. The triangle is not the star chamber. For the hyperbolic $(2,3,r)$ tilings with $r\ge7$, the [chamber growth proof](../../research/phase/shell/growth.md#which-crossing-first-tells-a-finite-rung-from-plastic) gives the unreduced denominator $E_{r+3}$; growth per crossing and stretch per lap share a Salem factor, not a clock.

**Which stretches can a tree reach?** See [tree ceilings](trees.md): three arms stay below 2, a second branch node reaches supersilver, and $T(1,3,4)$ shares $E_{13}$'s stretch.

Replay `cargo test --locked --offline --features experimental --lib three_affine_floors_and_one_shared_stretch` for the exact floor signs and factorizations, the adjacency check on the three growing families, and the reciprocal roots through ranks 18, 21 and 21.

#### What does the short-arm law close on an integer history?

[The integral separation stencil](../recurrences/separation.md#when-one-law-can-read-through-another) uses this unit identity to split golden from any one-node short-arm law $P_{1,b}$. That is a sum of two histories; the single delayed-and-closed tape below is different.

**What closes on an integer history?** Replace $x$ by the advance $S$. If a tape $a$ follows the delayed-and-closed golden law $S^2(S^2-S-1)+1$, then $(S-1)F(S)a=0$, so $c=a_{t+3}-a_{t+1}-a_t$ is constant. Since $F(1)=-1$, the tape $p=a+c$ follows plastic's law exactly. Conversely any plastic tape $p$ and integer offset $b$ give a closed-law tape $a=p+b$ with $c=-b$. This split is unique: the only constant plastic tape is zero. No division is needed, and a constant-one tape follows the quartic but not the cubic. For instance the quartic seed $(2,7,3,5)$ gives offset $4$ and plastic seed $(-2,3,-1)$. The operation changes the recurrence law; it does not turn an existing Fibonacci tape into a plastic tape. Replay with `cargo test --locked --offline --features experimental --example pump_entry closed_golden_history`.

#### What does every rung remember about golden?

All three rank steps have the form $L_{\rm next}=xL-c$: $c=1$ for both the $k$-nacci laws and the one-node short-arm laws, and $c=R$ for $E_n$. Away from $x=1$, subtract the fixed point $c/(x-1)$: the remaining term is simply multiplied by $x$. The first two closures are $(x-1)G=x^2(x-2)+1$ and $(x-1)F=x^2G+1$. In fact every finite $E_n$ can be written with the latter quartic alone: using $R=x^4-(x-1)F$ in the blend gives

$$(x-1)^2E_n=(x^{n-2}-x+1)(x-1)F+x^4(x-1).$$

At plastic $\rho$, $F(\rho)=0$, so $E_n(\rho)=R(\rho)/(\rho-1)=\rho^8$ at every rank. At golden $\phi$, $F(\phi)=\phi$, the fixed point is $3+4\phi$, and the deviation is exactly $\phi^n$. Conversely at the native Salem root $\lambda_n$, $F(\lambda_n)=-R(\lambda_n)\lambda_n^{2-n}\sim-\rho^{6-n}$, while $G(\lambda_n)$ never vanishes and tends to $G(\rho)=-\rho^{-2}$. These are evaluations of laws, not distances traversed; the [stereographic chart](#one-compact-chart-unity-and-the-flip-as-poles) describes the roots themselves.

Reducing any integer law modulo $G$ keeps just $L(\phi)=a+b\phi$ and forgets every multiple of $G$. Substitution $x\mapsto-1/x$ exchanges the two golden roots. Both a delay and $x-1$ become units here. The signed norm $a^2+ab-b^2$ is the resultant with $G$: its absolute value is the [separation index](../recurrences/separation.md#when-one-law-can-read-through-another), not necessarily the smallest scalar gain. For $F$ this is a free split; for $x^3-x+1$ the coordinate is $2+\phi$ of norm $5$, explaining the five classes. A zero norm means the golden factor is shared.

**The smallest limits are points of the coefficient plane.** The four smallest ladders that grow have a growing factor in the [cubic family](../pump/unified.md) $L_{u,v}(x)=x^3+ux^2+vx-1$:

| arms $a,b$ | $P_{a,b}$ | $(u,v)$ | $L_{u,v}$ |
|---|---|---|---|
| $1,2$ | $x^3-x-1$ | $(0,-1)$ | $P_{1,2}$ itself: plastic |
| $1,3$ | $(x+1)\,L_{-1,0}$ | $(-1,0)$ | $x^3-x^2-1$: Narayana, $1.46557$ |
| $2,2$ | $(x^2+x+1)(x^2-x-1)$ | $(0,-2)$ | $(x+1)(x^2-x-1)$: golden, the station |
| $3,3$ | $(x+1)(x^2+1)\,L_{-1,-1}$ | $(-1,-1)$ | $x^3-x^2-x-1$: tribonacci, $1.83929$ |

Each identity is a finite product of integer polynomials, checked coefficient by coefficient by `the_short_arms_name_two_charge_laws` (`--lib star`). The cyclotomic cofactors $\Phi_2$, $\Phi_3$, $\Phi_2\Phi_4$ are turns that do not grow. So the reading is that each ladder climbs to a growing rest of one cubic, and the rests ride with fixed turns. Golden is the one case where the cubic, not the star, carries the extra factor $x+1$. Larger arms leave the cubic plane: $P_{1,4}$ and $P_{2,3}$ are irreducible quintics, and $P_{1,5}=(x+1)(x^5-x^4-x^2-1)$ keeps a quintic core. The limit condition is a delay balance. The two finite arms of lengths $a,b$ satisfy $(x^a-1)/(x^{a+1}-1)+(x^b-1)/(x^{b+1}-1)=1$, which clears to $P_{a,b}=0$. The delay law $R_{a,b}=(x-1)P_{a,b}=(x^{a+b+2}-2x^{a+b+1}+x^a+x^b-1)/(x-1)$ keeps one of the numerator's two roots at unity.

#### Three arms of five: the Bimonster diagram before the quotient

The $Y_{555}$ diagram is $T(5,5,5)$: one hub and fifteen arm nodes. Put $S=1+x+\cdots+x^5=\Phi_2\Phi_3\Phi_6$. The star blend gives
$$C_{555}=S^2(x^6-x^5-x^4-x^3-x^2-x+1),\qquad P_{5,5}=S(x^5-x^4-x^3-x^2-x-1).$$
The stretch **on this rung** is $1.9468562683$; lengthening just the third arm approaches the five-step Pisot root $1.9659482366$. The sextic is Salem: divide by $x^3$ and put $y=x+1/x$ to get $y^3-y^2-4y+1$. This irreducible cubic (neither $1$ nor $-1$ is a root) changes sign on $(-2,-1),(0,1),(2,3)$. Thus two pairs rotate and one pair stretches. The quadratic lift is irreducible over the totally real cubic field because $y^2-4$ is negative in two embeddings and hence is not a square there. Test: `three_five_node_arms_have_a_sextic_stretch` (`--lib star`) checks the factorization, the value $-108$ at unity and both roots.

The real root lattice has signature $(15,1)$: the three positive $A_5$ arms have determinant $6$ each, and the hub's remaining diagonal entry after eliminating them is $2-3(5/6)=-1/2$. Its signed determinant is therefore $-108=C_{555}(1)$, not a group order. The discriminant group is $\mathbb Z/6\oplus\mathbb Z/18$: in the cokernel of the Cartan matrix the arm relations express the hub as six times any tip. If the tips are $u,u+v,u+w$, the remaining relations are $6v=6w=0$ and $3u+5v+5w=0$. Their Smith factors are $1,6,18$.

The infinite Coxeter group and the finite Bimonster use the same diagram but **different relations**. Label the hub $a$ and the first two nodes outward on the arms $b_1,b_2$; $c_1,c_2$; $d_1,d_2$. Imposing the extra *spider relation* $(ab_1b_2ac_1c_2ad_1d_2)^{10}=1$ gives the Bimonster $(\mathbb M\times\mathbb M)\rtimes C_2$, where the involution interchanges the factors (Conway's conjecture, Ivanov and Norton; [presentation and references, eq. (2.2)](https://arxiv.org/html/math/0402345v2)). This word is not the full Coxeter lap. The real stretch is not a stretch of the finite quotient. [Allcock's account of Basak's theorem](https://arxiv.org/abs/0802.1082) uses the same diagram with **order-three complex reflections** on an Eisenstein lattice of signature $(13,1)$; the [monstrous proposal](https://arxiv.org/abs/math/0606043) concerns a different quotient. Neither construction follows from factoring the real lap.

### One compact chart: unity and the flip as poles

Read each root on the stereographic chart $c=(x-1)/(x+1)$. The reciprocal $x\mapsto1/x$ is $c\mapsto-c$, a half-turn of the Riemann sphere fixing $\pm1$, so the dual pair shares one point $u=c^2=(y-2)/(y+2)$ with $y=x+1/x$. On this closed line unity is $u=0$ and the flip $x=-1$ of the $E_7$, $E_8$ half-period tick is $u=\infty$. A turn by $\theta$ is $u=-\tan^2(\theta/2)<0$: the 120° turn is $-3$, the quarter turn $-1$. A stretch pair $\lambda,1/\lambda>0$ is $0<u<1$.

Substituting $y=2(1+u)/(1-u)$ into $T$ and clearing denominators gives an integer polynomial $U$. For $n=3$ to $15$ its constant term is $E_n(1)=9-n$, halved for odd $n$ after removing the flip, and every other coefficient is positive. By Descartes' rule of signs, $n\le8$ has no positive $u$, $n=9$ has the simple root $u=0$, and each $n\ge10$ has exactly one: $0.00656$, $0.01067$, $0.01335$, $0.01514$, $0.01638$, $0.01724$, all below plastic's $u_\rho=\big((\rho-1)/(\rho+1)\big)^2\approx0.019511$. The sign of $9-n$ decides whether a rung grows. Descartes counts positive real $u$ only. That the remaining roots are negative, that is on the unit circle, comes from the real-rootedness certificate above. Test: `pump_entry` filter `the_stereographic_chart`.

The ceiling is an exact power. The morphic identities $\rho+1=\rho^3$ and $\rho-1=\rho^{-4}$ give $(\rho-1)/(\rho+1)=\rho^{-7}$, the [odds imbalance](../../research/recursive/coupling.md) $\tanh(\ln\rho/2)$, so $u_\rho=\rho^{-14}$. In general a scale with $x+1=x^k$ and $x-1=x^{-l}$ sits at $u=x^{-2(k+l)}$: golden, with $k=2$ and $l=1$, sits at $u_\phi=\phi^{-6}$.

## One rung up or down: which way does a state point?

Up or down means rank: rung $n$ to $n\pm1$. On the plastic ladder $(1,2,c)$, rung $n=c+4$ is $E_n$ with $(x-1)E_n=x^{n-2}F+R$, where $F=x^3-x-1$ and $R=x^3+x^2-1$ ([the blend](#balance-the-dual-pair-rotation-unity-salem)). **Proved.** Rung $n$ is a principal block of rung $n+1$, on the same chain and branch nodes; rung $n+1$ adds one node at the end of the long arm. The polynomial side moves the same way: subtracting $x$ times the blend for rung $n$ from the blend for rung $n+1$ gives $(x-1)(E_{n+1}-xE_n)=(1-x)R$, so

$$E_{n+1}=x\,E_n-(x^3+x^2-1).$$

**Hold out the third rung.** From two native characteristic polynomials recover $F=(E_{n+1}-E_n)/x^{n-2}$ by shifting coefficients and $R=xE_n-E_{n+1}$ by subtraction. Predict the next polynomial as $(1+x)E_{n+1}-xE_n$ and compare **every coefficient** with a fresh reflection sweep at rank $n+2$. Generating the third polynomial by the prediction itself checks nothing. This works even at unity; checking *only* unity misses a perturbation by $x-1$.

For fixed $|x|>1$, the normalized spectrum $x^{2-n}(x-1)E_n(x)=F(x)+x^{2-n}R(x)$ tends to $F(x)$. Two exact coefficient lists already remove the terminal term without taking that limit. Neither operation cancels three native time signals: for distinct expanding multipliers $u,v,w$, the first three samples of $a u^t+b v^t+c w^t$ form a Vandermonde system with determinant $(v-u)(w-u)(w-v)\ne0$. Only zero amplitudes vanish on all three ticks. Matching multipliers beforehand changes the experiment.

When $A_n$ is invertible ($n\ne9$), the new simple root splits uniquely as a part in rung $n$ plus a part $w$ orthogonal to rung $n$. By the Schur complement, $w$'s square is

$$(w,w)=2-(A_n^{-1})_{tt}=\frac{\det A_{n+1}}{\det A_n}=\frac{8-n}{9-n},$$

where $t$ is the old tip. The entry $(A_n^{-1})_{tt}$ is $(10-n)/(9-n)$, because deleting the tip gives rung $n-1$. The square is positive through $n=7$ (space). At $n=8$ it is zero: $w$ pairs to zero with every root of rung 9, so it is the affine $E_8$ null root $\delta$, the unity lock. At $n=9$ it is undefined, because rung 9 is degenerate and the time direction enters at 10. It is positive again from $n=10$.

**The detector.** In simple-root coordinates on rung $n+1$, the new node's coordinate is zero exactly on rung $n$, even when no orthogonal projection exists. For one tick $C_{n+1}=s_0s_1\cdots s_n$, with nodes ordered chain, new tip, branch, the branch reflection acts first and leaves the new coordinate at zero. The new tip's reflection sets it to the old tip coordinate $v_t$, and later reflections leave it alone. Thus the one-tick coordinate leak is $\ell(v)=v_t$. Only for $n\ne9$ does the tip weight $u=A_n^{-1}e_t$ represent it as $(u,v)$: at rank nine every such pairing vanishes on $\delta$, but $\ell(\delta)=1$.

| Step | $(w,w)$ | $\sup_{(v,v)>0}\ell(v)^2/(v,v)$ on rung $n$ | Leaked square $\ell(v)^2(w,w)$ |
|---|---|---|---|
| $7\to8$ | $1/2$ | $3/2$, at $v=u$ | at most $\tfrac34(v,v)$ |
| $8\to9$ | $0$ | $2$, at $v=u$ | $0$: the leak runs along $\delta$ |
| $9\to10$ | undefined | unbounded at fixed square $2$: $\alpha_0+m\delta$ leaks $m$ | undefined: no orthogonal complement splitting |
| $10\to11$ | $2$ | unbounded: $(u,u)=0$ | $2t^4$ on states with $(v,v)=2t^2$ |

On a definite rung the supremum is Cauchy–Schwarz for the form, attained at the tip weight. On the Lorentzian rung 10 the tip weight is null. With $z=\delta+\alpha_t$, also null and $\ell(z)=1$, the states $v=t^2z+u$ have $(v,v)=2t^2$ and leak $t^2$, so no per-tick bound exists. Before the lock each tick's leak is a bounded fraction of the state. At the lock it is a coordinate with zero length. Past it the leak is unbounded. The unity rung's shear and the first Salem exchange are in [the unity rung section](#the-unity-rung-steps-the-first-salem-rung-trades-with-a-boost-plane).

Test: `cargo test --locked --offline --features experimental --example pump_entry rung_detector` checks the principal blocks, $\det A_n=9-n$, the recurrence and the Schur square for $n=4,\dots,13$. It also checks that $w$ is orthogonal with square $\det A_n\det A_{n+1}$ after scaling by $\det A_n$, that $w=\delta$ at $8\to9$, the tip leak of every tick, and each table row.

**Can the higher tick carry the lower tick exactly?** Yes, with one active correction. Start on the embedded lower rung, with zero in the new coordinate. Write the marked higher tick as $C_{n+1}=U s_{\rm new} V$, with the branch reflection $V$ acting first and the old chain reflections $U$ last. Omitting $s_{\rm new}$ gives $UV$, which acts as $C_n$ on that embedded state. The new reflection adds the old tip reading $h$ times the new root. The remaining chain reflections carry that root inward, adding each preceding chain root once. Hence $\beta=U\alpha_{\rm new}$ has coefficient one on the entire chain, including the new tip, and zero on the branch. For the inclusion $i$,

$$C_{n+1}i(v)=i(C_nv)+h\beta,\qquad C_{n+1}=s_\beta UV.$$

The new tip still reads $h$. Subtract $h\beta$, or equivalently apply the end reflection $s_\beta=U s_{\rm new}U^{-1}$ to the received state. Only **then** delete the now-zero coordinate. This gives the exact lower tick; invert that tick to recover the start. Merely deleting the raw tip leaves $h$ on every old chain coordinate when the pulse fires. This is a controlled handoff, not spontaneous return or a perpendicular projection; it works even across the degenerate ninth rung. The `rung_detector` replay checks every lower basis state at $8\to9$, $9\to10$, and $10\to11$, including silent and firing tips. A single reading does not certify that the launch was on the lower rung.

The [marked rank-twelve carrier](lattice.md#one-register-runs-four-ladder-clocks) uses this handoff to switch among four native clocks. It gives both the one-read correction on the $E_8$ face and an ordered counterexample when the Salem side is live.

**Switch the new mirror off instead.** Leave $s_{\rm new}$ out of every lap. Nothing else changes the new coordinate, so whatever value $k$ it holds stays frozen, and the old tip reads it as a constant input on every tick:

$$UV(v,k)=(C_nv+k\,b,\;k)$$

for one integer vector $b$. Each remaining reflection becomes $v\mapsto v-\bigl((A_nv)_i-k f_i\bigr)\alpha_i$, where $f$ marks the frozen node's rung-$n$ neighbours: the old tip, and at $n=3$ the branch as well. This is the Weyl group action on framed dimension vectors of a quiver, with the frozen node as the framing ([Nakajima](https://doi.org/10.1007/s00208-003-0467-0)). When $A_n$ is invertible every one of these reflections fixes $z=k\,A_n^{-1}f$, which is $k$ times the framing weight, so $UV(v)-z=C_n(v-z)$. The rank drops by one, because the motion is rung $n$'s lap translated to the center $z$. Unlike the handoff, nothing is corrected and nothing is deleted.

**Which frozen values the lower rung absorbs.** For $n\ne9$, the center is a lattice point exactly when $|9-n|$ divides $k$: the framing weight generates the discriminant group of that order. Thus $E_8$ and $E_{10}$ absorb every integer $k$. In the translated coordinates $v-z$, orbits are bounded through $E_8$; from $E_{10}$ onward, only a nonzero component in the expanding direction grows by the stretch. The center itself stays fixed.

At $n=9$, $A_9\delta=0$ and $\delta^\mathsf T f=1$, so $A_9 z=k f$ has no solution for nonzero $k$. For $k=0$ the origin is fixed. Started from zero with $k=1$, the state's second difference over periods of thirty ticks is exactly $30\delta$, so the frozen drive grows quadratically along $\delta$.

**All the way down.** Freezing tips one after another runs $E_{10}\to E_9\to\dots\to E_4=A_4$. Rung four's long arm is empty, so the next node to freeze is the hub, and freezing it splits the tree into $A_2$ and $A_1$. The five-tick clock $\Phi_5$ becomes independent three- and two-tick clocks $\Phi_3$ and $\Phi_2$, both driven by the frozen hub. The charge splits the same way, $\mathbb Z/6=\mathbb Z/2\times\mathbb Z/3$: the $A_1$ part of the center is a lattice point exactly for even $k$, the $A_2$ part exactly for multiples of three. Switching the hub's mirror back on rejoins the pieces into the five-tick clock. Below rank three the ladder identity no longer describes deletions. It continues to [negative arms](trees.md#what-does-a-negative-arm-length-give), whose rungs are not subdiagrams.

Test: `cargo test --locked --offline --features experimental --example pump_entry frozen_` replays the switched-off lap for $n=3,\dots,13$. It checks the affine form, the framing, that every remaining mirror fixes the center, the smallest absorbed value $|9-n|$, the second difference $30\delta$ at rung nine, and the hub split with its per-piece charges.

**Card · rank admission: does a marked history need one rung more, one fewer, or neither?**

- **Question.** A sensor holds a window of states in the simple-root coordinates of rung $n+1$. Is it a rung-$n$ history, a rung-$(n+1)$ history, or undecided?
- **What moves.** The rank, by one node at the end of the long arm. A tick does not change the rank; it only exposes it.
- **What is read.** The new node's coordinate after every tick. Under a rung-$(n+1)$ tick it becomes $x_t-x_{\text{new}}$, with $x_t$ the old tip coordinate before the tick. Under a rung-$n$ tick it stays zero.
- **Step down: rung $n$ suffices.** The new coordinate stays zero and the rest follows the rung-$n$ tick. The rung-$(n+1)$ hypothesis predicts $x_t$ instead, so the two separate at the first tick whose old-tip coordinate is nonzero. For $n=4,\dots,16$ the old-tip readings of $n$ ticks determine the rung-$n$ state by an integer matrix of determinant $\pm1$, so every nonzero history separates within $n$ ticks. Fewer readings leave a nonzero integer kernel, so $n$ is also the worst case. At rung $3$, $A_2\times A_1$, the isolated $A_1$ node never reaches the tip, and histories on it never separate.
- **Step up: rung $n+1$ is needed.** The first nonzero new coordinate is the alarm; the table above says what its size means at each step. At rung nine the scalar history $s_t=t(t-1)/2$ passes every raw tick but fails the [plastic delay's admission test](observation.md#run-one-plastic-delay-tick-without-adding-a-state).
- **What a step adds.** Read it before taking the step, from the [value at unity](#readout-card-rotate-lock-or-grow): $8\to9$ adds the null drift, $9\to10$ the Lehmer boost.
- **Round trip.** Stepping back down is exact only at a tick where the new coordinate is zero. It keeps the square, not the state. From $\alpha_0$, three rung-8 ticks and then five rung-9 ticks give new coordinates $0,0,0,1,0$. Deleting the new node then returns a root of square $2$, but not the root that eight rung-8 ticks give. The excursion leaves its mark.
- **What it confuses, and when to abstain.** Every reading is linear in the window's initial state. Like the [relay tape](lattice.md#a-relay-using-the-shared-four-coordinates), which decodes every integer tape, a rank verdict cannot separate a genuine higher-rung mode from noise or an unknown starting coordinate. The sensor states its assumption, such as a quiet start or a bounded reading error, or abstains.
- **Refusals.** Word range: coordinates are machine integers. Marking: the basis and the reflection order must be the ladder's. Mathematics: rung nine has no orthogonal projection, so read the coordinate, not a perpendicular part.
- **Without the marked basis.** A scalar history goes to the [sensing front door](../sensing.md#when-does-a-reading-demand-a-higher-rank), which routes each outcome to one home and names the streaming reader.

Test: `cargo test --locked --offline --features experimental --example pump_entry rung_detector` also steps the round trip above, checking the new coordinate and the square each tick, and the determinant of the old-tip readings for $n=3,\dots,16$.

For first returns to the embedded sheet, use the [rank-nine re-entry gate](observation.md#can-a-packet-re-enter-rank-nine-at-a-chosen-tick).

### What fractional label survives a reflection tick?

At rank $n\ge10$ put $k=n-9$. For the integer root lattice $L$, the long tip's dual weight $w=A_n^{-1}e_t\in L^*$ pairs integrally with every root. The tip cofactor gives $(w,w)=w_t=(k-1)/k$. The adjugate makes $kw$ integral; $w_t$ has denominator exactly $k$. Thus $[w]$ generates the labels $L^*/L$, of order $|\det A_n|=k$.

Because the lattice is even, both the quadratic read $q(v)=(v,v)/2\bmod1$ and the pairing $b(u,v)=(u,v)\bmod1$ descend to the labels. On $[sw],[tw]$,
$$q(tw)=\frac{(k-1)t^2}{2k}\bmod1,\qquad b(sw,tw)=-\frac{st}{k}\bmod1.$$
Rank 10 has only the trivial label. At 11 the generator has order two and $q=1/4$; at 12 it has order three, $q=1/3$ and $b=2/3$ on itself. At rank 9 the null root pairs to zero with every vector yet has tip coordinate one, ruling out a tip dual. Quotienting the primitive radical leaves unimodular $E_8$.

**Phase does not fix charge.** In the Abelian $K=A_n$ convention, negating $K$ conjugates the spin and winding phases $e^{2\pi i q},e^{2\pi i b}$. Charge needs an integral coupling: $c^{\mathsf T}w\bmod1$ reads $(k-1)/k$ for $c=e_t$ but $1\equiv0$ for $c=A_ne_t$.

Each native reflection moves a dual state by an integral multiple of a root, fixing its label. Consecutive nondegenerate rungs have coprime label counts, so every additive map between their label groups vanishes. Integral lattice inclusions and experiments retaining the ambient complement remain possible.

The [exact witness](../../../examples/pump_entry/salem/fractional_sectors.rs) uses the native Cartan matrices and Coxeter ticks on integer numerators: `cargo test --locked --offline --features experimental --example pump_entry fractional_sectors`.

**Every one-lap phase is a label.** Read a real state modulo $L$ as a point of the torus $(L\otimes\mathbb R)/L$. Each native reflection fixes every label, so $L^*/L$ lies in the fixed set of $C$, and that fixed set has order $|\det(I-C)|=|E_n(1)|=k$. The labels are therefore **all** the fixed phases. On real coordinates the only fixed vector is zero, because $E_n(1)\ne0$. Waiting two laps adds nothing at even rank, where $\det(I+C)=\pm1$. At odd rank $\det(I+C)=0$: the integer vector $u$ given by the branch root minus $\alpha_3+\alpha_5+\cdots+\alpha_{n-2}$ satisfies $Cu=-u$. Every point of the circle $tu$ then returns after two laps, and generic points of it are not fixed by one.

**Extending the rung moves a label.** Embed $w$ in rung $n+1$ and run the native upper tick. The [handoff identity](#one-rung-up-or-down-which-way-does-a-state-point) with $h=w_t=(k-1)/k$ gives
$$C_{n+1}i(w)=i(C_nw)+w_t\beta\equiv i(w)-\beta/k\pmod{L_+}.$$
The label slips by $-\beta/k$. That slip has order $k$, because $\beta$ has new-tip coefficient one; at $12\to13$ it is a third of a turn. The marked end reflection removes it at once: $(C_{n+1}i(w),\beta)=w_t$, so $s_\beta$ returns $i(C_nw)$ and descent gives the lower tick.

Left alone, the unimodular $C_{n+1}$ permutes the finite grid $(\tfrac1kL_+)/L_+$, so the label does return. For $k=2,3,4,5$ the first return comes after $102$, $168$, $310$ and $3720$ upper laps. At that lap the new-tip coordinate is integral, and deleting it recovers $w$ modulo $L$: the label returns, not the state. The order of the first slip is not the return period. Active correction and passive recurrence answer different questions.

Both tests are in the same witness:
- `the_labels_are_every_one_lap_phase_and_odd_ranks_add_a_two_lap_circle`
- `a_fixed_label_slips_on_extension_and_returns_on_a_finite_grid`

## What gets back to the center?

The [center-impulse calculation](observation.md#what-gets-back-to-the-center) recovers the connected arm lengths and shows which modes a center reading misses. The [pickup and recovery sheet](observation.md) gives the minimal integral reading schedule on $T(1,2,c)$ and its proof over every field; on a two-arm path under uniform hopping, its [standing-mode rule](observation.md#standing-modes-on-a-uniform-open-path) tells a momentary zero from a permanently invisible mode and names the second pickups that remove the ambiguity. For equal short arms a hub-only checkpoint can keep the two pair sums; the [restoration rule](../../research/phase/salem/ladders.md#when-can-a-twin-arm-checkpoint-discard-two-words) gives the missing differences and parity condition.

## In Rust

`experimental::star::Star::new(a, b, c)` takes the arms in any order and refuses an arm of zero or a total above 64. `coxeter_law`, `short_law`, `ceiling_law`, `determinant` and `regime` return the objects above, with `Regime::Rotates`, `Regime::Balances` and `Regime::Grows`. `ceiling` returns the root above one of `ceiling_law` as a float: the star's own stretch and every `StarLadder::limit` with that shortest arm lie below it. `StarLadder` keeps the ladder view, and its `rung` is `coxeter_law` on the hyperbolic stars. Its `unity(c)` and `regime(c)` read every rung, the path at $c=0$ included. They give the same determinant and regime, read as [up or down at unity](../pump/unified.md#read-the-rest-back-the-label-the-fold-forgets). The tests (`cargo test --locked --offline --features experimental --lib star`) check five things:

- for every $a\le4$, $b\le5$, $c\le8$, the Coxeter law equals the characteristic polynomial of the integer reflection product, computed exactly by Faddeev–LeVerrier;
- the determinant equals the Bareiss determinant of $A$ and the law's value at $1$, and the ceiling identity holds coefficient by coefficient;
- for all arms up to $20$, the regime matches the classical list: $D$, $E_6$ to $E_8$ finite; exactly $\tilde E_6$, $\tilde E_7$, $\tilde E_8$ affine, each with a double root at unity; every other star hyperbolic, with `StarLadder::rung` agreeing;
- for $a\le4$ the short-arm root rises strictly with $b$ and stays within $10^{-6}$ of the ceiling at $b=40$;
- for every pair of short arms $a\le b\le3$ that grows, the power-iteration radius of the reflection product matches `stretch` to $10^{-12}$ for $c\le12$; the stretches rise strictly with $c$ and stay below `limit`, the root of `limit_law`; at $c=24$ the gap is under $5\cdot10^{-4}$, slowest on plastic's ladder ($4.9\cdot10^{-4}$) and $2.5\cdot10^{-7}$ on tribonacci's.

`StarLadder::new(a, b)` refuses $(1,1)$, whose rungs are finite $D_n$ groups; `rung(c)` refuses the finite and affine stars, $1/(a+1)+1/(b+1)+1/(c+1)\ge1$. Use `unreduced_limit_law()` when the coefficient list must retain the unity root. For the plastic ladder it returns $1-x^2-x^3+x^4=(x-1)(x^3-x-1)$, in ascending powers; `limit_law()` returns the cubic used in the Coxeter rung formula. Both have the same expanding root.
