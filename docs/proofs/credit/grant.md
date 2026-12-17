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

## What it does not say

Precision is relative to $P/D$, not necessarily to an input real ratio. Over $M$ offered units a per-unit share truncation smaller than $1/D$ can accumulate; the half-unit theorem does not remove it. A zero-share party gets zero on that offer, not a retroactive clawback. Counting equal units says nothing about heterogeneous task effort or actual completion. At nested splits, a child receives guarantees on units it was **offered**, not nominal root shares: see the [odd-parent/even-child witness](../../research/handbook/grants.md#fair-grants-when-priorities-change-midstream). This is not an $N$-party theorem; the [many-recipient proof](serve.md#statement) has a different bound.

In a full checkout, compare [smaller checkpoints and missing replies](../../research/handbook/grants.md#what-do-i-need-to-restart). Restricting future shares can reduce the state needed to predict payments. It cannot turn a proposed grant into a receipt.

## Pinned by

[Credit tests](../../../src/credit.rs) cover conversion endpoints and the $2^{-12}$ precision boundary, restored state, `u64::MAX` offers, constant-share batching, an interrupted grant and the nested counterexample. `every_prefix_is_within_half_a_unit_of_its_entitlement` checks specific schedules against an integer oracle; the telescoping identity, not the sample length, supplies the general bound. The [grant handbook checks](../../../tests/credit_handbook.rs) distinguish resetting rounding from carrying debt.

Replay the [interrupted sequence of requests](../../../src/credit.rs) with `cargo test --locked --lib credit`. Run the [public grant clock](../../../examples/grant_ticks.rs) with `cargo run --locked --example grant_ticks -- 0,1,2,3 8@1:3 4@0:1 2@1:0` to follow the exact rounding remainder.

### Machine-checked grant and restart model

The [standalone Lean proof](../../../proofs/lean/Credit.lean) checks the
grant bound and exact division identity at $D=2^{64}$. It also checks that
splitting a request list at a saved word preserves every later grant and
remainder, not just the final total. The ordered recipients and unit must
still agree. The proof uses represented shares and natural numbers; it
does not check Rust conversion, overflow, the rounded display or delivery.

In the full checkout, use the [same pinned Lean setup as Partition](../partition.md#machine-checked-address-model):

```sh
(cd proofs/lean && lean -DwarningAsError=true Credit.lean)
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
