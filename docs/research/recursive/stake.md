# The same belief, two different reasons to split

```sh
cargo run --offline --locked --release --example stake
```

Suppose exactly one of A and B succeeds, A with probability $p$. Allocate a fraction $a$ to A and the rest to B. The winning side pays twice its stake, including principal; the other pays zero. There is no reserve, fee or leverage. With $p=0.75$, splitting 3:1 is best if the output of each round becomes the next input and the objective is long-run log growth. If instead a fresh unit arrives each round and rewards **add**, allocating everything to A is best. Same evidence, different objective. This is a stylized allocation experiment, not a model of an actual market or team.

## Compounding and the price of being wrong

For repeated independent outcomes with fixed $0<p<1$ and positive fractional stakes, the long-run logarithmic growth per round is

$$G_p(a)=p\log(2a)+(1-p)\log(2(1-a)).$$

This follows by multiplying the realized factors, taking logs and applying the law of large numbers to the success frequency. Subtracting from the value at the true chances cancels the payout terms:

$$G_p(p)-G_p(a)=p\log\frac p a+(1-p)\log\frac{1-p}{1-a}=D_{\mathrm{KL}}(p\Vert a).$$

The right side is nonnegative: applying $\log u\le u-1$ to $a/p$ and $(1-a)/(1-p)$ gives the result, with equality only at $a=p$. With a positive chance of the uncovered outcome, all-in has expected log growth $-\infty$; that outcome eventually occurs almost surely under independent repetitions. The same cancellation works for $n$ exclusive events with fixed positive payouts: the loss is $\sum_i p_i\log(p_i/a_i)$. The [example](../../../examples/stake.rs) normalizes three weights with `Weights::cuts`: truth `(1/2,3/8,1/8)` versus stakes `(1/2,1/4,1/4)` costs 0.06540602 nats per round. This is the classical growth criterion; see [Kelly, *A New Interpretation of Information Rate* (1956)](https://doi.org/10.1002/j.1538-7305.1956.tb03809.x).

Under additive rewards, the expected gross payout per fresh unit is $2[(1-p)+(2p-1)a]$. This is linear: spend everything on A when $p>1/2$, everything on B when $p<1/2$, and any mix when tied. At $p=0.75$, proportional stakes give **0.130812 nats/round** compounded and **1.25 units** additive gross; all-in gives **$-\infty$** and **1.50 units**, respectively. Maximizing expected terminal wealth is also not the same as maximizing typical log growth.

## Temper the odds, not the probability

For a reported belief $b$, Morph takes a fraction $f$ of its log-odds scale and converts back to shares. The resulting stake is $a=\operatorname{logistic}(f\operatorname{logit} b)$. Thus $f=0$ means even stakes, not no stake; $f=1$ trusts the report. At truth 0.75 and belief 0.90, fraction 0.5 gives odds $\sqrt{9}=3$, restoring the correct 3:1 split. But applying 0.5 when the original report **was** 0.75 costs 0.030738 nats per round. No fraction is uniformly safer.

Here is a precise meaning of “safest”: suppose historical calibration supplies $p=0.70$, the next report is only known to lie in $[0.65,0.95]$, and one common $f\in[0,1]$ must be chosen *before* seeing it. Minimize maximum log-growth gap in this restricted family. As a function of $z=f\operatorname{logit}b$, the gap is $\log(1+e^z)-pz$ plus a constant, convex since the second derivative is $a(1-a)>0$. Its maximum on the report interval is at an endpoint. The low-report loss decreases throughout $[0,1]$ because even its full stake is below truth. The high-report loss decreases until $f=\operatorname{logit}(p)/\operatorname{logit}(0.95)$, then increases. It starts below the low-report loss for small positive $f$ and ends above it. Their crossing on the increasing branch is the unique minimax solution: **$f=0.48749237$**, worst loss **0.03326823**, versus 0.08228288 at zero and 0.32376069 at one. An unrestricted allocator that already knows this $p$ would simply use $p$. This conditional example is not an estimator for unknown truth.

## An actual whole-unit account

The [replay](../../../examples/stake/replay.rs) starts with $2^{20}$ units. Each round the winning side receives twice its **whole-number** stake. For the tested 3:1 split, round quarters to nearest, ties to even. Complementary rounding conserves the stake: a tie requires an even total, so rounding the two complementary half-integers to even yields complementary integers. Wealth is stored in base $2^{32}$; no wrapping counter, logarithmic substitute or reset when the account grows. Only the final reported logarithm uses a rounded leading mantissa. Tiny stakes can round to zero; the fractional optimum does not guarantee finite-bankroll survival.

On 65,536 seeded rounds, A won 49,197. The final balance had **12,460 bits**. Measured growth was **0.131566393 nats/round**, agreeing at the printed precision with fractional stakes on those same outcomes. The exact expectation over independent fractional rounds was **0.130812036**; the difference from the replay is not a numerical precision claim. Changing the starting wealth or observing another outcome sequence can change the result.

**Decision:** keep payoff rules, risk criterion, belief calibration and whole-account arithmetic in the consumer. The kernel's existing odds, fractional scale and share operations already express the allocation. Merely calling two work streams “bets” does not establish exclusivity, compounding, or any of these payoff laws.
