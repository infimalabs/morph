# How soon does a feed of tones nearly repeat?

[Return replays](../../../viz/docs/returns.md) · [Flat turns](flat/turns.md)

Forecast a feed by its own past: $x(n+q)$ is $x(n)$. The forecast's error at delay $q$ is the **return distance** $D(q)$, the root-mean-square of $x(n+q)-x(n)$. Take a feed of two tones,

$$x(n)=A_1\cos2\pi(a_1n+f_1)+A_2\cos2\pi(a_2n+f_2),\qquad A_1,A_2>0,$$

and write $d_i$ for the distance of $qa_i$ to the nearest whole number, and $t^2=d_1^2+d_2^2$. A harmonic of order $k$ returns to within $k d_i$ turns when its fundamental returns to within $d_i$. A second independent turn need not. Below, $D$ uses the long-run mean unless a finite window is specified, and $Q$ counts whole delays.

## The mean square of a return

**Proved.** $\cos(\theta+2\pi d)-\cos\theta=-2\sin(\pi d)\sin(\theta+\pi d)$. Suppose none of $2a_1$, $2a_2$, $a_1+a_2$ and $a_1-a_2$ is whole. Over $N$ samples the mean of $\cos2\pi(cn+e)$ is within $1/(N\lvert\sin\pi c\rvert)$ of zero when $c$ is not whole, since the sum is a geometric series. So the mean square tends to

$$M(q)=2A_1^2\sin^2(\pi d_1)+2A_2^2\sin^2(\pi d_2),$$

and over $N$ samples it is within $1/N$ times a sum of those reciprocal sines, each weighted by its term's coefficient in the squared difference. `cargo test -p morph-viz --lib a_record_mean_square` checks that bound at seven delays for plastic's two turns. The check uses binary64 sums with a tolerance of one part in a million.

## Every pair of tones returns within a constant over $\sqrt Q$

**Proved.** For any two turns and any $Q\ge2$ some delay $1\le q\le Q$ has $t^2\le4/(\pi Q)$.

1. The points $(q,\,qa_1-p_1,\,qa_2-p_2)$ for whole $q,p_1,p_2$ form a lattice of determinant one.
2. The cylinder $\lvert q\rvert\le Q$, $t\le r$ is convex and symmetric, with volume $2\pi r^2Q$. Minkowski's theorem puts a nonzero lattice point in it once the volume is 8, that is, $r^2=4/(\pi Q)$.
3. That point has $q\ne0$, since $r<1$ for $Q\ge2$ and a point with $q=0$ has length at least 1. Its negative is in the cylinder too, so some point has $q>0$.

When the four nonintegrality conditions above hold, use $\sin\pi d\le\pi d$ in $M(q)$ to get

$$D(q)\le\pi\sqrt2\,\max(A_1,A_2)\,t\le2\sqrt{2\pi}\,\frac{\max(A_1,A_2)}{\sqrt Q}.$$

**What if the sampled tones coincide or alternate?** The same final bound holds, possibly at a different delay. Do not add the two mean squares: two identical tones in phase give four times one tone's mean square, not twice.

For any turn $a$, the $Q+1$ points $0,a,\ldots,Qa$ on the unit circle have a gap at most $1/(Q+1)$. Subtract the smaller endpoint index from the larger to get a positive delay at most $Q$ with that phase accuracy. A single tone of amplitude $B$ with $2a$ not whole thus has $D(q)\le\sqrt2\,\pi B/(Q+1)$ by the same geometric sum.

* If $a_1\pm a_2$ is whole, the sampled tones combine into one at rate $a_1$, of amplitude at most $2\max(A_1,A_2)$, possibly zero.
* If either $2a_i$ is whole, take an even delay $q=2k$ so that tone returns exactly. This also handles the overlap with the first case. For the remaining tone use the circle argument on twice its turn with $\lfloor Q/2\rfloor$ choices of $k$. Its phase error is at most $1/(\lfloor Q/2\rfloor+1)\le2/(Q+1)$. If both tones are constant or alternating, delay two is exact.

In either case $D(q)\le2\sqrt2\,\pi\max(A_1,A_2)/(Q+1)$, enough since $(Q+1)^2\ge4Q>\pi Q$. `cargo test -p morph-viz --lib aliased_returns` checks complete periods of coincident, opposite and half turns. `cargo test --test flat_neighbours two_tones` checks the cylinder bound on $t$ at plastic's two turns for every $Q$ through $10^6$, on outward-rounded brackets.

**One tone.** The $1/Q$ upper bound need not be a floor. Rational turns repeat exactly. For an irrational turn with bounded continued-fraction digits, such as the golden one, the standard bad-approximation bound gives $d_1\ge c/q$ for some $c>0$. Then $\sin\pi d_1\ge2d_1$ gives a matching lower rate. With unbounded digits the convergents have $q d_1$ arbitrarily close to zero.

## Plastic's two turns never return faster

**Proved.** Take plastic's turns by powers, $a_1=\alpha$ and $a_2=\alpha^2$ with $\alpha^3+\alpha^2=1$. The flat page proves $t\sqrt{q+1}\ge F$ at every gap $q$, with $F=\sqrt{2\rho/\sqrt{23}}$, about .5485 ([from a gap to every count](flat/turns.md#from-a-gap-to-every-count): by powers no gap needs reading). For $\lvert d\rvert\le1/2$, $\sin\pi d\ge2d$ by concavity. So

$$M(q)\ge8\bigl(A_1^2d_1^2+A_2^2d_2^2\bigr)\ge8\min(A_1,A_2)^2\,\frac{F^2}{q+1},$$

and no delay $q\le Q$ forecasts that feed with root-mean-square error under

$$2\sqrt2\,\min(A_1,A_2)\,\frac{F}{\sqrt{Q+1}}.$$

`cargo test --test flat_neighbours two_tones` decides $t^2(q+1)>F^2$ at every delay through $10^6$ on brackets rounded outward. It brackets $F$ by $F^2=1/(D'\Lambda')$ between .54845 and .54855, and lists the 32 closest returns, each closer than every shorter delay's.

Thus plastic's pair has matching upper and lower rates of $1/\sqrt Q$. Splitting the feed lets each tone choose its own delay with error **at most** a constant over $Q$. This does not require a bounded-digit claim for either cubic turn.

## Whole-number samples

**Proved.** Rounding each sample to the nearest count moves each difference by at most one count. By Minkowski's inequality for the root-mean-square, it moves $D(q)$ by at most one count. Every bound above holds for a rounded feed within one count. `cargo test -p morph-viz --lib rounding_moves` checks this at every delay below 1,024 for plastic's two tones.

## Read backwards

**Proved.** Over every pair $q$ apart in a finite record, $D(q)$ is the same when the record is read backwards. Reversal maps those pairs onto themselves and only changes the sign of each difference. So the record delays, their distances and the rate are the same either way. `cargo test -p morph-viz --lib a_reversed_feed` checks this with a missing tick, and the replay checks every control.

The record reading therefore cannot tell a balanced three-wire feed from its reversal. For wires $\cos 2\pi(an+f-j/3)$ with $j=0,1,2$, reversing $N$ rows replaces $j$ by $-j$ **and** $f$ by $-a(N-1)-f$. It is just [the exchange of two wires](../../../viz/docs/sweeps.md#which-way-does-the-feed-turn) when the common phase is unchanged modulo a turn. A single real tone cannot show its sense of rotation at all. A nonzero signed sweep changes sign under reversal. The replay also finds wire B 329 ticks ahead of wire A, and read backwards, A 329 ahead of B.

## Three or more tones

**Not claimed.** The same volume argument in $k+1$ dimensions gives a delay of at most $Q$ within a constant times $Q^{-1/k}$ for $k$ tones. Whether a given triple of turns keeps a matching floor is not read here.
