# Two callers, two different rights

These recipes read fixtures or update private arithmetic. Neither opens a live host database, schedules work, nor changes a live entitlement.

The [title lookup](../../examples/topic_slices.rs) and [accounting replay](../../examples/entitlement_resume.rs) use public calls from the default kernel. To build their local API pages, run `cargo doc --no-deps --example topic_slices --example entitlement_resume`.

## CORE.RECIPE.NAVIGATE — read a byte without admitting a partial title

**Contract.** Fix the ordered `id<TAB>title` records on stdin and the exact bytes of the direct-seat map. Number the titles once in seat order; let $B$ be the cumulative UTF-8 **title byte** ends and $C$ the cumulative **title count** ends per seat. No framing bytes or descendant totals enter either view. A saved address carries the host's source tag, a map digest, the ruler (byte or title), cell and local offset. The example takes the last input ID as its source tag, so the host must supply the original ordered records, not arbitrary text bearing that ID. The [host tag check](../../examples/topic_slices/saved.rs) retains the map by reference and compares exact bytes as well as its FNV-1a checksum. A changed tag refuses before arithmetic; the tag is not a cryptographic proof of the input.

**Proof.** For byte $p<B_n$, `B.locate(p)` returns $(j,o)$, where $j$ names the *title*, not its length. The host's frozen ordering establishes that the same integer $j$ is the rank in $C$; no bytes are converted into title counts by division. Then `C.locate(j)` returns $(s,k)$. Applying `C.rank((s,k))` and `B.rank((j,o))` in that order recovers $p$ by [CORE.PARTITION](partition.md) twice. Each chart is its own grade-one integer line; the forward map subtracts its origin and the inverse adds it back. The order-preserving title lookup connects the two lines. `B.prefix_len(p)` is the count of whole titles admitted; it does not admit the title containing $p$. At the final end all titles fit and no byte is addressable.

**Witness.** The [public example and recipe rustdoc](../../examples/topic_slices.rs) use [`Partition::{from_ends,total,prefix_len,locate,rank}`](../../src/partition.rs). From the Morph checkout, try a three-title input with one empty seat:

```sh
(
  work=$(mktemp -d) || exit
  trap 'rm -r -- "$work"' EXIT
  printf 'first: 0\nempty:\nlast: 1 2\n' > "$work/seats.txt" || exit
  printf 'a\tred\nb\tgreen\nc\tblue\n' |
    cargo run --locked --offline --example topic_slices -- "$work/seats.txt"
)
```

The 12 title bytes give a half-byte budget of 6. Only the first title fits; byte 6 is at offset 3 in `b`, in seat `last`. The example checks the address round trip against a direct width walk and refuses a different ruler, source tag or map.

## CORE.RECIPE.ENTITLE — resume an account after demand changes

**Contract.** Two fixed labeled accounts, a common denominator $W=4$, an immutable offer tape, and a checkpoint `(ordered roster, next turn, balances)`. Start at zero. On each turn demand widths $w$ may change but still sum to four. Call `reserve` with the partition and expected cost $L>0$, then `settle` once with the same partition, returned index, reservation and actual cost $c$. Work on a copy: publish the new balances and cursor only on success. Resume only at a settled boundary on the same tape, with the same order and denominator. In the example the tape and denominator are constants; a persisted cross-run checkpoint needs identities for both. The authorization to serve real recipients is not present.

**Proof.** In the labeled Euclidean basis of [CORE.CREDIT.SERVE](credit/serve.md) and [CORE.CREDIT.SETTLE](credit/settle.md), encode balances as an integer vector $d$. If the external largest-balance rule picks $m$, the first action adds $L(w-We_m)$, the second adds $(c-L)(w-We_m)$. The sum is exactly $c(w-We_m)$: earn at the observed cost and charge the selected account. Its dot product with the all-ones vector is zero, so any balanced starting ledger stays balanced. It does not certify the roster: after the first turn $(1,-1)$ owes a quarter-unit to the first label, whereas the reversed order makes that label ahead by a quarter. The example refuses that otherwise well-typed restoration. For two shares on a stream of fresh offers without repricing, [CORE.CREDIT.GRANT](credit/grant.md) is a different recipe, not a call made here.

**Witness.** `cargo run --locked --offline --example entitlement_resume` runs the [public recipe](../../examples/entitlement_resume.rs) against an integer ledger that credits each label at actual cost, chooses the lowest-index maximum at reservation time, and debits the winner. Across the checkpoint its four settled balances are $(1,-1),(-1,1),(-1,1),(1,-1)$; cancellation changes neither component.

**With open turns.** [`Reservations`](../../src/credit/reservations.rs) adds a bounded outstanding charge book to the same arithmetic. Supply one fixed identity and denominator, and keep one width per roster position per open slot. A zero-width recipient can be ranked or excluded; exclusion does not write off its balance. Issue books the provisional cost and returns a ticket, then correction uses the ticket's original data against the current balances. Reusing a slot cannot revive its previous ticket. Pending terms and balances must be saved together; the recipe makes an in-memory checkpoint, not a durable commit, cost attestation or physical capacity allocator.

The same replay starts two turns before either bill (waiting permits just one). It checkpoints both, processes the first bill while that recipient is ineligible, and then issues after return without replaying an offer. It prints the balance-and-book size for the target and compares the restored account with uninterrupted execution. The space cost is one width per recipient per slot plus metadata, not a growing history. Correction translations commute when both intermediate vectors fit, but picks depend on which corrections have arrived. For example, issuing at widths 9 then 7 or 7 then 9 in tenths picks the first account twice and leaves `[-4, 4]` either way. Cancel the first ticket and the vectors differ: `[-3, 3]` versus `[-1, 1]`; at width 7 the next winner differs. This is conservation, not the [immediate correction fairness bound](credit/settle.md#statement).

## Disposition

| Operation | Decision | Reason |
|---|---|---|
| `Partition::{from_ends,total,prefix_len,locate,rank}` | Keep | Existing calls match the direct walk; byte identity and title identity belong to the host. |
| `credit::{reserve,settle}` | Keep | Existing calls match actual-cost bookkeeping; roster and commit boundary belong to the host. |
| `credit::Reservations` | Keep | Open charges survive demand changes, suspension and a checkpoint; the host still owns durable publication. |
| Tagged address and settled checkpoint | Caller recipes | They preserve different things. An address has no actuation rights; a balance does not locate a record. |
| Common persisted snapshot or transaction API | Park | No pair of distinct callers demonstrated failure of the existing calls or a priced improvement from changing them. |

Revisit a **shared snapshot or transaction API** if two distinct host
contracts expose a failure in the existing calls, show a gain in their own
units, and admit a compatibility path. That test is specific to unifying
these host recipes; it is not a live-consumer requirement for a checked
algebraic operation. See the [research reuse map](../math/README.md#what-should-move-into-the-normal-library-surface)
for the latter. No promotion here.
