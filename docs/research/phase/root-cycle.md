# A reversible move between the three rests at +3

At charge +3 the three real rests solve $x^3=3x+1$. A command acting on a labeled rest is not a Newton tick or an operation that finds the basin from an arbitrary start.

## Why three, not six?

Write `F(x) = 2 − x²`. Reducing powers by the rest equation `x³ = 3x + 1` gives `F(F(x)) = x² − x − 2 = B(x)` and `F³(x) = x`. Substitution shows `F(x)` satisfies the same cubic. Thus F and B undo one another on its three distinct roots, and the forward order is **positive → outer negative → inner negative → positive**.

The six numbers `2 cos(20° + 60°k)` alternate between `x³ − 3x = +1` and `−1`. Holding the cubic's constant fixed gives only three of them. The auxiliary number `u³` in `x = u + 1/u` satisfies `z² − z + 1 = 0` on the +1 branch. That same factor occurs in the [long plastic joining rule](../recursive/renewal.md); it does not supply a six-tick pump input or an absolute clock reference. Applying F repeatedly from different roots permutes their labels rather than bringing them together.

From the inner negative root use $F$ to reach the positive one; from the outer negative use $B$. The derivative of $F$ is $-2x$, so the exact root permutation is not a noise-rejection guarantee. Compare [reading the other rests](../../../examples/pump_swap.rs) with physically changing the state.
