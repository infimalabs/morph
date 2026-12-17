# Looking for a clock once per return

The [reversed three-piece rim](salem/exchange.md#three-pieces-do-the-cuts-follow-the-material) comes from a uniform rotation on a larger circle. Its mark makes one or two steps around that circle before it lands back on the rim. The circle has a clock; does the rim have one if we see **only the returns**, not how many steps each took? For golden widths the answer is **no**, even if the reading may be discontinuous. For plastic widths the continuous case is settled, but the measurable case is not settled here.

Normalize the larger circle to circumference 1. In the notation of the exchange, its turn is $\alpha=(b+c)/(1+b)$, and the window representing the original rim is $[0,\beta)$, with $\beta=1/(1+b)$. Let $T$ be first return to that window; one return is one physical lap. A measurable clock is a measurable unit-modulus reading $f$ with $f(Tx)=\mu f(x)$ for almost every starting point, for one fixed $\mu\ne1$. The measure is ordinary length normalized on the window. It is ergodic because the inducing rotation is irrational; the only invariant readings are constants up to null sets.

## A test for the window, not a fit to the mark

[Guénais and Parreau, Theorem 1, Proposition 1 and §1.3](https://arxiv.org/pdf/math/0605250) give a necessary condition for *any* nontrivial measurable eigenvalue of this first-return map. Write $p_n/q_n$ for the convergents of $\alpha$, and $\|x\|$ for distance to the nearest integer. The window length must belong to $H_1(\alpha)$, equivalently

$$\sum_n \|q_n\beta\| < \infty.$$

Why the theorem applies: a clock advancing by $e^{2\pi i u}$ at each return lifts to a circle reading advancing by that factor on the window and by 1 elsewhere. This is the paper's single interval indicator equation, with noninteger $u$. Membership alone does **not** supply a clock: Theorem 1 also imposes conditions involving $u$. In contrast, if the displayed series diverges, no nontrivial measurable clock exists. This is weak mixing of the return map; it does not mean that the mark itself is random.

**Golden.** Here $\alpha=1/\sqrt5=[0;2,\overline4]$ and $\beta=(1+\alpha)/2$. All the noninitial continued-fraction digits are even. The convergent recurrence therefore keeps $p_n+q_n$ odd (the two starting pairs are $0/1$ and $1/2$). Now $q_n\beta=(q_n+p_n)/2+(q_n\alpha-p_n)/2$. The first term is a half-integer and the second tends to zero. The summands tend to **one half**, not zero. Thus the reversed golden rim has no fixed nontrivial phase per lap for any measurable reading, despite the exact rotation generating it on the larger circle. The result is about this particular window; sampling the whole circle would give a different answer.

**Plastic.** Put $t=1/\rho$, so $t^3+t^2=1$. The same formulas give $\alpha=t^3$ and $\beta=1/(t+t^2)=t$. The necessary condition is therefore $\sum_n\|q_n t\|<\infty$ for the denominators of **$t^3$**, not those of $t$. The golden half-integer identity is unavailable: $1,t^3,t$ are rationally independent since $1,t,t^2$ form a cubic basis. This does not prove divergence.

## What would a plastic clock force?

**A nontrivial measurable clock on this window would prove that the plastic number has unbounded continued-fraction digits.** The converse does not hold as an inference: large digits alone say neither that the window qualifies nor which phase it supports.

Here is the pointwise test, with no sampled marks. Write $\alpha=t^3=[0;a_1,a_2,\ldots]$, $q_0=1$, and $\delta_n=q_n\alpha-p_n$. For a proposed phase of $u$ turns per return, $0<u<1$, [Guénais and Parreau, Theorem 1 and §1.3](https://arxiv.org/pdf/math/0605250) give an **if and only if**: there must be integers $b_n$ and $k$ satisfying all four conditions

$$
t\equiv\sum_{n\ge0}b_n\delta_n\pmod1,\qquad
\sum_{n\ge0}\frac{|b_n|}{a_{n+1}}<\infty,\qquad
\sum_{n\ge0}\|u b_n\|^2<\infty,\qquad
-ut\equiv k\alpha-\sum_{n\ge0}\operatorname{nint}(ub_n)\delta_n\pmod1 .
$$

Here $\operatorname{nint}$ takes a nearest integer; any ties under the square-summability condition are finite and changing their rounding can be absorbed into $k$. The minus sign comes from centering the window indicator: $u(1_{[0,t)}-t)$ has constant term $-ut$ in the lifted equation. The first two conditions express $t\in H_1(\alpha)$; the last two test the *particular phase*. For example, a proposed rational phase $u=j/d$ in lowest terms requires $d\mid b_n$ eventually, since otherwise the third sum has infinitely many terms at least $1/d^2$. Even then the last congruence must hold.

There must be infinitely many nonzero $b_n$: a finite sum puts $t$ in $\mathbb Z+\alpha\mathbb Z$, already excluded by the cubic basis. On their support, $\sum 1/a_{n+1}$ must converge by the second condition. Thus the digits $a_{n+1}$ tend to infinity **on that support**, not necessarily on all indices. And $\alpha=1/(1+\rho)$, so its continued fraction is obtained by prefixing zero and increasing the integer part of $\rho$ by one; the infinite tail is unchanged. This proves the stated implication. In particular, *if* these digits are bounded, the plastic return is weakly mixing for normalized length.

The relation between the turn and window is especially close: $t=\alpha/(1-\alpha)$. Consequently $(q_n-p_n)t-p_n=(1+t)\delta_n$, so $p_n/(q_n-p_n)$ approximates $t$ well. But the window test uses **$q_n$**, not $q_n-p_n$. Near-return on the latter denominators does not supply the required summability on the former.

**What remains undecided here.** The first unresolved test is $\sum_n\|q_nt\|<\infty$. Proving divergence would settle this window without settling the boundedness of the cubic's digits. A proof of convergence would establish unbounded digits but would still leave the two phase conditions above. [Cao, Erazo and Moreira, §1.1 (2026)](https://arxiv.org/pdf/2602.09700) report that no real algebraic number of degree at least three was known with proved bounded or unbounded simple continued-fraction digits. The plastic number is cubic. Its polynomial does not license an assumption either way. [Almost-everywhere weak mixing](https://annals.math.princeton.edu/2007/165-2/p07) does not select this individual window, nor does a finite run certify an infinite sum. This is the limit of the criteria applied here, not a claim that the spectral question for this pair is known to be open.

## What if the clock keeps the skipped step?

One bit per lap suffices to recover the original rotation: was the mark on the middle piece just before reversal? If so, count two rotation steps; otherwise count one. Let $K_n$ be the sum through $n$ laps starting at zero. The unwrapped phase is $K_n\alpha$ turns; reducing modulo one recovers the observed point on the normalized larger circle. No independent time sensor is necessary if the branch is already observed. These are steps of the inducing rotation, not extra physical laps.

**The mean rate is right but does not keep time to bounded error.** Let $H(m)$ count visits to $[0,\beta)$ at steps $1,\ldots,m$, not including the initial point. Equidistribution gives $H(m)/m\to\beta$, hence $K_n/n\to1/\beta$. But at a return, $H(K_n)=n$, so the error of using the mean is

$$K_n-n/\beta=-\bigl(H(K_n)-K_n\beta\bigr)/\beta.$$

By the [Hecke–Kesten interval discrepancy theorem (Kozma and Lev, §1.6)](https://arxiv.org/pdf/1009.2188), $H(m)-m\beta$ is bounded in absolute value exactly when $\beta\in\mathbb Z+\alpha\mathbb Z$. Starting at step 1 rather than 0 changes the discrepancy by at most one. Between returns there is at most one missing step; bounded error at every return would therefore bound the discrepancy at every step. For golden, $\beta=(1+\alpha)/2$ is not an *integer* combination of $1,\alpha$; for plastic, $\beta=t$ is not even a rational combination of $1,t^3=1-t^2$. The timing error is unbounded for both, despite the exact mean in the limit. Any *other* constant rate has linearly growing error. Unbounded **unwrapped** error does not mean the distance between two points on a circle can be unbounded.

**Control: change only the window to $\beta=1-\alpha$.** For the same start, a step $k$ is missed precisely when the next addition of $\alpha$ crosses the seam. Telescoping gives $H(m)=m-\lfloor(m+1)\alpha\rfloor$, hence $-\alpha\le H(m)-m\beta<1-\alpha$. Both turns are less than $1/2$, so $|K_n-n/\beta|<1$ step for every $n$. No special number is needed for this bound.
