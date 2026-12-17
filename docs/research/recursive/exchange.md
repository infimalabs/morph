# What is one bit worth to the worker pool?

**The pool can run on one exchange rate. Its readings do not establish one correct rate.** On centered arrival errors, a rate measured on day one came within 0.09% of the best tested constant in total. The same conversion on raw bill surprise had a worst case 61.69% above that case's best tested rate. A bit prices an observation under a probability model. What a change of setting is worth is a different question.

```sh
cargo run --locked --offline --release --example flux -- --exchange
```

## A price set before the decision

The command runs the existing [three surprise rules](unattended.md#can-the-pool-steer-by-surprise-instead-of-comparing-alternatives). The signed balance is in bits. Multiply its magnitude by the exchange rate (worker-minutes per bit); move one station for the next minute only if that covers the declared movement price times the change in spare slots. The host still sets the service obligation, prices and available stations. A station change is not itself a worker start. With free moves all positive rates give identical decisions within a signal; the first printed minimum is a tie in those rows.

The nine fixed rates run from 1/256 to 256, in factors of four. The tenth is read once from the initial day, **before the scored days**, and shared unchanged across all receivers. For each of 1,439 adjacent minute pairs let $m$ be the previous count floored at one and $k$ the new count. Divide the sum of $|k-m|$ by the sum of $|k-m|\log_2(1+1/m)$. The numerator is forecast error in one-worker-minute jobs; the denominator is absolute centered surprise in bits under the geometric count model. This gives **7.034296 worker-minutes per bit**. It translates the size of a reading error, *not the causal value of acting*. A day with no error cannot identify this rate. No future bill enters it.

| Signal | Best common grid rate (afterwards) | Bill at that rate | Bill at day-one rate | Worst day-one-rate gap to best grid rate for the case |
|---|---:|---:|---:|---:|
| Centered arrivals | 4 | 4,066,683 | 4,069,990 | +10.00% |
| Centered bill | 4 | 4,199,301 | 4,241,912 | +23.62% |
| Raw bill | 1/256 | 4,660,579 | 5,261,242 | +61.69% |

**How flat?** For arrivals the neighboring grid rates 1 and 16 cost 1.14% and 2.54% more in total than 4. For raw bills the minimum is at the low end of the sweep; 1/64 already costs 5.48% more. That is not a continuous optimum. The calibrated rate sometimes beats the case's best *grid* rate because it is not on the grid. At equal weight per signal and case the best single grid rate costs 13,428,402, **5.21% more** than choosing a grid rate separately for each of the 48 cases after seeing the bills. Summing three alternative uses of the same data does not create three independent weeks, or a recommendation to deploy all three. For scale, holding costs 4,186,586 across the 16 cases for one receiver.

All arms see the same recorded minutes, start at 15 spare, clear toward a two-minute horizon, choose among 7, 10, 15, 20 and 24 spare, and pay for days 2–7 through drain. Rent and waiting each cost one per unit-minute; the host supplies readiness of 0, 1, 3 or 10 minutes and price 0, 1, 4 or 16 per worker moved. One active pool and one geometric forecast per decision; no shadow simulations. Only the read-from-history rate needs the additional first-day calibration pass. CPU time is not in the bill. These are experiment and host settings, **zero caller-tuned policy numbers**.

## When the price does determine the odds

A different service contract has an exact answer. Each day of an unknown wait costs one. On seeing that today's service is needed, buy **before** renting for four and never pay again. A known duration $n$ costs $\min(n,4)$. The duration is fixed independently of the random draw; it cannot end in response to seeing you buy. [Online Algorithms, §§26.1.3–26.2.2](https://www.cs.cmu.edu/~15850/notes/lec26.pdf) gives the discrete model and the best possible deterministic and randomized ratios. The following is an exact four-day purchase-price example, not a fit on the job trace.

- **Fixed:** buy on day 4. Worst cost ratio is $7/4$. Buying earlier loses at least as much if the wait ends on the purchase day; buying later loses at least as much on a long wait. Never buying has unbounded ratio.
- **Draw once:** buy on days 1, 2, 3, 4 with integer weights **27, 36, 48, 64** out of 175. The weights increase by $4/3$; they equalize expected cost divided by the ideal across every duration. At duration one the costs for the four draws are `4,1,1,1`: expectation $256/175$, but the unlucky first-day buyer pays **four times** the ideal. At four days or longer the costs are `4,5,6,7`, expectation $1024/175$. The worst **expected** excess drops from 75% to 46.29%; individual outcomes are not protected by that bound.
- **Why nobody can do better:** put duration weights **16, 12, 9, 27** on days **1, 2, 3, 7**. Their weighted offline bill is 175. Buying on any fixed day from 1 to 4 has weighted cost 256; days 5–7 cost more and buying after day 7 costs 256 on these inputs. Any randomized online rule here is a mixture of purchase days: until the wait ends its only observation is that service continues. Its weighted expected cost is therefore at least 256. If it had ratio below $256/175$ on every duration it could not reach 256. The command enumerates every cell through duration 7 and checks both upper and lower certificates in integers; longer durations add no new cell for the two reported rules.

This is not [mixing two fixed ratio defaults](blind.md). The draw covers all four purchase days and optimizes the **worst expected ratio**, not the mean bill on a recorded week. The price alone selects those odds only *after* the observation timing, action set, adversary and objective are fixed. It supplies no conversion between a model's bits and another host's work.
