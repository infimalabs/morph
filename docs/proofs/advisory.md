## HOST.ADV.M — a suggestion without scheduling authority

**Display a suggestion, never start a worker.** For one resource, read `(w,s,u)`: additional workers, estimated saving over the timeout baseline and a nonnegative error radius. Both prices are in sixteenths of a worker-minute. Require `w=1`, room in the budget and `s>u`. Equality means no suggestion. The check does not establish that the error estimate is sound.

The caller supplies complete snapshots, not deltas. Each names a request, epoch, revision, observation tick, exclusive deadline, budget, eligibility and warm/disabled state. The receipt fixes the resource, units, baseline and format version.

**At most one display per `(epoch, revision)`.** Start with no last pair and no pending receipt. After each call, the last pair can only increase in lexicographic order, and any pending receipt belongs to that pair. A missing or mismatched input cannot stage anything. A matching, strictly newer snapshot replaces the last pair and clears the old receipt **before** the adapter checks whether to stage a new one. A duplicate can leave the original pending but cannot replace it. Every delivery costs a read.

Display takes the receipt before checking the live view and the interval `observed ≤ now < until`. Success and refusal both empty the slot. The last pair remains, so no later delivery can stage that pair again. A disabled live view invalidates any pending receipt, and a matching disabled snapshot advances the last pair if newer. Re-enabling alone cannot refill the slot: that takes an enabled snapshot newer than the last pair.

This proof covers one uninterrupted stream, not dispatch. The caller must report the live view at display time and advance the epoch on reconfiguration. A disable and re-enable hidden between calls can look like no change. After a restart, replaying a still-valid snapshot can display it again unless the caller retains the last pair or fences off old records with a new epoch.

**Projection and fiber.** Use the real extension of the integer measurement lattice in units `(worker, price unit, price unit, read)`. For a represented estimate `x=(w,s,u,k)`, read `Lx=(w,s,u)` and embed with `J(w,s,u)=(w,s,u,0)`. Then `LJ=I` and `P=JL` has `P²=P`, image the three-dimensional subspace with zero audit coordinate and kernel the read axis. The exact Rust projection copies the three integer fields, leaving the original ledger untouched. Readback on the image is invertible; off the image all admissible `k` share the reading. IDs, epochs, budget and eligibility are **not** coefficients. Requests 101/epoch 1 and 999/epoch 2 in the example have identical numeric projections; no inverse in this space recovers which one was current.

## HOST.ADV.G — which fields survive the projection?

In `Cl(4,0;ℝ)` choose unit orthogonal vectors `e_w,e_s,e_u,e_k` after declaring the four units above. Encode `x` as a grade-one vector `X=Σxᵢeᵢ`; reading coordinate `i` means taking the scalar part of `Xeᵢ`. Since `⟨eⱼeᵢ⟩₀=δᵢⱼ`, the vector `Σ⟨Xeᵢ⟩₀eᵢ` over the **first three** axes equals `J(Lx)`. Applying it twice changes nothing. The inequalities, integer ranges, clock and identity checks restrict issuance *after* the linear read; the admissible set is not itself a vector subspace. This is a passive read, not a rotor or authority transfer. Compose with HOST-COST-1 only under the same baseline, resource, tick and prices. Saving and original read count are not interchangeable costs.

## Dry-run example

From a source checkout, run `cargo run --locked --offline --features experimental --example readiness_advisory`. The simulation delivers the same snapshot twice and prints one receipt at tick 12 for the observation at tick 10. A second display fails. So does a first display at the exact deadline. No recording is needed.

Run `cargo test --locked --offline --features experimental --example readiness_advisory` to check loss of a joined reading, re-enabling at the same pair, recovery with a fresh revision, and restart.

One pending receipt and one last pair suffice per stream. The example prints their storage including the read counter and target-dependent padding. Each delivery takes a bounded number of comparisons. After a dropped revision, one fresh snapshot suffices.

The dry run checks issuance, not savings. For the priced model, see `docs/research/coordination/readiness.md`. The example runs from a source checkout.
