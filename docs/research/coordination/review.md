# What can a review predict?

**A finding warrants a response. It doesn't tell you whether to shrink
a file.** Deleting a necessary test and removing duplication can produce
the same size change. A review records a verdict on a contract, not the
benefit of changing a particular file or the reviewer's surprise.

**A lower bound on prediction errors.** Group reviews by the input
available at prediction time. A deterministic rule gives one verdict
per group, so even the best hindsight rule misses at least the sum of
the minority counts. Two clean verdicts and one finding on identical
inputs force at least one error. More context can lower this in-sample
floor without improving accuracy on future reviews.

## What to carry between scales

Take a file of 50 lines and 150 lines in its siblings. Its share is one quarter. These three observations require different responses:

| Next observation (file, siblings) | File movement | Whole movement | File share |
| --- | ---: | ---: | ---: |
| (50, 150) | unchanged | unchanged | 1/4 |
| (60, 180) | up 20% | up 20% | 1/4 |
| (50, 100) | unchanged | down 25% | 1/3 |

A policy that sees only shares cannot distinguish holding still from uniform growth. A policy that acts whenever the file's share increases would act on an unchanged file in the third row. Repeating both measurements at every level does not fix this if every level drops absolute size. Conversely, looking only at a file cannot tell whether it grew alone or along with its environment. Compare it to its **siblings excluding itself**; using its parent as independent confirmation would partly count it twice.

Even absolute endpoints lose history. A file going `50 → 60 → 50` and one staying at 50 finish with the same scale. One made 20 lines of absolute movement; the other made none. Neither number tells us whether the edits bought understanding. Keep accepted revision identity, order and actual cost separately from accumulated scale. New, deleted and renamed units need their own events; do not manufacture finite log growth out of a zero baseline. Likewise, under a latched flex contract, the same value above base could mean temporary headroom or continuing latched debt: the bound rule depends on latch state and applicability. The state is not recoverable from the current value alone.

## When does the observation become available?

Predict the first verdict at handoff. Suppose clean is the majority.
Copying the previous first verdict differs from always guessing clean
only after a finding. If the conditional chance of another finding is
$p$, copying costs $1-p$ errors against $p$. Clustering above the base
rate does not justify switching labels until $p>1/2$ at equal costs.
A daily check cannot predict rework completed before the first check.

Use the first review, not the final clean verdict after repairs.
Reentering implementation after completion is a proxy for reopening;
waking from deferral isn't. Successful landings don't enumerate refused
attempts. Attribute declines or friction reports only when the task is
identified, not to whoever happens to hold a claim.

To compare inspection queues, freeze the rule before a later period,
group retries, give raw size and ordered growth the same review budget
and include unflagged files in blinded assessment. Price inspection
time and identify behavior a proposed change must preserve. A different
queue alone doesn't establish better findings.

## Does moving file allowances pay on later revisions?

**Size transferred; chasing recent growth did not.** Among equal,
size, growth and sticky grants, the rule picked on early JSON revisions
was also cheapest on both later samples. On net demand, growth covered 411 more lasting
bytes than size on Bytes, but moved 315,730 more quota bytes. The small
gain over size from *permuting* historical weights on Bytes went the
other way on JSON. Neither history warrants adding a predictor.

The [replay](../../../examples/file_headroom/measured.rs) uses local Git
histories of [Serde JSON](https://github.com/serde-rs/json/tree/762783414e6c4f8d670c9d87eb04913efb80d3be)
(MIT or Apache-2.0) and [Tokio Bytes](https://github.com/tokio-rs/bytes/tree/19d1427c971f6b619356966163459e43f797de2f)
(MIT). To prepare fresh directories and then compare offline:

```sh
git clone --bare --single-branch --branch v1.0.140 --depth 129 https://github.com/serde-rs/json.git target/replay/json-7627834.git
git clone --bare --single-branch --branch v1.10.1 --depth 129 https://github.com/tokio-rs/bytes.git target/replay/bytes-19d1427.git
cargo run --locked --offline --example file_headroom -- target/replay/json-7627834.git target/replay/bytes-19d1427.git
```

**What was available?** Start with the complete tree 128 first-parent
steps before each pinned commit. Count regular `.rs` files under `src`,
`examples` and `tests`, excluding `vendor`, `generated`, `fixtures` and
`target` components. Keep exact Git renames, not edited moves. Check
every path and size against `ls-tree` at all 129 snapshots. The opening
inventories have 70 and 30 files; across snapshots 8,786 and 3,874 entries
qualify and 2,853 and 1,751 do not. Missing history is an error.

Warm up for 16 transitions. In the next 48 on JSON, pick the cheapest
simple rule on net demand for the first 40, reserving eight so no
persistence score uses a later observation. Freeze that choice. Score
the next 56 on both histories, using the final eight only to finish
the windows. Keep every transition, including 8 and 7 with no eligible
edit. Before each change allocate the [usual extra bytes and birth
reserve](../handbook/hosts.md#should-a-file-earn-room-to-grow-from-its-existing-foundation).
Use the full extra for 16 scored steps, halve it rounding down for 24,
then restore it for 16. Recompute the reserve from that amount. Never
restart the grants at a boundary.

**Who gets the room?** Split by cumulative integer cuts in path-component
order. Equal uses unit weights. Size, growth and support add one to,
respectively, current bytes, positive change over four steps, and the
minimum size now and four and sixteen steps ago (absent means zero).
Permuted rotates support weights within each directory and binary size
band. Nested repeats the support rule on group totals at each fork.
Sticky starts equal, keeps surviving grants, divides any surplus equally
and cuts proportionally only when necessary. It minimizes movement, not
shortfall. Pool commits a single pot for existing files. It takes requests
at admission, not before the edit, and covers as many bytes as possible
without knowing which will last. Both that pot and the separate birth
reserve prorate shortages by request size in file identity order.

Gross counts positive increases. Net spreads positive tree growth over
those increases; a deletion can hide an unrelated birth. Lasting demand
is the charged increase still above the parent size eight transitions
**after** the edit, capped at the charge. Credit served bytes to lasting
first. This scores endpoints, not continuous survival or line identity.

| 56 steps | No demand | Demand | Lasting | Size short: lasting / temporary | Pool short: lasting / temporary |
| --- | ---: | ---: | ---: | ---: | ---: |
| JSON net | 33 | 12,756 | 8,799 | 1,660 / 1,940 | 0 / 0 |
| JSON gross | 32 | 12,767 | 8,810 | 1,660 / 1,940 | 0 / 0 |
| Bytes net | 26 | 48,850 | 47,491 | 33,156 / 506 | 3,749 / 377 |
| Bytes gross | 24 | 49,610 | 48,179 | 33,746 / 508 | 3,749 / 377 |

**When is pooling worth asking for?** In sixteenths charge 64 per
lasting byte short, 16 per temporary byte short, one per absolute byte
change in each grant (including reserves, births from zero and retirements
to zero), one per current file and one per historical size lookup.
Charge $p=16$ per positive centralized file request, including births.
These are example prices, not measured time. Unused allowances expire:
even the 593,356 unused byte-steps under size on Bytes net cannot cover
a request at a different file or time.

At these prices size costs 176,491 and 2,147,603 on net demand.
Against size the pool saves $137662-30p$ and $1884326-44p$ respectively;
on gross demand the savings are $137662-31p$ and $1922118-46p$.
Above each break-even ratio size wins. Changing this price cannot
reorder the simple rules: all make the same birth requests. Pooling
removed the entire shortfall only on JSON. It needs coordination the
other policies avoid. These accepted edits cannot tell us what a real
limit would have delayed, prevented or improved.

## What does delaying a notice save?

One delivery counts as one interruption. Its first acknowledgment is
observable, not the time spent reading. Two requests batched at the
second arrival save a delivery but add the entire interarrival gap
to the first acknowledgment if response lags stay fixed. Shift dependent
proposals with delivery, holding service lifetimes fixed. Integrate
admitted tasks until observed termination; leave unresolved work open
and count tasks waiting outside any admission cap separately.

One control posts a price each second: mean dispatch-to-acknowledgment
delay among **already answered** deliveries times tasks open at that
second's start, rounded up; zero before any answer. Accumulate one
item-second per queued item. When accumulated wait reaches the current
price send that recipient's batch and clear its balance. Admission has
its own balance. These units
are chosen, not a measured cost of attention.

For an optional information dependency, freeze the price when both
tasks have a phase. Release on settlement or expiration of that many
seconds, whichever comes first. A result arriving one second later
cannot have informed that decision. Hard prerequisites never expire
under this rule. See the separate [notice comparison](../recursive/notice.md)
for priced job signals.
