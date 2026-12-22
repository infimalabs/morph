# Which side leads at this ruler setting?

A whole tube cannot distinguish a binary interval string from its reflection.
The two strings have the same gap lengths but opposite ordered leads. Read
both branches to resolve the lead; to recover escape mass at a gap endpoint,
keep which side of the event the clock includes. Neither change requires
estimating a rate or fitting a new global model.

## One tube, two answers

Keep `[0,r_L]` and `[1−r_R,1]`, with $r_L+r_R<1$, and repeat inside each kept
interval. The central gap is $g=1-r_L-r_R$; the gap at address $w$ has length
$\ell_w=g\prod_{j\in w} r_j$. At ruler diameter $z$, the **inner** tube reading
in branch $i$ is $V_i(z)=\sum_{w\text{ starts with }i}\min(z,\ell_w)$.
The whole reading adds the initial $\min(z,g)$. Take $p_i=r_i^D$, where
$r_L^D+r_R^D=1$. The lead is the sign of $V_L/p_L-V_R/p_R$. Reflection
preserves the entire unsigned multiset, including multiplicity, and swaps
both pairs $(V_L,V_R)$ and $(p_L,p_R)$. It reverses the lead even if the caller
keeps the unsigned reading at **every** diameter. An exact zero is a tie;
a bound containing zero without resolving it is not.

For escape, use the baker branch map
$(x,y)\mapsto((x-d_i)/r_i,d_i+r_i y)$ with $d_L=0$ and $d_R=1-r_R$.
The starting area of itineraries with prefix $w$ is $\prod_{j\in w}r_j$.
In that cylinder, the fraction $g$ stops at the next gap. Thus the starting
mass stopping there is $\ell_w$, not the density of tracers at observation
time. With durations $-\log_4 r_i$, that stop is at time
$-\log_4(\ell_w/g)$. At $z=g4^{-t}$, a gap shorter than $z$ therefore survives
strictly past $t$. The left slope of $\min(z,\ell)$ counts $\ell\ge z$ and the
right slope counts $\ell>z$. Consequently $V_i-zV'_{i,-}$ is the strict
survival mass; $V_i-zV'_{i,+}$ also includes stops at exactly $t$.

Take $(r_L,r_R)=(1/4,1/16)$ and $t=1$, so $z=11/64$. The left passage has just
ended and needs a second passage for strict survival; the right passage is
still going. Direct counting gives $(r_L(r_L+r_R),r_R)=(5/64,4/64)$, versus
$(16/64,4/64)$ if the endpoint is included. The left shares $5/9$ and $4/5$
straddle the reference $p_L=(\sqrt5-1)/2$. Reflecting swaps the branches and
reverses each lead. Between the first two events, for example at $z=11/128$,
both endpoint conventions give $(5/64,4/64)$ before reflection.

For a finite list, use [`clip::Lengths`](../../../src/clip.rs) separately
on each branch. In units of $1/4096$, the first two gap depths give
$[44,176,704]$ and $[11,44,176]$. At $z=704$ the sums strictly below are
$(220,231)$; including equality gives $(924,231)$. At $352$ both give
$(220,231)$. The missing tail is **not** part of the read. Here the
construction supplies it: every deeper gap fits below both rulers and
the remaining cylinders have lengths $(1024,256)(5/16)^2=(100,25)$.
Adding those lengths recovers the two escape conventions above.

At a fixed positive passage count $n$, left and right initial masses are
$r_i(r_L+r_R)^{n-1}$, so the left share stays $4/5$. The infinite survivor
support is the same under either clock: positive bounded passage durations
make unbounded count equivalent to unbounded elapsed time. Equal support
does not imply equal conditional weights.

For the [limiting clock weights and a strain comparison](tube-strain.md), keep the distinction between escape, carried tags and geometric content.

## Can a moving ruler reverse the lead?

For $(r_L,r_R)=(e^{-\sqrt2},e^{-2})$, use $z=g e^{-2t}$. The bounded replay
certifies **left, right, left** at $t=4.2,4.4,4.6$. It sums clipped gaps,
substituting the full cylinder length once its largest gap fits the ruler.
Independently it subtracts the sum of positive gap excesses from each full
branch length. Integer intervals enclose the exponentials with a Taylor
remainder and retain only certified comparisons when bisecting for $D$.

Between consecutive gap lengths, $V_i=N_i z+S_i$: $N_i$ counts gaps above
the ruler and $S_i$ is the length sum below it. Write $\Delta N$ and
$\Delta S$ for the differences normalized by the branch weights. The replay
locates both crossings within open affine pieces, where $-\Delta S/\Delta N$
is a root only if it lies inside that piece. At a corner, compare both sides:
a touch is not a reversal. If $\Delta N=0$, the piece is either a flat tie or
has no root. An enclosure straddling zero is unresolved.

With uniform stretch $a=e^{\lambda s}$, the physical tube at fixed ruler
$z_0$ reads $aV_i(z_0/a)$, so the sign follows these same crossings. A ruler
that scales to $az_0$ holds the initial sign. Branch ratios and characteristic
roots have not changed: this is a changed observation, not a pole crossing.
The generated control demonstrates two crossings, not a universal sign law,
an asymptotic rate, or a fluid mechanism.

```sh
cargo test --locked --offline --example oriented_tube
cargo run --locked --offline --example oriented_tube
```
