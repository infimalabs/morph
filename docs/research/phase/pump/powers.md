# What changes if the pump solves a higher power?

The [ordinary and geometric-algebra proof cards](../../../proofs/pump/degree.md) identify the exterior grade that reads the charge and prove where radical formulas and polynomial root swaps stop. The [public Rust comparison](../../../../examples/pump_degree.rs) runs with `cargo run --locked --features experimental --example pump_degree`.

## What survives a change of degree?

The classical Newton update for $f(x)=x^n-qx-1$ is

$$N(x)=\frac{(n-1)x^n+1}{n x^{n-1}-q}.$$

Every simple real root is a rest. From a positive start the numerator is positive, so the next state is negative exactly when $q>n x^{n-1}$; equality refuses the tick. This tests one tick, not the final basin. At degree two this is Newton's quadratic iteration, **not** the continued-fraction update $x\mapsto q+1/x$, even though they share the same positive root.

All charges have one positive root. An even degree has one negative root too. At odd degree, solving $f=f'=0$ gives the first negative root at $x=-(n-1)^{-1/n}$, $q=n/(n-1)^{(n-1)/n}$. That double root is a pole of the *unsimplified update* (both numerator and denominator vanish), not an accepted tick. Above the fold there are two simple negative rests; below it neither exists. The fold falls from 1.889882 at degree three to 1.649385 at five and 1.506993 at seven. The integer-charge sweep never lands exactly on a fold.

At degree five the factorization worth keeping is

$$x^5+x-1=(x^2-x+1)(x^3+x^2-1).$$

The quadratic supplies two primitive sixth roots of unity. The cubic is the negative of the reversed plastic polynomial, so its positive root is $1/\rho\approx0.754878$. The Rust comparison checks this factorization by multiplying its integer coefficients; it does not search for all factors at every charge. At zero charge the equation is simply $x^n=1$: degree six gives all sixth roots of unity and degree seven gives all seventh roots. A nonreal root is not a trajectory of the real Newton map.

## What was inverted?

After clearing the denominator at a proposed landing $y$, the candidate starting values satisfy

$$(n-1)u^n-nyu^{n-1}+1+qy=0.$$

The derivative is $n(n-1)u^{n-2}(u-y)$. Split at zero and $y$, test the endpoints, and exclude zeros of the original denominator. Multiple candidates are possible. For the positive-rest comparison run `cargo run --features experimental --example pump_degree`; bracketing a root does not classify its basin.
