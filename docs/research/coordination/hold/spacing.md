# Space the holds or the checks?

The [account](README.md#definitions) can take every second golden hold rung while widening the interval between sums by $\varphi$ or by $\varphi^2$. Rung placement determines the choices and the cost of each sum. The widening factor determines how long the account can go without reconsidering. Match offers and prices and vary these two decisions separately.

## The hand record

At price 1 use four cold twelve-minute blocks. Offers by zero-based
minute: `9`; none; `0,3,6,9`; `11`. Keep learner memory. Golden has
positive rungs 2, 4, 6, 10, 16 through the first spanning the block.
From break-even 4, taking two steps at a time gives 0, 4, 10, 26.

Waking blocks 1, 3 and 4 teach gaps of 14, 2, 2, 2 empty minutes.
The first gap favors no hold by $141-64=77$. After moving, the lead
plus one sum gives $77+20=97$ room. Each short gap consumes $64-34=30$,
leaving 7: no further sum. At 86 reads, 92 tests, 1 idle, 6 warm,
6 serve, 6 wait and 12 moves the bill is $178+16(19+12)=674$.

```sh
cargo test --locked --offline --features experimental --example readiness priced_timer::tests::stride_hand_record
```

