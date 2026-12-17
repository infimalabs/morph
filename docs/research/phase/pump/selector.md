# A six-position readout of the signed pump

## What a caller can read

At each accepted [pump tick](reset.md) one can read the signed state, assign it to a position, or report a crossing between successive readings. For instance, substitute the following commands into the Newton quotient:

| Command from zero, in order | Raw result | Readout |
|---|---:|---|
| −2 | ½ | positive station |
| +2 | −1 | enters HOLD, edge −1 and downward crossing at −1 |
| +2 | −1 | no edge or crossing |
| +1 | −½ | leaves −1 but stays in HOLD; departing equality is not a crossing |

The three views answer different questions:

- **Raw:** the signed state, not a probability or calibrated physical gain. In the example it leaves −1 immediately on release; the label does not.
- **Position:** any negative value gives 0 (HOLD); a nonnegative value gives 1–5 for the nearest of the five ordered positive station roots. Zero belongs to position 1; a midpoint belongs to the lower root. These are **six output labels**, not six coexisting attractors. HOLD includes the other negative root and negative transients; it does not prove −1 capture.
- **Edges:** boundary `j` separates positions `j−1` and `j`. Report each crossed boundary once, in order, with a positive sign upward and a negative sign downward. A caller can instead ask `crossing(level)` about a raw threshold: −1 or +1 on reaching or passing it from above or below, zero when holding it or departing from equality. These are comparisons between samples, not evidence the orbit continuously visited every value in between. Reading any of them leaves the underlying state unchanged.

The exact shortcut above is path memory. From the **same** initial `1/2`, visit charge 0 on the way to charge 2: the states are `5/3` then `277/171`, and holding 2 approaches the positive golden root rather than −1.

**Same reading, different sensitivity.** Keep the known charge alongside the raw result, so the observed pair is `(next state, charge)`. Use dimensionless state and charge as orthonormal axes. Arriving from ½ and staying at −1 both produce `(−1, 2)`. Here are the two first-order responses of the underlying continuous Newton map; the selector itself accepts only the five station commands:

| At charge 2 | Change the incoming state | Change the dial | Signed area scale |
|---|---|---|---:|
| Arriving from ½ | `(−18/5, 0)` | `(4/5, 1)` | −18/5 |
| Holding at −1 | `(0, 0)` | `(−1, 1)` | 0 |

On arrival the two responses span a plane with reversed orientation. On hold only the dial direction survives to first order; a finite state error can still leave a quadratic residual. Neither the HOLD label nor the pair `(−1, 2)` distinguishes arrival from continued hold. Retaining the previous raw state does distinguish them; it still does not measure the instrument's actual gain. See [what each pair retains](../../response.md#follow-a-pump-update).

## What the pooled table hides

For example, two independent gains can start at log gain 0, receive the same command 1, and move all or three quarters of the way to it. Their resulting log gains are 1 and 0.75. Every command-only selector gets identical input; only the actual plant reading differs.

### Result: the mirrored pair found a tradeoff, not a settling certificate

A range selector driven only by commands cannot certify the gain of a separate instrument. Two instruments can receive exactly the same commands but approach their target gains at different rates. The selector then has identical input in both worlds; a settling decision needs a plant model with a bound or an independent reading.
