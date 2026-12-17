# When both pool size and class shares can change

**A strict fixed baseline hid all seven rent losses in 64 trials.** Give the fixed crew the same class tolerance as the follower before pricing the saving. First isolate what tolerance buys at the same sizing rule (`together`), then match against fixed crews at no more total waiting (`matched`).

Both week reports use the [prepared Google trace](replay.md#the-data). The default tests do not require it.

```sh
cargo run --offline --release --example together
cargo test --offline --release --example together
cargo run --offline --release --example matched
cargo test --offline --release --example matched
```

Use the [week replay](replay.md#the-model) and [class divisions](classes.md#the-model). Each minute size first, divide by backlog, then serve. There is no cap or rate limit on following. A run that strands work is ineligible: once arrivals stop, a minute with waiting but no movement, warming or service repeats forever. The two-worker [stall](classes.md#the-model) still works at horizon one. The tests check small divisions and stalls.

When service instead stays busy inside a host-supplied range, [each matched whole-week pair pays the same rent](soaked.md#can-branches-still-save-rent-by-following-their-queues). The open match also requires no more refusals or unfinished work. The finite percentages below do not carry over.

## Changing size and division

At zero delay a strict division, including checked width 0, serves $\min(B,N)$ by the [quota argument](classes.md#what-is-proved). Whenever sizing depends only on total backlog and previous size, a divided pool and an undivided one starting equal choose the same size, serve the same total and receive the same arrivals. Induction from empty gives equal rent, wait and peak, not necessarily equal movement. The [minimum movement bound](classes.md#what-is-proved) still applies when size changes.

With the carried setting $(h,s)=(w+1,8)$ and three-minute warm-up, width 4 paid 174,004 and waited 360,716. The four strict rules paid at least 181,192 and waited at least 390,654; **different rules** attained those minima. The undivided pool still won (161,586 and 308,081). Taking the first class with room instead of picking by load erased the gain (187,050 and 412,667). Width 16 never finished at delay 3 or 10. At zero delay even width 1 raised pay from 193,825 to 196,828 and wait from zero to 2,937.

Choose the completing width with least wait, narrower on ties, from 0, 1, 2, 4, 8 and 16. Across the 15 swept settings it beat **every** strict rule on **both** measures in 0, 10, 12 and 13 cases at delays 0, 1, 3 and 10. Nine of the ten losses at positive delay had zero sizing slack; the other was $(w,h,s)=(1,16,4)$. The largest improvement, at $(10,1,16)$, still lost to a fixed crew below.

## The carried rule

Now choose the cheapest completing fixed pool of 1–128 workers that waits no more than the follower. Try strict divisions only, then all ten. Both sides see the week; the follower tunes only width within each sizing rule. **Share** divides rent by matched fixed rent, not wait.

| Delay | Width | Follower paid / waited | Peak | Strict fixed size / share | Any fixed size / share |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 193,825 / 0 | 94 | 94 / 20.5% | 94 / 20.5% |
| 1 | 2 | 178,841 / 116,087 | 71 | 26 / 68.2% | 26 / 68.2% |
| 3 | 4 | 174,004 / 360,716 | 80 | 24 / 71.9% | 23 / 75.0% |
| 10 | 4 | 172,440 / 1,216,094 | 57 | 22 / 77.7% | 21 / 81.4% |

At delay 3, strict against strict gave 74.9%. Allowing width only to the follower gave 71.9%. Fixed 23 at width 4 paid 231,886 and waited 300,190, below the limit of 360,716. Saving a quarter of rent still required a peak of 80 against 23.

## All 64 rows

Including the carried setting, the follower saved rent in all 46 rows with horizon at least the delay (15.9–91.9% of fixed) and 11 of the other 18. Here are the seven losses:

| Delay | Horizon | Slack | Width | Paid | Waited | Peak | Fixed size, width | Fixed paid | Share | Share against strict |
|--:|--:|--:|--:|--:|--:|--:|:--|--:|--:|--:|
| 3 | 1 | 0 | 8 | 291,735 | 141,404 | 229 | 28, within 8 | 282,352 | 103.3% | 82.7% |
| 10 | 1 | 0 | 16 | 556,536 | 406,205 | 427 | 27, within 16 | 272,484 | 204.2% | 87.6% |
| 10 | 1 | 4 | 16 | 513,264 | 343,681 | 432 | 28, within 16 | 282,548 | 181.7% | 49.9% |
| 10 | 1 | 16 | 16 | 451,288 | 221,787 | 444 | 32, within 16 | 322,560 | 139.9% | none to compare |
| 10 | 2 | 0 | 16 | 323,792 | 492,212 | 227 | 26, within 8 | 262,392 | 123.4% | 80.3% |
| 10 | 2 | 4 | 4 | 319,285 | 443,041 | 228 | 27, within 8 | 272,430 | 117.2% | 62.1% |
| 10 | 2 | 16 | 8 | 297,870 | 272,449 | 209 | 29, within 16 | 292,639 | 101.8% | none to compare |

The last column is what a strict baseline would have said. In five of these seven rows the following pool paid less than every strict fixed pool of up to 128 workers that waited no more, and in the other two no such pool waited as little. At a 10-minute warm-up with a horizon of 1 and a slack of 4, the cheapest strict fixed pool has 102 workers and the cheapest held within a width has 28. A strict baseline hid every one of the seven losses.

## Chosen the day before

Under the carried setting, take yesterday’s least-waiting width and its rent match across all ten fixed divisions. Run both unchanged on today’s cold day. The donor rule itself was selected on this week. These are ratios of summed rents through drain, **not** matches on today’s service.

| Delay | Following / fixed rent | Days paying less | Of those, waited no more |
|---:|---:|---:|---:|
| 0 | 25.7% | 6 | 6 |
| 1 | 69.8% | 6 | 5 |
| 3 | 78.0% | 6 | 3 |
| 10 | 85.2% | 6 | 3 |

Against the **same sizing rule** with strict division, yesterday’s width paid and waited less in all 18 positive-delay trials and tied in the other six. Against **yesterday’s fixed crew**, it saved rent in all 24 but waited no more in only 17. Day 7 lost on wait at every positive delay. At delay 10 it saved 11,873 worker-minutes but added 82,744 job-minutes versus fixed 23 at width 8. Total waiting does not bound the longest individual wait.

## A width can wait less than no classes at all

For a fixed pool the class study proves that the undivided pool waits no more than any division. Under a following size it is not so. With no warm-up, a horizon of 16 and a slack of 16, the undivided pool pays 175,907 and waits 604,420, as width 0 does. Held within 2 the divided pool pays 176,525 and waits 599,212: it waited less and paid more. A test checks these figures.
