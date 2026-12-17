# Signed sweeps

[Stream replays](stream.md) · [Contrast replays](contrast.md) · [Anonymous port replays](ports.md)

A sweep is twice the signed area between two rows' channel differences. These replays ask what its sign shows about channel order and direction, and whether the sign predicts anything. Run the commands from the project root.

## Which way does the feed turn?

**Forwards and backwards. Proved, for any rows:** the sweep is the determinant $ut-vs$ of the earlier row's differences $(u,v)=(A-B,B-C)$ over the later row's $(s,t)$, at any lag. Reversing time exchanges the rows. Swapping B and C maps $(u,v)$ to $(u+v,-v)$. Each negates the sweep; doing both preserves it. Cycling ports sends $(u,v)$ to $(v,-u-v)$ and preserves it too. The sign cannot tell which reversal occurred. On one forward turn the sweep is forwards short of half a cycle, zero at half, backwards past it and zero again at a whole cycle: `synchronized_turns` checks all six lags of a six-tick wave.

**Measured, [synthetic check](stream.md#channel-order-and-interleaving).** On one whole balanced six-tick turn, ends included, the backward rows **are** the exchanged rows, so only clock or wiring metadata tells them apart. Doubling B parts them: the louder column stays under reversal and moves under exchange. Live, or from the finished record read backwards, readers learn $x^2-x+1$, its own reverse: 87 right, 0 wrong, 60 withheld each way. Neither direction forecasts across a missing row. Keeping its law, a reader withholds 3 words per channel after the gap, against 20 restarted fresh; if the turn doubles in speed there, it withholds rather than misses.

See [Rennes sweeps at every lag, both directions, and the return they bracket](returns.md#when-does-the-sweep-change-sign), [which signs survive rounding](contrast.md#which-signs-survive-rounding), [the joined contrast, its ratio and curvature](contrast.md) and [anonymous ports and the cost of changing forecasts](ports.md).

## Can a recovered forecast identify a lost slot?

**No. Proved for arbitrary continuations.** Start two transmitters in the same order. At a row boundary drop just $A_r$ from the first stream, without a marker. Keep the second clock intact but change the wiring permanently to $(B_j,C_j,A_{j+1})$ from row $j=r$ on. Buffer one row to make the offset possible. Grouping the survivors of the deletion in threes gives exactly those same triples for every $j$. The transmitting slots differ by one. The received prefixes agree at every length, so the same causal reader must make the same choices, mistakes and recoveries. This requires no periodicity.

**Measured.** `cargo test -p morph-viz --lib blind_strides_cannot -- --nocapture` uses the [nine-tick waves](ports.md#when-one-strand-breaks). After 90 rows the joint and local choices and `Chain` are all disrupted. Each matches its counterpart forecast for forecast, silence included, and finishes the next 270 words with at least 27 consecutive hits.

**Minimum for these two alternatives.** Ask for one bit of independently synchronized transmitter time: even or odd scalar slot, stamped after wiring but before any deletion. The first surviving word already distinguishes them. A duplicate downstream is a function of the same words and contributes nothing. A parity marker first observed after the seam with unknown phase also fails: flipping its phase absorbs the one-slot difference forever. If the unknown phase is stable, a stamp just before the seam and one just after suffice: equal bits mean one skipped slot, opposite bits mean none. This distinguishes the two histories, not arbitrary wiring faults.

## How many slots went missing?

**Words never bound the gap. Proved.** Let between $0$ and $G$ scalar slots vanish at the seam, and from the seam on let the wiring shift by any offset $w$: a rotation of the three channels plus whole rows of buffering. After the seam the receiver sees the source scalar at its own index plus $g+w$. Every gap $g$ with the same total $g+w$ gives the same words at every length. The one-slot case above has $g+w=1$.

**A counter can. Proved.** Stamp each transmitting slot, after wiring and before any loss, with a counter modulo $m$ whose phase is unknown but stable. Keep its reading $r_i$ at receiver index $i$ before the seam and $r_j$ at index $j$ after it. Then $g\equiv(r_j-j)-(r_i-i)\pmod m$. Further readings on one side only test consistency. Counters read on both sides fix $g$ modulo the least common multiple $L$ of their moduli, not their product. A counter restarted at the seam has an unreported phase afterwards. That phase absorbs any $g$, so the counter adds nothing however often it is read; the same holds for a counter read only after the seam. The gap is therefore identified for every $g\le G$ exactly when $L\ge G+1$. Below that, $g$ and $g+L$, both at most $G$, leave the same words and the same readings.

**Measured, synthetic.** `cargo test -p morph-viz --lib strides::local::gap -- --nocapture` uses the same nine-tick waves with $G=15$ and the seam after 90 rows. It enumerates every gap, every wiring offset up to 15 and every counter phase. For every possible tuple of kept residues, including tuples no history produces, solving the congruences lists exactly the gaps whose histories reproduce both the words and the readings. Gaps 0 and 15 are both reached.

- One counter modulo 16, read once on each side, leaves each gap alone.
- Counters modulo 4 and 6, each read three times at scattered indices, identify gaps 4–11 but leave the pairs $\{g,g+12\}$. No loss under wiring offset 15 and a 12-slot loss under offset 3 give one record, as do losses of 1 and 13.
- A counter modulo 4 plus a restarted counter modulo 16 leaves the four gaps congruent modulo 4.
- A single counter separates all 16 gaps only from modulus 16. Pairs modulo 6 and 8 ($L=24$) and modulo 6 and 9 ($L=18$) separate them despite a shared factor; 4 and 6 ($L=12$) do not.

## Does the sign predict more than persistence?

**Measured, synthetic.** `cargo test -p morph-viz --lib ordered::signs -- --nocapture` turns each consecutive sweep into its sign, −1, 0 or +1, and feeds those signs to another Stream reader. It is the reader each channel gets, minus the constant law, so only the quarter turn $x^2+1$ is given. Persistence forecasts the previous sign. Both forecast one sign ahead and are scored before each receipt.

On the six-tick wave, exchange B and C on two rows in every four. The signs then repeat every twelve rows, and 24 of the 140 are zero. Row 71 is missing. No sweep spans the gap, and both forecasters start again after it. Each run of 70 signs learns $x^6+1$ and scores 50 right, 1 wrong (the given quarter turn) and 19 withheld. The two runs are identical, so nothing crossed the gap. Zeros stay zeros: 16 forecast right and none wrong.

Overall the reader scores 100/2/38 right/wrong/withheld. Persistence scores 44/94/2, and 32 hits are shared.

**Measured, Rennes.** With `dir` from [the Rennes recipe](stream.md#channel-order-and-interleaving):

```sh
cargo test --locked --offline -p morph-viz --lib rennes_sweep_signs -- --ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

Every control keeps each row's values, so any reader of the row sum sees the same feed. Scores are right/wrong/withheld over 4,999 signs.

| Order | Signs −/0/+ | Reader | Learned | Persistence | Both right |
|---|---|---|---|---|---:|
| In order | 0/0/4,999 | 4,979/0/20 | $x-1$ | 4,998/0/1 | 4,979 |
| B and C exchanged | 4,999/0/0 | 4,979/0/20 | $x-1$ | 4,998/0/1 | 4,979 |
| Ports cycled every row | 4,999/0/0 | 4,979/0/20 | $x-1$ | 4,998/0/1 | 4,979 |
| B and C exchanged two rows in four | 2,500/0/2,499 | 4,966/10/23 | none | 2,499/2,499/1 | 2,483 |

**Persistence explains every hit on a fixed order.** A cycle spans about 2,000 rows, so consecutive sweeps never change direction. The reader learns the constant after 20 signs, and persistence gets every sign the reader gets plus 19 more.

Under the changing order the signs alternate in pairs. The given quarter turn forecasts them where persistence misses half. Its 10 misses fall where the sweep across a change of order changes sign with the phase.

What is predicted is the direction of the next turn in the plane of differences, under that order. It is not a voltage, a wire or a source. A fixed exchange and ports cycled every row give the same signs, so the sign cannot separate them, nor reversal from exchange (above). [Receipt symbols](stream.md#can-stream-predict-its-own-misses) and [record delays](returns.md#do-the-record-delays-obey-a-law) are separate feeds.
