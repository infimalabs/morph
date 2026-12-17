# A negative flag need not mean the pump has locked

## Where a negative rest becomes possible

A fixed point with nonzero denominator obeys $x^3+bx-1=0$ with [drive](../../../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b$. At a repeated root, $3x^2=q$ also holds. Substitution gives $x_*=-2^{-1/3}$ and $4q_*^3=27$. Below the fold there is no negative fixed point; above it there are two. **At equality the repeated root itself is a pole of the implemented update**: filling in a limiting value would change the program.

For either charge just below or just above the fold, choose $0<x<\sqrt{q/3}$. The numerator is positive and the denominator negative, so both first ticks throw. A sign cannot distinguish whether the cubic has a negative root. Nor does absence of a negative root prove every orbit returns positive.

## Did the replay exercise the inverse?

For a finite landing $y$ the possible earlier states solve $2z^3-3yz^2+1+qy=0$, excluding poles. At $q=0$ both $1$ and $-1/2$ land on 1. Test `near_the_fold_every_listed_predecessor_steps_back` in the [Rust pump](../../../../src/experimental/pump.rs) for the forward check on returned candidates.
