# Calendar replays

[Anonymous port replays](ports.md) · [Stream replays](stream.md) · [Stream controls](views.md#stream)

Can the chain reader (`experimental::stream::Chain`) find the calendar's structure on its own? It gets no width, law or channel. Every run below uses the largest order the library accepts (12) and its default arithmetic. No reader constant was changed for these feeds.

## What does the chain reader find in month lengths?

Run `cargo test -p morph-viz --lib calendar`. The default tests take well under a second.

**Measured.** Feed the length in days of every month from January 1600 for 3,200 years (38,400 words), using the civil rule. With `Chain::with_local_order` the first sparse law suggests twelve positions. Instead of dividing the order by twelve, the reader waits for 24 rounds to fit each position separately and tests a fresh round. The other eleven months stay constant. February learns $x^4-1$ and splits into four phases.

Each constant phase keeps its level on the first miss. In February 1700 the prediction is 29 and the receipt is 28. In 1704 that phase still expects 29 and gets it. There are **24 misses**, exactly the common century years. Their 23 intervals in months repeat 1,200, 1,200, 2,400. Fitting all intervals at half their length gives $x^3-1$. That is a retrospective fit, not a forecast of the first exception.

Holding a level costs an extra miss on a permanent step. The second consecutive miss on that phase sets the new level. The `local_levels_wait_for_another_miss_on_the_same_clock` test checks both the isolated and permanent cases.

### Can the exceptions themselves be forecast?

**Measured.** The [second forecast](../src/scene/stream/calendar/exceptions.rs) cuts the 24 wrong months to **eight** on the same receipts. After February 2600, seven settled intervals suffice to call February 2700 with a correction of $-1$ day. All 16 calls through 4700 are right, including the waits across leap centuries. The first eight omissions were not forecast.

The unmodified local chain still receives every word. On each wrong prediction, feed its signed error (receipt minus prediction) and the distance since the previous miss to separate `Growing` readers, omitting the first unknown distance. Each has room for 25 samples, enough to fit order 12 and test one more. When both speak, reserve the positive delay and nonzero correction. Keep one reservation until due even if an earlier miss intervenes. Add the correction to the chain's forecast **only at that tick**, then retire it. A spurious correction spoils a correct word. A wrong amount on a true miss leaves both forecasts wrong.

**Control.** Repeat 11, 23, 7, 17, 31 for 621 words. Starting at tick 200 (zero based), add alternating $+7,-3$ every 40 ticks through 560. At 560 the readers have already made five successful corrections and call $+7$ at 600. Change only the ending:

| Ending | Wrong without correction | Wrong with correction | Spurious |
|---|---:|---:|---:|
| Add 7 at 600 | 11 | 5 | 0 |
| Omit it | 10 | 6 | 1 |
| Add 7 at 595 or 605 instead | 11 | 7 | 1 |
| Subtract 7 at 600 | 11 | 6 | 0 |
| Raise the same position permanently by 7 from 575 | 12 | 8 | 1 |

The omission costs one **at 600**, even if the tape stops there. On the permanent rise the chain misses at 575 and 580, then holds the new level. Adding seven again at 600 is a new error. Neither reader gets the period, the change times or the calendar.

### What does sharing the order cost?

The default `Chain::new` still reads the same three levels indirectly, with less history before its first forecast:

1. **Months.** The month feed splits into twelve strands, one per month. Eleven never miss: seven at 31, four at 30. Only the February strand misses.
2. **Leap years, as a rhythm of breaks.** February's strand does not learn 28, 28, 28, 29 as its own law $x^4-1$. Splitting order 12 into twelve strands leaves each strand order 1. So February's strand reads a constant. It re-seats on each leap day and again on the next year's 28. Its breaks come 12 months apart, then 36. Feed those spacings to a fresh reader of the same kind and it splits them into two strands, 12 and 36: the four-year cycle.
3. **Centuries, as the law of their breaks.** In a common century year (1700, 1800, 1900) one leap day is absent. The 36 strand then reads a single 84 and re-seats twice. Over 3,200 years that strand misses 48 times, two for each of the 24 common century years. The spacing reader's own break reader (`Chain::breaks`) learns $x^6-1$ on spacings 2, 46, 2, 46, 2, 96 in its own ticks: two common centuries 48 ticks apart, then 98 across the leap century 2000. That is the 400-year rule: common century years 25 leap-year slots apart, then 50 across a leap century.

**Limits of the default reading.**

- **$x^4-1$ in February's strand.** This needs a strand of order 4. The reader divides its order among its children, so twelve strands of order 12 get order 1 each, and 48 is beyond the library's order ceiling of 12.
- **Single breaks that return to the law at once.** A strand of order 1 seats on its newest word. A leap day, or an 84 among the 36s, becomes the new seat, so the next ordinary word is a second break. Every exception shows as a pair of breaks, one tick apart in that strand. The spacing reader still recovers the rule, but from pairs.
- **The centuries in one reader.** The month reader's own break reader sees spacings 12, 36, … and an 84 once a century. That period is 48 or more words, beyond order 12. The rule shows only once the spacings are fed again.

### What if each discovered strand gets a fresh reader?

**Measured.** Replay every position of the learned twelve-way split separately, each with the original order ceiling of 12. This is a second pass, not the original child's forecast. Eleven readers learn constants. Only the second position (February) splits again, into four constant phases forecasting 28, 28, 28 and 29 days.

In 1700 it predicts 29 and receives 28. The other three phases keep their forecasts. In 1704 the affected phase predicts 28 and receives 29, then recovers. These are the only two misses per common century, 48 in all. A leap century such as 2000 causes neither miss. In years the intervals are 4, 96, 4, 96, 4, 196, and the strand's break reader learns the same $x^6-1$ as above.

## What does the reader do with the weekday a month starts on?

**Measured.** Feed the weekday of each month's first day from January 1600 through December 1999, Sunday 0 to Saturday 6. The reader returns `Learning` on all 4,800 words. It never proposes a law or issues a forecast.

**Proved.** Compare the runs starting in January 1600 and January 1628. They start on the same weekday: 28 years with seven leap days make 1,461 weeks. Their first **866** month starts agree, through February 1672 and February 1700. Then 1672 has a leap day and 1700 does not. The two March starts differ. Any fixed recurrence of order at most 866 would give equal successors from equal histories, so none fits the whole feed. The test checks that equality and the first disagreement on the very words given to the reader.

The 400-year calendar repeats after 146,097 days, or 20,871 weeks. This gives an upper bound, the law $x^{4800}-1$, not the lower bound. To recover month lengths, keep the running day count before reducing modulo seven and take differences. The reader does not use arithmetic modulo seven.

## Can a reader recover a two-hour delay?

Generate source and documentation events at the same irregular hours, with every documentation event shifted two hours later. The reader counts one touch per directory per event, retains empty hours, and recovers the planted delay.

```sh
cargo test --locked --offline -p morph-viz --lib commit_hours_recover_a_documentation_delay
```
