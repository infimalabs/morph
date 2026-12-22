# A router that learns whom to favour

In the shifting-rate fixture the learned router failed about **22%** of jobs versus **55%** under even shares. Serving the seat most owed held the worst discrepancy to **1.13 units, rounded**, measured per offer. This is a different promise from predicting which seat will succeed. When an opponent can predict the next seat and arrange for it to fail, a deterministic choice loses.

```sh
cargo run --release --example learned_router
```

## The loop

Each seat holds one [`LogScale`](../../../src/lib.rs). A failed unit composes $-\beta/(M p)$ onto its seat, where $p$ is the represented share, $\beta=20$ and $M=500$. Every weight then takes the fraction $f=1-1/M$ of itself. **Only for selection with conditional probability $p$**, and failure probability $\mu$ given selection, is the indicator of a selected failure divided by $p$ an unbiased estimate of $\mu$. Then $E[L_{t+1}\mid L_t]=f(L_t-\beta\mu/M)$, with fixed mean level $-f\beta\mu$ under stationary rates. This is a statement about a log weight, not convergence of a normalized, floored exponential. Deterministic routing has no per-turn unbiasedness claim.

[`Weights::ends`](../../../src/split.rs) turns the weights into whole units, with a floor of 1/64 for each agent present, and [`credit::serve`](../../../src/credit.rs) picks the recipient. The total stays $2^{20}$ on every call, which is the condition of the [many-recipient bound](../../proofs/credit/serve.md).

## What it measured

Six seats and 60,000 units. Failure rates shift at 20,000 and 40,000. One agent leaves at 40,000 and a newcomer takes its seat at 50,000. Five seeds; outcomes come from one SplitMix64 stream per seed.

| Rule | Mean failures | Range over seeds | Worst gap, units |
| --- | ---: | ---: | ---: |
| Learned shares, most owed | 13,406 | 13,312–13,518 | 1.13 |
| Learned shares, random draw | 13,519 | 13,317–13,620 | 144.41 |
| Learned shares, golden turn | 13,380 | 13,306–13,557 | 41.65 |
| Even shares, most owed | 33,214 | 33,141–33,362 | 0.84 |

At the same fixture rates, the best always-present seat costs 25,000. A clairvoyant picker that switches to the lowest-rate present seat each stretch quotes 10,500 without a floor. That is a different contract from keeping every present seat eligible. Assign each present seat its 1/64 first, then give the rest to the lowest-rate seat: the quote rises to **12,570.3125**. The extra cost is $(42{,}000+49{,}000+17{,}000+24{,}500)/64$, summing every present seat’s excess rate over the best and multiplying by the number of completed jobs in each stretch. These are rate quotes, not sampled failures or claims about who gets each completed job.

The gap is measured on **offers**, before checking whether a seat is present: the largest distance between cumulative granted units and represented entitlement, per persistent seat. For six recipients the proof allows at most $1/2+\dots+1/6=1.45$ owed and $5/6$ ahead. The observed 1.13 is rounded. A retry is a new offer, not another completed job.

The three learned rows train independently. Their failure ranges overlap, but that does not establish equivalent policies, and their realized shares differ. To isolate selection, the last block of the executable scores two choices on the **same 60,000 represented partitions** learned by the seed-1 most-owed run. At each completed job both arms see the same outcome variate and their respective seats’ failure thresholds; the random replay never changes the learner.

| Matched choice | Completed jobs by seat (0–5) | Failures | Worst gap per completed job |
| --- | --- | ---: | ---: |
| Most owed | 18,386 / 1,803 / 11,248 / 1,136 / 26,466 / 961 | 13,448 | 1.97 |
| Independent draw | 18,394 / 1,794 / 11,195 / 1,121 / 26,522 / 974 | 13,348 | 81.23 |

One seed is a paired selector comparison, not a ranking of adaptive policies. A policy comparison needs separate learners, the same exogenous job and potential-outcome table, and only each learner’s accepted results for its updates. Match exploration, retries and timing, and charge delayed feedback to the generation that earned it. The accepted-job gap of 1.97 is **not a violation** of the 1.45 bound: the matched replay excludes the returned offer to the absent seat.

**The departure.** A seat with no share can still be owed a fraction of a unit. The largest number of returns in the five most-owed runs was one. The router asks again; a newcomer receives a fresh log weight but inherits the seat's balance. Whether to settle departing balances is host policy.

### What can the offer floor tell us about the jobs that finish?

In stretch $j$, let each component of $\delta_j$ be a present seat’s failure rate minus the best present rate, or zero for an absent seat. On an offer with shares $p$ and pick $m$, the debt in units of work changes by $\Delta D=p-e_m$. The picked seat’s excess is therefore $\delta_j\cdot p-\delta_j\cdot\Delta D$. A return contributes zero picked excess, but any offer, including a retry, has a nonnegative quote. Add the best present rate just once per completed job. If $D_j$ is debt at the end of stretch $j$, summing from zero gives the accepted exposure above the best-rate total:

$$
\sum_{\text{offers}}\delta_j\cdot p
  + \sum_{j=1}^{3}(\delta_{j+1}-\delta_j)\cdot D_j
  - \delta_4\cdot D_4.
$$

Subtracting a constant from each coefficient vector does not change its pairing with zero-sum debt. Subtract a median to minimize the sum of absolute coefficients; the resulting sums here are $1.15,0.35,0.15,1.35$. The per-offer debt bound of $1.45$ then allows at most $4.35$ downward correction. For most-owed selection, the accepted cost scored at the fixture rates is **at least 12,565.9625**, not a lower bound on observed failures or a floor on accepted counts. If the rates and choices are already known, count accepted picks by seat and stretch and multiply by their rates: no offer-debt replay is needed.

The [exact control](../../../examples/learned_router/controls.rs) gives three seats widths $(1,1,2)/4$ twice, picking C and A at rates $(0,1,1)$. B leaves; the next widths $(3,0,1)/4$ pick B, then the same widths pick A on retry. Rates are now $(0,\text{absent},1)$. Three completed jobs cost $1$ directly; four offers quote excess $2$, and the debt correction is $-1$. Ignoring B’s offer loses the accounting identity even though it incurred no completed-job loss.

## Where it loses

| Opponent fails the agent it expects | Failure rate |
| --- | ---: |
| Learned shares, most owed | 1.000 |
| Learned shares, golden turn | 1.000 |
| Learned shares, random draw | 0.188 (mean 11,270 failures; 11,178–11,331 across seeds) |

The opponent commits to **one seat before the offer**. For most-owed it reads the public balances and increments and picks the first highest due; for golden it projects the known next counter. For a random draw it predicts the first widest seat without access to the draw or its seed. Only an actual match fails. Two equally likely seats expose the difference: the opponent predicts seat 0; positions 0 and $2^{63}$ choose seats 0 and 1, one hit and one miss. A reproducible PRNG is a simulation device, not protection against someone who knows its state. Exact accounting does not itself preclude random selection; predictability here is a property of these selection rules.

## What this says about the core

Nothing was missing. Composition is the update, a fractional step is the forgetting, the inverse of the best weight rebases the others so their factors stay in $(0,1]$, and the split, the partition and the grant rule are used as they stand. The one thing the caller writes itself is the floor, as whole units added to the cumulative ends.

The penalty is inspired by [Auer, Cesa-Bianchi, Freund and Schapire, 2002, §3 and Fig. 1](https://doi.org/10.1137/S0097539701398375). Exp3 mixes in a uniform random draw; only the drawn arm's bounded reward enters its update, divided by its draw probability. The other estimator entries are zero, not observations. Its expected regret comparison is against the best single arm on the reward table. This router adds discounting, floors and seat turnover, so it does not inherit that bound.

## What does a chosen result leave unknown?

Keep the router's log-weight penalty and forgetting, start two present seats with equal weights and draw at random. For a two-offer test, fix the loss row $(1/2,0)$ at both offers; the half is a bounded synthetic loss, not a binary job outcome. In a full-feedback control, feed both losses directly into the same update. After offer one, the full-feedback weights favour seat 1. The chosen-result rule favours it only on the branch that drew seat 0: the estimator is $(1,0)$ on that branch and $(0,0)$ otherwise. Averaging the two branches gives $(1/2,0)$; neither a single draw nor its estimator recovers the row.

As a control, replace the row by $(1/2,1)$ at both offers. Now full feedback favours seat 0. If the first draw was seat 0, the chosen-result rule still favours seat 1: it received exactly the same result as before. If the first draw was seat 1, its estimator is $(0,2)$ and it favours seat 0. Again the branch mean is the true row. Stop at the next offered distribution: randomness gives positive sampling support, not the missing result at the deadline. Most-owed selection has no such per-offer sampling identity. Keep full feedback as a simulation control; never train the chosen-result run on the other result.
