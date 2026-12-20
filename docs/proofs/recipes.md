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

**With open turns.** [`Reservations`](../../src/credit/reservations.rs)
keeps issuance slots, original widths and the next sequence.
Save `header()` and every `open()` slot in order, including holes, with
the balances in one host checkpoint. `Ticket::parts()` goes separately
with each issued job. After validating the host envelope, `restore()`
builds a new book into caller storage; `ticket(parts)` matches a returned
identity to its current live slot and `correct()` settles it against the
current balances. A zero-width recipient can be ranked or excluded;
exclusion does not write off a balance or prevent an old bill.

Store the original terms, not just the totals. Issuing at widths 9 then
7 or 7 then 9 in tenths picks the first account twice and leaves `[-4, 4]`
either way. After restoring and cancelling the first ticket, the vectors
are `[-3, 3]` and `[-1, 1]`; at width 7 the next winners differ. Keep
the next sequence in an empty image too: the first slot can be reused
without reviving a late receipt. Correction translations commute when
both intermediate vectors fit; an intervening **choice** need not.

**Authority.** The [logical parts](../../src/credit/reservations/checkpoint.rs)
check slot and width lengths, sums, representable reservations, recipient
indices, and distinct live sequences below the next sequence. `u64::MAX`
is exhausted for issue, not for outstanding correction. A refused restore
does not write a row; a refused correction keeps the ticket open and the
balances intact. The library does not certify past choices, balances,
evidence of cost, or which roster and units the numeric lineage names.
It cannot distinguish an earlier well-shaped image or a well-shaped fork.
The host authenticates the receipt and cost, binds order and units,
publishes one current generation with its balances, and rejects rollback
or forks. The host owns delivery and permits; neither a refund nor a
retry fences or releases capacity. Logical parts are not a Rust layout,
serialized format or production transaction protocol.

**Replay.** `cargo run --locked --offline --release --example entitlement_resume`
runs a generated check dispatcher and a generated tenant service. The
former reserves estimated check ticks, the latter provisionally books
service units; both receive independent receipts after a new process
reads the committed image, with no previous offers. The dispatcher waits
for the first bill before starting its deferred check; the service grants
again before either prior bill. Both settlement orders pass. The replay
compares every suffix reply, balance and next
sequence to an uninterrupted book, a direct bounded ledger and an
issue-order sum recomputed from effective costs. A partial staging write
does not replace the approved image. The trusted launch names that
exact committed file independently of the candidate and receipts.
The two width-order histories pass shape under the same generation,
but the child refuses the unapproved image before any bill or grant.
This is a single-publisher fixture, not receipt authentication, a
production fence, or a power-loss guarantee.

The generated cases report image and width-scratch bytes, setup, snapshot,
restart, issue and correction separately. A direct bounded ledger can
store the same terms in the same image and avoid the library's conversion
and shape checks when its input is already trusted. A short replay may
beat either checkpoint; the growing replay case must process all its
historical offers and bills. The checked book uses no heap, owns no codec,
and works with default features off. Issue scans slots and widths, and a
changed correction visits one width row; validated restart checks every
live width row plus pairwise live sequence uniqueness, not old offers.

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
