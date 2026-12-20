# Coordination studies

| Decision | What to compare |
|---|---|
| [Inspect a growing file](review.md) | A change of share, a review finding and a useful intervention are different observations. |
| [Prepare a worker](task-arrivals.md) | Price the hint before crediting the wait it saves. |
| [Price a readiness signal](readiness.md) | Compare a priced preview with on-demand and fixed hold on the same generated queue. |
| [Keep a worker](hold/README.md) | Bill the hold, the checks and the switches against the same jobs. |
| [Give a queue the next slot](activity-counts.md) | A smaller count error need not serve more work. |
| [Route with partial feedback](learned-router.md) | Distinguish an unseen alternative from an observed loss. |

## Two rulers on one order

Assign each title one unit to count titles, or its UTF-8 length to budget payload bytes. Both views use the same direct seat members in the same order. Including descendant totals would count some titles twice. The byte view excludes identifiers and delimiters; a wire budget must charge actual encoded lengths.

In the [three-title recipe](../../proofs/recipes.md#corerecipenavigate--read-a-byte-without-admitting-a-partial-title), six bytes admit only `red`, but byte 6 belongs to `green` at offset 3. A whole-record prefix may stop before the byte budget; a lookup can enter the next record. The two partitions recover the byte rank and the record ID from the full address, not from the seat alone.

### Can a small answer keep the counterexample?

**Keep the ordinary default.** At a chosen 768-byte record budget the joint choice sent fewer bytes than fixed excerpts across three held-out questions, but sent one qualification by reference. Reading the original cost 24,091 more source bytes. At 1,024 bytes both methods delivered all the evidence in three pages instead of four for uniform clipping. With ordinary limits the joint choice saved just 28 bytes over fixed excerpts and priced 3,594 extra bytes of JSON. No price for that work or the extra visit is assumed.

In the [page replay](../../../checkout/tests/page.rs) the reader names three passages in order: the decision, its qualification and a way to check it. Each has a required prefix and optional context. The reader knows the passages, not whether an arbitrary extract is a good summary. Missing evidence is marked by offset, required length and withheld bytes. Do not act on an incomplete answer until the original has been checked.

The [choice](../../../checkout/tests/page/questions.rs) compares a uniform clip, the longest ordered prefix of protected passages that fits with references for the rest, fixed protected excerpts, and a joint choice. Only the last pairs the decision with its qualification: show both complete or refer to both. Independently choose a replay. Maximize the number of complete passages, then minimize encoded bytes. One more complete passage is worth one byte more than the whole ceiling. Charge the actual JSON fields, including escaping and omitted lengths; a complete field can be cheaper than a cut with a notice. The [same spending operation](../handbook/capacity.md) combines those two menus. This plans one record against a fresh page, not against its remaining tail. A subsequent record that does not fit closes the page even if a thinner version could squeeze in.

The [reader](../../../checkout/tests/page/reader.rs) pages all 2,029 tracked paths at `51b79dc` as source addresses by role, not as a second copy of the content. It reads bodies only for the declared questions. A continuation names the snapshot, ordered view including policy, first withheld index and limits. The host charges encoded rows; the reader also counts the surrounding reply, including the variable-length continuation. Explicit text requests always control. Reopen the same snapshot rather than applying the offset to a newer text. If even the handles do not fit, widen or use named export within its ceiling. No reference substitutes for a missing object.

Prepare the read-only consumer at `558b1af` with dependencies cached. Set `MORPH_RUNNER_SOURCE` to its repository and, for an isolated dependency store, `MORPH_RUNNER_VENDOR` to the vendor directory for its lockfile. Run `cargo test --locked --offline -p morph-checkout --test page -- --ignored --nocapture`. The disposable build uses its `wire/src/output.rs` contract and atomic export. Compare restart and posted price first; reserve calendar holes, hold lengths and byte addresses for the unchanged rules. The bill counts whole blobs read on construction (including refused rows), another visit per incomplete answer, encoded page bytes, measurement work and storage separately. Independent audit reads, Git internals and compilation are outside the bill. Fewer visible bytes alone do not justify a new default.

### When is another page cheaper than reopening a source?

**Price the missing source, not the missing passage.** At 768 bytes the
earlier joint rule sends 2,564 reply bytes across the three held-out
questions but reopens a 24,091-byte blob for the missing qualification.
The [priced replay](../../../checkout/tests/page/questions.rs) sends 2,986
reply bytes and no reopen, using one offered wider continuation. Its
422 extra wire bytes avoid one visit and one whole read. These policies
take three pages each. At equal page prices any avoided source bill above
422 reply-byte units favors widening on this trace. Fixed protected
excerpts take the same three pages and five construction reads, send
3,020 bytes with no reopen, and avoid the 6,228 pricing bytes.

The [replay's selector](../../../checkout/tests/support/evidence_policy.rs) scans host-encoded
alternatives, including their omission fields, without building a table.
The host couples the claim and qualification and supplies a visit identity
for each source that must still be read. One visit may supply several
passages; several actual visits must have separate identities, even when
they read the same source. Unpriced and unavailable visits cannot beat a
known offer. A form includes the bytes spent and slack under its exact
limit. The replay fixes prices at one per source byte, 32 per source visit
and 256 for an advertised wider request in the triple comparison. These
are chosen charges; actual wire and pricing bytes are counted separately.

The [two-source replay](../../../checkout/tests/page/forms.rs) refuses a
150-byte row at 149 bytes and checks the exact continuation before
admitting the full row. It charges the 321-byte refusal to the wider
form and compares it to direct visits. When the bodies contain only the
required passages, paying two visits plus 23 source bytes beats the same
wider row at the same price. The wire still controls UTF-8 clipping,
explicit limits, the first withheld record and export. No later rows
are measured after the first refusal. Changed source or ordered view
invalidates a continuation or reference; a zero-row response does not
authorize reading its sources.

Keep fixed excerpts or the direct prefix when they already answer the
question. The measured 34-byte saving over protected excerpts at 768
does not earn the pricing work or a default change. The import is useful
when the host actually has differently priced, explicitly legal routes.

### Should an unknown stream use the same cut as an index?

**Keep the direct loops.** The [indexed cut](../../../src/partition.rs)
works when the caller already has ordered cumulative ends. Obtaining them
for an unknown stream would price records the caller may never read.
At widths `[2, 2, 1]` and three bytes, stop at the second record. The
cheap third record cannot jump the queue.

The two consumers at `c25bf71` disagree about the cost of stopping.
[Wire](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/wire/src/output.rs#L349-L426)
measures the first withheld record even on a row stop and counts the
rest without measuring them. With a two-byte row followed by five bytes,
a two-byte budget shows the same row with either one or two slots.
One slot resumes at the second record unchanged; two slots request five
bytes. Even the same first withheld key and admitted total cannot decide
how to resume.

[Current task and trust pages](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/journal/src/guard/indexed_read/head_page.rs#L86-L293)
fetch the extra key at a row stop but skip reading its length in Rust.
They refuse an oversized first bundle; otherwise the caller resumes
after the last admitted key and checks the journal witness. The trust
report must charge and decode its extra head or refuse the frontier.
Skipping that decode would hide a corrupt head.

The [generated comparison](../../../checkout/tests/cutoff.rs) requires
the same decisions, calls and recovery, then a net procedure removed in
**both** consumers. Compare the originals with one private journal helper
and with a standalone, allocation-free prefix decision. The latter takes
the existing counters by value or reference; the host still closes the
stream, holds the withheld record or last key, and handles errors.

| Disposable build | Wire lines added net | Journal lines added net |
|---|---:|---:|
| Direct | 0 | 0 |
| Private journal helper | 0 | 4 |
| Shared prefix import | 3 | 3 |

These are nonblank caller lines including imports, adapters and one
dependency entry per import, excluding instrumentation and the separate
28-line candidate. Line counts depend on layout; the decisive point is
that the wire writer still needs its own measurement and complete stop
decision. The import saves no reads. Decision state stays constant:
the accepted count and byte total, not a second index. Returned records,
the wire stop and the host's continuation are separate.

With `MORPH_RUNNER_SOURCE` and optional `MORPH_RUNNER_VENDOR` as above,
use `cargo test --locked --offline -p morph-checkout --test cutoff -- --include-ignored --nocapture`.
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

For one pass, keep the existing admission rule. For repeated cuts in a
fixed view, Morph needs only the measured cumulative ends, not the private
text. A direct scan of the same widths buys no more readings either. The
index pays one checked sum and one retained word per measurement, then
answers a new byte limit by binary search. If all known records fit but
more exist, even a row stop needs another measurement to quote the next
size. Neither method authorizes reuse across a change of order, visibility
or clipping. Widths alone cannot reproduce a page.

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

[Partition](../../proofs/partition.md) states and proves the cut and the address used above. Order validation is linear once. A whole-record prefix or rank lookup is a binary search; a cell's range and the reverse address take constant time. The library neither copies the ends nor allocates result records. A caller building ends from sizes must use checked sums. A streaming scan over an unknown population needs no index.

The unit, order and version belong to the caller. Refit the topics or change one width and a cached seat/offset can point somewhere else. Persist a source identity, not a transient rank. A byte offset is not necessarily a Unicode character boundary. A cosine is not a probability or a number of worker slots. `LogScale` and `split::shares` can express a preference between two sides; they cannot make the resulting fractional cut a legal place to stop. There is no privileged ratio in this probe.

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
