# What can a grant checkpoint recover?

The [exact credit](../../proofs/credit/grant.md#proof) resumes **any** offer, not the request index or [delivery status](grants.md#did-b-get-paid). Fix the recipient order A, B, unit and epoch. On grid $D=2^{64}$ unless stated otherwise, an offer of $n$ units at represented share $P/D$ adds $nP$ to the unsigned word. From opening $b$, after any prefix with sum $S=\sum nP$:

$$b+S=DA+b',\qquad 0\le b'<D.$$

Here $A$ counts units paid to A; B gets the rest. `EVEN` starts at $D/2$ (half ties to A). A single unit pays A iff $b\ge D-P$. **Prefix cuts** at $-S\bmod D$, including zero, partition openings into half-open intervals of identical payments: each prefix total jumps only at its cut, and differences give the individual grants.

Count fixed-width bits, excluding shared menus, tables and policy. Distinguish a [restricted payment promise](#when-does-a-smaller-checkpoint-suffice) from [early reads of a lossless archive](#how-little-of-an-exact-record-can-i-fetch), [exit labels](#which-feedback-paths-can-run-in-any-order) from [travel times](#what-does-a-travel-deadline-add), and [merged totals](#can-disconnected-writers-recover-the-next-split) from [individual receipts](#would-withdrawing-an-earlier-offer-change-my-receipt).

## Where did the requests stop?

**A closing word identifies a group of positions, not a position.** From `EVEN`, unit shares $1/4,3/4,3/4$ give the opening word again after two requests. The next winner is B at the start, A after two.

Group positions $0,\ldots,L$ on a known tape by $S\bmod D$. Let $q$ count groups and $m$ be the largest size.

- Known opening and closing: save the position's rank in its group. Exactly $\lceil\log_2 m\rceil$ extra bits: no members differ on the word. Unknown opening: every position fits by subtraction. If replay from a known opening is cheap, save just the $\lceil\log_2(L+1)\rceil$-bit position instead of any word.
- Vary the opening: exactly $q$ payment sequences by the prefix cuts. Thus $qm\ge L+1$, equality only for equal sizes. Above $q=3,m=2$.

At fixed unit numerator $P$ the period is $M=D/\gcd(D,P)$ since $D\mid jP$ iff $M\mid j$. Count completed periods: $m=1+\lfloor L/M\rfloor$. For $L=D-1$, $q=M,m=D/M$: the two **separate** prices sum to 64 bits. Halves cost one for payments, 63 extra for position. At `Share::of(1, 2)` they cost 64 and zero: $3P=D-1$ gives [position](../../../tests/credit/checkpoint.rs) $3(b_0-b')\bmod D$ from opening $b_0$.

## Can two credits rejoin without changing a payment?

**Use the closest authorized offer to exact reunion. Stop before the first
grant it cannot match.** Suppose both openings $a,b$ are known, both recipients
are eligible, and each turn offers one unit. The comparator reveals share
numerator $w$ and the host permits live numerators in $[l,u]$, with
$0\le l\le w\le u\le D$. Only the offer may change, never a stored credit
or an earned payment.

Write $e=a-b$ and $b+w=Dq+c$ with $0\le c<D$. Live share $x$ matches
comparator payment $q$ exactly when $0\le c+e+x-w<D$; then $e+x-w$
is the next discrepancy. Choose $x$ by clamping $w-e$ to $[l,u]$:
lower the offer by at most $w-l$ if $e>0$, or raise it by at most
$u-w$ if $e<0$. Equality at the upper edge $D$ does not match: it
changes the winner.

Starting from nonzero $e_0$, sum the directional slack $s_i=w_i-l_i$
for $e_0>0$, or $s_i=u_i-w_i$ for $e_0<0$. On each matching prefix,
the chosen discrepancy is
$\operatorname{sgn}(e_0)\max(0,|e_0|-\sum_i s_i)$.
No other matching prefix can move farther toward zero before the sum
reaches $|e_0|$: subtracting the common grants leaves only the sum of
the share differences, each bounded by its slack. In particular, before
reunion every other discrepancy is on the same side of zero and at least
as large in magnitude. If the chosen successor falls outside $[0,D)$,
every other matching prefix would fail on that turn as well. Otherwise the
first prefix with enough slack gives exact reunion; after that, leave
offers unchanged. Equal openings need no repair.

On four cells, live opening 2 and comparator opening 0, two offers
$w=1$ with menu $[0,1]$ pay B twice when live uses 0 both times. They
rejoin at 2. Neither offer can do it alone; waiting for a single complete
correction changes the second payment if it keeps the ordinary share.
With eight cells the same ordinary tape pays B twice without any
repair; if there is no later use for equal credit, leave it alone.
Conversely, from $(a,b)=(7,0)$ on eight cells, $w=2$ with menu $[1,2]$
already fails: even the smallest live offer pays A. More slack on a
later turn cannot repair a missed payment.

Reunion requires total absolute share deviation at least $|e_0|$;
the choices above attain it, in grid units, by moving only toward zero.
That is not the number of changed offers. In the eight-cell example,
if the second $w$ and upper bound are both 2, waiting repairs on the
same turn with one changed offer instead of two, at the same total
deviation. Use the cheaper rule if only the paid prefix matters or the
host has a cheaper authorized correction. Equal shares alone translate
both words by the same amount modulo $D$, so they cannot rejoin unequal
openings. In the opposite-half example the menu $[0,D]$ allows an
override with nothing or all, matching the comparator's half payment
and exact successor. That changes entitlement, so permission and price
are separate from the grant equality.

[Replay](../../../tests/credit/credit_mirror.rs) with
`cargo test --locked --offline --test credit_handbook credit_mirror`.
The test enumerates legal offer strings on small grids, exercises
both real 64-bit boundary crossings and checks the next grant after
restoring the matched checkpoint.

### When does a dispatcher need the next permission before sending?

**One turn of permission preview suffices for two matching freezes.**
Both FIFO heads are eligible on every turn. Fix the ordinary unit share
at \(P/D\) with period greater than two, and start the live credit two
ordinary steps ahead of the known comparator. A permission allows an
endpoint offer (nothing or all) for the comparator's winner: it sends
the same head and freezes live credit. Use at most two such offers.
No credit writes, skipped turns, or intermediate shares are allowed.
This extends the [paid dispatch rejoin](../../proofs/acquisition.md#can-one-matching-send-also-restore-the-ordinary-credit)
to an advance of two ordinary steps.

Number turns from one and write \(w_t\) for the comparator's ordinary
winner. After \(f\) freezes the live ordinary winner on turn \(t\) is
\(w_{t+2-f}\). The period assumption means exact reunion takes exactly
two freezes, so horizons zero and one cannot rejoin. For \(n\ge2\):

- The first freeze \(i\) must be no later than \(L\), the first
  \(w_t\ne w_{t+2}\) capped at \(n-1\) (use the cap if none occurs).
- The second \(j>i\) must be no later than \(J(i)\), the first
  \(w_t\ne w_{t+1}\) after \(i\), capped at \(n\).

The deadlines include the mismatching turn: a permitted endpoint
can still send the right head then; a later permission cannot repair
that missed send. These bounds plus permission at \(i,j\) suffice:
ordinary offers match in each interval between freezes, and after
\(j\) the two credits are equal.

**Choose on arrival, not from the whole tape.** Up through \(w_{L+1}\)
the word has period two. If it is constant there, \(J(i)\) is the same
for all \(i\le L\); take the first permission and then the next by the
second deadline. If it alternates, any \(i<L\) requires \(j=i+1\):
freeze at the first observed pair of consecutive permissions. If
none was used before \(L\), use a permission at \(L\) and then the
first available one by \(J(L)\); at \(L\) the second freeze need not
be adjacent. If a deadline arrives without its required permission,
refuse there rather than issue an unmatched or unauthorized offer.
In the constant case a future-bit purchase changes no decision.

**Sixteen-cell control.** Take \(P=7\), live credit 3, comparator 5 and
four turns. The target is `BABA`. Permissions on \(\{1,2\}\) require
freezes on both; \(\{1,3,4\}\) requires waiting until turns 3 and 4.
The current permission is identical at turn 1. Preview after its offer
is too late. Without a rejoin requirement, ordinary offers match
through three turns at zero repair cost but mismatch on turn four.
On the six-turn extension, \(\{4,6\}\) works and \(\{5,6\}\) misses
the first deadline. At \(P=3\) with comparator credit 0, \(\{1,4\}\)
and \(\{1,5\}\) work with the same first freeze and no preview;
\(\{1,6\}\) misses the second deadline.

Each exact rejoin changes two offers, not two service decisions.
The share movement is \(P\) per forced B, \(D-P\) per forced A;
charge preview separately. A saved credit restores credit, not a
queue, undelivered packet, or receipt. The
[replay](../../../tests/credit/mirror_permissions.rs) enumerates
literal offer strings and checks the same rights through a restart,
with matching ordered FIFO identities and the next ordinary grant
on the native 64-bit grid:
`cargo test --locked --offline --test credit_handbook credit_mirror::permissions`.

### How far can a larger credit advance push the preview requirement?

For any credit advance \(k\ge3\), two individually feasible
permission schedules can require seeing \(2k-2\) future turns before
the first offer. This is a lower bound: the preview suffices on this
pair, not necessarily on every pair. For two freezes, the [one-turn
rule](#when-does-a-dispatcher-need-the-next-permission-before-sending)
still suffices.

Choose a power-of-two grid \(D\) large enough that
\(P=\lfloor(D-1)/k\rfloor>2r>0\), where \(r=D-kP\).
The period \(D/\gcd(D,P)\) exceeds \(k\), since
\(\gcd(D,P)=\gcd(r,P)\le r<P\). Start the comparator at \(3r\);
\(k\) ordinary steps leave the live credit at \(2r\). Each block
of \(k\) ordinary offers, starting at \(3r\), \(2r\), or \(r\),
sends \(B^{k-1}A\): the credit stays below \(D\) until the final
offer and that offer subtracts \(r\) from the opening credit.
After the third block the credit is zero and the next \(k\) sends are B.

Use horizon \(3k-1\). The early tape gives permission on
\(\{1,k\}\cup[k+2,2k-1]\). Exactly \(k\) freezes are needed:
after \(f\) freezes the live dispatcher is still \(k-f\) steps
ahead, and no nonzero lag at most \(k\) can give equal credit.
The early tape has only \(k\) permissions, so the first must be used.

- After freezing at turn 1, ordinary sends match on turns 2 through
  \(k-1\); at \(k\) the shifted word offers B and the comparator
  offers A, so freeze again.
- Turn \(k+1\) matches: live sees \(w_{2k-1}=B\). From \(k+2\)
  through \(2k-1\), the comparator wants B but live sees \(w_{2k}=A\).
  Every freeze holds that same live winner. The last freeze removes
  the lag, and the remaining ordinary sends match.
- On the late tape, remove permission at \(2k-1\) and add it at
  every turn from \(2k\) through \(3k-1\). Freezing at 1 still
  forces the same sequence, but now fails at the missing turn.
  Instead send ordinarily until \(2k-1\): the two words agree
  there because both lie in the three repeated blocks. Freeze on
  each of the final \(k\) turns to restore exact credit.

The tapes agree through turn \(2k-2\); learning the permission at
\(2k-1\) distinguishes them. At \(k=3,D=16,P=5\), compare
\(\{1,3,5\}\) and \(\{1,3,6,7,8\}\). Three future bits miss
the deciding permission; four see it. With no rejoin requirement,
ordinary offers alone match the whole \(3k-1\) horizon at zero preview
cost; yet one more ordinary offer sends a different head.
The [literal offer replay](../../../tests/credit/mirror_permissions.rs)
checks both rights tapes, the missed turn, and that service-only control:
`cargo test --locked --offline --test credit_handbook credit_mirror::permissions`.

## Predicting payments from partial information

### Can two auditors decide from one bit each?

Split a two-bit opening between two auditors. The high bit decides
a half, but a quarter pays A only on `11`. The high bit merges `10`
and `11`, the low `01` and `11`. The high-bit auditor needs one more
bit in the worst case; a third reader needs both independent messages.
A verdict is not a checkpoint: `10` and `11` both pay A at half but
leave `00` and `01`, so three quarters next pays B and A respectively.

**Same opening or successive payments?** Let $D=2^w$, $0\le h,k<D$.
The shares $(D-h)/D,(D-k)/D$ both pay A from the same opening iff
$b\ge\max(h,k)$. In succession they need $b\ge h+k$ since the first
win leaves $b-h$. Already $b=h=k=1$ separates these tests.

For $H(b,h)=[b\ge h]$, difference $H(b,h)H(b,k)$ along each threshold
axis (subtract the next column, zero at $D$). This isolates $[b=h=k]$:
one shared index. Independent suffix sums at the two auditors invert it.

Under [OpenAI’s planar tensor model, §1.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf),
each shared bit costs half the perimeter of its sites’ convex hull.
On a unit equilateral triangle, sharing both bits among the issuer and
both auditors costs $2(3/2)=3$. Sharing one different bit with each
auditor costs $1+1=2$ but loses independent access to the quarter answer.
Move one auditor between the other two sites a unit apart: sharing both
bits now costs $2(1)=2$. This prices the tensor, not network traffic.
[Replay the grants and both table conversions](../../../tests/credit/checkpoint.rs)
with `cargo test --locked --offline --test credit_handbook two_auditors`.

### What does a wrap preserve after the offer advances the credit?

**The same three cut ranks can describe different laws.** Write $N=2^w$
for the cell count and use the thresholds just above with $D=N$.
A native opening has bits $b\,2^{64-w}+\ell$. A legal unit offer has
$0\le h<N$ and share $(N-h)/N$. It pays A iff $b\ge h$ and moves to
$b-h\bmod N$, leaving $\ell$ unchanged. The zero-share offer $h=N$
is allowed as padding, not included as a table index.

The held double-win table has the two threshold differences above,
with either threshold $N$ padded by zero. The successive double-win
table is $S(b,h,k)=[b\ge h+k]$. Difference along the opening instead:
$S(b,h,k)-S(b-1,h,k)=[b=h+k]$, with $S(-1,h,k)=0$. Prefix sums
over openings invert this map; the held conversion uses two suffix
sums instead. The successive difference is the coefficient table for
multiplication in $R[x]/(x^N)$, including zero beyond the last cell.
The three flattenings of each table have rank $N$: use pairs of
equal indices for the diagonal, and pair each index with the other
input zero for multiplication. Nevertheless the tables are not
site-locally equivalent over $\mathbb C$ when $N\ge2$. The
multiplication slices for inputs $0,1$ are the identity and a nonzero
nilpotent shift. For the shared diagonal all slices are diagonal, and
normalizing by any invertible slice keeps them diagonalizable.
Under invertible maps on all three sites, the slice space is changed
by left and right factors, so normalized slices change only by
similarity. Equal ranks force invertibility for these dimensions.

**Keep the residue and the wrap count.** Insert a formal weight $z$
per wrap, not a new share. The coefficient of $x^b$ in
$x^h x^k$ modulo $x^N-z$ is $z^{\lfloor(h+k)/N\rfloor}$ at
$b=(h+k)\bmod N$, zero elsewhere. For a finite sequence, let its
threshold sum be $H=qN+r$. The product is $x^r z^q$. Combining two
records $(r_1,q_1),(r_2,q_2)$ reduces $r_1+r_2$ modulo $N$ and adds
$q_1+q_2+\lfloor(r_1+r_2)/N\rfloor$ in the exponent. Associativity
is Euclidean division of the sum, not a choice of order or batching.

Actual payments give a different count: if the opening is $b$,
closing cell is $c$ and $L$ unit grants paid B, telescoping the
updates gives $c=b-H+NL$. Thus $r=(b-c)\bmod N$ and
$q=L-[c>b]$. The correction is the terminal borrow, not another
grant. Keeping only the total cannot recover the ordered payments:
on four cells from opening 2, thresholds 1 then 3 pay A,B; reversing
them pays B,A with the same close. This conversion uses sealed
opening, closing and deficit data or a known offer tape. It cannot
certify an unrecorded intermediate payment or authorize replaying
a live one.

On a dyadic grid the two-input coefficient table contracts one
two-state carry per bit. Start carry at zero; for bits $h_i,k_i$
and carry $c_i$, require output bit $(h_i+k_i+c_i)\bmod2$ and pass
$c_{i+1}=\lfloor(h_i+k_i+c_i)/2\rfloor$. Close with $z^{c_w}$.
Only one carry path contributes for fixed inputs. Independent
bit products erase even $1+1$: on four cells they give zero
instead of two, and on two cells they drop the wrap weight.

For complex $z\ne0$, the $N$ roots of $x^N=z$ are distinct.
Evaluation there (an invertible Vandermonde map) makes the product
pointwise and therefore the tensor a shared index. In
[Arithmetic tensor geometry, §1 and Theorem 1.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf),
that index has planar value $\Delta\log_2 N$, where $\Delta$ is the
hull's half-perimeter. At $z=0$ the roots coalesce; this gives no
value for the singular law. Over $\mathbb F_2$ with dyadic $N$,
$(1+x)^N=x^N+1$, so substituting $1+x$ sends the truncated
generator to a generator of the cyclic law $z=1$. The basis of its
powers is unit triangular. Neither complex diagonalization nor
equal cut ranks imply an integral inverse or a wire bill.

[Replay](../../../tests/credit/carry_tensor.rs) with
`cargo test --locked --offline --test credit_handbook carry_tensor`.
It checks native transitions with nonzero low bits, both difference
inverses, multiple wraps and the exact characteristic-two substitution.

### Can equal ranks replace a shared index?

**No for $d\ge3$, even before pricing.** On the unit triangle compare
$Y=\sum_{j=1}^d e_j^{\otimes 3}$ with $U$, the sum of the three placements
of $e_1$ among two copies of $e_j$ for each $2\le j\le d$. Every site against the
other two has rank $d$: the rows have disjoint nonempty supports
($(j,j)$ in row 1 of $U$, $(1,j),(j,1)$ in row $j>1$).

Converting either way therefore needs invertible local maps, preserving
the possible ranks after contracting one site. $Y$ admits rank one.
For $U$ the functional $(a,v)$ gives
$\left[\begin{smallmatrix}0&v^\mathsf T\\v&aI_{d-1}\end{smallmatrix}\right]$.
A nonzero $v_j$ gives minor $-v_j^2$; otherwise every nonzero slice has
rank $d-1$. This excludes rank one for $d\ge3$, not for $d=2$.

The [spectral price, §1.2, p. 3](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf)
cannot increase under separate complex linear maps at the sites. Each
placement in $U$ shares a $(d-1)$-valued index along one edge. Taking
their direct sum and adding locally gives

$$P(U)\le\log_2(d-1)+\tfrac32\log_2 3,\qquad P(Y)=\tfrac32\log_2 d.$$

Doubling and exponentiating puts the bound strictly below $P(Y)$ when
$27(d-1)^2<d^3$. The first integer is **25**: at 24 the bound fails
($14283>13824$), at 25 it succeeds ($15552<15625$). The ratio
$d^3/(d-1)^2$ increases for $d>3$ and fails the test at 2 and 3.
At 64 the shared index costs 9. Even processing many independent copies
together cannot convert $U$ into the same number of copies of $Y$:
each spectral functional adds over copies. Keep the joint table, not
just its three ranks, to check a proposed replacement. This argument
does not price a protocol that sends messages between sites.

### Can a sum of local maps recover the shared index?

**22 summands for 64 labels.** Number from zero: $U$ contains the
permutations of $(0,j,j)$ for $1\le j\le63$. Each placement of zero
is one slice (a function of one index times a function of the others).
Separate real linear maps preserve this form. By [Tao’s diagonal lemma](https://terrytao.wordpress.com/2016/05/18/a-symmetric-formulation-of-the-croot-lev-pach-ellenberg-gijswijt-capset-bound/),
the shared diagonal needs 64 slices; $21\cdot3$ falls short.

For each triple of output labels (or remainder) assign each a different
site and distinct $j>0$. Map $e_0$ at its site and $e_j$ at both others
to that label, killing all unspecified vectors. Only the intended
placement survives, giving three labels per full summand.

**Slice counts need not multiply.** Restrict two copies to $(0,i,i)$
and $(j,0,j)$. The first two sites retain $j,i$ respectively; the third
keeps just equal pairs and outputs their common index. The resulting
diagonal needs 63 slices, not $3^2$.

For $n$ independent openings, group the $n$ inputs at each site.
Each supported triple of words has exactly $n$ zeroes. Assign it to
the first site with at least $n/3$ zeroes. For that site and word
use one slice: the word indicator times the table of assigned pairs.
There are at most $2^n$ choices of zero positions and at most
$63^{2n/3}$ fillings. Thus $m$ mapped powers give at most
$r=3m\,2^n63^{2n/3}$ slices. For $m=2^{o(n)}$ this falls short of
$N=64^n$ eventually, since $8\cdot63^2<64^3$.

**Approximation cannot rescue subexponential sums.** At each site project
orthogonally off the span of its single-index factors, killing every slice.
The target loses squared norm at most $r$: its rows at each cut are
orthonormal, so each projection alone loses the discarded dimension,
and the projections commute.
Squared error is at least $N-r$. For one opening use $r=3m$: keeping
63 labels with 21 summands attains relative error $1/8$; **less** needs
22. For many openings $r/N\to0$, so even zero is asymptotically optimal.

**A large divisible correction changes the test.** On the same unit
triangle write $Y^{\otimes n}=Z+G+E$, where $Z$ sums the $m$ mapped
powers, $2^b Z$ and $2^{-q}G$ are integral entrywise, $b\ge0,q\ge1$
are integers, $b/q\to0$ and $\|E\|_F/8^n\to0$. The projection need
not kill $G$. Instead [Corollary 1.2, first assertion](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf)
requires $\liminf P(Z)/n\ge9$. For each functional, take the product
before applying the maps, then add the $m$ blocks locally as above.
Uniformly, even after taking the supremum,

$$P(Z)\le n(\log_2 63+\tfrac32\log_2 3)+\tfrac32\log_2 m.$$

This is strictly short per copy for subexponential $m$.
Expanding each power into $3^n$ wire products would **not** qualify
for the corollary’s second assertion. Neither test applies to repeated
reads of one opening or to arbitrary messages between auditors.

### Can a small error hide a lost answer?

**Yes.** In one auditor’s equality table $I_r$, losing one match costs
only $1/\sqrt r$ relative Frobenius error. The missing unit is not even.

- **Ordinary error.** The [Eckart–Young minimum, pp. 214–216](https://doi.org/10.1007/BF02288367)
  squared error for real rank $k$ is $r-k$: $I_r-Z$ acts as identity on
  $\ker Z$, and every orthogonal rank-$k$ projection attains the bound.
  In two dimensions projecting onto $(1,0)$ or $(1,1)$ costs one
  but preserves different answers.
- **Congruence.** Integral $Z\equiv I_r\bmod 2$ has odd determinant.
  Neither projection qualifies (odd loss or fractional entries).
  Conversely $3I_r$ passes despite squared error $4r$ but fails modulo four.

Allow both errors: $I_r=Z+G+E$ with $2^bZ,2^{-q}G$ integral,
$b\ge0,q\ge1$ integers and $\|E\|_F\le\epsilon\sqrt r$, $0\le\epsilon<1$.
For integral $Z$, each nonzero error row costs at least one squared.
Delete these rows and corresponding columns: the remaining minor is
identity modulo two. Rank is at least $r-\lfloor\epsilon^2r\rfloor$;
erasing $\lfloor\epsilon^2r\rfloor$ diagonal ones attains it.

**With fractional bits**, use [OpenAI, Theorem 2.1, p. 6](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf).
Put $s=\operatorname{rank}(I_r-E)$ and $R=\operatorname{rank} Z$.
On the kernel of $I_r-E$, $E$ acts as the identity, so
$s\ge(1-\epsilon^2)r$. If $R\le s$, any nonzero order-$s$ minor $M$
of $Z+G$ satisfies

$$2^{q(s-R)-bR}\le |M|\le (1+\epsilon\sqrt{r/s})^s.$$

In the row expansion at most $R$ rows can come from $Z$ in a nonzero
term. That gives the power of two on the left. On the right, the product
of the singular values is at most their root mean square raised to $s$;
the submatrix has Frobenius norm at most $\sqrt s+\epsilon\sqrt r$.

**Clear denominators before taking residues.** Let $A$ be square,
integral except in at most $s$ rows with denominators dividing a positive
integer $d$. Multiply those rows by $d$, padding the determinant scale
to $d^s$. Do the same to $A+MB$ for integral $B$ and integer $M>1$.
Both scaled determinants are integers congruent modulo $M$. Don't
cancel factors shared with $M$. If $0<|d^s\det A|<M$, the other
determinant survives; equality fails for $d=1,A=[M],B=[-1]$.

[ScaledMinor.lean](../../../proofs/lean/ScaledMinor.lean) checks this
row expansion, strict test and endpoint on rationals. `Clears` permits
repeated row marks within budget. Not checked: machine arithmetic,
error budget or the norm estimate below. From the checkout root, run
`(cd proofs/lean && lean -DwarningAsError=true ScaledMinor.lean)`.

**Sixteen words, $b=1,q=8$: rank can first drop at error one.**
For $\|E\|_F\le1$ the general bound gives at least 13 after rounding.
The kernel argument gives a nonzero minor of $I_{16}-E$ of order 15
(16 for error strictly below one). At most four entries of $E$ are
nonzero since each half-integer error costs at least $1/4$ squared.
Scale the minor by $2^4$ as above. For the affected row errors of
norms $e_i$ padded to four, $\sum e_i^2\le1$ gives $\sum e_i\le2$.
Hadamard and arithmetic–geometric mean bound the magnitude by
$16\prod_i(1+e_i)\le16(1+2/4)^4=81<256$.
Thus the corresponding minor of $Z$ survives. Erasing one diagonal
one attains rank 15 at error one; the identity attains 16 below it.
Even full rank can change a match: halve the first diagonal entry.

**One bit changes which ranks are possible.** For $I_4$, modulus 256
and relative error below $1/255$, rank one needs **exactly 24 fractional
bits**. Indeed $s=4$. With $R=1$ and $b\le23$, the determinant would
have magnitude at least $2^{24-b}\ge2$ but less than $(256/255)^4<2$.

To attain the bound, take $Z_{ij}=2^{qi}2^{-qj}$ for $0\le i,j<r$.
Cancel its strict lower triangle with $G$ and its strict upper triangle
with $E$. The top right entry needs $b=q(r-1)$ bits. The matrix $Z+G$
is triangular with determinant one, and

$$\frac{\|E\|_F^2}{r}=\sum_{k=1}^{r-1}(1-k/r)4^{-qk}<\frac1{4^q-1}.$$

At $r=4,q=8$ this is less than $1/255^2$. But the first row of
$Z+G$ gives $1/256$ instead of zero at the second column. Even testing
for a nonzero entry would report a false match. Use the [exact grant
differences](../../../tests/credit/checkpoint.rs) for payments.

At $r=2^n,q=n\ge1$ the same rank-one product imitates an $n$-bit wire
but violates $b/q\to0$ in the many-copy bound (Theorem 1.1, Corollary 1.2).
The bound on the costliest wire product also requires $2^{o(n)}$
summands. Even an exact identity is a sum of $2^n$ rank-one diagonal terms.

### When does a smaller checkpoint suffice?

**After the last report, one bit buys halves forever. Before it,
[even the next half can need 64](#what-if-a-writer-has-not-reported-yet).**
Here the reader sees each offer and must reproduce payments, not debt.

Suppose only binary64 `owed() == 0.25` and two payments to B survive.

Write $b=3D/4+j$. At a quarter the binary64 spacings below and above are $2^{-55}$ and $2^{-54}$, or 512 and 1,024 grid steps. Both halfway cases round to the quarter by ties to even, so $-256\le j\le512$: **769 words**. Every one is possible. From `EVEN` offer A nothing, then $(D/4+j)/D$, one unit each.

- **No bits** for totals over each pair of one-unit offers at a quarter then three quarters. Each gets one and the word returns.
- **One bit** for every winner on that same tape. The order is `AB` if $j\ge0$, `BA` otherwise.
- **Ten bits** if you can change the next share after saving. Every adjacent pair has a separating offer by the [weight construction](../../proofs/credit/grant.md#proof). Save $j+256$.

Need the quarter's winner from the first bit of the full record? That bit splits the words 256 to 513. Nine more bits miss by one, so the record needs eleven. Allow **two** bits before paying and ten total suffice: the top two bits of the ten-bit index are `00` exactly for `BA`. If you are saving the display just to restart, keep `bits()` instead.

Start with the two words in [`Credit::owed`](../../../src/credit.rs): $3D/4$ and $3D/4-1$. At a constant numerator $P$ their cumulative grants first differ at the least positive $n$ with $nP\equiv D/4\pmod D$. A quarter separates them immediately. A half never does. For `Share::of(1, 2)`, $3P=D-1$. Multiply by three, invertible modulo $D$, to get $n\equiv D/4$. The first different winner comes **$2^{62}$ payments later**. Batching skips the wait.

**Indefinitely.** Let $S$ be the allowed `Share::numerator()` values, $g=\gcd(D,S)$ and $M=D/g$. Keep the top $\log_2 M$ bits. Write $b=gq+r$, $0\le r<g$. At numerator $gp$ the grant is $\lfloor(q+np)/M\rfloor$ and the next saved value is $(q+np)\bmod M$. The omitted $r$ never changes. If $M>1$, some reduced $p$ is odd, so its multiples visit every residue modulo $M$. Repeating that share can move any two different $q$ values to opposite sides of a grant threshold. Hence no smaller message works. The representation matters: a third via `from_fraction(1.0 / 3.0)` needs 54 bits; integer weights `1:2` need 64.

**Only the next $N$ one-unit offers.** Allow every sequence from $S$. Save the index of the last cut at or below $b$, and restore from the cut itself:

$$C_0=\{0\},\qquad C_{j+1}=C_j\cup\{(c-P)\bmod D:c\in C_j,\ P\in S\}.$$

These are exactly the [prefix cuts](#what-can-a-grant-checkpoint-recover)
through $N$, by appending one numerator at a time. Every internal cut
separates adjacent words on some prefix. Save $\lceil\log_2|C_N|\rceil$
bits. Resaving after $j$ payments buys only the remaining $N-j$.

At shares $1/8,3/8$:

| Promised answer | Interval starts in eighths | Fixed bits |
|---|---|---:|
| Next winner | 0, 5, 7 | 2 |
| Both winners, in order | 0, 2, 4, 5, 6, 7 | 3 |
| Only the total after exactly two offers | 0, 2, 4, 6 | 2 |

Two offers sum to 2, 4 or 6 eighths, so their totals jump at 6, 4 or 2.
The shorter prefixes add 5 and 7. Top two bits merge 4 and 5: $(3,1)$
pays `BA` versus `AB` despite equal totals. Two bits can encode the
next winner's interval but need not be the two high bits.
Replay the prefix groups with
`cargo test --locked --offline --test credit_handbook every_allowed_prefix_matters_not_just_the_last_total`.

For the integer third, $-3P\equiv1$. Group the cuts $-jP$ by $j\bmod3$. For $0\le N<D$ they form three sorted runs with starts $0,P+1,2P+1$ and lengths $\lfloor N/3\rfloor+1,\lfloor(N+1)/3\rfloor,\lfloor(N+2)/3\rfloor$. Skip empty runs. Count their entries through $b$ and subtract one to encode; subtract whole run lengths and add the remaining index to its run start to decode. Use wide counts. A million payments need 20 bits without a million-entry table. The [checkpoint replay](../../../tests/credit/checkpoint.rs) shows failure on payment 1,000,001. The ordinary eight-byte word has no deadline or menu restriction.

### What if the next share depends on the phase?

**Alternating thirds need one bit or all 64.** On $D=2^{64}=3P+1$,
`Share::of(1, 2)` gives numerator $P$. Follow it with its exact
complement, constructed from integer weights $(D-P,P)$. Every pair
returns the opening $b$. It pays `BA` below $D-P$ and `AB` from that
cut on. One bit suffices for every repetition, given the phase.

Round the second share independently with `Share::of(2, 1)` instead.
Its numerator is $2P$, one step smaller. After $j$ pairs, $1\le j<D$,
A has received

$$\left\lfloor\frac{b+j(D-1)}D\right\rfloor=j-1+[b\ge j].$$

Every adjacent pair of words separates. Even 0 and 1, once in the
same cell, now pay `BB` and `BA` on the first pair. Changing the
promise after saving the bit cannot recover the word.

**Count the cells.** Let a finite strongly connected graph specify the
legal one-unit offers. The caller knows the current vertex (phase)
and chooses an outgoing edge $i\to j$ with represented numerator
$0\le w\le D$. Choose a root and let $a_i$ be the weight of any one
path from it to $i$, reduced modulo $D$, with root potential zero. Set

$$g=\gcd(D,\{a_i+w-a_j:\text{edges }i\to j\}),\qquad
K=|\{-a_j\bmod g:\text{vertices }j\}|.$$

At **each** phase exactly $N=K(D/g)$ credit states are necessary and
sufficient for all ordered winners from arbitrary openings. Save
$\lceil\log_2 N\rceil$ bits, apart from the phase, graph and shared
tables. A single vertex with all offers as loops gives the unrestricted
menu calculation above.

Indeed, closed walks at a vertex give a subgroup modulo $D$:
concatenation adds, and repetition supplies inverses. Their weights
are multiples of $g$ by telescoping. Conversely, append a common return
to the two root paths of weights $a_i+w$ and $a_j$ modulo $D$.
Subtracting gives the edge discrepancy. At any other vertex, insert
those walks into a trip to the root and back and subtract again. Thus
the subgroup is exactly the multiples of $g$. Paths from $i$ to $j$
fill $a_j-a_i+g\mathbb Z$ modulo $D$: telescope for inclusion and
prepend a closed walk for the reverse.

A prefix of weight $S$ pays A $\lfloor(b+S)/D\rfloor$ in total.
Its only possible internal jump is at $-S\bmod D$. Including the empty
prefix, the cuts at $i$ are therefore the $K$ progressions
$a_i-a_j\bmod g$, each repeated $D/g$ times. Every internal cut has
a witnessing prefix. Between cuts all prefix totals agree, hence so
do their differences, the individual payments.

**Run the counter.** Sort just the $K$ distinct residues $-a_j\bmod g$.
Repeat this list every $g$ in both directions, numbering zero as cut
zero. Let $F(x)$ index the last cut at or below $x$. Start with
$K\lfloor x/g\rfloor$ and add the zero-based predecessor index of
$x\bmod g$ in the list. The rank and the increment for an edge are

$$r_i(b)=F(b-a_i)-F(-a_i),\qquad h=r_j(w).$$

Since $F(x+g)=F(x)+K$ and $a_i+w-a_j$ is a multiple of $g$,
$r_j(b+w)-r_i(b)$ is constant in $b$; evaluate at zero to get $h$.
Also $r_j(x+D)=r_j(x)+N$. Divide $r_i(b)+h$ by $N$: its quotient
is the actual payment to A and its remainder the next rank. This
includes exact ties and $h=0,N$ for $w=0,D$. Store one potential
per vertex and optionally one increment per edge, not a table over
the word space. Use wide arithmetic: $N$ itself can be $2^{64}$.

Without a return path, cells can merge. On fourths, let edges of
weights 1 and 2 lead to separate sinks with only zero loops. The
fork needs cuts 0, 2, 3; each sink needs only zero. And with a known
root opening but an unknown past walk to a known phase in the strongly
connected case, only one coset of $D/g$ words is reachable, all
distinguishable since every cell has width at most $g$. Saving a rank
neither [identifies an unknown opening](#how-many-honest-payments-find-an-unknown-opening)
nor certifies settlement.

Compare the [counter](../../../tests/credit/phase_rank.rs) with full
winner and successor tables on small grids and replay both thirds
on the native word:
`cargo test --locked --offline --test credit_handbook phase_rank`.

### When do returning policies need the whole credit word?

**Two returning policies can still require all 64 bits.** On a dyadic
grid $D$, let the active policy offer $a,D-a$ on alternating out and
back phases; the other policy uses $b,D-b$. Both numerators are interior
and odd. Given $s$ future switches allowed before a grant without
changing its phase, the exact alphabet has
$2\min(s+1,D/\gcd(D,a-b))$ labels. Count only credit: the caller carries
the active policy, current phase and **remaining** rights separately.

Write the initial phase as $e$ (0 out, 1 back), $\delta=a-b$, and
$a_j$ for the active numerator after $j$ switches. If switch $i$ occurs
in phase $e_i$, a prefix ending in phase $f$ has displacement

$$f a_j-e a+\delta(e_1-e_2+\cdots+(-1)^{j-1}e_j).$$

Without switches a grant is the change in the potential “phase times
numerator,” modulo $D$. A switch changes that potential without
advancing credit, giving the alternating correction. Any sequence of
switch phases and either final phase can be reached: insert a grant
to change phase or a full pair to keep it. For $f=0$ the correction
coefficient covers every integer from $-\lfloor j/2\rfloor$ to
$\lceil j/2\rceil$. For $f=1$, replacing $a_j$ by $a$ shifts that
interval down one when $j$ is odd, giving
$[-\lceil j/2\rceil,\lfloor j/2\rfloor]$. For each $f$ the ranges nest,
so $j=s$ already covers every cut from earlier stops. The negatives of
the two displacement ranges have opposite parity. Each is an orbit
segment of length $s+1$ with period $D/\gcd(D,\delta)$, including period
one for identical policies. Zero is present (the empty prefix).
For any two openings straddling a newly reachable cut, choose the
switch phases and final phase that reach it. Their cumulative payments
differ on this prefix, so at least one ordered grant differs.

Rank an opening by counting the cuts through it and subtracting one.
For a segment of residues $r_i=(c+i h)\bmod D$, the difference
$\lfloor(c+i h+D-B)/D\rfloor-\lfloor(c+i h)/D\rfloor$ counts $r_i\ge B$.
Sum by Euclidean floor sums, or count the congruence class directly
when the segment covers its period. No cut table is needed. A decoder
can take the smallest opening at the saved rank and then replay and
re-rank after each legal grant. With $D=2^{64}$ and $a,b=1,3$, saturation
starts at $s=2^{63}-1$: each parity is full, the rank is the credit
word, and only the **alphabet count** needs more than 64 bits.

In eighths with $a,b=1,3$, the counts are 2, 4, 6 and 8 at $s=0,1,2,3$.
Openings 1 and 2 agree without a switch. Offer $1$, switch on the back
phase, and offer $5$: the first opening pays `BB`, the second `BA`.
Switching only between completed pairs leaves zero displacement per
pair, so only zero and the two possible out cuts remain. From a back
restart the first grant is forced; the two later cuts are pulled
back by that grant, one agreeing with zero, again at most three classes.

The [replay](../../../tests/credit/switch_budget.rs) compares ranks,
next payments and successor ranks with ordinary `Credit::grant` and
finite table refinement. Run
`cargo test --locked --offline --test credit_handbook switch_budget`.
The checkpoint predicts payments on all legal continuations; it
does not identify the original word, pay for diagnostic offers, or
certify receipt delivery. Raising the switch allowance can invalidate
an existing code; a restart cannot silently renew a consumed right.

### How many honest payments find an unknown opening?

**On $m^2$ cells with increments 1 and $m$, the worst specified pair
needs $2m-2$ payments. Identifying an unknown opening needs $3m-3$
with feedback, or $m^2-1$ on a fixed list.** The host chooses freely
repeatable one-unit offers, sees truthful winners in order and cannot
reset the issuer. Each question pays someone. Knowing the menu does
not mean knowing the opening, and predicting a payment does not issue it.

Take $N=ab$ cells numbered from zero, $a,b\ge2$. Share $p/N$ adds
$p\in\{1,a\}$ to the cell modulo $N$, paying A on wrap and B otherwise.
For dyadic $N$ dividing $2^{64}$ this identifies the high cell, not the
unchanged low bits. Other grids here are ideal. If available, save
`Credit::bits()` instead: no probes, exact restart. Neither result
certifies delivery or the request index. Refused commands are not moves.

* **Specified pair.** Reaching displacement $qa+r<N$, $0\le r<a$,
  costs $q+r$: exchange $a$ singles for one large step; extra laps
  cannot help. Every pair has a separating prefix cut. Cells 0 and 1
  require displacement $N-1$, the worst cost $C=a+b-2$.
* **Fixed list.** Each prefix adds at most one cut. Repeating 1 visits
  all $N-1$ internal cuts in as many payments.
* **Feedback.** Try up to $k<b$ large steps until A wins. On that win
  the current cells are the bottom $a$; another $b-1$ large steps move
  them to the top. On $k$ misses the top $N-ka$ remain instead.
  Scan either top interval with singles: its first wrap, or none in
  width minus one payments, identifies the cell.

The optimal worst cost is

$$\min_{0\le k<b}\max\{k+C,\;N-1-k(a-1)\}
= C+\left\lceil (a-1)(b-1)/a\right\rceil.$$

For necessity follow B replies until displacement $S$ first reaches
$N-a$. It cannot exceed $N-1$. If the path used $k$ large steps, its
last one could have paid A and left all bottom $a$ cells, including
the hard pair. That costs at least $k+C$; for $k=0$ use the original
pair. On the miss branch $w=N-S\le a$ cells remain. If $w>1$ their
bottom pair needs displacement $w-1$ modulo $N$, hence at least
$w-1$ singles by reduction modulo $a$. Adding the payments already
made gives the second bound. Round the intersection of the two integer
cost lines up in $k$: the rising line increases by just one per step.
At $(a,b)=(2,4)$ stop after two large misses, not three: the deadlines
are 4, 6 and 7. Interleaving $1,2,1,2$ can leave the hard pair after
four payments, costing eight in all.

**Other menus.** Let $d(s)$ be the shortest number of offers reaching
displacement $s$ modulo $N$. A generating menu still admits a fixed
list of length $N-1$. Start with the singleton path at zero. When adding
a generator, take one translated copy of the old subgroup path per
coset in the enlarged subgroup, stepping from each endpoint by the new
generator to start the next copy. This visits each displacement once.
Otherwise an unreachable cut leaves its adjacent openings inseparable.

For feedback keep just two widths: $L_t,H_t$ are the largest bottom
and top intervals solvable in at most $t$ payments. Start both at one.
Keep the previous widths and maximize over $0<s<N$ with $z=t-d(s)\ge0$:

* if $H_z\ge N-s$, offer $L_t$ the width $\min(N,N-s+L_z)$;
* if $L_z\ge s$, offer $H_t$ the width $\min(N,s+H_z)$.

At the first informative payment a bottom interval sends $N-s$ cells
to the top and the rest to the bottom. A top interval sends $s$ to the
bottom and the rest to the top. The common prefix costs at least $d(s)$.
Conversely execute a shortest word, even if earlier replies distinguish
some cells: the cumulative payment still gives the split. Smaller
intervals inherit the strategy. An uninformative move can be essential:
with only 1 on six cells the bottom pair needs four misses before the
separating grant.

The [replay](../../../tests/credit/identification.rs) compares both
widths with decision trees on actual successor sets, then checks the
rectangles and `Credit::grant` at both edges of each dyadic cell:
`cargo test --locked --offline --test credit_handbook honest_`.

### How many damaged winner reports can identify the opening?

**128 opening cells and one possibly false winner need 255 fixed reports, or
256 if the tape must return the credit.** Fix the one-unit offers in advance.
The issuer applies every offer once and carries the true credit throughout.
The observer gets the ordered winners with up to $t$ flipped reports and $e$
known erasures. The offers, issuer state and report positions are not damaged.

On $N\ge2$ cells, an offer at share $p_j/N$ advances the opening by $p_j$
modulo $N$. For a dyadic $N$ dividing $2^{64}$ these are exact `Credit` offers;
they recover the high-bit cell, not the unchanged low bits. Other $N$ here
describe an ideal grid. Let $q_j=-\sum_{i\le j}p_i\bmod N$, with $q_0=0$.
For openings $x<y$, the cumulative A totals differ by one precisely when
$q_j\in(x,y]$. Subtract consecutive totals: a winner differs exactly when
the indicator changes. The Hamming distance is the number of walk edges
crossing that interval, or equivalently its complement.

**Every such cut needs at least $d=2t+e+1$ crossings.** Erasing $e$ positions
leaves two candidate words differing in at least $2t+1$ positions, so no
reply can be at most $t$ flips from both. Conversely, when a pair differs
in at most $2t+e$ places, erase up to $e$ differences and split the rest
between the two words. One received word now has both explanations.
Count acquired reports, not copies or reruns on guessed checkpoints.

**Sharp fixed lengths.** Each singleton is an interval cut or its complement
(for zero), so each vertex needs degree at least $d$ after ignoring self-loops.
At most the start and end of the walk can have odd degree; none do on a closed
walk. Summing degrees and dividing by two gives the minimum
$\lceil d/2\rceil N-(d\bmod2)$ with no return required, and
$\lceil d/2\rceil N$ with return. To attain these bounds, repeat any available
coprime step for $\lceil d/2\rceil$ circuits. Each circuit enters and leaves
every proper interval. For odd $d$, drop the last edge if return is optional.
For a one-short closed control with all grid offers allowed, combine the
final two steps modulo $N$. The walk still closes but bypasses one vertex,
whose crossing count drops by two.

The degree bound does not certify an arbitrary tape. On four cells, steps
`3,1,3,3,3,1,3` give singleton degrees `3,4,4,3`, yet openings 1 and 3 pay
`1010101` and `1011101` (1 means A). Erasing report four makes both words fit
exactly; flipping it makes one look like the other's honest word.

At 128 cells, use one circuit at $1/128$ followed by one at $127/128$.
Every opening returns with 128 grants to each recipient; dropping the final
report still corrects one flip. [Freely placed arcs](../../proofs/acquisition.md#how-many-arcs-locate-one-misplaced-unit)
need 192 reports under the same error model, but can choose both endpoints
of each arc: a grant inherits one endpoint from the previous cut. For
[sealed interval totals](scales.md), the analogous distance counts distinct
acquired reports crossing a separating cut of the boundary graph. A unit
shift of prefix totals on one side witnesses the distance when independent
integer cell ranges can realize it. That graph need not be one walk, and its
query endpoints, not the cyclic order of candidate credit cells, choose the
separating cuts.

Replay actual credits, closing words and damaged transcripts with
`cargo test --locked --offline --test credit_handbook winner_tapes::`.

### What if I can change the offers after reading winners?

On 128 credit cells with every grid share available and at most one
false winner report, the exact worst-case numbers of one-unit grants are:

| When reports can change offers | No return required | Return the exact credit | Return and balance service |
|---|---:|---:|---:|
| Never (fixed tape) | 255 | 256 | 256 |
| Once (two fixed lists) | 31 | 32 | 32 |
| After each grant | 11 | 12 | 13 |

Balance means that A actually gets $\lfloor r/2\rfloor$ of the $r$
payments on **every** path. The fixed and two-list return constructions
already do this. With full feedback, restoring the credit and splitting
service 6:7 takes one more payment than just restoring the credit.

[Freely placed arcs on a stationary mark](../../proofs/acquisition.md#how-many-arcs-locate-one-misplaced-unit)
need 192, 26 and 11 under the same report error model. A grant inherits
one cut from the last grant. The issuer always carries the true credit;
only its reports can lie. The reader knows the shares it issues, not the
true opening or winners.

**One pause.** Use sixteen offers at $3/16$. In cyclic order of the
first-list positions by cumulative displacement, each block of eight
opening cells has a distinct triple of consecutive A reports. A clean
reply leaves just its eight clean openings. A damaged triple has two or
four A reports and can come from at most two triples, leaving at most
sixteen spent openings (no lie left). For the next list, contract the
gaps between surviving openings, representing the wrap gap by cut zero
(the first list returns to zero). Visit all gaps in a circuit. Each pair
of candidates differs twice or more per circuit. Use two circuits less
one edge for eight clean openings; one circuit less one edge suffices
for up to sixteen spent. Pad unused offers with zero shares to make the
second list fifteen grants.

For a returning second list use full circuits. A gap permutation pays
one A per ascent: the share numerator from gap $g$ to $h$ is
$(g-h)\bmod128$, and the numerators sum to 128 times the ascent count.
Start at zero, visit the next $w-1$ gaps in increasing order and the
rest in decreasing order, then return to zero, to pay $w$ A. The first
list pays three A; the two eight-gap clean circuits pay six and seven
more, a sixteen-gap spent circuit pays thirteen, and an eight-gap spent
circuit pays seven with six full-share and two zero-share offers to
fill the list. Thus all 32 grants return the opening word and pay 16:16,
regardless of the false report.

**Why shorter lists lose.** With $k$ first grants there are at most
$k+1$ clean runs of constant winner words. For a run of $a\ge2$ openings
the contracted second walk must correct a lie on those openings alone.
It needs at least $2a-1$ grants, or $2a$ for return, since the initial
and final cuts of the second walk are then in the same gap of the run.
For a second list of at most $b$ grants, the run cap is
$\max(1,\lfloor(b+1)/2\rfloor)$, or $\max(1,\lfloor b/2\rfloor)$ for
return. Multiplying by $k+1$, at 128 cells the only budgets not excluded
with $k+b\le30$ (or $31$ for return) are $k=15$ and $b=15$ (or $16$),
with sixteen runs of eight. The last cut must be new. Its neighboring
runs differ only in the last report. An honest first reply on one run
therefore leaves eight clean and eight spent openings. Neighbor pairs
around the contracted circle require $3,2,1$ incident cut ends according
as both, one or neither opening is clean. The fourteen within-run gaps
and two joining gaps require $7\cdot3+2\cdot2+7=32$ ends. Fifteen
grants cannot supply them. Sixteen could only meet the requirements
exactly, but fourteen of those degrees are odd and a returning walk has
none.

**Read after each grant.** At $r$ remaining offers give a clean opening
$r+1$ possible reply strings and a spent opening one. Split the live
openings in current credit order so that the weights of the two next
states are closest; choose the shortest prefix on ties. A reply's
matching side contributes $r-1$ extra per clean opening and one per
spent opening, on top of a common base of one per clean opening
anywhere. Update disagreements with the delivered report, but rotate
*all* retained candidates by the applied share. The replay identifies
every one of 128 openings in eleven grants for every lie position or no
lie. Ten cannot suffice: $128(10+1)>2^{10}$ reply strings would have to
fit. At sixteen cells seven grants would force exact halves of the
remaining transcript count. The first cut leaves eight clean then eight
spent openings in current order, or the reverse. At the second cut a
prefix with $c$ clean and $s$ spent would need $8+5c+s=32$. One of the
counts must be zero or eight, and no actual prefix meets the equation.
Eight grants work here despite seven for freely placed arcs.

**The last returning grant cannot identify the opening.** On any common
prefix with two survivors, if one is clean it can mimic the other's last
report. If both are spent, their actual A counts differ from the observed
count by $\pm1$, but differ from each other by at most one on the known
prefix of shares. They must therefore be equal. A final returning
share fixes the total A count to the sum of the issued numerators divided
by 128, so both must pay the same last winner. The opening has to be
known before that step. Append a complementary share to return after
the eleven adaptive reads, ignoring the last report for choice of
opening. This preserves all 64 bits of credit, not the recipient
history; unlike the 32-grant list it need not pay equal totals. Keeping
the original word is cheaper if it is already available. Neither return
nor report correction revokes a delivered payment.

#### How much service must the remaining grants provide?

On $N$ cells, returning with exactly $k$ A payments requires total
numerator $kN$. At any prefix subtract the applied numerators to get
the remainder $R$. A live current cell $u$ needs exactly
$\lfloor(R+u)/N\rfloor$ more A payments. With $r$ grants left, clip
each proposed numerator to

$$[\max(0,R-(r-1)N),\;\min(N,R)].$$

This preserves every feasible split. A winner removed at the upper
limit would have needed zero A payments; a winner forced by the lower
limit needs all $r$. The interval keeps the remainder payable and
forces it to zero at the end, even after identification.

**Honest reports.** If all candidates need $k$ A payments, the capacity
is $\binom r k$. There are only that many winner words. Give B a low
prefix of at most $\binom{r-1}k$ candidates and A the remaining high
suffix of at most $\binom{r-1}{k-1}$. Any such cut is available, and
clipping preserves it. Recurse on the observed branch. At $k=0,r$
there is just one possible word, including the empty word at $r=0$.

**One false report.** A clean cell agrees with every report; a spent
cell disagrees once. The same applied sum allows at most two adjacent
true payment counts. With clean cells present and needing $k$ more A,
spent cells therefore either all lie above them needing $k+1$, or all
below needing $k-1$. With none clean, the spent counts must agree.
Reflect $(u,p)$ to $(N-1-u,N-p)$ and exchange A and B to put spent
cells above; this complements the winner even at the cut and reflects
the next cell too.

Let $F(r,k,c)$ be the largest number of high spent cells supportable
with $c$ clean cells. Fewer candidates are always easier: delete them
and keep the same rank cuts on survivors. An impossible population is
not capacity zero. With $c=0$ use $\binom r{k+1}$; with $k=r$ allow
at most one clean and no high spent. This includes the terminal test.
Otherwise maximize the following feasible allowances:

* **$j>0$ clean get A.** All old spent get A too. On a reported B,
  the $j$ become low spent, the old spent disappear and $c-j$ remain
  clean. After reflection require $F(r-1,r-1-k,c-j)\ge j$.
  On a reported A the $j$ are clean; the other $c-j$ join the old
  spent above them. This permits $F(r-1,k-1,j)-(c-j)$ old spent.
  Require $k>0$ and a nonnegative result.
* **No clean get A.** Those old spent getting B can number up to
  $F(r-1,k,c)$. On a reported A only spent cells remain: those getting
  A and all $c$ newly spent, each needing $k$. This permits another
  $\binom{r-1}k-c$ old spent. Add the two allowances only when both
  are feasible.

These exhaust the possible cuts. In each case the old spent can be
placed on the required side by cutting in current order. Winners wrap
to the bottom; the clipped share realizes the chosen split. Empty
reports impose no constraint. The table prices a plan, not a checkpoint:
the reader still needs live positions, which are clean, and the remaining
entitlement to issue the next offer.

Counting report words alone is optimistic. Each opening gives $k$
distinct reports of weight $k-1$ by flipping one of the A wins on its
honest path, and $r-k$ of weight $k+1$ by flipping a B. Later offers
can change but the actual quota cannot. Different first errors produce
different strings; distinct openings need disjoint strings. Thus for
$0<k<r$ the two weight classes bound the opening count by
$\lfloor\binom r k/(1+\max(k,r-k))\rfloor$. For $(r,k)=(11,5),(12,6),
(13,6)$ this gives 66, 132 and 214. The largest feasible clean counts
are only **56, 106 and 180** on ideal grids. No quota through twelve
grants fits 128. At thirteen the [balanced replay](../../../tests/credit/balanced_tapes.rs)
returns the full word and pays 6:7 on all 1,792 opening and error paths.
It also compares the table with direct grant search on small grids.

`cargo test --locked --offline --test credit_handbook winner_tapes::adaptive_tapes`
replays both low-bit extremes of each cell, including false first and
last reports and padding.

### Can this checkpoint outlast its promise?

**Compare the extremes.** For a decoded interval $[l,h]$ (original
menu and horizon), the first possible disagreement is the first new
cut in $(l,h]$. Its prefix ends paying B from $l$ and A from $h$.
Words in one width-$g$ cell never separate; otherwise repeating an
odd reduced numerator separates them within $M-1$ offers.

**On the actual tape use one grant.** Write $l+nP=qD+u$,
$0\le u<D$, span $s=h-l<D$. Offsets add at most $s$ to $u$.

| Low remainder test | Possible payment → new inclusive interval |
|---|---|
| $u+s<D$ | $q\to[u,u+s]$ |
| $u+s\ge D$ | $q\to[u,D-1]$ or $q+1\to[0,u+s-D]$ |

This is `next.bits().checked_add(s)` after `low.grant(n, share)`.
On overflow stop **before** paying. Otherwise advance on commitment.
Only the batch total is certified. Since $P\le D$, even a carry pays
at most $n$; for $n<D$ the dividend fits two words.

If the issuer already paid, use [`CreditRange`](../../../src/experimental/grants.rs)
with inclusive ends: `grant(...).certain()` needs one branch;
`after(amount)` selects the reported branch or refuses an impossible
amount. Each surviving remainder identifies one opening given the payment.
Without a report keep both branches. At $D=8$, half on $[3,5]$ gives
$0\to\{7\}$ or $1\to\{0,1\}$; taking the hull invents five words.

For the displayed quarter, two halves safely pay `AB`. Only numerators
$D/4-512\le P<D/4+256$ split the range next. A quarter leaves the top
256 words after B or bottom 513 after A; three quarters then pays the
other side. Repeating this pair never narrows either branch.
Replay `cargo test --locked --offline --test credit_handbook displayed_quarter`
and `cargo test --locked --offline --features experimental-grants --test credit_handbook credit_range_a_late_receipt`.

**A relative cut forgets the old origin.** For $w$ words starting
at $l$, `share_for_cut(k)` offers numerator $D-l-k$ for $0<k<w$.
At offset $x$ the dividend is $D+x-k$, independent of $l$.
B leaves the first $k$ at the top, A the rest at the bottom, in order.
After `after(paid)` width and last winner suffice to cut again;
a singleton can continue but has nothing left to distinguish.

**Read the opening by paying.** From a wholly unknown word, reading
$j$ leading bits in $j$ unit reports forces halving: each child has
only $2^{j-1}$ reply strings left. Start at half. At $i=2,\ldots,64$ offer $2^{-i}$
after B or $1-2^{-i}$ after A (`range.share_for_cut(1_u64 << (64 - i))`).
The midpoint wraps, so A reads one and B zero, high first; the low
$64-i$ bits stay fixed. At 64 A leaves zero and B leaves $D-1$.
That last bit suffices to resume but fits $2^{63}$ openings.
Without adaptation each prefix adds at most one cut. Reading $j$ bits
needs $2^j-1$ grants, attained by repeating $2^{-j}$ (seven vs three
for eighths). These probes change service.

**When does the last winner matter?** Start with the bottom 37
sixty-fourths and the [plastic cuts](../recursive/two/splits.md#the-question-starting-from-nothing)
below. Halving need not be optimal with [unequal receipt times](../recursive/cost-cut.md#can-the-price-change-after-every-answer):
either tree reaches the same middle 12 in four ticks.

| Tree | Middle payments | Live range | Next half | Offer for a $7+5$ cut |
|---|---|---|---|---|
| $16+(12+9)$ | `AB` | top 12 | A | $5/64$ |
| $(16+12)+9$ | `BA` | bottom 12 | B | $57/64$ |

Common offers preserve the word difference modulo $D$. Matching
**both** next payment and word requires equal dividends, so the host
must allow the bottom entitlement to exceed the top by $52/64$.
The last column does this at every offset; the end can then be forgotten.
Offering $12/64$ at the top and zero at the bottom matches only the words.

To compare the words without paying, use `top.rebase(word, bottom)`.
It preserves the offset and rejects unequal widths or a word outside
the source. If the route is gone, [one extra bit can cover a whole
collection of live words](scales.md#can-a-live-word-carry-its-own-address).

Replay the allocation-free reader:
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook credit_range`.

**Which deadline failed?** Let $8\le m\le 2^{62}$ be a power of two.
In steps of $D/(4m)$ allow $P=m,Q=m+1$. One-payment codes start
at $0,3m-1,3m$. Restore each left end.

| What must agree with the restoration? | First possible failure | One shortest sequence |
|---|---:|---|
| Every code, including the first | 2 | Two $P$ offers split the first code at $2m$ |
| Every word in the last code | 4 | Three $P$ then one $Q$ split it at $4m-1$ |
| Just the original $3m+1$ in that code | $m$ | One $P$ then $m-1$ copies of $Q$ |
| Every word in the middle code | Never on this menu | One grid cell, even when it contains many words |

After $n$ offers including $j$ copies of $Q$, the displacement is $nm+j\bmod 4m$. To split the last code it must lie strictly between zero and $m$. For $n<m$, since $0\le j\le n$, this requires a multiple of four offers and $j>0$. To separate $3m$ from $3m+1$ it must equal $m-1$, first possible at $n=m$. That longer deadline is unsafe once only the code remains.

Four $P$ offers instead return the last code unchanged.
[Replay](../../../tests/credit/checkpoint.rs): `cargo test --locked --offline --test credit_handbook checkpoint`.

### How little of an exact record can I fetch?

**A million integer thirds: send 20 bits for winners alone, or store
65 and fetch 21 to retain the opening.** A payment code cannot simply
be extended. At deadlines two and three, code zero restores zero in
both two-bit codes. Its interval shrinks from $[0,P+1)$ to $[0,1)$:
word one qualified but pays `BBA`, not `BBB`.

Give each opening a distinct $W$-bit record. Read from the front with
shared layout and menu, no other opening information. Save intervening
displacement separately to resume. A $d$-bit prefix holds **at most**
$2^{W-d}$ words. For a guaranteed stop at depth $d$, each payment cell
of size $a_i$ needs its own prefixes. Assign these and number originals
in their suffixes. Thus the exact test is

$$\sum_i\left\lceil a_i/2^{W-d}\right\rceil\le 2^d.$$

With $W=64$ every prefix fills. Even the first third can need all 64:
the $P$ openings paying A are odd in number. At a million, only the three
run ends are nonsingletons. For $W=65$, reading 20 needs 1,524,287
of 1,048,576 prefixes; 21 needs 2,048,576 of 2,097,152. For any $K$
cells reading $j+1$, $j=\lceil\log_2 K\rceil$, works: before rounding
the sum is $2^j$ and rounding adds less than $K$.

**Stop separately per opening, $W=64$.** For uniform words, mean reads
sum the fractions still undecided at depths $0,1,\ldots$ for bits or
$0,8,\ldots$ for bytes. A size-$a$ cell holds at most $\lfloor a/B\rfloor$
whole prefixes at depth $d$, $B=2^{64-d}$. One permutation attains
every bound at every deadline on a known menu: start from single words,
pair equal blocks within each cell from finer partitions to coarser,
leaving the binary expansion of each size. The root is one block.
Label siblings zero and one; no later join breaks an earlier block.
This ignores layout construction and lookup cost.

At a million thirds this raises two-bit stops from a quarter to three
quarters, but lowers mean bytes only from 1.011765 to 1.003922.
If the host fetches whole records, keep the ordinary word.

For one cut ordinary high bits already attain this bound. Only the block straddling the cut needs another bit. At the integer third the cut is odd: two words need all 64 bits, but the mean is $\sum_{d=0}^{63}2^{-d}=2-2^{-63}$. **If you often start at zero, beware the rearrangement.** A half offer from `EVEN` leaves zero. Its high bit settles the first third. After three thirds the cell sizes are $1,P,P,P$ with $P\equiv1\bmod4$. Every optimal packing at depth 62 leaves just one mixed block of four: zero and one word from each other cell. One pays A first, so zero must read at least 63 bits for that first winner. Pair zero with a B word to attain 63.

**Offers arriving one at a time.** Retain the prefix and common
displacement; refine until every opening agrees on all winners so far.
Across the four quarters of openings, two quarter offers give
`BB BB BA AB`; a quarter then half gives `BB BA BA AB`. Each tape can
average $3/2$ bits. Their only one-bit stopping halves overlap without
coinciding, so no permutation attains both.

For **any fixed tape independent of the opening**, ordinary order costs **less than two extra mean bits** against a layout chosen knowing the tape. Each interval of size $a$ loses at most one whole prefix at each $B\le a$: align its left edge, wasting less than $B$. Each loss costs $B$ more openings another bit. Summing powers of two through $a$ gives less than $2a$; sum over cells and divide by $D$.

Nearly two are unavoidable even if the writer knows the length and both shares. Set $L=2^{18}, m=2^{19}, G=D/(mL)$. Offer numerator $G$ for $\delta$ turns, $0\le\delta<L$, then $LG$ to a million turns. In units of $G$, the cuts are zero, $kL-\delta$ for $1\le k<m$, and the final $\delta$ positions. There are at least $m-1$ large steps. At $B=2^jG$, $1\le j\le18$, all middle cells divide exactly. A writer who knows the shift leaves at most the two ends, fraction $1/m$, undecided.

In **any** fixed permutation, the least and greatest words of a prefix span at least $B-1$ steps. Excluding the least and including the greatest gives at least $2^j-1$ consecutive multiples of $G$. Each of the first $2^j-1$ is a cut for a different shift modulo $L$, splitting that prefix. Average over shifts and sum over these depths. No other depth beats the informed writer. Some tape therefore costs at least

$$\sum_{j=1}^{18}\left((2^j-1)/L-1/m\right)=2-20/L-18/m>1.999889$$

extra mean bits. The [replay](../../../tests/credit/archive.rs) checks the pairing on every order of cuts in eighths and the shift argument even for scattered prefix groups.

**Choose the deadline after writing.** One layout per menu suffices with 65 stored and at most **six** extra bits read above each deadline's separate minimum. For level $j$ take the finest cut partition with at most $2^j$ cells. Later deadlines only add cuts, so these partitions nest. Read $\min(W,j+r)$ bits for allowance $r$.

Count required prefixes backwards from level $t=W-r$, where each word needs its own record. In each parent cell pair up the prefixes its children require, rounding an odd count up. This is both necessary and sufficient: a shorter prefix has two extensions and may serve only one parent. Equivalently, place words in order, aligning each new boundary first needed at level $j$ to the next available multiple of $2^{\max(0,t-j)}$. Each parent packs its children left to right with only the final half-slot possibly empty.

Total demand satisfies $T_t=D$, $T_j\le T_{j+1}/2+2^{j-1}$ since each cell costs at most half a slot in rounding. Thus $T_0\le\lfloor D/2^t+t/2\rfloor$. For $W=65,r=6$ that is 61 of 64 available prefixes.

Five cannot work for every menu. With weights `u64::MAX:1`, cuts arrive in order $0,1,2,\ldots$. Set aside word $D-1$. By payment $2^j-1$, another $2^{j-1}$ words have become singletons, for each $j=1,\ldots,64$. Each needs an exclusive prefix by depth $j+5$. Padding shorter records if needed, these disjoint prefixes consume $\sum_{j=1}^{64}2^{j-1}2^{-(j+5)}=1$ of the space. Nothing remains for the last word.

For integer thirds only three cells can still split once all runs appear.
Counting backwards with five extra bits needs 33 of 32 prefixes at 68
stored, **32 of 32 at 69**. [Replay both sides of the cuts](../../../tests/credit/archive.rs):
`cargo test --locked --offline --test credit_handbook archive`.

### Private shared state for scheduled grants

Keep the [preview deadline and ordered grants](grants.md#what-does-the-preview-deadline-cost-in-disclosure).
Now let the sender and dispatcher retain a common private draw before
the notice arrives. The public still sees the same preview and issues.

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

The individual ceiling follows from the
[minimum-support argument below](#can-equal-shared-states-replace-a-short-block).
For two states it is also sufficient.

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

#### Can equal shared states replace a short block?

**Not one ticket short with three or more states.** For the binary
preview let \(q=\lceil m/h\rceil\), and allow exactly \(q\) shared values
of masses \(p_s>0\). Every value must satisfy \(p_s\le h/m\), even with
independent private coins at the dispatcher. But if \(m=qh-1\),
\(q\ge3\) and \(h\ge2\), the uniform law fails despite satisfying that
ceiling. A biased law of \(q\) states works: take \(q-1\) blocks of size
\(h\) and one of size \(h-1\), sampled in proportion to size.
For \(q=2\) the equal law works by splitting the boundary ticket; if
\(m=qh\) the equal law works by packing full blocks.

**The individual ceiling.** The prefix rows at the absolute cap
have rank \(q+1\). Choose a basis from the rows with supports \(T_i\).
They cover \(d>qh\) owners, so each has an exclusive owner, and the
union of any two supports exceeds \(h\). The exclusive coordinates
make the coefficients of every nonnegative row in the basis
nonnegative; the size bound then forces each row onto one direction.
Sum rows along each direction, and multiply by \(m\) to obtain
\(u_{ij}\), with \(\sum_i u_{ij}=1\) for each owner \(j\).
The public direction probabilities are \(y_i(S)=\sum_{j\in S}u_{ij}/m\).
Swapping exclusive owners in a notice shows that the affine span of
\(y\) is the entire probability hyperplane.

In state \(s\), let \(a_s,b_s\) be the dispatcher's distributions on
directions conditional on the two symbols. They do not depend on the
notice. Each direction can vanish, by omitting its entire support
from a notice. Hence each symbol must be used somewhere and the two
distributions have disjoint supports. If \(f_s\) is the sender's
probability of choosing the \(a_s\) symbol, then
\[
y=\sum_s p_s[b_s+(a_s-b_s)f_s].
\]
The \(q\) difference vectors must be independent, since \(y\) spans
dimension \(q\). Thus \(f_s=c\cdot y\) for an affine functional (its
constant can be added to every coefficient of \(c\)). In particular,
\(c\cdot(a_s-b_s)=1/p_s\). On any notice avoiding an \(a_s\) direction,
\(f_s=0\). Choose such a notice with the exclusive owner of any other
direction, then exchange that owner for the exclusive owner of the
avoided direction. Nonnegativity of \(f_s\) shows that the coefficient
of the avoided direction is maximal. The \(b_s\) directions likewise
have minimal coefficients, by using \(f_s\le1\). The two extrema
therefore differ by \(1/p_s\). Any two notices differ by at most \(h\)
owner exchanges. Going from a notice forcing zero to one forcing one
changes \(c\cdot y\) by at most \(h/(mp_s)\), proving the ceiling.

**Why the equal law fails.** With one ticket short, the \(q+1\) supports
are either disjoint with one short support, or all full with one owner
shared by two supports. A full unshared direction has \(h\) tickets.
If both arms of a state contain one such direction, compare the notices
avoiding those full supports. Each avoided owner lies at the respective
coefficient extreme, so the change from zero to one is exactly
\(h/(mp_s)\). This would force \(p_s=h/m>1/q\).
The same argument applies if one arm contains both overlapping
directions and the other contains a full unshared direction: the
shared owner's ticket is split only among coefficients at one extreme.

So each state has a singleton arm on a deficient direction. Its
ticket mass must be at least \(m/q=h-1/q\), because some notice
forces the whole state onto that arm. At most one deficient direction
has this much: two overlapping directions together have \(2h-1\)
tickets, strictly less than \(2m/q\) when \(q>2\). In the disjoint
case the short direction is already too small. In the overlap case
all states must share the same singleton arm. Avoid any other
direction: every state that lists it must send its entire mass onto
the common arm. Since \(2m/q>h\), at most one state can list it.
There are \(q\) other directions and \(q\) nonempty other arms,
so each direction has just one provider. Any full unshared direction
needs \(h/m\) probability when its entire support is in the notice,
more than its only provider's \(1/q\).

At seven owners with five early issues, the necessary per-state
ceiling is \(2/5\). Three equal states each pass that ceiling but
fail together; masses \(2/5,2/5,1/5\) reach posterior \(1/15\).
The [ordered replay](../../../tests/credit/shared_preview.rs) checks
the biased installation and uses a separate finite arm-capacity check
for the obstruction. The shared-state support bound is not a bound
on the number of fresh private coins or on shared entropy.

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

## Grants that pass through several splitters

### Which feedback paths can run in any order?

**Balance predicts exits. Acyclic last sends certify the visit counts.**
Fix each splitter's share, credit and two destinations. From finite
queues on a finite network, take any available unit, `grant(1,…)` and
deliver once to the selected queue or exit. Units are interchangeable;
no new arrivals. The host guarantees delivery, not the word.

Every input drains iff every site reaches an exit by positive shares.
Otherwise a trapped unit cannot leave. In an infinite run a site fires
infinitely often on every positive edge. Bounded queues propagate this
to an exit, contradicting finite supply.

For one input check proposed nonnegative visit counts by one
`grant(count,…)` per site (when representable):

1. Count equals initial supply plus incoming sends.
2. Draw each used site's last send (A iff the closing word is below
   $P$, i.e. the addition wrapped). These arrows must be acyclic.

This adapts [Friedrich and Levine's stack argument, §3](https://arxiv.org/html/1006.1003v2#S3)
to empty queues instead of occupied sites. No legal run can first exceed
a balanced count: all incoming prefixes are then at most their proposed
totals, so the queue is empty. Thus balance alone ensures termination
and any two legal completions bound each other. Last sends in a completion
point strictly later or out. Conversely subtract the legal counts from
the proposal. The excess sends balance internally, with none left for
exits. If any exist, following their last edges stays in the excess and
finds a cycle. This proves the test and the uniqueness of each exit total.
It certifies neither payment order nor a labelled unit's path.

**A false lap can survive every exit test.** With unchanged routing,
append another run to a balanced report. The combined counts balance
on the combined input; subtracting the common first exits gives the
same future exits as legal service. Yet on a ring with A exiting,
B forwarding clockwise and one unit per site at half from `EVEN`:

| Visits per site | Exits per site | Closing word | Next local winner |
|---|---|---|---|
| One, legal | 1 | 0 | B |
| Two, fictitious lap | 1 | `EVEN` | A |

Changing a share can even change exits. On two sites set the first
share to zero after one global event. Serving it first pays both exits;
serving it second pays only the other exit.

**Find the batch on a ring.** Cut one link. Guess $x$ returning units,
pass once around, adding each local supply, and call the final forwarding
count $F(x)$. One more input adds zero or one forward at each site, so
$F(x)-x$ drops by zero or one. Bisect for its first nonpositive value:
that first equality gives the legal counts by the bound above. Overlarge
local offers stay overlarge at higher guesses. At most 64 trials and a
final pass suffice for `u64` counts; refuse if no representable solution.
For a short queue just fire it. For a self-loop exiting at share $1/2^{64}$
from word one, a single unit takes `u64::MAX` firings; word zero needs
one more.

**If only exit labels matter, how many states remain?** On a ring of
at least two sites let the reduced exit shares be $p_i/d_i$ strictly
between zero and one, $q_i=d_i-p_i$. Keep the high $\log_2 d_i$ bits
$r_i$ of each word: the low bits never change or affect a send.
Whenever all $r_i\ge p_i$, subtract $p_i$ everywhere. This undoes one
unfunded forwarding lap, preserving all future exits by the same balance
argument. Repeat until some $r_i<p_i$. Exactly

$$M=\prod_i d_i-\prod_i q_i$$

states remain. **Repeated offers at site zero alone distinguish them all.**
Every payment leaves its exit site below threshold. In a return after
$t>0$ payments, each site has made a multiple of $d_i$ visits. So exactly
$q_i/d_i$ of its visits forwarded. Site zero's count is therefore
$t\prod_i d_i/M$, forcing odd $M$ to divide $t$. The orbit must visit
all $M$ states before repeating.

Even watching **any one exit** (paid or not) suffices by the score
test below. Score that exit one and the rest zero. Every site's score lies strictly
between zero and one, so forwarding and exiting have different scores.
Site zero alone reaches every phase by the orbit calculation. With
just one exit even its label is constant.

**Can a later deadline need a smaller checkpoint?** Yes. Keep this
ring of $n$ sites, all reduced openings possible. Repeatedly inject one
unit at site zero, drain it before the next, and charge one tick per
send, including the exit. Read whether one fixed site paid and whether
the trip took at most $h$ ticks. The same $h$ applies to every trip.
For two quarter-share sites:

| Deadline $h$ | 0 | 1 | 2 | 4 | 6 | 8 |
|---|---:|---:|---:|---:|---:|---:|
| Restart states | 7 | 10 | 12 | 10 | 8 | 7 |

Group openings in chains $r^*,r^*+p,r^*+2p,\ldots$ without wrapping,
where $r^*$ is the reduced state after undoing all possible laps.
Starting one step lower forces one full forwarding lap to reach the
next opening. All members therefore pay at the same site and leave
identical words after the first trip, but each step up saves $n$ ticks.
Different bottoms are already distinguished by the exit stream. Thus
keeping the **first duration** as well would require all $\prod_i d_i$
states. A single deadline adds just one state per chain whose bottom
is late and top is on time.

Count visits $v_i$ to site $i$ in the first $h$ sends if all forwarded.
The trip is late exactly when $r_i+v_i p_i<d_i$ at every site. This
leaves a box of widths $c_i=\max(0,d_i-v_i p_i)$. Inside it, nonbottoms
have every $r_i\ge p_i$, and nontops have every $r_i<q_i$. Subtract
late tops from late bottoms; the box volumes cancel. The exact count is

$$
M + \prod_i\min(c_i,q_i) - \prod_i\max(c_i-p_i,0).
$$

For the quarter pair, `(1,1)`, `(2,2)` and `(3,3)` take five, three
and one ticks. Changing $h$ from two to four separates the first pair
but merges the last. Retaining **both** flags refines either record
(15 states). Moving a threshold replaces an observation; waiting longer
for an unchanged sealed report can only add availability. Neither rule
stops service at the deadline.

**Where should $K$ comparators go?** Keep their flags together for
the same completed trip, alongside the watched exit. Fixed deadlines
$n,2n,\ldots,Kn$ maximize the number of distinguishable openings:

$$
\prod_i d_i-\prod_i\max\{d_i-(K+1)p_i,0\}.
$$

Each threshold cuts at most one link of a chain. Its fastest member
exits within $n$ sends: otherwise adding $p$ would still fit the box.
Every step down takes exactly $n$ more sends, so the proposed deadlines
cut the first $K$ links from the fast end of **every** chain, or all
its links if shorter. A chain of length $a$ thus leaves
$\max(a-K-1,0)$ links uncut, the minimum possible. Count those links
by their lower openings $r$: $r+(K+1)p$ must still fit in the box.
That gives the subtracted product. All openings separate for the first
time at $K=\min_i\lfloor(d_i-1)/p_i\rfloor$, when this box empties.

The quarter pair gives 7, 12, 15 and 16 states for $K=0,1,2,3$.
Repeated deadlines buy nothing. Ordered flags give at most $K+1$
patterns, not $2^K$ independent choices; they split each exit class
only up to its size. This can match an exact duration for restart
without measuring a timestamp. It neither accelerates a trip nor
describes interrupting it while credit is still in flight.

[Replay](../../../tests/credit/ring.rs) every opening against literal
queue transitions and all nonconstant deadline subsets on small rings:
`cargo test --locked --offline --test credit_handbook feedback_ring_deadline`.

### Which credits survive a branch?

**Two exits can require every acyclic state, even when their fractional
totals agree.** Let a hub send A left and B right at half. Each arm
exits on A at the same reduced share $p/d$ strictly between zero and one,
and returns B to the hub. Offer one unit at any named site, drain, and
report only which arm paid. This needs exactly **$2pd$ checkpoints**.
Merge the exit labels and one suffices.

Write the reduced words as $(b,l,r)$, hub first. Its last arm is left
for $b=0$, right for $b=1$. If that arm's word is at least $p$, undo
the two last sends: subtract $p$ there and flip $b$. Repeat. Store the
bit, the last arm's word below $p$ and the other word below $d$. This
is an exit checkpoint, not a receipt: $(0,p,0)$ reduces to $(1,0,0)$,
reversing the hub's next local grant.

**Why every remaining state matters.** On any finite draining network
as above with strictly interior shares, score the exit labels by numbers.
Assign each site the weighted mean $h_i$ of its destinations' scores
using its represented share. If the two destination scores differ at
**every** site, then all acyclic reduced states are distinguishable
when the host can offer at every site (or any set acting transitively).

* Undoing any cycle of last sends preserves future exits by balance:
  replaying it is a balanced report for zero input. Undoing cycles
  terminates. Otherwise some site backs through its whole period
  infinitely often, propagating to an exit, which cannot be on a cycle.
  A legal payment preserves acyclicity: used arrows lead later or out,
  unused ones cannot form a new cycle.
* Any acyclic target is reachable. Choose visit counts giving its words
  modulo each $d_i$ (each $p_i$ is odd). To make the required supplies
  nonnegative, send one **fractional** unit from every site, splitting
  by the shares on every pass. The total visits are rational: for internal
  routing matrix $P$ they are $\mathbf1^T(I-P)^{-1}$, since some fixed
  number of passes loses a positive fraction from every starting site.
  This convergence also gives the unique scores above. Scale these visits
  to whole multiples of the local periods. Adding this vector leaves
  words fixed and increases every required supply by the same positive
  integer. The last-send test now certifies the target. Offers commute
  on states by balance and uniqueness, so each acts by a permutation:
  its nonempty image is closed under every offer and hence is the whole set.
* Put $V=\sum_i (r_i/d_i)(h_{A_i}-h_{B_i})$. A local grant increases
  $V$ by the site's score minus the chosen destination's. Thus a payment
  adds the starting score minus the exit score. Two states paying alike
  under every common continuation keep a constant difference in $V$.
  Either can be driven to the maximum, so this difference is zero.
  The unique maximizing corner is acyclic: each last arrow points to
  the lower score, strictly downhill. Driving one there therefore brings
  both there, and permutations cannot merge distinct starts.

Score left one and right zero. The hub and arms have scores
$1/2,(d+p)/(2d),(d-p)/(2d)$, so $2dV=pb+l-r$. Modulo one, $V$ just
adds the offered score; the arm scores generate all $2d$ residues
since $d+p$ is odd. Even the **unrounded** $V$ can tie. At $p/d=3/4$,
$(0,0,1)$ and $(0,1,2)$ both give $-1/8$. Offer left: the first
returns through the hub and pays right, the second pays left immediately.

#### What if every unit starts at the hub?

**Only $2+2p(p-1)$ exit records remain, independent of $d$ at fixed
$p$.** With arms at $3/4$ or $3/8$, both need 14 records instead of
24 or 48. The all-site argument above cannot drive an arbitrary start
to its maximizing corner using only the hub. For instance at $3/4$,
$(0,0,0)$ and $(0,0,1)$ both alternate right, left forever. Offer
one unit at the left arm instead: the former pays left, the latter right.

**Count the gaps.** Ignore waits. The hub alternates visits even
across payments, so group slots into left-right pairs. Both residues
advance by $p$ modulo $d$ per pair. Their difference $\delta$ (right
minus left) just before a pair stays fixed. At a left exit write $a<p$
for its new residue; the right arm has not yet taken its slot. Its
residue is

$$y=(a+\delta-p)\bmod d=a+\delta-p+d[a<p-\delta].$$

The next left exit, $m$ pairs later, has $a'=a+mp-d=(a-d)\bmod p$.
The right arm has had exactly $m$ sends between exits, so its number
of payments there is

$$\frac{y+mp-y'}{d}=1+[a<p-\delta]-[a'<p-\delta].$$

Over $d$ pairs each arm pays $p$ times and the slot state returns.
All $p$ left residues occur once by coprimality. For $\delta=0$ or
$\delta\ge p$ every gap is one: just the two alternating streams.
This includes every start when $p=1$.

Otherwise $h=p-\delta$ lies in $1,\ldots,p-1$. Subtract one from
the cyclic gaps to get the first differences of a nonconstant binary
sequence. They determine it uniquely: the additive constant must put
its minimum at zero. Its weight recovers $h$. It has no shorter cyclic
period: a translation preserving the proper residue interval $[0,h)$
must fix its unique entering boundary, and the step $-d$ generates
all residues modulo $p$. A period of the exit word must take left
exits to left exits and preserve those gaps. Hence the least period
is $2p$, with $2p$ distinct rotations for each of $p-1$ weights.
All occur: choose any left post-exit $a$ and the displayed $y$,
an acyclic start with hub bit zero. Advancing around its cycle also
visits every right post-exit rotation, with bit one.

**Update without a table.** Orient the calculation by the last paying
side (hub bit), calling its residue $a$ and the opposite one $y$.
Recover $\delta=(y+p-a)\bmod d$. Store that bit and code zero for
alternation, otherwise $1+(h-1)p+a$. A fixed-width record needs
$1+\lceil\log_2(1+p(p-1))\rceil$ bits; the host keeps $p,d$.
Flip the bit on every alternating step. Otherwise compute $a'$ above:

* If $a\ge h>a'$, the gap is empty. Pay the same side and replace $a$ by $a'$.
* Else pay the opposite side and flip the bit. Its first successful
  residue is $(y-d)\bmod p$: use $a+p-h$ if $a<h$, else $a'-h$.
  Replace $h$ by $p-h$ since swapping the leading arm shifts the
  pairing by one slot and changes $\delta$ to $(p-\delta)\bmod d$.

This reproduces paying sides only, not paths, time or delivery. The
[replay](../../../tests/credit/hub.rs) compares entire classes and
successors with literal `Credit` drains for every reduced interior
share on grids 2, 4, 8 and 16. Run
`cargo test --locked --offline --test credit_handbook feedback_two_arms_need_every_acyclic_checkpoint`.

### What does a travel deadline add?

**On a line, exits need $n+1$ states. Adding travel time needs $2^n$
for arbitrary starts, $n+1$ for acyclic starts.** Put a half-share `Credit` at each
site $1,\ldots,n$. A sends one step right, B one step left. These
[alternating routers](https://arxiv.org/abs/0801.3306) use just the high
bit: write `R` or `L` for the **next** send. Each request starts one unit
at a chosen site $i$ and drains to $0$ or $n+1$ before the next request.
Charge one tick per send. A deadline asks whether the unit arrives by
that tick, not whether to interrupt it.

Let $x$ be the travelling position and $r$ the number of `R`s. Each
step flips one arrow, so

* $x+r$ stays fixed. Starting with $r$ rights, exit left iff $i+r\le n$.
  Subtract the exit position from $i+r$ to get the new count. Distinct
  counts put the exit threshold at distinct sites or boundaries.
* $x^2+2\sum_{j:\mathrm R}j$ increases by exactly one. On a left exit
  every visited site last sent left (otherwise it was visited again).
  Thus a prefix now points right and the rest is untouched. Exactly $i$
  left arrows changed, and the farthest visited site initially pointed
  left or the walk would have gone farther.

So for initial left positions $p_1<\cdots<p_{n-r}$, set the first $p_i$
arrows to `R` and charge

$$T(i)=2\sum_{j=1}^i p_j-i^2.$$

Reflect sites and directions for a right exit. Conversely the exit menu
gives $r$, and successive differences of $T(i)+i^2$ starting at zero give
every $2p_i$. Thus any two distinct words differ on **one** possible
request, even if the host asks only for the exit and a deadline comparison:
put the deadline one tick before the later arrival.

**Undoing cycles gives a sharp upper bound, not a clock.** A cycle of
last sends is exactly an adjacent `LR`. Undo it to `RL`. Sorting leaves
the unique acyclic word with that count, all rights first. It stays
sorted under the prefix or suffix update, so the count now suffices even
for timing. It maximizes each left time at $i(2r+1)$, and likewise by
reflection on the right. More precisely, let $I$ count all pairs with
an `L` before an `R`. Sorting decreases the position sum of rights by
$I$. By the tick identity, on any common request tape the sorted start
charges exactly $2(I_{\rm start}-I_{\rm end})$ extra ticks. Each update
only removes such pairs. If $n-r>0$, injecting at $i=n-r$ removes them all.

`LRR` and `RLR` both exit right in one tick from 3. From 1, `LRL`
and `RLL` exit left in one and three ticks: only `RLL` misses tick two.

Replay [literal queues, false laps and exit codes](../../../tests/credit/reports.rs)
with `cargo test --locked --offline --test credit_handbook feedback`.

## Concurrent requests and withdrawals

### Can each writer know its split in one turn?

**Yes, for separately funded offers.** Keep one `AtomicU64`.
`Credit::from_bits(0).grant(n, share).1.bits()` gives displacement
$d=nP\bmod D$. `phase.fetch_add(d, Relaxed)` returns this writer's
opening $b$; use `Credit::from_bits(b).grant(n, share)` even if another
writer has since moved on. Keep the offer: `ALL` and `NOTHING` both
have zero displacement.

To withdraw once at the original inputs, `phase.fetch_sub(d, Relaxed)`
returns the current word $b$. Debit the grant $a$ from predecessor
$u=(b-d)\bmod D$ and its complement $n-a$. Then $b-nP=u-Da$;
telescoping gives the net split, word and next grant for omission with
other inputs fixed in modification order.

From `EVEN` two unit halves pay `AB`. Reversing the first now debits B,
not A as immediate reversal would. Subtracting its receipt leaves B paid;
restoring its opening pays A next instead of B.

Relaxed orders arithmetic, not payload publication, funding, duplicate
prevention, crash recovery or delivery. On targets with 64-bit atomics
[delay one receipt and check all prefixes](../../../src/credit/atomic_tests.rs):
`cargo test --locked --offline --lib credit::atomic_tests`.
No timing or wait-freedom guarantee.

### Can the forward grant also compute the debit?

**Reflect the carry bits, not the weights.** For the word `b` returned by `fetch_sub`, call `let (debit, r) = Credit::from_bits(!b).grant(n, share);`. The new word is `!r.bits()`. This uses the original share and needs no second read. Write $R(b)=D-1-b$. If $u$ is the predecessor and $a$ the debit, then

$$u+nP=Da+b \quad\Longleftrightarrow\quad R(b)+nP=Da+R(u).$$

The debit forces the reflection. One unit at `Share::of(1, u64::MAX)` advances one bit. Any relabelling that runs this step backwards must satisfy $R(b-1)=R(b)+1$ modulo $D$, hence $R(b)=R(0)-b$. Only $b=0$ borrows, so the reflected step must cross there: $R(0)=D-1$. Ordinary modular negation restores the same predecessor but debits at 1 instead of 0.

Plot word $b$ at $x_b=(b+\alpha)/D$, $0\le\alpha<1$. The same division gives $x_u+nP/D=a+x_b$: every offset preserves the motion and the number of crossings. But $x_b+x_{R(b)}=(D-1+2\alpha)/D$ is an integer only at **cell centers**, $\alpha=1/2$. Only there does circle inversion $x\mapsto -x$ give the right debit. No center lands on an edge. Every word is still reachable by one-bit steps, and `Credit::EVEN` still means zero debt.

Alternatively, advancing at the exact complement $D-P$ gives $n-a$ crossings and word $u$. Swapping weights need not produce that complement: after one unit at `1:2` from word zero, `2:1` ends at $D-1$ instead of zero. The next one-bit offer pays the wrong side in the [replay](../../../src/credit/atomic_tests.rs).

### Can disconnected writers recover the next split?

**Merge entitlements, not grants.** Two independent halves from `EVEN`
both pay A, but together split one each. Each writer keeps separate
issued and withdrawn totals of $(n,nP)$ using `Share::numerator()`.
Only the issuer may withdraw a live offer, once at its original inputs.

Take fieldwise maxima per writer. Complete nonforking reports form a
chain in all four fields; duplicates and reordering cannot matter.
Torn reports, forks or slot reuse break this. A strictly increasing
revision selecting the latest net pair also works; maximizing net fields
alone resurrects cancellations.

Subtract per writer before summing: gross sums may overflow. Apply
the opening division once to net units and entitlement. This gives
totals and next credit for every order of fixed surviving offers,
not the receipts. [Replay](../../../tests/credit/reports.rs) with
`cargo test --locked --offline --test credit_handbook reports`.
Running and net unit totals must fit `u64`; entitlement plus opening
then fits `u128`, tight for maximum units of `ALL` at maximum word.
Refuse a wider view, keeping reports for a possible withdrawal.

**Locked survivors need [actual counts](../../../tests/credit/withdrawal.rs).**
From `EVEN`, four halves pay `ABAB`. Withdraw two by label. Every
row reports $(4,2D)$ issued and $(2,D)$ withdrawn and replays as `AB`.
With survivors locked but new units freely assignable, how can the
host reach the totals for continued half offers?

| Survivors | One new half: target (2,1) | Two: target (2,2) |
|---|---|---|
| `AA` | B | both B |
| `BB` | impossible: even A leaves (1,2) | both A |
| middle `BA` | A | one each |

The middle case already matches totals although both receipts differ.

### What if a writer has not reported yet?

Suppose the reader will learn a shift $r$ exactly, but the sender must encode $b$ **before** knowing it. With no second message, the next half asks whether $(b+r)\bmod D\ge H$, where $H=D/2$. For any $x<y$, choose the same pending one-unit offer in both histories:

* If $y-x\le H$, set $r=(H-y)\bmod D$. The closing words are $H-(y-x)$ and $H$.
* Otherwise take $r=-x\bmod D$. They close at $0$ and $y-x$.

Use `NOTHING` for zero or weights $r:(D-r)$ otherwise. Both additions wrap or neither does. Even the merged grants agree, yet the next half pays different recipients. Thus all 64 bits are necessary. After the merge only the high bit matters for continued halves.

For a restricted set of possible shifts, count distinct **rows of answers**, not intervals. Let $L$ give the [settled interval index](#when-does-a-smaller-checkpoint-suffice). Save the row of $L((b+r)\bmod D)$ over allowed $r$ by its index among distinct rows. Equal rows suffice; unequal rows supply a separating report and prefix. This prices only payments **after** the merge with no other information about $b$.

For example, allow shifts by any number of quarters and pay at $1/16$. Only starting sixteenths 3, 7, 11 and 15 can pay A next, each for a different shift. All twelve others share one answer. That's five states across eight intervals. [Replay both cases](../../../tests/credit/reports.rs) with `cargo test --locked --offline --test credit_handbook`.

### Would withdrawing an earlier offer change my receipt?

Keep your opening and closing words $b,b'$. Hold surviving offers and
order fixed. For withdrawn offers **before yours** sum $d=\sum n_iP_i\bmod D$.
Replacing each boundary $x$ by $x-d+D[x<d]$ in the grant identity gives
A's change $[b<d]-[b'<d]$ and B's opposite. Thus a receipt changes iff

$$\min(b,b') < d \le \max(b,b').$$

Over each contiguous surviving run the marks telescope: at most one
unit changes sides in total. Keep zero fixed: rotating $D/4,D/2$ by
$-D/4$ without moving the mark loses the crossing at $d=D/2$.

**Harmless alone, not together.** From `EVEN`, unit eighths `1,1,3,5`
and `1,1,5,3` both pay `BBAB`. Removing either first offer alone leaves
all survivors unchanged. Removing both gives `BA` vs `AB`, same totals,
`EVEN` and A next at half. Each final pair turns once, hiding one order
bit per pair. Replay cannot undo delivery.

### Can I know before everyone reports?

**Yes, if two reported boundaries in one contiguous run of survivors straddle its $d$.** Somewhere between them a consecutive pair must cross it, even if neither reporter's own grant changes. This proves a conflict, not whose. For nonzero $d$, seeing only one side is not in general an all-clear.

From even credit, omit the first of three one-unit half offers. The two survivors' first-side grants change from `0,1` to `1,0`. Insert a zero-share offer just before each survivor. Neither inserted grant changes, but they report carry words $0$ and $D/2$. Those two reports suffice. With only the first report and the final word (also zero), replacing the survivors by `ALL, NOTHING` looks identical, yet no grant changes.

Start each run with `(0, 0)` and merge `(!minimum, maximum)` by taking the larger value in each coordinate (`!` flips all bits). Reports can arrive late, twice or out of order. A witnessed crossing persists as either coordinate grows. With every boundary covered the test is exact: a changed receipt itself supplies both sides.

**Split at withdrawals.** From even credit, `NOTHING, half, NOTHING` on single units puts the two idle reports at $D/2$ and $0$. Joining across the omitted half would signal a conflict at $D/2$, yet both grants stay zero. The host supplies run membership and completeness; the two extrema do not establish an epoch, snapshot or order.

### How many receipts would need reissue?

Keep the same order and split at each withdrawal. For each surviving
edge $b\to b'$ add $+1$ at its smaller word and $-1$ at its larger
word in a signed histogram. Sum entries **strictly below** the run's
shift $d$. Each edge contributes one exactly for
$\min(b,b')<d\le\max(b,b')$, including wraps and excluding self-loops.
Add the counts across runs. Unlike the extrema alarm, addition requires
disjoint reports or deduplication by source and range.

From `EVEN`, withdraw a leading half before four more one-unit halves,
or before `NOTHING, half, ALL, half`. With $H=D/2$, the original
survivor boundaries are respectively `0,H,0,H,0` and `0,0,H,H,0`.
Even their word frequencies agree. At $d=H$ both alarms fire and the
endpoint marks give zero net change. But four receipts change versus two.

**What does an exact quote have to retain?** Start at word zero and
take $m$ pairs of one-unit offers with numerators $(x,D-x)$,
$1\le x<D$. Each pays `BA` and returns to zero. At a later supplied
shift $1\le d<D$, both receipts in a pair change iff $x\ge d$. Thus

$$C(d)=2\#\{i:x_i\ge d\},\qquad
\operatorname{multiplicity}(x)=\frac{C(x)-C(x+1)}2,$$

where $C(D)=0$ and zero shift also changes nothing. So even given all
old winners, a record answering every shift without the tape needs
exactly $\binom{m+D-2}{m}$ labels on this family: one per multiset
of heights. This counts possible records, not the work of encoding or
replay. Permuting the pairs preserves every quote but can change which
labels need correction. To name them, keep labelled edges or replay;
none of these summaries authorizes reversing delivered service.

[Replay](../../../tests/credit/withdrawal.rs) all three questions with
`cargo test --locked --offline --test credit_handbook withdrawal`.
