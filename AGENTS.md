# Working on Morph

Morph divides a whole into whole units and asks what a caller can still recover when something changes. **Make the next change cheap.** Keep enough state to continue rather than reconstructing it from scratch.

That carried state is a standing hedge. When conditions stay fixed, a tuned rule can beat Morph; Morph aims to [come close](docs/feedback.md#how-close-does-one-unchanged-rule-stay), not win every case. Don't make a win on the fixed case a condition of adoption. The working expectation, not a guarantee, is that Morph will often stay near the best available result or beat a fixed rule once conditions start moving. Test an unannounced change: what can the caller still see, what can they do next without starting over, and what did that cost? A fixed rule may not produce that information; if it does, count what it costs to obtain and keep it. Before optimizing, name the decision the gain would change. Stop when it changes none or falls within measurement noise. Adapting with nothing to tune is the experimental part; say which choices the host still makes.

In the [byte example](README.md#which-record-owns-this-byte), a position and a `(record, offset)` pair are interchangeable on the same ordered boundaries. A [running allocation](src/lib.rs) needs something different: the credit left by the last grant. Test the next grant after a restart, not just the total before it.

## What earns its place?

- Name two inputs the next decision must distinguish. Find the first operation that makes them look alike. Try changing what you measure before adding machinery. In the [eight-reading example](docs/math/representations.md#how-much-noise-does-the-volume-predict), changing only the probe recovers four missing directions. If the evidence cannot distinguish the inputs, preserve “cannot tell.”
- When a later reading breaks a tie, name what the caller kept between readings. Replay both histories without it. The [linked clocks](docs/research/cameras/half-turns.md#can-one-clock-supply-a-sign-the-other-misses) give the same pair and triple readings at every tick for `(+,+)` and `(-,-)`. Keeping one arrow in the same frame until the other clock’s next tick reveals the sign.
- When changing coordinates, check that stepping then converting agrees with converting then stepping, including what the caller reads. Matching endpoints can hide a lost intermediate observation.
- Compare against the simplest alternative with the same information, choices, deadline and prices. Charge for measuring and switching. Keep the case where the simpler rule wins.
- Compose existing operations first. A useful experiment need not become [public API](docs/README.md#what-can-a-caller-rely-on). Keep the kernel allocation-free and usable without `std`.

## What establishes the claim?

Prefer one fast, in-process Rust test that exercises a family and its nearest failure. Check the answer by an independent route. For example, build the observation matrix from the actual steps and check the predicted spectrum with exact arithmetic. A finite sweep establishes only the cases tried unless an argument covers the rest.

Share consequential mathematics with the team as soon as you find it: a surprising example, failed hypothesis, or invariant is most useful while it can still change the argument or the next experiment. Include what it changes and where it holds.

Do not commit downloaded or supplied recordings, datasets, logs, or extracts and normalized copies of them, even if small or publicly licensed. Use `corpus sync` on demand with an ignored cache such as `target/replay`, or accept a file the caller supplies. Keep build and default tests independent of those files. Independently generated controls may be checked in; identify how they were made and keep source citations with any recorded replay.

From a [prepared checkout](README.md#full-source-checkout), replay the example and check citations:

```sh
cargo run --locked --offline --release --example tour -- ordinary_gray_scan
cargo test --locked --offline --test references
```

Use the [README checks](README.md#check-a-change) for workspace tests, documented filters and lint. A filter can select passing tests while missing the one that matters. Check the named test and its assertions. The [tour](docs/examples/README.md) compares quoted results, not proofs.

## What belongs in the record?

Answer questions in chat. Give each durable result [one home](docs/README.md#where-a-result-belongs). Lead with the result, then where it holds, then its replay; cut what a reader would not miss, and do not narrate revisions. Keep a number only when the mathematics or the construction fixes it or a deterministic replay prints it; say which values an example merely chooses, and do not promote one run's figure to a default. Use standard terms or [define the local name](docs/math/nomenclature.md). Cite the source where used, distinguish what Morph derives or measures, and keep [references](docs/references.md) linked both ways.
