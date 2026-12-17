# Which cut is gentlest, and which one reveals the most?

Fix the outer share $u$, the bulk share $v$, and a unit radius. A cut assigns a fraction $f(r)$ of the radius-$r$ shell to the first child, with $0\le f\le1$, $f(1)=u$, and $E[f(R)]=v$. The law of $R$ for a uniform $d$-ball has CDF $r^d$. Integer $d\ge1$ gives the ordinary Euclidean bulk law. In dimension one each shell consists of two points. Geometric cuts realizing arbitrary shell fractions require dimension at least two or an auxiliary source of randomness. All integral statements below also hold for the specified radial law at any real $d>0$. They require no assumption about directions in fractional dimension.

These are two distinct optimizations over real cut profiles. They apply to any admissible input shares. The golden and plastic numbers give the particular pair $u=\phi^{-2}$, $v=\rho^{-3}$ in the worked example. The envelope inequality bounds the slope; the chord inequality bounds the information.

## Least possible change per unit radius

Measure steepness by the global Lipschitz constant $L$ of $f$ in **physical normalized radius**. Thus a displacement of $0.01$ radius changes the shell area fraction by at most $0.01L$. This objective measures the worst change in coverage. Curvature, interface surface area and changes in polar angle have different units and different objectives.

Suppose $v>u$. Every $L$-Lipschitz profile with the given endpoint obeys
$$
 f(r)\le \min(1,u+L(1-r)).
$$
For $v<u$, the corresponding lower bound is $f(r)\ge\max(0,u-L(1-r))$. Write $M=1-u$ in the first case or $M=u$ in the second. Integrating either envelope yields the **sharp bound**
$$
 |v-u|\le E[\min(M,L(1-R))]
 =\frac{L}{d+1}\left[1-\big(1-M/L\big)_+^{d+1}\right].
$$
Indeed, integrate $P(L(1-R)>t)=(1-t/L)_+^d$ from $0$ to $M$. For positive $M$, the right side increases strictly from zero to $M$ as $L$ increases to infinity. If $0<v<1$ and $v\ne u$, matching the right side to $|v-u|$ therefore gives a unique minimal slope. The corresponding clipped envelope realizes the target. Every other minimizing profile agrees everywhere with it: equality of means forces equality with the one-sided bound almost everywhere, and continuity plus full radial support extends equality to the interval endpoints. If $v=u$, the unique minimum is the constant profile at $L=0$. A continuous profile with $v=0$ or $v=1$ must equal its mean everywhere.

When $(d+1)|v-u|\le M$, no clipping is needed and the unique optimizer is
$$
 L_*=(d+1)|v-u|,\qquad f_*(r)=u+(d+1)(v-u)(1-r).
$$
In three dimensions these inputs give $L_*=0.1927747910$ and $f_*(0)=0.5747408023$. **The original curved cut was already the unique least-steep shell-coverage profile.** The uniqueness is among profiles of coverage. Rearranging a cap on its own shell leaves that profile fixed and can give many different physical interfaces. At a child cut the same result applies in its reset radius $F_{\rm parent}(r)^{1/d}$. The optimizer in that coordinate need not minimize slope in the original ball's physical radius.

For these fixed shares the unclipped regime ends at $d=(1-u)/(v-u)-1=11.823958683\ldots$. The first ordinary dimension requiring a saturated central core is 12. For a visibly saturated check in ordinary three-space, taking $u=0.2$, $v=0.8$ requires $L_*=4.222431657$ and $f=1$ out to $r=0.810535714$. The unconstrained straight line would assign an impossible coverage above 100%.

The proof works with any specified radial probability law. For bulk with CDF $F$, the envelope's mean increment is $\int_0^M F((1-t/L)_+)\,dt$ for continuous $F$ on the unit interval. Replacing Euclidean bulk by Haar-distributed rotations changes the expectation and therefore the minimal physical-chart slope.

## Does the gentlest cut also minimize interface area?

**No, even among nested polar caps in the same unit ball.** Use the golden/plastic shares above, $u=0.381966011\ldots$ and $v=0.430159709\ldots$. At each shell take a north polar cap with coverage

$$f_a(r)=u+4(v-u)(1-r)+a(1-r)(r-3/5).$$

Compare the least-slope profile $a=0$ with $a=-1/16$. Both end on the *same boundary circle*, not merely equal-area patches. Both enclose fraction $v$: under density $3r^2$, $E[1-r]=1/4$ and $E[r(1-r)]=3/20$, so the added term integrates to zero. Both profiles are strictly decreasing and stay between zero and one. Thus both labeled pieces still reach every positive radius. The competitor changes neither the ball nor the bulk and exterior shares.

If $\theta(r)$ is the polar angle of the cap edge, $\cos\theta=1-2f$. Its ring circumference is $2\pi r\sin\theta$ and its meridian length element is $\sqrt{1+r^2\theta'^2}\,dr$. Multiplying gives the interior interface area, counted **once**, without the outside of the ball:

$$A=4\pi\int_0^1 r\sqrt{f(1-f)+(rf')^2}\,dr.$$

| Profile | Certified interval for $A/\pi$ |
|---|---:|
| Least change per unit radius, $a=0$ | [1.02679839, 1.02680559] |
| Same shares, $a=-1/16$ | [1.02652907, 1.02653762] |

### Can a smaller interface survive the next split?

**Yes.** Write $t=1-r$. The $-1/16$ profile adds
$(t^2-2t/5)/16$ to the affine cut. Instead add
$3(t^3-t/5)/64$. The difference is $t(1-t)(1-3t)/64$:
the cubic gives the north more beyond $r=2/3$ and less inside,
with the same endpoint values. The mean change is zero because
$E[t^3]=1/20$ and $E[t]=1/4$. The slope magnitude
stays positive, but its maximum rises from about 0.293 to 0.324.
Choose the cubic for area, not for a tight slope budget.

Keep four latitude bands in the same order at depth two. In cumulative
north-to-south area coordinates, fix the two other interfaces at
the affine profiles with exterior and bulk shares
$(u^2,v^2)$ and $(1-(1-u)^2,1-(1-v)^2)$. Only the middle interface
changes. Subtract adjacent cumulative shares to recover all four
prescribed exterior and volume fractions. These are direct cuts in
physical radius, not a second application of the parent’s radial law.
The first profile stays below 0.304, both middle profiles lie between
0.381 and 0.613, and the last starts above 0.618 at the rim and
increases inward. No bands cross or disappear.

| Middle profile | Middle area divided by $\pi$ | All three interfaces divided by $\pi$ |
|---|---:|---:|
| Quadratic, $a=-1/16$ | [1.02652907, 1.02653762] | [2.817112, 2.817138] |
| Cubic | [1.026494, 1.026503] | [2.817077, 2.817102] |

The [volume bound](../recursive/README.md#the-cost-of-making-new-surface)
gives only $I_2/\pi\ge 2[(v^{2/3}+(1-v)^{2/3})^2-1]$, about 1.161.
Keeping the latitude order raises the lower bound to
$4c(3-2c)$, about 2.387, where $c=u(1-u)$. Both bounds count each
interior sheet once, as does the table.
This comparison does not identify a minimizer.

`cargo test --locked --offline --test research_witnesses least_slope_is_not_least_interface_area`
isolates the two shares by integer polynomial signs. On 65,536 radial
panels it bounds the radicand, rounds square roots outward and
integrates the remaining factor $r$ exactly.

## Maximum information under monotone coverage

Now assume $0<u<v<1$ and allow any measurable coverage profile nonincreasing outward. It takes values in $[u,1]$. Under the parent-quantile recursion the next observed child is a binary channel with input the true radius quantile, and success probability equal to the profile. Its per-choice mutual information is
$$
 J=h(v)-E[h(f(R))], \qquad h(t)=-t\ln t-(1-t)\ln(1-t).
$$
Natural logarithms give nats. There is no derivative bound in this second optimization. Strict concavity of $h$ gives the pointwise secant bound $h(t)\ge(1-t)h(u)/(1-u)$ for $u\le t\le1$. Hence
$$
 J\le h(v)-\frac{1-v}{1-u}h(u).
$$
Equality requires $f(R)\in\{u,1\}$ almost surely. Under monotonicity this determines a central region of coverage one and an exterior region of coverage $u$. The central fraction of bulk is $a=(v-u)/(1-u)$ and the cut switches at $r=a^{1/d}$. This is an attained maximum for measurable monotone profiles and a supremum if all shells must be divided strictly and continuously. To approximate it, give the core coverage $1-\varepsilon$, use a smooth monotone narrow transition in the uniform-volume coordinate $r^d$, and move the transition until the mean equals $v$. As its width and $\varepsilon$ tend to zero, bounded convergence gives the displayed limit. The increasing-outward case follows by exchanging child labels.

For the same golden/plastic ball, $a=0.0779790410$ and the switching radius is $0.4272275952$. The information maximum is $0.07019898529$ nats, equivalent to $0.1012757280$ bits per choice, **24.77 times** the least-steep profile's rate. The maximizing cut assigns every innermost shell completely to the first child. It changes the sheet geometry and discards the original rule that every finite piece approaches the center. Positive finite branch masses still exist. The original rate is appropriate when smooth radial behavior is the objective; maximizing information imposes different geometry.

There is no positive lower bound on $J$ from these two shares alone. Monotone continuous profiles can approach the constant $v$ throughout most of the volume while still reaching $u$ at the single outer boundary. For example, using the uniform-volume coordinate $x=r^d$ and $k$ sufficiently large, take
$$
 c_k(x)=v+(u-v)\frac{(k+1)x^k-1}{k}.
$$
It has mean $v$, endpoint $u$ and converges to $v$ almost everywhere. Thus $J_k\to0$. Golden and plastic determine the split's totals and word frequencies. Choosing an interior law and a cost for varying it determines the attainable performance.

## Exact information at a fixed slope budget

Suppose an instrument can change its shell coverage by at most $L$ per unit of normalized physical radius. Fix $0<u<v<1$, let $P(R\le r)=r^d$ for $d>0$, and require nonincreasing $f$ with $f(1)=u$, $E[f(R)]=v$ and $\operatorname{Lip}(f)\le L$. The next child label has probability $f(r)$ conditional on $R=r$. Its information about $R$ is $J(f)=h(v)-E[h(f(R))]$, with natural logarithms. The following result gives the **whole attainable interval of rates** for each budget.

Put $\delta=v-u$ and $M=1-u$. Feasibility is equivalent to $L\ge L_*$, where $L_*$ is the unique positive root of

$$
\delta=\frac{L_*}{d+1}\left[1-(1-M/L_*)_+^{d+1}\right].
$$

For any feasible finite $L$, the most informative profile places its ramp toward the center. The least informative profile places its ramp against the outer boundary. Write

$$
g_L(r)=\min\{1,u+L(b-r)_+\},\qquad
q_L(r)=\min\{c,u+L(1-r)\}.
$$

Here $b\in(0,1]$ and $c\in(v,1]$ are fixed by the bulk share. In particular,

$$
b^{d+1}-(b-M/L)_+^{d+1}=\frac{(d+1)\delta}{L},
\qquad
c=u+L\left[1-\left(1-\frac{(d+1)\delta}{L}\right)^{1/(d+1)}\right].
$$

For $g_L$, integrate $P(R<b-t/L)$ over $0<t<M$ to obtain the equation for $b$. Its left side increases strictly with $b$, starting at zero. The feasibility bound at $b=1$ guarantees a unique solution. The inner saturation radius is $(b-M/L)_+$. For $q_L$, integrate the endpoint envelope with headroom $c-u$. The formula selects the smallest plateau height realizing the mean, including when the plateau first touches the center. At $L=L_*$ we have $b=1$ and $g_L=q_L$, including when the minimum-slope profile already has a positive-radius saturated core.

The sharp bounds are

$$
\boxed{\quad h(v)-E[h(q_L(R))]\ \le J(f)\le\ h(v)-E[h(g_L(R))].\quad}
$$

**Proof.** On the inner saturated part of $g_L$, $f-g_L\le0$. Along the ramp, $f-g_L$ is nondecreasing by the slope bound. Beyond the ramp, $f-g_L\ge0$ since $f\ge u$. Thus $g_L$ transfers coverage inward compared with $f$, with equal amounts transferred because their integrals agree. For a direct entropy calculation, take their common coverage $t$ at the crossing. On the inner side $g_L\ge f\ge t$, and on the outer side $g_L\le f\le t$. The decreasing derivative of $h$ gives $h(g_L)-h(f)\le h'(t)(g_L-f)$ on both sides. Integrating proves the upper bound. Distinct profiles with equal means have an interior crossing value $u<t<1$ and strict inequality on a set of positive mass. For the lower bound, $f-q_L$ is nonincreasing on the inner constant portion and is nonpositive on the outer ramp by the endpoint envelope. It crosses in the opposite direction. The same entropy argument now gives $E[h(f)]\le E[h(q_L)]$. Each optimizer is unique by continuity and full radial support. Every convex interpolation of $q_L$ and $g_L$ obeys the same slope and share constraints. Continuity of $J$ along the interpolation gives every intermediate rate.

With $d=3$, $u=\phi^{-2}$ and $v=\rho^{-3}$, $L_*=0.1927747910$. The rows give nats per observed child label. As the finite budget grows, continuous cuts approach both limiting endpoints. If measurable monotone cuts with jumps are allowed, both endpoints are attained. The upper optimizer is the central step described above. The lower optimizer takes the constant value $v$ for $r<1$ and drops to $u$ on the boundary, which has zero bulk probability.

| $L/L_*$ | Outer end $b$ of maximizing ramp | Least $J$ | Greatest $J$ |
|---:|---:|---:|---:|
| 1 | 1.000000 | 0.00283396 | 0.00283396 |
| 2 | 0.840896 | 0.00077844 | 0.00797098 |
| 5 | 0.668741 | 0.00026204 | 0.02098405 |
| 10 | 0.567494 | 0.00012485 | 0.03876879 |
| 100 | 0.443057 | 0.00001199 | 0.06666530 |
| $\infty$ | 0.427228 | 0 | 0.07019899 |

Two independent control profiles show what the interval means for an actual cut. The broad quadratic $f(r)=u+\tfrac{d+2}{2}\delta(1-r^2)$ uses $1.25L_*$ and gives $0.00202932$ nats. The more centrally concentrated quadratic $f(r)=u+\tfrac{(d+1)(d+2)}{2}\delta(1-r)^2$ uses $5L_*$ and gives $0.00877505$ nats. Both realize the same bulk and boundary shares in this ball. At $5L_*$ either cut is affordable, and reshaping the ramp raises the attainable rate to $0.02098405$ nats. An increased budget permits a more informative sensor and also permits a less informative one. The rate quantifies information in a child label about this radius under the specified prior. A bound on coordinate error for a particular observed word requires its posterior.

The table evaluates the two envelopes above. For the unclipped maximizing ramp, integrate its linear segment against the shell weight $d r^{d-1}$; where it clips at one, add the full inner mass before solving for the ramp endpoint. The same entropy integral applied to each control gives its rate.

## Short independent calculation

Run `cargo test --test research_witnesses least_slope_profile_has_positive_information_below_the_step_limit`. The calculation uses 20,000 radial midpoints with exact shell-volume weights to compare the mean and information of the affine profile with the step limit.

[Conditional quantile model and information-rate derivation](prior-art.md) · [Same-image controls and finite pixels](../handbook/cameras.md#camera-pixel-control)
