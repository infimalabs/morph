# Can a rule start its worker early by expecting the last gap to repeat?

**Repeating the last gap raised the sleeping stepper’s bill in all 30 workload–price comparisons.** On 1,999 generated records the increase ranged from 2.98 to 11.87 percentage points of the reference bill; the bill fell in only 6 of 11,994 record–price pairs. The equal-period control was an exception at the two lowest move prices: the echo saved 4.96 points at price 1 and 0.51 at price 2. On the jittered control it cost 7.76 to 11.05 extra points at every price.

Unlike a [perfect warning](warned.md), a correct prediction costs an
inspection and need not change service.

```sh
cargo run --release --locked --offline --features experimental --example readiness -- --hold-echo
```

The [Rust reader](../../../../examples/readiness/told_report.rs) generates 400 records for each of five workload families and two controls (seeds 3600 to 3999) and uses the same decisions as the raw `--echo` replay. One daily seed gave no scored block, leaving 1,999 workload records with 322,048 blocks of 120 minutes and 800 control records with 182,817 blocks. The stepper’s memory starts empty once per record and the worker starts absent in every block.

## What is measured

**A gap** is a positive run of empty minutes between offers. Adjacent occupied minutes reset the elapsed time but do not replace the last remembered gap with zero. Elapsed time continues across skipped minutes; an echo cannot ask during those minutes.

**The echo** remembers the length *E* of the last gap that ended. When a minute opens it knows *q*, the empty minutes since the last offer, up to the minute just closed. It asks for a worker when *q* + 1 = *E*: if the open gap repeated the last one, the next minute would hold an offer, and a worker that starts warming now is ready for it. A worker that is present is kept for that minute; one that is absent is started.

**The twin** asks at the same moment, but only when the last two gaps were equal.

**An ask** costs one read and one test, whether or not a worker is present. An echo asks only at the openings of a block’s own minutes, not while a block finishes the jobs left over. Which openings it asks at depends on the tape alone; the reader requires the same count under on demand and under every hold.

**After an early start.** When an ask has started an absent worker in a minute with no offer, the rule looks at no age at the next opening and counts no run-out. The worker stays only if a job is there.

**Three rules** are each scored as they are, with the echo and with the twin. **On demand** starts a worker when a job is waiting and lets it go when none is. **The hold** keeps its worker for [the break-even hold](README.md#definitions). **The stepper** is the golden [sleeping stepper](ledger.md#hold-nap).

**The echo adds** is a rule’s bill with the echo less its bill without, in points of the reference bill; below zero the echo made the rule cheaper. A jackknife standard error over records follows in parentheses. **The reference bill** is, per record, the cheapest of on demand, keep one and the hold, none of them with an echo. **The excess** is a rule’s bill above it.

**The asked minute** is the minute after an ask. An ask at the last opening of a block asks for a minute past the block and is counted as finding no offer.

**The controls** are built to have a gap to repeat. Each regular record draws an offer-to-offer period of 2 to 240 minutes on a logarithmic scale: a period of 8 leaves 7 empty minutes. Each jittered record draws its own period, then independently adds −1, 0 or +1 minute to each interval, with equal probability. The controls use separate random streams, not a before-and-after replay of identical periods and starting phases. Neither represents a measured workload.

## A correct start can cost more

At [price 1](README.md#definitions) the break-even hold is four minutes.

**Twenty-four minutes, one offer in minutes 2, 10 and 18.** Both gaps are 7.

| Rule | Reads | Tests | Idle | Warm | Serving | Waits | Moves | Bill |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| On demand | 24 | 24 | 0 | 3 | 3 | 3 | 6 | 288 |
| On demand, echo | 25 | 25 | 0 | 3 | 3 | 2 | 6 | 274 |
| Hold of 4 | 39 | 39 | 9 | 3 | 3 | 3 | 6 | 462 |
| Hold of 4, echo | 40 | 40 | 10 | 3 | 3 | 2 | 6 | 464 |

The echo asks once, at opening 17, and is right. On demand saves a waiting minute for an ask: 14 less. The hold lets its worker go at opening 23 either way, so starting a minute early is one more worker minute for one waiting minute less, and the ask makes it 2 more. The twin has seen only one gap by then and does not ask in this block; its rows equal the plain ones.

At price 1 the reader also checks all 256 binary eight-minute tapes,
the same tapes split by a three-minute gap, and all 2,024 placements
of three offers in 24 minutes. Among these 2,536 cases the echo lowers
the on-demand bill in 107, raises it in 1,641 and leaves 788 unchanged.
For the four-minute hold the counts are 17, 1,731 and 788. Correctness
alone doesn't tell us which policy benefits.
