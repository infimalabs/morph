# One common growth rate: what can it control?

```sh
cargo run --offline --release --example common_dial -- 2
```

Change `2` to a sensing delay from 0 to 8 ticks. The [Rust experiment](../../../examples/common_dial.rs) controls two positive quantities that receive the **same growth factor**. At two ticks of delay its stability boundary happens to be the inverse golden ratio. No named station was chosen. At eight ticks the boundary is 0.184537; applying the two-tick tuning there would be unstable.

## Choose the measurement before the rate

Let $x_i>0$ be observable quantities and $b_i>0$ their targets in matching units. Only the **ratios** are combined. Define log errors $y_i=\log(x_i/b_i)$ and choose a measured error $e=\sum_i w_i y_i$, where $w_i\ge0$ and $\sum_i w_i=1$. This is the log of a weighted geometric mean. The example uses weights ¼ and ¾; they are a host choice, not probabilities inferred from the data. At every tick the actuator multiplies each $x_i$ by $\exp u$. Thus $y_i'=y_i+u$ and $e'=e+u$. The contrast $y_i-y_j$ cannot change.

**Two systems the sensor cannot distinguish.** With targets $(64,16)$, both $(16,4)$ and $(2,8)$ read $e=-\log4$. Any identical sequence of common commands gives them identical sensor histories in real arithmetic. Multiplying by four solves the first system; the second reaches $(8,32)$, with one component still eight times below target. No sequence of common multipliers can solve both component errors in the second system: their initial relative errors differ. In general, once the aggregate is zero the individual log errors are $y_{i,0}-e_0$. Monitoring only the aggregate hides this residual; measuring it as well does not by itself supply the missing actuator. To steer separate branch growth, use independently adjustable shares; to impose a ceiling on the sum of committed units, check the integer total separately. Neither follows from a geometric mean.

A second sensor measuring $c=y_1-y_2$ separates the same two inputs: its readings are zero and $-\log 16$. Together, $(e,c)$ recover $y_1=e+(1-w_1)c$ and $y_2=e-w_1c$. This is an independent observation of the state, not a transformation of $e$. It restores observability, not controllability.

A [posted price](posted-price.md) is a different kind of common setting: each contributor chooses a whole action. The price can change choices, but not every feasible choice has a supporting price.

### Which mean preserves the measurement?

**An arithmetic mean preserves a sum; a geometric mean preserves a product.** With equal positive inputs they coincide. Otherwise $(x+y)/2-\sqrt{xy}=(\sqrt{x}-\sqrt{y})^2/2>0$. The fact that the numbers describe a split of one, or come from a named scale, does not change that identity.

Three actual uses have different contracts:

- The [flux replay](flux.md#one-change-made-midway) averages observed durations, one vote per change. Multiplying the arithmetic mean (minutes per change) by the number of changes recovers total observed change-minutes. Zero duration is a valid observation, not a missing factor.
- The [common dial](../../../examples/common_dial.rs) takes a weighted **arithmetic mean of logs**, hence a weighted **geometric mean of positive ratios**. For ratios 4 and ½ with weights ¼ and ¾ the geometric reading is **0.840896**, below target 1; the weighted arithmetic reading is **1.375**, above target. Changing the mean would reverse the corrective command.

- At a degree-two vertex the tree update reflects a signed level about the arithmetic mean of its two neighbors, equally weighted and in the same units. For neighbors 1 and 9 and old level 1 the arithmetic center 5 sends 1 to 9; the geometric center 3 sends it to 5. The part of the invariant depending on that vertex is $Q(x)=x^2-10x$: $Q(1)=Q(9)=-9$, but $Q(5)=-25$. A geometric substitution already breaks the invariant on positive data; the original rule also accepts signed levels.

**Pooling shares is not averaging odds.** Give equal budgets to two allocations with odds $r$ and $1/r$. Their first shares $r/(1+r)$ and $1/(1+r)$ pool to ½. For two *successive scale changes* the product is 1, so the constant equivalent factor per equal-duration step is also 1, the geometric mean of the factors. Using their arithmetic mean *as odds* before normalizing favors the first label whichever orientation came first:

| Reciprocal pair | First slots out of 100: pool shares | Average odds arithmetically, then split | Average log odds, then split | Two steps at the arithmetic mean factor |
|---|---:|---:|---:|---:|
| Unity | 50 | 50 | 50 | 1 |
| Plastic | 50 | 51 | 50 | 1.081179 |
| Golden | 50 | 53 | 50 | 1.25 |
| Ordinary control: 2 and ½ | 50 | 56 | 50 | 1.5625 |

The [replay](../../../examples/which_mean.rs) uses `CubicStep` and `Weights::ends(100)` (nearest integer, ties to even). Run `cargo run --locked --offline --release --example which_mean`. No log is needed to pool widths: replacing both shares of a ¼:¾ split by their arithmetic mean retains one whole; replacing both by their geometric mean leaves only $\sqrt{3}/2$. With widths `[0,1]`, the first grant is legitimately zero. Neither zero nor a negative value is accepted as a `LogScale` factor; do not discard the datum or invent a positive floor. **Keep the existing conventions.** Decide first whether the caller needs an additive inventory, a composed change, or a quadratic invariant.

## Safe gain for this plant, not for every plant

With a fixed delay $d\ge0$ and gain $g>0$, request $u_t=-g e_{t-d}$. The kernel can express a gain up to one as a fractional inverse scale; above one this example explicitly scales the finite log. The ideal scalar plant obeys

$$e_{t+1}=e_t-g e_{t-d},\qquad z^d(z-1)+g=0.$$

Every initial history decays exactly when all characteristic roots are inside the unit circle. At small positive $g$ the root at one moves inward ($z=1-g+O(g^2)$); the other $d$ roots approach zero. To leave the disk a root must cross $z=e^{i\theta}$. For $0<\theta\le\pi$, $z-1=2i e^{i\theta/2}\sin(\theta/2)$, so the first possible crossing has $(d+1/2)\theta+\pi/2=\pi$. Its gain is therefore

$$g_*(d)=2\sin\frac{\pi}{4d+2}.$$

At every unit-circle crossing the root is simple: the only possible nonzero repeated root is $d/(d+1)$, strictly inside. Implicit differentiation gives

$$\frac{d\log|z|}{d\log g}=\operatorname{Re}\frac{z-1}{(d+1)z-d}=\frac{(2d+1)(1-\cos\theta)}{|(d+1)z-d|^2}>0.$$

All crossings go outwards as gain grows. Hence **$0<g<g_*(d)$** is the full asymptotic stability interval. At equality the first mode persists, with period $4d+2$ ticks; above it some histories grow. For $d=0$ this is simply $e'=(1-g)e$; $g=1$ corrects the aggregate in one tick. For $d=2$, $g_*=2\sin(\pi/10)=(\sqrt5-1)/2$. The number is selected by sampling delay, not by a universal preference for golden growth.

Does this limit also tell a worker pool how quickly to clear a backlog? [The clearing-time trial](live/kept.md#a-stable-scalar-loop-can-cost-a-pool-more) tested the transfer. The scalar boundary reproduced, but using it in the pool cost more overall than keeping the two-tick target.

## Reproduce a success, a refusal to move, and a loss

The simulator starts with constant prehistory and runs 80 ticks. It compares the two `LogScale` states against a direct scalar log recurrence at every tick. The open-loop control repeats the stable controller's **first** rate rather than reading the new error. At $d=2$, starting at $(16,4)$:

| Policy | Peak absolute log error, first 16 ticks | Peak, last 16 ticks |
| --- | ---: | ---: |
| Feedback at $g_*/2$ | 1.38629 | <0.00001 |
| Feedback at $g_*$ | 1.52358 | 1.52368 |
| Feedback at $1.25g_*$ | 3.82070 | 276.52927 |
| Fixed first rate | 5.03953 | 32.88479 |

Large errors are reported in **log units**, not as claims of representable physical quantities. The run with initial $(2,8)$ finishes at $(8.00000,31.99999)$ to display precision, despite the same zero-error aggregate limit. This losing case is structural, not a tuning defect.

The final feedback control limits commands to factors in $[1/1.2,1.2]$ and deliberately withholds frames timestamped 2 through 6. It held at identity on five missing observations, clipped seven commands, and the final-window error again fell below 0.00001 on this one trace. Holding a command is not a measurement of no error. The proof above is for **unclipped, fixed-delay, observed** log-linear dynamics, not for intermittent sensors, resource contention or integer decisions. Unattended actuation needs a sensor with known meaning and timestamp, an explicit missing-data policy, actuation limits, and a test of how the real plant responds. Morph supplies checked scale arithmetic; it cannot pick a goal or make an unobserved contrast controllable.
