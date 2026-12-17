# When does a ratio earn its place in a rule?

At a million candidates, golden and plastic cuts match the [capacity bound](recursive/cost-cut.md#the-optimum-without-searching) at prices 1:2 and 2:3. They beat halving, not the optimum. Exhaustive comparison checks the bound through 4,096 candidates. Give both replies the same price and the golden cut costs 28 against 20 for halving.

Each linked source gives a Rust example. **Percent** compares a difference to the rival’s value; **points** subtracts two percentages. A zero reference cannot be the denominator. **Exact** means a finite calculation or an identity, not a guarantee for other inputs. A bill goal asks how close a bill is to its reference; a gain goal asks for an improvement. A small gain can win the comparison and still miss the goal.

## Allocation and search

| Question and measure | Ratio arm | Comparator | Distance | Evidence | Label | Note |
| --- | --- | --- | --- | --- | --- | --- |
| [Does plastic’s second way to cut pay?](recursive/two/splits.md) Units refused as a share of units asked | plastic with both laws: 12.07% | plastic with its first law alone: 13.29% | 1.22 points below; gain goal | unknown | not convincing, below target | Smallest block, siblings. |
| [The two-law ladder against no ladder](recursive/two/splits.md) Units refused | plastic with both laws: 329350546 | no ladder, exact sizes: 192657417 | 71.0% above | unknown | not convincing | The ladder used 4022137 operations against 10635977. |
| [A doubling ladder against no ladder](recursive/two/splits.md) Units refused | doubling: 610882933 | no ladder, exact sizes: 192657417 | 217.1% above | unknown | not convincing |  |
| [Where to cut when one answer costs twice the other](recursive/cost-cut.md) Worst case at 1,000,000 candidates | the golden share: 30 | capacity optimum: 30 | level; bill: ideal | exact |  | Halving costs 39. |
| [Where to cut when the answers cost 2 and 3](recursive/cost-cut.md) Worst case at 1,000,000 candidates | the plastic share: 51 | capacity optimum: 51 | level; bill: ideal | exact |  | Halving costs 59. |
| [The golden cut when both answers cost the same](recursive/cost-cut.md) Worst case | the golden cut: 28 | halving: 20 | 40.0% above; bill: outside 5% | exact |  | The cut is tuned to costs the list does not have. |
| [Three answers, each required to be possible](recursive/three-answers.md) Bill at size 17 | golden shares: 8 | the least possible: 7 | 14.3% above; bill: outside 5% | exact |  | The first size at which it misses. |

## State and timing

| Question and measure | Ratio arm | Comparator | Distance | Evidence | Label | Note |
| --- | --- | --- | --- | --- | --- | --- |
| [Stepping down a ladder and back exactly](recursive/six/parts.md) Sizes restored | a golden step carried as six whole numbers: 4,096 | rounding after each step: 2,531 | 61.8% more | exact; reference 2,531 of 4,096 |  | Arithmetic; no workload was served. |
| [Following a driver that keeps reversing](recursive/fickle.md) Bill under strict alternation | plastic limit: 1,915,358 | holding: 1,612,800 | 18.8% above; bill: outside 5% | exact |  |  |
| [Three-way grants](recursive/grant-words.md) Largest count gap | plastic substitution: 5 | largest-debt service: 2 | 150.0% above | exact |  |  |
| [Keeping checkpoints of a long history](recursive/forget.md#equal-counts-and-the-price-of-a-hard-cap) Checkpoints kept in the replay’s losing case | golden: 32 | greedy eviction: 28 | 14.3% above | exact |  | Greedy eviction also leaves a tighter worst-case age ratio. |
| [A book that repairs one lost label, golden clock](recursive/clock/repair.md) Ticks for a byte | the golden clock’s own timing: 17 | a classical modulus: 18 | 5.6% below | exact |  |  |
| [A book that repairs one lost label, plastic clock](recursive/clock/repair.md) Ticks for a byte | the plastic clock’s own timing: 31 | a classical modulus: 33 | 6.1% below | exact |  |  |
| [One golden turn read at both ends for tickets](recursive/ticket.md) Pairs unused | golden high and golden low: 295 | striped grid: 0 | not on one scale | exact |  | The grid wastes fewer pairs. |
| [Retry delays without knowing the count](recursive/retry-slots.md) Minimum linear spacing, in slots | golden turn: “two” slots | counted even spacing: “four” slots | 50.0% fewer | exact |  | Even spacing needs the roster size; golden does not. Jitter’s 87.10% collision probability is a different measure. |

## Counts

Generate the rollup from the linked rows above:

```sh
cargo test --locked --offline --test ratio_record -- --show-output
```

The ticket comparator leaves no unused pairs, so it has no relative distance. The allocator comparisons do not establish independent replications. The rollup counts rows, not deployment odds.

## The rows beyond 20

The rollup names the losing rows more than 20% or 20 points behind. Restricting block sizes or tuning a cut to unequal prices can lose. A short-run count gap or minimum spacing is not a long-run proportion.

The check verifies the arithmetic, the figures against their sources, and the evidence labels. It does not turn a workload into an identity.
