# What the pump does when its dial is driven

A drive applies the [Newton map](reset.md) to the carried state at the next commanded charge, without settling between commands. From positive $x$, the first tick throws exactly when $q>3x^2$; equality refuses the tick. Charge alone is not a transition label.

## Where a throw lands, and leaving the lock

For example, applying charge 2 at $x=1/2$ lands exactly at $-1$, a negative rest. Applying charge 0 first lands at $5/3$; charge 2 then lands at $277/171>0$. From the lock, charge 1 sends $-1$ to $-1/2$. A changed state is not necessarily a cleared sign.

## Where the state is when it is thrown

Write the state as a point $[X:W]$ on the projective line, with $x=X/W$ and one point at infinity, $W=0$. A tick is

$$[X:W]\longmapsto[\,2X^3+W^3 : W(3X^2-qW^2)\,].$$

For a regular horizontal tangent the projective image is at infinity; the finite Newton update refuses. At a multiple root both the slope and the residual vanish and the unsimplified quotient is undefined. Neither case is a negative sample. See the [Rust pump](../../../../src/experimental/pump.rs) for the finite-state interface.
