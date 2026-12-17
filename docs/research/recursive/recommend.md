# Can a learner choose how quickly to forget?

```sh
cargo run --locked --offline --release --example blind -- --recommend
```

A learner that never chose a forgetting rate in advance came within **44.21 bits** of the least costly fixed rate on 150,331 jobs (about 0.00029 bits per job). It did not do so for free: following the best performer so far on the doubling ladder took 14 four-class forecasts and updates per minute. If a single update is the budget, the falling-rate rule is a useful control: 1,019.71 more bits than doubling, but no other models to maintain.

One recorded week is **not convincing** as a ranking of forgetting rates. Differences in coding cost and in mistakes are separate measurements.

## What did the learner actually predict?

At the start of a minute, recommend the class with the greatest count and quote odds for all four classes. The [prepared Google trace](replay.md#the-data) records counts, **not** the order of jobs within a minute. Keep the prediction unchanged for all arrivals in that minute. Every arrival outside the recommended class is one mistake; an arrival in class $i$ costs $-\log_2 p_i$ bits. A minute with no arrivals costs nothing, but the memories still decay. Nothing reads the current outcomes before the choice. This tests a next-job classifier at minute resolution, not a reconstruction of which job was first.

Each [fixed learner](../../../examples/blind/recommend.rs) starts with zero counts. For span $w$ minutes and observed counts $n_i$, quote $p_i=(c_i+1)/(\sum_j c_j+4)$, score, then update $c_i\leftarrow (1-1/w)c_i+n_i$. The one extra count per class keeps all odds finite. The falling schedule uses $1/\sqrt{t}$ in place of $1/w$ at minute $t$ (starting at one). The causal commonest-class control counts everything seen with no forgetting; the separately labeled constant uses the whole week's class frequencies and is not deployable at minute one.

Each ladder uses the [same seven growth rules as the blind comparison](../../../examples/blind.rs), starting at one minute and stopping at the known length of the replay. Its prediction follows the rung with the **least accumulated bit cost through the previous minute**, not the fewest top-one mistakes. Ties go to the shortest span, or the lowest class index. The union contains 110 fixed spans. One day is 1,440 minutes; daily scoring does not reset the models. Those conventions, the seven candidate grids and the prior are study choices; the caller sets zero rates. A replay shares identical rungs, but the printed work is what each policy would do alone: a ladder of $k$ rungs scores and updates $k$ four-class vectors and makes $k-1$ leader comparisons each minute. Those are counts, not timings.

| Rule | Mistakes | Bits | Model updates/minute |
|---|---:|---:|---:|
| Commonest so far | 91,885 | 243,821.46 | 1 |
| Falling rate | 90,189 | 241,029.87 | 1 |
| Doubling | 88,997 | 240,010.16 | 14 |
| Plastic | 88,959 | 240,013.53 | 31 |
| Golden | 88,963 | 240,063.82 | 19 |
| Span 16, best fixed by bits afterwards | 88,929 | 239,965.95 | 1 |
| Span 12, best fixed by mistakes afterwards | 88,648 | 240,054.13 | 1 |

All seven ladders beat the two causal single-model controls on both measures. The spread between ladders was 189.82 bits, under 0.08% of the cheapest ladder's total. Doubling beat plastic by 3.37 bits with fewer than half the updates. This is evidence for comparing memories here, **not** for a special ratio or a universal benefit over one well-chosen span. Among 49 day/ladder combinations, the largest signed gaps to that day's best fixed setting were **104.43 bits and 297 mistakes**, both on day six with tripling. The two minima are taken separately; the model best at stating odds need not be best at picking one class.

## How much can frozen odds cost against the best fixed window?

Declare a positive cap $B$ on arrivals per minute **before** forecasting. Keep $K$ positive four-class forecasts, one per fixed window. With normalized weights $w_e$ from *previous* minutes, publish one vector $p=\sum_e w_e p_e$ for the entire next minute. After observing counts $n_i$, charge each expert $L_e=-\sum_i n_i\log_2 p_{ei}$, multiply its weight by $2^{-L_e/B}$, and renormalize. An empty minute costs no bits and leaves the weights alone; each expert's count memory still decays. If the cap is exceeded, refuse the comparison rather than changing $B$ after seeing the data.

For $\sum_i n_i\le B$, the function $G(p)=\prod_i p_i^{n_i/B}$ is a concave weighted geometric mean: include a dummy coordinate equal to one with the missing weight $1-\sum_i n_i/B$. Thus $2^{-L(p)/B}=G(p)\ge\sum_e w_e G(p_e)$. Multiplying these inequalities over time cancels the successive normalizers. For any one expert $e$ with initial weight $\pi_e>0$ this gives

$$L_{\rm mix}\le L_e+B\log_2(1/\pi_e).$$

Uniform weights cost at most $B\log_2 K$ bits against the **best represented fixed window** over the whole tape. This is an upper bound on excess log loss, not a promise to beat that window, follow the best *switching* sequence, make fewer top-one mistakes, or save worker time.

**Why not just $\log_2 K$?** After the same prefix let two generic experts quote $(0.9,0.1)$ and $(0.1,0.9)$. At least one class gets probability at most $1/2$ in any frozen odds. If all $B$ arrivals have that label, the excess over the correct expert is at least $B\log_2(1.8)$. With $B=4$ even the minimax half-and-half quote pays 3.39 extra bits, not one. These are two possible continuations, not the initialization of this study's identical empty memories. Mixing *joint* batch distributions or updating odds after each job changes what the host publishes.

`cargo run --locked --offline --example blind -- --batch` runs stationary and changing synthetic tapes with the same four windows (1, 2, 4 and 8 minutes), cap four set by construction, including empty minutes. It prints cumulative bits and mistakes for the mixture and for the hindsight window selected **by bits**; the mixture scores and updates all four experts, then also scores their shared quote. It is separate from the recorded week above: no future maximum from that trace was used as its cap.

## What did the comparator hold fixed?

[Feder and Polyanskiy, §1.1, eq. 5](https://proceedings.mlr.press/v134/feder21a.html)
compare against a single distribution from a declared model class on
the whole sequence. Here we also compare against a fixed **rate**:
its forecast changes with the previous counts. The two comparators
need not even agree on the sign of excess loss.

For three one-job minutes, keep four classes and the same one prior
count per class. Compare a uniform quote to the best of spans 1 and 2
and to the replay's smoothed week-wide constant, fitted here on just
those three jobs. The table gives products of the probabilities quoted
for the observed outcomes; larger is better.

| Observed classes | Uniform | Fitted constant | Span 1 | Span 2 |
|---|---:|---:|---:|---:|
| A, B, A | $1/64$ | $18/343$ | $1/100$ | $3/220$ |
| A, A, B | $1/64$ | $18/343$ | $1/50$ | $1/55$ |

For A, B, A the constant probabilities of A and B are $3/7,2/7$;
span 2 quotes the observed classes $1/4,1/5,3/11$. Uniform's excess
loss in bits is $\log_2(1152/343)>0$ against the constant and
$\log_2(48/55)<0$ against the best fixed span. Swapping the last two
jobs keeps the fitted constant unchanged, but span 1 wins and the
excess becomes $\log_2(32/25)>0$. An unrestricted best constant would
instead use the empirical odds and give product $4/27$ on both
orders; it is not the smoothed replay arm. Use the fixed-rate
comparison to judge forgetting on this tape. Neither comparison
measures the cost of acting on a prediction.

## What transfers to training?

[Besson and Kaufmann](https://arxiv.org/abs/1803.06971) study removing a known horizon by restarting at growing horizons; their geometric restarts preserve some bounds and not others. These ladders run concurrently and never restart. [Orabona and Pál](https://proceedings.mlr.press/v64/orabona_parameter_2016.html) give parameter-free online linear optimization via coin betting, with a guarantee competitive with a tuned learning rate. Following the best rung so far is not their algorithm and inherits none of those guarantees.

A real recommender chooses among items for a user and often sees feedback only for the items it showed. Here there are no users, item features, ranked lists, learned embeddings, gradients or effects of a recommendation on what arrives. All learners get every label. One public trace establishes neither held-out generalization nor serving latency. What the experiment earns is a cheap baseline for a future learner: measure accuracy **and** the cost of its odds, on the same information, against a one-update rule.

## Does waiting longer require forgetting?

No. [Besson and Kaufmann, §2 Algorithm 1](https://arxiv.org/abs/1803.06971)
start a fresh horizon-specific learner after each boundary. Theorem 4
preserves the order of an $O(T^\gamma(\log T)^\delta)$ upper bound with
geometric boundaries ($0<\gamma<1$, $\delta\ge0$, under its remainder and
spacing conditions). In the i.i.d. stochastic bandit model a logarithmic
*lower* bound on the base learner becomes $\Omega((\log T)^2)$ under
these restarts (Theorem 5). Faster, doubly exponential boundaries can
instead preserve a logarithmic upper bound (Remark 8, given a bound
$c\log T$ for the base learner). Those are expected bandit regret bounds
against a fixed arm, not costs for publishing a decision less often.

In a [finite control](../../../examples/blind/tests.rs), everyone sees the
same A/B label after predicting it, and starts by predicting A. A learner
remembers the last label. Start with an endpoint of 2, then double it
(2, 4, 8, 16, …) or square it (2, 4, 16, 256, …). At round $t$ just
*after* an endpoint, either reset the memory to A and resume predicting
each round from memory, or read the current memory once and publish
that prediction until the next review without stopping the updates.
The simplest control uses the last label each round with no boundary
action. No rule knows the stopping round.

Charge one unit per mistake and one per restart or scheduled review
after startup. Reading each label once is common to all arms. On the
20-round tapes below, entries are **misses + boundary actions = bill**.

| Boundary rule | B throughout | B through round 7, then A |
|---|---:|---:|
| Geometric, restart | 5 + 4 = 9 | 4 + 4 = 8 |
| Faster, restart | 4 + 3 = 7 | 4 + 3 = 7 |
| Geometric, review only | 2 + 4 = 6 | 3 + 4 = 7 |
| Faster, review only | 2 + 3 = 5 | 11 + 3 = 14 |
| Use the last label | 1 + 0 = 1 | 2 + 0 = 2 |

On all B, the first restart introduces a wrong A at round 3; the
review instead reads B. Ending after round 8 avoids the round-9
restart and its miss. When A starts in round 8, geometric review
reads that change and acts at 9; faster review does not act until 17.
Move the change one round later and reset happens to guess A correctly
at 9 while geometric review reads the preceding B. These are price
and timing controls, not estimates of future misses. In this case
using the last label is cheaper than either schedule. Keep the
estimator when only the review cadence needs to change; price a reset
separately if there is a reason to discard its history.

`cargo test --locked --offline --example blind slower_reviews_keep_the_reading_that_horizon_restarts_discard`
