# Can clocks spread a nudge without changing their total?

Yes, if the clocks mix **signed positions**. Three wrapping clocks suffice for golden; four suffice for plastic or supergolden. The total is conserved on every beat, not just in the mean. This is not a way of making particles multiply or excluding two particles from a site.

Take one of the laws $p$ below. Write $(x-1)p(x)=x^N-\sum_{i=0}^{N-1}c_i x^i$. Each beat shifts the first $N-1$ positions one place to the right and distributes the **old** last position with coefficients $c$. All additions take place modulo $2^{64}$. For example, golden sends $(a,b,d)$ to $(-d,a,b+2d)$.

| Clock | $p(x)$ | Last column $c$, first clock first |
| --- | --- | --- |
| Golden | $x^2-x-1$ | $(-1,0,2)$ |
| Plastic | $x^3-x-1$ | $(-1,0,1,1)$ |
| Supergolden | $x^3-x^2-1$ | $(-1,1,-1,2)$ |

The beat is multiplication by $x$ on coefficients modulo $(x-1)p(x)$. Evaluation at 1 is therefore invariant: it reads exactly the sum of the positions. Equivalently, every column sums to one. The shift links every clock to its successor; the negative return from the last clock to the first closes the cycle. To undo the beat, negate the new first position to recover the old last one, then subtract its contributions from the other positions. This inverse works over both the integers and the wrapping grid. Every orbit on that finite grid is periodic.

## What grows, and what a center reads

Run two copies one unit apart at the first clock. Their signed difference on the integer lift always sums to **one**. Its largest magnitude, however, eventually grows by the dominant root $\lambda$ per beat. The initial difference represents the polynomial 1, which does not vanish at $\lambda$; the other roots of $p$ have modulus less than one, and the extra root at 1 does not grow. This uses the same growing roots as the [plastic and supergolden substitutions](rauzy-tiles.md#two-substitutions), not their nonnegative letter counts.

The signed growing direction $v$ is a right eigenvector: fix $v_{N-1}=1$ and work backward with $v_{i-1}=\lambda v_i-c_i$. Its coordinates sum to **zero** because the growing part cannot change the total. A center's signed share of absolute displacement tends to $v_i/\sum_j|v_j|$, not a fraction of a growing net sum. For golden these shares are $(-1/(2\phi),-1/(2\phi^2),1/2)$. The direction has irrational ratios; **not every normalized entry is irrational**. The shares' absolute values sum to one. They describe the lifted nudge, not an allocation, time average or unbounded growth on the finite grid.

`cargo run --release --features experimental --example coupled_turns` prints the peak ratio and the per-center signed shares while every difference still fits strictly within $2^{62}$. `cargo test --release --features experimental --example coupled_turns` checks the integer characteristic law, directed cycle and determinant of each implemented beat, then runs 64 seeded starts forward and backward by 10,000 beats each. The measured peak ratio must agree with $\lambda$ within $10^{-6}$ and every signed share with the eigenvector prediction within $10^{-9}$.
