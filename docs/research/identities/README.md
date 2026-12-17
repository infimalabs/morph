# The identities Morph leans on

| Question | Test | Nearest failure |
|---|---|---|
| [Which powers close?](numbers.md) | For $r>1$, require both $r+1$ and $r-1$ to be integer powers of $r$. | The adding rule alone admits infinitely many bases. |
| [What undoes a step?](stations.md) | Take the reciprocal at the same charge. | Negating the charge gives another factor except at zero. |
| [Which side wins?](numbers.md#compose-odds-or-swap-the-two-shares) | Swapping shares negates the margin. | Rounding can hide its sign. |
| [Where should a flat view cut a ball?](ball.md) | Equalize misses and false alarms for skin or bulk against disk. | Only three of five balance odds are forward stations. |
| [When do turns coincide?](turns.md) | Distinguish a continuous beat from an integer return. | At a half turn even the direction can be lost. |

The [replay](../../../examples/identities.rs) checks examples, not proofs.
[Tour](../../../examples/tour.rs) compares the quoted decimals with its output.

```sh
cargo run --offline --release --example identities
```
