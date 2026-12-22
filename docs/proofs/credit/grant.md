# Credit: exact grants against represented entitlement

## CORE.CREDIT.GRANT — what a checkpoint preserves

Keep the exact rounding remainder. The [two histories](../../../README.md#who-gets-the-next-unit-after-a-restart) both pay B twice and display the same debt to A. Only one reaches the tie on the next request.

Save `Credit::bits()` from the last committed request, together with the recipient order, unit and position in the ordered requests. Restore with `Credit::from_bits`.

## Statement

[`Share` and `Credit`](../../../src/credit.rs) split each new offer of $n$ whole units between the **same two recipients**. Write $D=2^{64}$. The first share is $P/D$, with $0\le P\le D$. `NOTHING` and `ALL` are exact. Starting from `Credit::EVEN` and using the returned remainder exactly once per committed offer, each prefix grants the first recipient its accumulated represented entitlement rounded to nearest, halves up. The second gets the remaining units. The bound holds even if future shares depend on past service.

## Proof

For a `u64` offer $n$ and opening remainder $0\le b<D$, write $b+nP=Da+b'$ with $0\le b'<D$. `grant` pays $a$ to the first recipient and $n-a$ to the second, then saves $b'$.

The stored integer $b$ encodes the signed rounding error $b/D-1/2$: entitlement minus grants, positive when the first recipient is still owed part of a unit. `EVEN` has $b=D/2$, so the error is zero. `owed()` rounds this error for display.

The largest numerator is $(D-1)+(D-1)D=D^2-1$, so the division fits `u128` including `ALL` at the maximum offer. Since $0\le b+nP<(n+1)D$, the grant lies in $[0,n]$. Thus $a+(n-a)=n$ every time.

Entitlements add, even when the opening debt is negative. A [geometric mean](../weights.md#whole-unit-boundaries-ends) preserves a product of positive factors, not this sum. The division identity telescopes over offers:

$$D\sum a_t+b_{\rm final}=b_{\rm initial}+\sum n_tP_t.$$

Starting even, the accumulated grant is $\lfloor\sum n_tP_t/D+1/2\rfloor$. The remaining debt is always in $[-1/2,1/2)$; the second recipient's error has the opposite sign. Splitting a batch at constant $P$ preserves its total grants and final credit by uniqueness of quotient and remainder.

Given the request and its represented share, recover $b=(b'-nP)\bmod D$ even without $a$. Without the ordered requests this does **not** recover a service history.

**Where do I resume?** From `EVEN`, offer one unit each at $1/4,3/4,3/4$. The remainder returns to `EVEN` after two offers. The next recipient is B at the start but A after two. Even with a fixed half share and known opening, the remainder tells you only whether the number of one-unit requests is odd or even. Keep the [number of completed periods](../../research/handbook/checkpoints.md#where-did-the-requests-stop) to recover the position.

**Did the recipient get paid?** A position is not a receipt. If a reply is missing, check the [original request ID](../../research/handbook/grants.md#did-b-get-paid) to distinguish commitment from cancellation before advancing.

**Which entitlement?** `Share::of(a,b)` computes $P=\lfloor Da/(a+b)\rfloor$ and rejects $a=b=0$. The numerator and sum of two `u64` weights fit `u128`. `from_fraction(p)` accepts only finite $p\in[0,1]$, scales by the exact power of two $D$, and truncates. Both conversions lose less than $1/D$ of a share, always downward, relative to **their supplied inputs**. The latter is exact for zero and every binary64 fraction from $2^{-12}$ to one: binary64 has 53 significant bits so its spacing there is at least $2^{-64}$ and all values align to that grid. Smaller aligned values are exact too.

**Why all 64 bits?** `from_bits(bits())` resumes the same ordered pair A, B with its debt intact. Include that opening debt when measuring error since restart.

For unrestricted shares, even knowing every winner cannot shorten a fixed-width checkpoint if no other history survives. From `EVEN`, one unit at half share pays A and leaves remainder zero. One unit at $b/D$ then pays B and leaves **any** remainder $b$: use `NOTHING` for zero, otherwise weights $b:(D-b)$. For $b<h<D$, a third unit at weights $(D-h):h$ pays A from $h$ but B from $b$. All these weights fit `u64`. Thus the [same two payments](../../../tests/credit_handbook.rs) leave $2^{64}$ distinguishable states.

The minimum changes with the **future** offer menu. With one-unit halves
only, the low half pays B and moves to the high half; the high half pays A
and moves to the low half. All words within one half give the same
alternating suffix, so one bit suffices for future payments if earlier
requests could leave either half. With a known even opening and an entirely
half-share history, the known request count already tells which half.
Neither shortcut recovers the discarded rounding remainder or tolerates
an unannounced change of shares.

For an indefinitely repeatable menu and arbitrary openings, the exact
[menu bound](../../research/handbook/checkpoints.md#when-does-a-smaller-checkpoint-suffice)
is 64 bits minus the number of low bits shared as zeros by every represented
share numerator (at most 64). Quarter shares need two bits; integer weights
`1:2` need all 64 because their represented numerator is odd. A deadline
may reduce the number further. Replay the unrestricted split at thresholds
1, $D/2$ and $D-1$ with
`cargo test --locked --offline --test credit_handbook identical_winners_can_leave_adjacent_checkpoints`.

**Optional geometric interpretation.** The two debts always sum to zero. In an orthonormal basis, their numerators form the vector $(b-D/2)(e_1-e_2)$. Each offer adds $(nP-Da)(e_1-e_2)$, perpendicular to $e_1+e_2$. Reading the sum by the scalar part of the Clifford product with $e_1+e_2$ therefore misses every change. The half-unit bound comes from the remainder, not from orthogonality.

## Can receipts decide one more grant without the saved bits?

**Sometimes.** Three verified one-unit offers at share \(3/8\) can pay
`BBA`, `BAB` or `ABB`. Each pays A once. For another \(3/8\) offer, they
imply B, no decision, and A respectively. For \(5/8\), even `BAB` implies
A: its least possible current word reaches the tie. `BBB` contradicts
the grant law.

Restore trusted exact bits and call `grant` directly when they survive.
Otherwise start with all integer opening words \(0\le b<D\). For each
one-unit receipt use the *represented* share numerator \(P_i\) (including
zero) and the first recipient's committed grant \(a_i\in\{0,1\}\). Set
\(T_j=\sum_{i=1}^j(P_i-Da_i)\), with \(T_0=0\). The word at each prefix
must be \(b+T_j\) and lie in \([0,D)\). This is also sufficient: each
recorded quotient and resulting remainder then satisfy the division
identity, so `grant` would produce them. Intersecting these prefix
constraints and moving to the current word gives
\([T_n-\min_j T_j,\ D+T_n-\max_j T_j)\).

In code, avoid accumulating prefix sums: translate both interval endpoints
by \(P_i-Da_i\) and intersect with \([0,D)\) at each receipt. These
signed updates fit `i128` for admitted unit receipts. Stop on an empty
interval. On the nonempty interval \([l,h)\), run the proposed grant at
\(l\) and \(h-1\), its *attainable* endpoints. The grant is nondecreasing
in the word, so it is determined exactly when those outputs agree.
For `BBA`, `BAB` and `ABB` the current intervals in units of \(D/8\)
are \([1,3)\), \([3,6)\) and \([6,8)\).

The host must bind the same ordered pair, units, epoch and request
position. Verify every represented share and committed grant in order
through the proposed offer's predecessor. A gap, reorder, reset or changed
binding invalidates the inference; a matching total or rounded debt cannot
fill a gap. Even a determined payment need not determine the word or the
next remainder. The check recovers neither position nor delivery and does
not authorize reissuing or resetting. The [core-only replay](../../rust.md#credit-after-a-restart)
checks the exact cuts against forward grants.

## What it does not say

Precision is relative to $P/D$, not necessarily to an input real ratio. Over $M$ offered units a per-unit share truncation smaller than $1/D$ can accumulate; the half-unit theorem does not remove it. A zero-share party gets zero on that offer, not a retroactive clawback. Counting equal units says nothing about heterogeneous task effort or actual completion. At nested splits, a child receives guarantees on units it was **offered**, not nominal root shares: see [the downstream retuning term](../../research/handbook/grants.md#when-does-changing-a-child-share-cost-the-leaf). This is not an $N$-party theorem; the [many-recipient proof](serve.md#statement) has a different bound.

In a full checkout, compare [smaller checkpoints and missing replies](../../research/handbook/grants.md#what-do-i-need-to-restart). Restricting future shares can reduce the state needed to predict payments. It cannot turn a proposed grant into a receipt.

## Pinned by

[Credit tests](../../../src/credit.rs) cover conversion endpoints and the $2^{-12}$ precision boundary, restored state, `u64::MAX` offers, constant-share batching, an interrupted grant and the nested counterexample. `every_prefix_is_within_half_a_unit_of_its_entitlement` checks specific schedules against an integer oracle; the telescoping identity, not the sample length, supplies the general bound. The [grant handbook checks](../../../tests/credit_handbook.rs) distinguish resetting rounding from carrying debt.

Replay the [interrupted sequence of requests](../../../src/credit.rs) with `cargo test --locked --lib credit`. Run the [public grant clock](../../../examples/grant_ticks.rs) with `cargo run --locked --example grant_ticks -- 0,1,2,3 8@1:3 4@0:1 2@1:0` to follow the exact rounding remainder.

### Machine-checked grant and restart model

The [standalone Lean proof](../lean/Credit.lean) checks the
grant bound and exact division identity at $D=2^{64}$. It also checks that
splitting a request list at a saved word preserves every later grant and
remainder, not just the final total. The ordered recipients and unit must
still agree. The proof uses represented shares and natural numbers; it
does not check Rust conversion, overflow, the rounded display or delivery.

In the full checkout, use the [same pinned Lean setup as Partition](../partition.md#machine-checked-address-model):

```sh
(cd docs/proofs/lean && lean -DwarningAsError=true Credit.lean)
cargo test --locked --offline --lib credit::tests
cargo test --locked --offline --test credit_handbook displayed_quarter_prices_the_right_to_change_the_next_offer
```

The Lean command prints both theorems' axiom dependencies. The Rust checks
cover `Share::of` truncation, the maximum offer, splitting a batch and
adjacent words that display `0.25` but pay in opposite orders. Cargo does
not run Lean.

### What would a proof of the compiled grant need?

[Lucas et al.](https://www.anthropic.com/research/formal-verification)
start from assertions. The [zlib `checksum_fuzzer` Rocq proof](https://github.com/theorem-labs/oss-verify-proofs/tree/main/projects/zlib/checksum_fuzzer)
of `plain_halts` covers one static riscv64 binary in the Linux process
model. It assumes no memory refusal for exceeding 16 GiB and no
environment refusals unless forced. Allowed exits
(0 or 2) exclude a failed assertion, but files ≥64 MiB exit 2 before it.
Where tested, chunked and one-shot checksums agree; neither is proved
against an independent specification.

For a grant, the observation to compare is the **ordered pair of
payments and the next saved word**, at each step. Let $D=2^{64}$.
The adjacent words $3D/4$ and $3D/4-1$ display the same quarter-unit
debt. A one-unit offer at share $1/4$ pays A and leaves word $0$
from the first, but pays B and leaves $D-1$ from the second. A
following one-unit offer at $3/4$ reverses the recipients, so testing
only the two-offer totals would miss the error. Any restore that
discards the distinction must get at least one of those next steps wrong.

Keep the exact-word restart theorem and the Rust differential checks.
The Lean induction covers every finite request list without a fixed
loop bound. A bounded machine harness would instead need to name the
64-bit offer and saved word, the widened numerator, the admitted
share representation, the request limit and the unwinding checks
that exclude truncated executions. It would have to compare both the
output and the updated word after the same request; neither a clean
exit nor the current Lean model establishes that binary-level result.

## Where was the missing third before the counter clicked?

**Send the first two attempts to A and the third to a fresh B.**
If a source waits three attempts and then transfers one whole unit,
B clicks on the third attempt. If each attempt transfers a third and
only the detector waits for a whole unit, neither detector clicks:
A holds two thirds and B holds one third. Pool those residues afterward
and the fractional case gives a click at pooling, not on attempt three.

Fix the transfer plane just before the detectors. An *attempt* advances
the source one stage in the first model or sends \(1/m\) across the
plane in the second. The first source sends a whole only at wrap;
an integrating detector receives whole units immediately and saves
any fraction below one without reporting it. Assume no other storage,
loss, delay or leakage. Routing sends everything that crosses on
each attempt to the selected detector.

**One detector cannot locate the remainder.** Match the opening
source stage \(0\le r<m\) to opening detector fill \(r/m\). If \(N(t)\)
counts attempts up to time \(t\), both cumulative click records are
\(\lfloor(r+N(t))/m\rfloor\). Differences give exactly the same clicks
at every attempt or clock tick, including pauses and bursts. After
any \(k\) attempts the residue index is \(s=(r+k)\bmod m\).
After a checkpoint, any further \(j\) attempts produce
\(\lfloor(s+j)/m\rfloor\) new clicks, with the next attempt clicking
exactly when \(s=m-1\). But \(s\) is upstream progress in the
whole-unit source and \(s/m\) is already downstream material in the
integrating detector. Knowing the opening and attempt count locates
the phase in the model, not which model made the record.

This is the same division as [`Credit::grant`](#proof). For \(m\)
dividing \(D=2^{64}\), use `Share::of(1, m - 1)` and
`Credit::from_bits((r * D / m) as u64)` with the arithmetic widened
to `u128`. Offer one unit per attempt; the first grant is the
crossing count and `bits()` saves the new residue on the \(D\)-grid.
An empty detector opens at zero bits, **not** `Credit::EVEN`,
which starts the rounding numerator with half a unit. `owed()`
subtracts that half and is not the fill; the remaining offered
units belong to the other recipient of the allocator, not to this
detector. Thirds themselves need the exact \(m=3\) integer model.
`Share::of(1, 2)` truncates; from zero bits it pays zero on the
first three offers, saves \(D-1\), and pays one on the fourth.

**Switch without resetting.** Start both models empty. Precommit A
for the first \(k\) of \(n\) attempts and B for the last \(n-k\).
After A's last attempt, B is empty in both models. A has the same
whole count; the index \(k\bmod m\) is still upstream in the first
model but contributes a fraction to A in the second. Do not query
or transfer this carried state at the switch. At the end, put
\(a=k\bmod m\) and \(b=(n-k)\bmod m\):

| Model | Whole deliveries at A, B | Upstream remainder | Downstream residues at A, B |
| --- | --- | --- | --- |
| Whole-unit source | \(\lfloor k/m\rfloor,\ \lfloor n/m\rfloor-\lfloor k/m\rfloor\) | stage \(n\bmod m\) | \(0,0\) |
| Fractional transfers | \(\lfloor k/m\rfloor,\ \lfloor(n-k)/m\rfloor\) | none | \(a/m,b/m\) |

The first model transferred only its whole deliveries across the
plane, \(\lfloor n/m\rfloor\) in all; against an accrual of \(n/m\)
its remaining obligation is \((n\bmod m)/m\), not a delivered
fraction or a measurement of charge. The second transferred
exactly \(k/m\) to A and \((n-k)/m\) to B. Pooling downstream transfers
nothing more across the plane. It leaves the whole-unit model
unchanged, and adds \(\lfloor(a+b)/m\rfloor\) whole deliveries at
the pool in the fractional model, with residue
\(((a+b)\bmod m)/m\). Individual residues at A and B are then zero.
Now the total whole count agrees again, not its timing or the
location of a nonzero remainder.

For \(m=3\), this gives the following predictions. B's attempted
share starts on the next attempt even when A has not clicked.

| Attempts A + B | Whole-unit A, B; end stage | Fractional A, B; end residues | Extra whole at pool; pooled residue |
| --- | --- | --- | --- |
| \(0+3\) | \(0,1;\ 0\) | \(0,1;\ 0,0\) | \(0;\ 0\) |
| \(1+2\) | \(0,1;\ 0\) | \(0,0;\ 1/3,2/3\) | \(1;\ 0\) |
| \(2+1\) | \(0,1;\ 0\) | \(0,0;\ 2/3,1/3\) | \(1;\ 0\) |
| \(3+0\) | \(1,0;\ 0\) | \(1,0;\ 0,0\) | \(0;\ 0\) |
| \(3+3\) | \(1,1;\ 0\) | \(1,1;\ 0,0\) | \(0;\ 0\) |
| \(5+5\) | \(1,2;\ 1\) | \(1,1;\ 2/3,2/3\) | \(1;\ 1/3\) |

Switching at a whole period makes even the timed clicks match:
the source and B both start the B span at zero phase. The \(3+3\)
control also leaves no residual inventory anywhere.

[Riwar](https://arxiv.org/abs/1811.06468) analyzes effective
fractional charge in the counting statistics of sequential
electron tunneling with underlying integer transfers. This does
not require the two toy mechanisms to match the waiting-time
predictions of that transport theory. [Di Luca et
al.](https://arxiv.org/abs/2509.04209) measure conductance
oscillations in a gate-defined bilayer graphene antidot. Their
charge estimates use gate-voltage periods and slopes against
magnetic field, with integer-regime calibration; they are not a
count of every third event. The toy switch is neither
experiment. It says what an idealized click record cannot imply
about transfers across a specified plane.

Run `cargo test --locked --offline --test research_witnesses detector_routing`.
The [deterministic replay](../../../tests/research_witnesses/detector_routing.rs)
steps a source countdown and separate detector fills, compares their
timed outputs to the division formulas, and checks the next payment
after a saved word, including the representable `Credit` cases.
