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
