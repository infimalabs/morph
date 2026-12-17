# Poll or set a timer?

**Charge completion, not just setup.** For a four-minute hold and a
single offer at 12, stop measuring after minute 15. Polling still owes
18 units (dispatch read and test plus release at move price 1); the
timer owes 19 because it must also fire at 16. With a cold worker and
no work both owe zero. A burst can also leave service and waiting.
Drain with no new arrivals; carry is the final bill minus the snapshot.

## Same decisions, different clocks

Poll a ready worker's positive hold at each opening, even during service:
one test and normally a read. Adaptive block-spanning holds skip the read;
on demand and keep one do not check age. Instead, for last offer $s$ and
hold $h$, set one alarm on the first actually idle opening with time left.
Release is due at $s+h+1$, capped at the block boundary. Never arm while
busy, warming, expired or draining. Keep one's idle hold lasts to the
boundary; price it too.

A set costs one test, cancellation on an earlier offer one test,
firing one read. Exactly one cancellation or fire must follow each set.
An offer at expiry gets service after the fire, not a needless restart.
Keep the same jobs, learner and dispatch; the replay checks idle choices
agree. This prices events, not operating-system latency.

On the [hand record](spacing.md#the-hand-record), the fixed hold replaces
13 reads and 13 tests with five sets, three cancellations and two fires:
$546-26+10=530$. Golden twice sets once and fires once: $674-4+2=672$.
Reprice all fixed references before choosing the cheapest; a saving against one fixed path need not reduce the excess above the best fixed path.

```sh
cargo test --locked --offline --features experimental --example readiness priced_timer::tests
cargo test --locked --offline --features experimental --example readiness timer_carry
```
