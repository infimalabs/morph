# Picking a number blind

**On the week of recorded arrivals, the safest blind pick depends on what the number controls.** To offer capacity, a lottery between two ladders had the smallest worst miss. To divide capacity among four classes of unknown rank, equal shares were safer than any lean. Neither result chooses a universal default.

Prepare the [Google trace](replay.md#the-data) for both commands below. `--batch` instead runs constructed inputs.

```sh
cargo run --offline --release --example blind
cargo run --offline --release --example blind -- --cases
```

The first eight comparisons test seven fixed ratios: golden, plastic, silver (1 + √2), 5:4, 3:2, doubling and tripling. Five use the recorded week; three enumerate constructed cases. Each has additional controls in its own units. Two further comparisons test the actual spare-worker allowances and review intervals of the [pool replay](review-clock.md#decide-every-minute-without-judging-on-just-one-minute). A minute is not a ratio: those two picks do not enter the cross-ratio ranking.

A default's **miss** is its percentage excess over the case's ideal where known, otherwise over the best listed fixed option. The mark is available only afterwards. **Safest** means smallest maximum miss over these cases. Two pre-case lotteries compete in each individual comparison; for each, maximize its **expected cost per case**, not the worst possible draw. The cross-pick ranking compares the seven fixed ratios that apply to all eight problems. Nothing is fitted.

[What if a local driver keeps changing its mind?](fickle.md) uses the same seven ratios with a fixed service bill, changing when news arrives rather than the price after the fact.

## What it prints

`--cases` prints the fixed candidates, the mixed and uniform expectations, the cheapest and dearest fixed costs, and the ideal when available, for all 8,245 cases. Divide every numeric column in a case row by the section's printed denominator. Lottery numerators are exact for the stored scores; forecasts and code lengths use fixed-point units of $2^{-16}$, and circle gaps are scored to thousandths. Only the compact case display rounds costs to whole units.

Worst miss, percent:

| Pick | Safest listed | 5:4 | plastic | 3:2 | golden | doubling | silver | tripling |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1. Which sizes to offer | mixed, 20.40 | 27.29 | 26.06 | 20.63 | 24.62 | 41.77 | 55.63 | 77.68 |
| 2. Which lengths of memory to keep | every length, 0.41 | 0.67 | 0.44 | 0.89 | 1.54 | 0.44 | 1.43 | 2.57 |
| 3. How fast a pool may grow and shrink | one at a time, 49.86 | 93.13 | 116.99 | 177.31 | 205.99 | 280.78 | 332.42 | 383.41 |
| 4. The first split, nothing known | even, 26.92 | 43.09 | 48.21 | 60.36 | 68.53 | 94.18 | 119.96 | 152.54 |
| 5. The first split, yesterday's order known | golden | 16.41 | 14.87 | 13.10 | 12.77 | 14.61 | 19.19 | 27.26 |
| 6. When to stop waiting and act | the price itself, 100.00 | 125.00 | 132.36 | 150.00 | 161.67 | 200.00 | 241.39 | 300.00 |
| 7. How to grow to a size not yet known | doubling | 523.53 | 440.09 | 349.54 | 323.37 | 299.76 | 311.94 | 349.77 |
| 8. Where to put the next of an unknown count | golden | 19900.00 | 313.10 | 33233.30 | 89.20 | 49900.00 | 105.80 | 33233.30 |
| Worst on the recorded week, picks 1 to 5 | 5:4 | 93.13 | 116.99 | 177.31 | 205.99 | 280.78 | 332.42 | 383.41 |
| Worst without the placing pick, picks 1 to 7 | doubling | 523.53 | 440.09 | 349.54 | 323.37 | 299.76 | 332.42 | 383.41 |
| Worst anywhere, picks 1 to 8 | golden | 19900.00 | 440.09 | 33233.30 | 323.37 | 49900.00 | 332.42 | 33233.30 |

Among the eight ratio comparisons, golden is safest in two and plastic in none. Over their 8,213 cases, golden's worst miss is 323.37%, the smallest of the seven fixed ratios; silver is next at 332.42% and plastic third at 440.09%. Every short-denominator fraction is at 19,900% or worse, all from circle placement. Leave placement out and doubling is safest at 299.76%.

A caller of any default sets 0 numbers. The trial itself was set up by hand with the seven ratios, change prices 0, 4, 16 and 64, worker prices 0 and 16, a price of 720 for acting, sizes to 4,096, counts to 1,000 and windows to one day.

### Starting allowance and review spacing

All arms start empty, take the same arrivals, warm up and clear every job; there is no forced shutdown or polling fee. The score is workers paid plus job-minutes waited plus priced starts and stops. At each review the cheapest of five held stations over the preceding 240 minutes sets the new allowance, using the available prefix. Compare the same 16 warm-up/price cases as the [clock study](review-clock.md).

| Blind decision | Fixed candidates | Smallest worst miss | Mixed | Uniform |
|---|---|---:|---:|---:|
| Starting allowance; review every 240 minutes thereafter | 7, 10, 15, 20, 24 spare | 20 spare: 0.21% | 15 or 20: 1.05% | 2.22% |
| Interval between reviews; start at 15 spare | 1, 5, 15, 60, 240 minutes | 5 minutes: 0.52% | 15 or 60: 1.01% | 0.94% |

Each native lottery chooses the third or fourth listed setting with weights 610:377. This tests a mixed control, not a translation from golden to a worker count. Reviewing every minute has a smaller **mean** miss (0.12%) than every five (0.13%), but a larger **maximum** (0.58%). Both comparisons reuse one week.

## Where the self-similar pick is safest, ordinary and unsafe

**Safest among these turns: placing points one at a time when the count is unknown.** A half turn revisits the same two points. Its physical hole stays half a circle; relative to the ideal gap of $1/n$ turns, that hole is $n/2$ times as wide. After 1,000 points the excess is 49,900%. Over the tested prefixes, the maximum excess was 89.20% for the golden turn, 105.80% for silver, 313.10% for plastic and 764.00% for the fractional part of π. The program uses rational approximations to the irrational turns. These figures distinguish the tested spacings, not self-similarity as a cause, or behavior past 1,000 points.

**Safest by a hair, on this one week: a first split when yesterday's order is known.** Shares that fall by the golden ratio, with the largest share given to yesterday's largest class, miss the day's own shares by at most 12.77%; 3:2 misses by 13.10% and an even split by 26.92%. The week's four classes hold 58,483, 50,865, 39,800 and 1,183 jobs. That is one week of one system, and a different mix would favour a different ratio.

**Ordinary: several ladders do comparably well.** For memory the spread is 0.44% to 2.57% against 32.97% for remembering only the last minute. For growing, doubling is safest at 299.76% and golden is 323.37%. For offered sizes, divide the lottery’s expected bill by the cheapest **listed fixed bill for that day and change price** (including the every-size option). Each bill counts capacity taken plus the price times the number of size changes. The largest percentage excess across the 28 cases was 20.40% for the lottery and 20.63% for the best single ladder, 3:2.

**Unsafe: leaning when the direction is unknown, and limiting a pool by a ratio.** With nothing known about which class is largest, any lean loses to an even split, and loses more the steeper it is: golden 68.53% against 26.92%. For the pool, every ratio limit is far behind adding or removing one worker at a time whenever a move has a price: golden 205.99% against 49.86%. The tighter the limit the safer, with no special place for a self-similar one.

Across the eight ratio picks the largest miss **in expectation at any one case** is 364.35% for the 610:377 golden/plastic lottery, versus 323.37% for fixed golden. For a uniform draw from each problem's fixed menu it is 25,793.34%.

## What it costs to get that close

The practical gain is in the work, and every ratio gets it:

- Memory: 15 lengths on the golden ladder forecast the week within 1.54% of the best listed; all 1,440 lengths get within 0.41%. Plastic keeps 25 and doubling 11.
- Sizes: the ladders offer 6 to 17 sizes up to the largest minute; every size is 94.
- Growing to 4,096: the ladders take 9 to 34 sizes; one more each time takes 4,096.

## Growing and shrinking

The pool pick prices a worker added and a worker removed separately. The two bills are nearly the same: on day 1 the 5:4 limit pays 72,458 when only adding is priced and 72,282 when only removing is. A pool that ends a day near where it began removes about as many workers as it adds, so on totals alone a price on growth and a price on shrinking are one price on round trips. What differs between them is timing, which this bill does not see.

This pool tries to clear its backlog every minute. In the [continuous-service replay](soaked.md#can-a-limit-on-growth-or-shrinking-still-win), all nine limits tie when the external range is narrow. Widening the change in the requested range makes the limit matter again. Which model describes a real pool depends on its service obligation.

## Proved and observed

Counted exactly, every case in the stated range:

- Acting once waiting has cost the price itself never pays more than twice what the oracle would, for every need from 1 to 2,880 ticks. That no fixed rule does better is the known result of Karlin, Manasse, Rudolph and Sleator.
- Doubling pays less than four times every need from 1 to 4,096, and golden pays four times or more for some. That four is the best a fixed ladder can promise is stated by Chrobak and Kenyon-Mathieu.
- A half turn leaves a hole of 500 even shares after 1,000 points.
- With nothing known about the order, the even split has the smallest worst miss of any split. For any shares, the average over all orders of the bits per job is at least two, by convexity of the logarithm, so some order costs at least what the even split always costs.
- No split names a day in fewer bits than the day's own shares.

That an irrational turn cuts the circle into holes of at most three widths is the three gap theorem, proved anew by van Ravenstein. That no turn at all does better than golden is not checked here and is not claimed.

Everything on the recorded week is observed on one week of one system. In picks 1 to 3 the mark is the best of the listed defaults, not the best possible. The mixed and by-lot columns are expected costs, not runs.

Rows from the recorded week, in [what it prints](#what-it-prints) and [where the self-similar pick is safest](#where-the-self-similar-pick-is-safest-ordinary-and-unsafe), are **not convincing** as rankings. Gaps in the worst-miss percentages are in points, not bill ratios.

## Sources

- A. R. Karlin, M. S. Manasse, L. Rudolph, D. D. Sleator, "Competitive snoopy caching", *Algorithmica* 3 (1988), 79–119.
- M. Chrobak, C. Kenyon-Mathieu, "Competitiveness via doubling", *SIGACT News* online algorithms column 10 (2006).
- T. van Ravenstein, "The three gap theorem (Steinhaus conjecture)", *Journal of the Australian Mathematical Society* A 45 (1988), 360–370.
