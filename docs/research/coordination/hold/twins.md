# Which holds matter at equal cost per sum?

**Compare placement separately from count.** Golden twice takes alternate rungs from break-even. Its twin takes the other half, starting one golden step higher. Both include zero and stop at the first rung that spans the block. At price 8 they offer `0 3 7 18 47 123` and `0 1 4 11 29 76 199`. Both widen checks by $\varphi$. Fewer rungs make each sum cheaper, but can change which hold wins and how often another sum is needed.

## Add break-even without changing the start

On the [hand record](spacing.md#the-hand-record) the twin starts at 6
with `0 2 6 16`. Add 4. At the fourth gap the bill estimate for 2 is
$105+3(36)=213$ against 249 for 4 and 256 for zero. The added rung
doesn't win, but both sums must examine it. Conversely, from 10 on
`0 4 10 26`, removing 4 leaves service unchanged and saves eight looks
(one cheaper sum and four cheaper bracket searches): 674 becomes 666.

```sh
cargo test --locked --offline --features experimental --example readiness the_break_even_hold_is_added_to_the_twin_or_taken_from_golden_twice_at_a_fixed_start
```
