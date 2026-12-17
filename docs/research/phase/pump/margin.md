# How much room is left for the next change?

For a positive carried state at unit gain, compute **ceiling = 3x²** once. Subtract a proposed next charge to get its signed margin. Positive means the next state stays positive; negative means it crosses to the negative side. Zero is a pole: do not take the step. This lets several readers ask different next-move questions without replaying the observations that produced `x`.

The public Rust guard `morph::experimental::pump::entry` classifies a proposed move without taking it. The [entry proof cards](../../../proofs/pump/entry.md) give the exact fixed-charge guarantee, its projective construction and the binary64 boundary. Run `cargo run --locked --features experimental --example pump_entry` for the station table (including ±π), the copy-tick comparison and an integer incidence check.

## Starting from rest, then driving through it

At positive rest $r$ the present charge is $r^2-1/r$. The upper boundary for the next charge is $3r^2$, not inclusive: the difference $2r^2+1/r$ is the supremum of the upward change preserving a positive landing on the unbounded dial. Away from rest use the actual carried state.

## Changing the gain changes the sensor

For fixed gain `g`, the update is `x + g(N−x)`, where `N` is the unit-gain Newton step. Write it as `P/D`:

$$D=3x^2-q,\qquad P=(3-g)x^3+(g-1)qx+g.$$

The denominator still locates the pole, but the numerator now depends on the proposed charge too. For an accepted update, a negative result requires **opposite signs**, not merely a negative margin.

## How much does bounded noise move the limit?

Under state error $d$ and charge error $e$, the nominal margin changes by $6xd+3d^2-e$. A bound on this change certifies one tick only if the possible margin interval excludes zero and the state remains positive.

## Reuse, deliberate choice and undo

In line coordinates, the carried value is `x`; its ceiling is a scalar readout, not another evolution. At `x=0.75` the ceiling is 1.6875. A reader can compare it with **unity** (`q=0`), **plastic** (`q=1`) and **golden** (`q=2`) at the cost of one comparison per additional station, with no new input or write to `x`. The first two steps stay positive; the third would land at −5.9.

Changing the **reader** is reversible because no state changed. Applying the **update** is not generally reversible: at `q=0`, gain 1, both `x=1` and `x=−0.5` map to exactly `1`. To undo arbitrary committed steps one simple sufficient record is the old state per step.
