# Reconfigure what changed; keep the other layers

## One interface, two decisions

Each layer carries its own signed Newton state and runs the [unchanged update](margin.md). The rest factors permitted on the mixed ladder are 1, 1.324718 and 1.618034. Each fixed ladder allows unity and its own factor. The stack log factor is the sum of the layer log factors. Thus order does not affect the target, but it **does** affect which physical slots need changing.

## What actually moves on growth?

Appending a named slot at unity multiplies the current product by 1. It changes the number of slots without changing any old state or the total. Retargeting that slot afterward is a separate operation. At a nonzero rest its charge is recoverable as $x^2-1/x$; the product alone cannot distinguish a permutation of labeled slots.

## Safety and limits

For a positive state, the next unit-gain update is positive when $q<3x^2$. Starting at or above unity, any move among charges 0, 1, 2 has positive denominator. The positive Newton landing is at or above the selected positive root (the tangent to this convex cubic crosses the axis at or to the right of that root). Thus these three station moves keep the invariant $x\ge1$ in exact arithmetic.

## How much can change while two slots stay fixed?

Keep four named slots installed. Start at `(golden, plastic, unity, unity)`. Leave the first two alone and change the last two to `(plastic, golden)`. That multiplies the whole by $\rho\phi$; changing those same slots back divides it by $\rho\phi$. The log change is **±0.762411**. Even with the existing ±0.08 log tolerance, one slot cannot do it: a single slot spans at most $\ln\phi=0.481212$. Two moves suffice for this request. This does not cover arbitrary requests: from all unity, two changes can produce at most $\phi^2$, not $\phi^4$.
