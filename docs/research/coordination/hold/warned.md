# How much could starting a worker before a job arrives save, and how good must the warning be?

**A free, exact warning saved the sleeping stepper 6.14 to 13.78 percentage points of the reference bill at move price 1, but only 0.08 to 1.00 at price 32.** On 2,000 generated records, starting early accounted for 3.29 to 8.98 points at price 1; the rest came from keeping a worker that would have left. For on-demand service, adding perfect start warnings to perfect keep warnings actually raised the bill in 16 of 30 comparisons. The study did not test a forecaster or establish how accurate one would have to be.

Compare the same [worker and prices](README.md#definitions) before
asking whether [a paid prediction](echo.md) can realize the saving.

```sh
cargo run --release --locked --offline --features experimental --example readiness -- --hold-warned
```

The [Rust reader](../../../../examples/readiness/told_report.rs) generates 400 records for each of five workload families (seeds 3200 to 3599) and uses the same decisions as the raw `--warned` replay. The stepper’s memory starts empty once per record; the worker starts absent in each of the 318,161 service blocks. A warning can look one minute ahead within a 120-minute block, never into the next block. Nothing was tuned, and no real record was read.

## What is measured

**The warning** tells a rule, at the opening of a minute, that the next minute of the block holds an offer. It is never wrong and costs no read or test.

**Three rules** are each scored three ways. **On demand** starts a worker when a job is waiting and lets it go when none is. **The hold** keeps its worker for [the break-even hold](README.md#definitions). **The stepper** is the golden [sleeping stepper](ledger.md#hold-nap).

- **As it is:** the warning is not heard.
- **Kept:** a worker that is present stays for the next minute when the warning sounds.
- **Warned:** as kept, and a worker that is absent is started one minute ahead. At the opening its early start was for, a rule looks at no age and counts no run-out: it knows the offer is arriving.

**The keep part** is the bill as it is less the bill kept. **The start part** is the bill kept less the bill warned. **The warning saves** their sum. All three are in points of the reference bill, with a jackknife standard error over records in parentheses.

**The excess** is a rule’s bill above the cheapest of three fixed rules per record (on demand, keep one, the hold; none of them warned), as a percentage of that reference bill.

**A bare minute** has no worker and no job, a next minute in its block, and no offer in that next minute. **The share an offer follows** is the warned starts divided by the warned starts plus the bare minutes. It is the base rate among eligible minutes **on the exact-warning policy’s path**. A forecaster’s prior hits, misses and false starts can leave workers present at different times.

## A wrong start and a right one

The ledger charges 16 for a worker minute, whether the worker warms, idles or serves, 16 for a minute a job waits, and 16 × price for a move.

- **An isolated false start** on an otherwise empty tape warms a worker for one minute and moves it in and out: 16 + 32 × price. That is 48 at price 1 and 1,040 at price 32. A unit test of the example requires it on eight empty minutes at both prices.
- **A keep that nothing follows** is one idle minute: 16 at any price, also required by a unit test.
- **An isolated correct start, on demand.** If one job arrives, it waits one minute less (worth 16) and the worker leaves sooner. A backlog can propagate that saving to later jobs.
- **An isolated correct start, under a hold.** If release still happens at the same opening, starting a minute earlier costs one extra worker minute. For one isolated job away from the block boundary, that can cancel one saved waiting minute. Consecutive arrivals and the time needed to finish serving jobs after a block ends can change the balance.

For fixed net saving $s$ per hit and cost $c$ per miss, precision $q$
breaks even at $qs=(1-q)c$, or $q=c/(c+s)$. With isolated on-demand
starts at price 1 that is $48/(48+16)=75\%$. This is not a threshold
for a real predictor: alerts change which openings are eligible, false
starts need not be isolated and waits spared are not net savings.

## Can starting early hurt even with a perfect warning?

Yes. On demand, warming early can shift the next release earlier and
force another start. The start part turns negative from price 8 in four
families and from price 4 on heavy tails.

The opposite can happen without simultaneous arrivals. At price 1 take
`00011000`: the hold of four with keep warnings loses two waiting
minutes and bills 170. Starting early adds one idle minute, removes
both waits and bills 154. The two gains don't come from two warnings:
serving the first job sooner also advances the second.

**Told the next minute, on demand is cheaper than the warned stepper at prices 1 and 2 in every family, and dearer at price 8 and above in every family.** Warned, on demand is 13.95% to 15.96% below the yardstick at price 1, against the stepper’s 3.79% to 12.88%. At price 32 it is 76% to 365% above. The stepper learns its hold from gaps as if it had no warning.
