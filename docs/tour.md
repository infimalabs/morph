# Order and report local checks

Check order determines when a finding is available. Reporting determines when a reader sees an available finding. The local tour measures these separately; neither changes which checks must pass or who can dispatch them.

### When does reordering a check pay?

`cargo run --locked --offline --release --example tour -- --order` runs three tour recipes in menu order: sample, rates, pool. Every documented figure for those recipes must match. For each recipe, the experiment changes one expected number **in memory only** and checks that the matcher rejects it against the same stdout. The experiment constructs the sequences of successes, failures and hints. Every arm has one available worker, checks all three independent recipes and verifies the same complete verdict mask. The default tour still uses menu order.

How soon does someone get a useful answer? On red, count completed recipes through the first mismatch; on green, count through the last verdict. **Menu** keeps the existing order. **File** moves the recipe named by the changed-file hint to the front. **Every** rebuilds before each revision using the last known failing recipe; **Changed** installs the same preference only when it changes. **Priced** applies the [notice rule](research/recursive/notice.md) to that decision: count the recipes completed before a failure on prior revisions, then rebuild if the accumulated delay reaches two and there is a different recipe to promote. Nothing sees the current verdict before choosing. The two-level arm counts delay it could have avoided *had it known the verdict*; recurrence of the same failure is not guaranteed.

| Six revisions | Menu | File | Every | Changed | Priced |
|---|---:|---:|---:|---:|---:|
| All green | **18** | 25.5 | 31.5 | 19.5 | 19.5 |
| Same defect, correct file hint | 12 | **9.5** | 20.5 | 10.5 | 11.5 |
| Bursts, misleading hints | **11** | 24.5 | 23.5 | 15.5 | 15.5 |
| Defect moves every time, misleading hints | **12** | 27.5 | 28.5 | 24.5 | 22.5 |

The table prices one policy lookup at ¼ of a recipe verdict and one rebuild at two; those are **assumptions**, not build times. The command gives the raw counts to reprice: on persistent failure, the file hint saves six verdicts for six lookups and one rebuild. It beats the menu when `6 × lookup price + rebuild price < 6`. All arms finish 18 verdicts per row before scheduler overhead. Replays reuse captured outputs; they do not launch 18 processes per arm.

**Keep the ordinary tour order.** A second loop avoided wasted rebuilds but never beat both the menu and the file hint here. When the failure moved every revision, following the last failure lowered total delay variation from 7 to 4 while raising time to first findings from 12 to 15 verdicts. Smoother feedback need not be earlier feedback. The printed peak second difference measures a change in successive delays, not human attention. Equal recipe work units, deliberately placed failures and serial availability do not establish savings for concurrent runs.

### Batching verdicts

`cargo run --locked --offline --release --example tour -- --notices` batches the verdicts the tour would report immediately by default. A failure and the end of the tour force a flush. The same checks run and return the same verdicts in the same order.

The [shared notice comparison](research/recursive/trial-interfaces.md#what-the-runs-showed) defines the bill and gives the command to reprice delivery. Keep immediate delivery when notices are free or the reader cannot tolerate delayed green results. The comparison measures notices and waiting, not elapsed time, human attention, or less check work.

### When order can change

A host may compare a dispatch policy only when two required, trusted, uncached checks could already start in the same available slot. Do not wait for a competing check or change prerequisites, concurrency, cancellation or the final verdict. If the host cannot offer that choice, keep its ordinary order. A field comparison would have to price lookup and policy updates and measure both first actionable findings and complete results against the unchanged order. The local replay does not establish a speedup on such a host.

## Write a checked recipe

In the [runnable menu](examples/README.md), the tour runs `sh` fences and `demo` table commands and checks their adjoining quoted results. On [identity pages](math/identities/README.md), each entry must state exactly one status and have a replay. On [cited research pages](../examples/tour/cited.rs), `text run=N from="ANCHOR"` attaches output to the Nth distinct recipe. An ordinary `cargo run` counts once; use `sh replay` to keep setup, command, failure checks and cleanup together. `from` identifies the unique first output line; `rows=0-2,5` selects relative offsets rather than consecutive rows. The matcher checks those rows word for word, not prose, external facts, arithmetic on the quotes, or elapsed time.

`cargo test --locked --offline --example tour` checks coverage and matching without running the recipes. The normal tour runs them in parallel and reports verdicts in menu order; `-- --notices` [batches the same verdicts](#batching-verdicts).
