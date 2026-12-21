# Coordination studies

For the next action, start with the [checkout decisions](../../README.md#what-should-i-do-next). These comparisons retain their own inputs and cost boundaries. A replay checks the named decision, not a live host.

## How do I decide after a command set changes?

The [workflow replay](../../../checkout/tests/support/workflow_preflight.rs) changes the command table while the opening phase is uncertain. It uses generated flows and [Spice's adjacent- and final-phase rules at `c25bf71`](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/board/src/phase.rs#L29-L87), not claims from a live board. Compare with direct phase tests when the opening is known, or the [session's parity rule](../../examples/session.md#can-useful-commands-run-while-repair-is-in-flight) for its fixed menu. The [ring election replay](../recursive/ring/election.md) shows the opposite limit: some equal infinite readings leave the role unknown.

The workflow tables use 13 state readings and 13 or 52 destinations. Compile with two temporary index arrays and at most 13 refinement rounds per table. Reopening scans old class indices at most twice and saves two words per compatible opening. Prediction and application each take a pass over survivors; a delayed reply takes one more pass **by opening**, without replaying command history. A separating word shows that openings can disagree, not which one is real. The host must verify request identity, scope and order before submitting a delayed reply. See [`machine`](../../../src/machine.rs) for table binding, observations and refusals.

```sh
cargo test --locked --offline -p morph --lib machine::
cargo test --locked --offline -p morph-checkout --features experimental --example session clock_repair
cargo test --locked --offline -p morph-checkout --test checkout_consumer documented_consumer_builds_from_the_archive -- --ignored
```

## How do I resume an eligibility search?

In the [sparse scan](../../../src/search/tests.rs), a witness at slot 16 costs 17 predicate calls with a cursor across two-call stops, 89 with prefix replay and 18 with no progress when position is forgotten. Uninterrupted `find` also costs 17; if eligibility is known, direct indexing needs no probe. The same witness needs no new probe on the same decision; changing the rule to reject all slots needs 17 and reversing the order puts the witness first. The replay's ARM64 cursor without gaps and witness with one ordinal occupy 56 and 40 native bytes, not a storage format. The generated [phase exchange](../../../examples/phase_read/fixture.rs) and [pulse tap](../../../examples/pump_entry/salem/carrier.rs) supply their own order and evidence; neither a missing donor nor equal predictions buys work.

### What can I keep when the candidate list changes?

Use [`Cursor::transfer`](../../../src/search.rs) only when old coverage is still justified by the ordered identities, rule and authority. Bind the exact saved image through a host-owned channel. The [standalone replay](../../../checkout/tests/search_transfer.rs) passes approved bytes separately to a new process, then checks scope and image shape. It rejects substitution of a valid `First` image with less coverage, or a valid `Any` image with the same frontier but different gaps, before probing. The rightful `First` images resume at different slots; rightful gap queues `[1, 0]` and `[0]` leave an unknown and prove absence, respectively. This is not authentication by path or by the shape of the image.

The generated dispatcher uses the [offer order at `c25bf71`](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/board/src/next.rs#L526-L556); the room case finds the first owed row of a [validated snapshot](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/spice/src/rooms/catch_up.rs#L87-L139). Append costs six literal prefix comparisons and two new probes instead of eight from zero. After suffix replacement the room checks four ordering edges in both arms, then spends five prefix comparisons and one probe instead of five probes. A trusted edit boundary could remove those literal comparisons. With the same cut, [direct gap repair](../../../checkout/tests/search_transfer/host.rs) matches the new probes and checks both saved gaps; it needs scratch to rebuild the retained gap. Transfer keeps it in place and skips the gap walk when the old frontier survives.

Both arms pay the full approved-image comparison (a two-gap text image is 15 bytes). The replay builds once and starts one save and three resume processes, including two substitution controls; that setup is not in either repair count. Use a plain scan when the predicate is cheaper than establishing and reopening the retained coverage.

```sh
cargo test --locked --offline -p morph --lib search::tests -- --nocapture
cargo test --locked --offline -p morph-checkout --test search_transfer -- --nocapture
```

## Other host comparisons

[Worker arrivals](task-arrivals.md), [readiness](readiness.md), [holds](hold/README.md), [queue counts](activity-counts.md), [routing with partial feedback](learned-router.md), and the [pinned dispatcher comparison](../recursive/governor-account.md) have separate source evidence and prices.

## Two rulers on one order

Count each direct title once in seat order, using one unit per title or its UTF-8 length. Descendant totals can double-count titles; a wire budget must charge identifiers and delimiters as well as title bytes. The [two-ruler recipe](../../proofs/recipes.md#corerecipenavigate--read-a-byte-without-admitting-a-partial-title) checks whole-record admission and byte addressing against a direct walk.

### When is another page cheaper than reopening a source?

**Price the missing qualification, not just the visible excerpt.** In the [page replay](../../../checkout/tests/page.rs), the reader names a decision, its qualification and a check. Only the [joint choice](../../../checkout/tests/page/questions.rs) shows the decision and qualification both complete or refers to both. It chooses the check separately and prefers more complete passages, then fewer encoded bytes; a cut with an omission field can cost more than a complete passage. Compare with clipping, a direct ordered prefix, and fixed excerpts. An incomplete passage names its offset, required length and withheld bytes; a reference cannot replace a missing source.

At a 768-byte record cap the joint minimum sends 2,564 reply bytes across three held-out questions but leaves one qualification that costs an extra visit and a 24,091-byte read. The priced arm takes an offered wider continuation: 2,986 reply bytes, no reopen. Both use three pages, so at equal page prices the avoided visit and read must repay 422 extra reply bytes **plus** the wider request and any extra pricing work. Fixed excerpts send 3,020 on three pages without the reopen or the 6,228 bytes of pricing work. At 1,024 bytes both joint and fixed choices cover all the evidence in three pages versus four for uniform clipping. At ordinary limits the joint choice saves only 28 wire bytes against fixed excerpts and prices 3,594 extra bytes of JSON. Keep fixed excerpts or a direct prefix if they already answer the question.

The [two-source control](../../../checkout/tests/page/forms.rs) refuses a 150-byte row at 149 bytes, charges the 321-byte refusal, then checks the wider continuation. When sources contain just 23 required bytes, reading the two instead can win. The [selector](../../../checkout/tests/support/evidence_policy.rs) prices only legal offers with known charges. Count each actual visit once even if it supplies several passages. The three-question fixture prices a source byte at one, a visit at 32 and a wider request at 256; those are chosen prices, not measured effort. Count whole blobs read in preparation and follow-up, including refused construction rows, and charge encoded rows, omission fields, escaping, reply envelopes, continuations, pricing work and retained storage separately. Independent audit reads, Git internals and build time are outside that bill.

The [reader](../../../checkout/tests/page/reader.rs) lists 2,029 tracked addresses at `51b79dc` without reading all their bodies. A continuation binds the snapshot, ordered view and policy, first withheld record and limits. A record that does not fit closes the page; do not measure the suffix or silently substitute a thinner form. Reopen the named snapshot, not the same offset in changed text. Explicit requests still control; widen or use named export if the handles do not fit. Neither a continuation nor missing evidence grants permission to read or act.

Set `MORPH_RUNNER_SOURCE` to a local Spice repository containing `558b1af`. Cache its dependencies or set `MORPH_RUNNER_VENDOR` to the vendor directory for that lockfile. The disposable build checks the pinned `wire/src/output.rs` and atomic export:

```sh
cargo test --locked --offline -p morph-checkout --test page -- --ignored --nocapture
```

### Should an unknown stream use the same cut as an index?

**For an unseen stream, scan directly.** Admit whole records in order
and stop at the first row or byte refusal without measuring the tail.
With widths `[2, 2, 1]`, three bytes fit only the first record; the cheap
third record cannot jump the queue.

**For repeated cuts of a validated, fully measured view**, scanning stored widths
and using [`Partition::prefix_len`](../../../src/partition.rs) capped by
the row limit need no new length readings. The index pays one checked sum
and one retained end per record to replace each linear scan with binary
search. At row cap three, byte limits `3 → 5 → 3` admit `1 → 3 → 1`
records. Reordering the same widths to `[1, 2, 2]` admits two at three
bytes. Reuse ends only while order, visibility and clipping stay fixed;
equal totals don't suffice. Widths alone can't reproduce a page.

A valid index of a measured prefix is not an index of the whole view.
If all indexed rows fit and the row cap allows another, check the next
record on demand. With measured widths `[2, 2]`, a row cap of three and
a byte cap of four, a next width of zero fits and a width of one refuses.
The indexed cut alone establishes neither exhaustion nor refusal.
A row cap of two settles admission without the next width; reporting
the first withheld size may still require measuring it.

The [standalone control](../../../checkout/tests/cutoff.rs) checks both
cuts against literal prefix sums on complete width lists, including stop
reasons and stream measurement counts. Run from the checkout without
another repository:

```sh
cargo test --locked --offline -p morph-checkout --test cutoff whole_prefix_or_first_refusal
```

#### What did the pinned callers need to keep?

The two consumers at `c25bf71` disagree about the cost of stopping.
[Wire](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/wire/src/output.rs#L349-L426)
measures the first withheld record even on a row stop and counts the
rest without measuring them. With widths `[2, 5]` and a two-byte budget,
row caps one and two return the same first record. The row stop resumes
at the second record unchanged; the byte stop requests five bytes.
Neither the prefix length nor the first withheld key certifies how to
continue.

[Current task and trust pages](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/journal/src/guard/indexed_read/head_page.rs#L86-L293)
fetch the extra key at a row stop but skip reading its length in Rust.
They refuse an oversized first bundle; otherwise the caller resumes
after the last admitted key and checks the journal witness. The trust
report must charge and decode its extra head or refuse the frontier.
Skipping that decode would hide a corrupt head.

The pinned comparison required the same decisions, calls and recovery
before asking whether a private journal helper or shared allocation-free
cut removed work in both callers. The callers still handle the stream,
withheld record or last key, and errors.

| Disposable build | Wire lines added net | Journal lines added net |
|---|---:|---:|
| Direct | 0 | 0 |
| Private journal helper | 0 | 4 |
| Shared prefix import | 3 | 3 |

These nonblank caller counts include imports, adapters and dependencies
but exclude instrumentation and the 28-line candidate. The import saves
no reads: the wire writer still measures and decides how to stop. The
accepted count and byte total stay constant-size; neither needs an index.

Only this pinned replay needs `MORPH_RUNNER_SOURCE` and optional
`MORPH_RUNNER_VENDOR` as above:

```sh
cargo test --locked --offline -p morph-checkout --test cutoff --include-ignored -- --nocapture
```

The wire cases charge 462 encoder calls including failures. The journal
budget sweep observes 233 keys, 211 length probes and 230 joined-head
decodes charging 63,916 stored bytes. One task probe covers several
heads, including claim and lease bytes when present. These are Rust
boundary counts, not SQLite work or elapsed time. Separate corruption
and changed-witness checks are outside the journal bill.

### Which work can wait until the next page?

Validate the whole source window, but prepare text only from the requested
key through the first withheld record. The [context reader](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/spice/src/session_command/context.rs#L63-L94)
can defer redaction and clipping, **not** validation of complete UTF-8
records. Appending to the shorter side can move `before-4` in the merged
order without changing which record it names. Resume by side and distance,
not the previous row number. The [history reader](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/spice/src/room_command.rs#L291-L344)
can defer resolving later sources after a byte stop. It already limits
the rows fetched. A citation unavailable on one read may resolve on the next.

Prefer lazy projection for both readers. A full page with nothing withheld
still needs every transformation. The [paired trial](../../../checkout/tests/projection.rs)
compares public replies and exports from generated tapes and rooms, counts
the transformations and encoded lengths, and changes the budget on the
same measurements. The storage count covers the occupied slots of the
intermediate keyed row vector, not nested allocations, the validated input
or the output. The counts are not elapsed times. With an offline
Cargo cache for the pinned Spice binary and `MORPH_RUNNER_SOURCE` as above:

```sh
cargo test --locked --offline -p morph-checkout --test projection -- --include-ignored --nocapture
```

After an append, the four-row context page starting at `before-4` needs
five redactions instead of 35. Both paths make four tape reads and check
the same complete records. A room page fitting one of twelve contributions
resolves two citations instead of twelve, including the one needed to price
the first omission. These are citation checks, not twelve separate file
opens. Neither change saves an encoding: admission already stops measuring
at the first refusal.

See [cutoff coverage](#should-an-unknown-stream-use-the-same-cut-as-an-index)
for what the retained measurements can decide about the next page.

### Should a locked proof lookup reread its selected receipt?

No. At [Spice `c25bf71`](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/gate/src/evidence_store.rs#L678-L729),
the ordinary action-index reader already checks the receipt's digest, schema
and action binding. Return that checked receipt beside the index so single
and exact batch lookups can consume it. The ordinary hit goes from two
receipt opens and validation passes to one; index readers that need only the
pointer still check the object. An absent index opens no receipt. The
bounded fingerprint path already returns the pair and gains nothing.

Keep the pair only inside the lookup that checked it. An incomplete
fingerprint can have the same two hits and middle hole before either a peer
fills the hole or an earlier receipt is damaged. The next classification
then reports three present actions or refuses the damaged receipt. Retaining
the old hit or treating the old hole as final would change those decisions.
Ordinary publication recovery and lease authority are separate from reuse.

The [disposable comparison](../../../checkout/tests/receipt_lookup.rs)
injects generated fixtures into the pinned gate tests and runs the pinned
fallback classifier with generated action authorities. It compares ordered
reports, receipt identities, pending actions and first errors. The printed
bill counts file reads and bytes at `fs::read`; validation counts are
entries into action-index and receipt checks, not successful proofs.
Fingerprint manifest reads are shown separately. A size or missing-file
refusal before `fs::read` is not an open. These are not timing measurements.
In the generated partial case the bounded lookup reads the two 501-byte
receipts once each in both builds. Later classification reads 2,004 receipt
bytes originally and 1,002 with the pair. Across those two locks that is
six receipt opens versus four, not two: the second lock still checks both.

**Host verdict:** use the private paired return. It removes four nonblank
lookup lines and adds six in the layout including the index-only wrapper,
with no dependency or new public surface. **Library verdict:** no Morph
operation. The pair is a host-owned result; sharing it would not remove
another open or another authority decision.

With `MORPH_RUNNER_SOURCE` and optional `MORPH_RUNNER_VENDOR` as above, run
`cargo test --locked --offline -p morph-checkout --test receipt_lookup -- --ignored --nocapture`.

## What the library promises

See [Partition](../../proofs/partition.md) for address and cut guarantees. A caller chooses the unit, order and version. Changing width or order can give an old rank a different owner; persist the source identity. A byte offset need not be a character boundary. If the stream is unknown, the direct loop above does not need an index. A fractional preference does not make a whole-record cut legal.

### Can the same address survive a smaller index?

Yes, using an established structure. For nondecreasing ends $e_i$, put a separator bit at **$e_i+i$**, not at $e_i$. Those positions strictly increase even for empty cells. With ends `[0,2,2,5,5]`, the bits in address order are `1001100011`: each zero is one unit, each one closes one cell. A plain bitmap marking `{0,2,5}` loses the multiplicities. Even the number of cells does not disambiguate `[0,0,2,5,5]` from the original.

With zero-based bit positions, `select1(i) − i` gives end $i$. Conversely let `p = select0(r)` for unit $r$. Then `p − r` separators precede it: that is the **cell ID**, including all earlier empty cells. The offset is the number of zeroes since the preceding separator. At the final end there is no next zero, hence no address. The useful peculiarity is that selecting ones answers the boundary question and selecting zeroes answers the owner question on the **same bits**.

In `1001100011`, the fourth one is at position 8, so cell 3 ends at $8-3=5$. The third zero is at position 5, so rank 2 belongs to cell $5-2=3$.

**Why the size is bounded.** For $n>0$, $U=e_{n-1}$, choose $\ell=\max(0,\lfloor\log_2(U/n)\rfloor)$ when $U>0$, otherwise zero. The low stream has $n\ell$ bits. The last high separator is at $\lfloor U/2^\ell\rfloor+n-1$, so its stream has exactly $n+\lfloor U/2^\ell\rfloor$ bits. If $U\ge n$, the floor-log choice gives $U/2^\ell<2n$; if $U<n$, the high quotient is just $U<n$. Thus the two streams need **fewer than $n(\ell+3)$ logical bits**, before byte padding or metadata. Decoding high separator $p_i$ gives the quotient $p_i-i$; appending the stored low remainder reconstructs $e_i$ by Euclidean division, even when two values coincide. For $n=0$ both streams are empty.

This is unary gap coding and rank/select, not new mathematics. For widely spaced endpoints, **Elias–Fano** packs the low $\ell$ bits of each end separately and uses the separator trick only on `e_i >> ℓ`. [Elias (1974)](https://doi.org/10.1145/321812.321820), [Vigna's description and worked example with duplicate 8](https://vigna.di.unimi.it/ftp/papers/QuasiSuccinctIndices.pdf), and [the Rust `sux` implementation](https://docs.rs/sux/0.15.4/sux/dict/elias_fano/index.html) cover the representation, access and prior art. Morph's `Partition::rank` maps a cell and offset to a global unit; it is **not** bitvector rank, which counts marked bits in a prefix.

**Decision:** a payload bound is not a faster lookup, a smaller whole application, or an original structure. Keep the borrowed endpoints in the kernel. If a caller retains enough immutable views for memory or cache misses to dominate, first measure an existing Elias–Fano implementation including its directories, rebuilds, payload IDs and lookup latency. No new codec or generic storage interface without that measurement.

### Which room sources can wait for the next page?

**Skip a suffix only when the sources permit it.** A room inbox delivers
in [journal order](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/spice/src/rooms/catch_up.rs#L78-L143)
but [reads citations by room](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/spice/src/room_command/unread.rs#L156-L211).
First validate **all** metadata, including routes and repeated positions
after the item ceiling. The first selection finds up to 16 owed items.
Their rendered lengths start at zero, a lower bound, not a measurement.

As each length arrives, stop considering ranks beyond the first prefix
known to exceed 4,096 bytes. Nonnegative lengths can only move this cut
earlier. Still read earlier holes in the original room order. At widths
above half a page and rooms B, B, A, A, A, reading A first proves a stop
at item four. Reading B moves it to three, then two. The first item always
goes through, even alone above budget. The final selector still decides
which skipped positions the delivery passes. Only accounting the delivery
line advances the cursor; neither retry nor another snapshot inherits
measured lengths.

The [Rust replay](../../../checkout/tests/inbox.rs) starts just after
gathering, with generated room rows and Git citations. It compares the
pinned reader, a direct journal walk with a reader per touched room, and
the room-order bound. Require the same text, structured result, errors,
delivery and next page. Require fewer projections and blob bytes on a
byte-limited drain, without new speculative reads or extra opens or renders.
Read each page twice before accounting, through the final empty page.

For 16 one-per-page posts from one room, eager projection takes
$2(16+15+\cdots+1)=272$ reads of a 1,000-byte blob. Both alternatives
need $2(15\cdot2+1)=62$, including the first refused post. With small
posts at the item ceiling neither saves a read. Interleaving can cost the
bound extra reads: four rather than two on the first B, B, A, A page.
The replay reports Git opens, logical blob bytes, publication renders
(pricing and display), rows submitted to each selector and scanned in
the surrounding passes, rank comparisons, prefix probes and peak retained
items separately. These are not disk traffic or timing measurements.

On immutable inputs, prefer the direct walk if keeping several readers
is cheap. The bound keeps one reader at a time and two extra machine words
over existing candidate storage. If availability can change during a read,
even preserving relative order can change the answer: remove the repository
just before projection four, and the first B citation changes from unreadable
to available when an A read is omitted. Keep the original path without a
freshness guarantee. No new Morph operation: rebuilding cumulative ends
after each out-of-order measurement buys no reusable index here.

With `MORPH_RUNNER_SOURCE` and optional `MORPH_RUNNER_VENDOR` as above,
run `cargo test --locked --offline -p morph-checkout --test inbox -- --include-ignored --nocapture`.
