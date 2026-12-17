# What the [cameras](../../morph.md#camera) measure

[Mathematical handbook](../../morph.md)

<a id="camera-model"></a>
## A complete measurement contract for the two cameras

Choose a point uniformly by volume in the unit ball. How far is it from the center? Give the decoder the prior, the camera rule and only the first few letters of the point’s address. Each `L` or `R` says which side of a known cut contains the point. The decoder gets neither the original coordinates nor a [screen pixel](#pixels). Keep the true radius $r$ to score the estimate.

**Ordinary radial projection** shows direction alone. Under this prior the volume fraction $x=r^3$ and equal-area latitude $y=(1-\cos\theta)/2$ are independent and uniform on $[0,1]$. Longitude is independent of both. Even an exact direction tells us nothing about radius. At the center there is no preferred direction.

**The address camera** uses radius as well as latitude to choose each branch. It keeps longitude and puts the point in the exterior band with the same address. Each left child takes a fraction $u$ of its parent’s surface area and $v$ of its volume (the golden and plastic shares from the [aperture calculation](../recursive/ring/ball.md#golden-on-the-skin-and-plastic-in-the-core-of-the-same-3-ball)). After $n$ letters with $k$ left turns the band has width $u^k(1-u)^{n-k}$ in equal-area latitude.

Now change [how the cut varies with radius](#three-cuts-and-a-control-camera). **Both cuts give any particular prefix the same probability**, yet they answer “Is the point in the inner half by volume?” differently:

| Cut | Best accuracy from [one letter](#when-is-one-branch-worth-reading) | From an infinite exact address |
| --- | ---: | --- |
| Original | 52.98% | Recovers radius almost surely |
| Folded | 50% | Still cannot tell which side of $r=2^{-1/3}$ contains the point: both remain equally likely |

**Finite replay.** For the original cut, [four letters](#what-radius-estimate-can-four-choices-actually-deliver) reduce the root-mean-square error of the conditional mean radius from 0.193649 to **0.19145–0.19146** in units of ball radius. This average weights all 16 prefixes by their probabilities. It gives neither an error guarantee for a hand-picked point nor the resolution of a physical camera.

**Output measurement.** Decide in advance whether the unknown is a physical radius, an enclosed-volume quantile, the yes/no event that the point lies within the volume median $2^{-1/3}$, or the original latitude. For a finite prefix the posterior median minimizes absolute radius error. A central 90% posterior interval describes conditional mass; an individual held-out radius can lie outside. For the median event the decision minimizing 0–1 loss picks the more likely half. The reported error is an ensemble average of the smaller of the two posterior class probabilities.

**[Ideal inverse](#a-necessary-and-sufficient-test-for-almost-sure-recovery).** For the original monotone cut, an infinite word determines the radius almost surely. At the recovered radius the widths of the address's physical latitude intervals tend to zero, so it also determines latitude. Longitude is on the image. Consequently the ideal address camera admits an almost-sure measurable inverse despite mapping a volume law to a surface measure of dimension 1.992952893. The exceptional rays, branch endpoints, finite sensor resolution and finite arithmetic matter whenever the claim is used operationally. Away from the poles ordinary spherical distance is locally comparable to product distance in equal-area latitude and longitude. The projected volume's typical local dimension is therefore
$$
 1+\frac{-v\ln v-(1-v)\ln(1-v)}{-v\ln u-(1-v)\ln(1-u)}=1.992952893\ldots
$$
The numerator is the Bernoulli entropy of a branch choice, not the much smaller [information gained about radius](../cameras/prior-art.md#exactly-how-much-radius-information-is-in-a-prefix). The denominator is the mean decrease in log latitude width. Independent longitude supplies the leading one. The poles have zero mass. This dimension belongs to the projected measure. Its support is the whole two-dimensional sphere. A measurable inverse can exist even where a continuous or well-conditioned one is impossible. [Derivation in latitude and longitude](../recursive/conditioning.md)

**Try [two worked points](#try-one-point-at-four-depths).** What does the decoder learn from twelve choices that it cannot learn from direction alone? When the cut changes but the image distribution stays the same, which [observation of a known point](#which-camera-is-installed) distinguishes the cuts? Why can neither the four-letter average nor the two chosen points establish the infinite-address result?

<a id="controls"></a>
## An interior law can change everything the picture remembers

Use $X=R^3$ as the enclosed-volume percentile. A channel is specified by a shell coverage $c(x)$ in the parent's current volume percentile. Set $G(x)=\int_0^x c(t)\,dt$. The endpoints $c(1)=u$ and $G(1)=v$ enforce the surface and bulk obligations. If $x$ is a threshold's current posterior probability, a left observation updates it to $T_L(x)=G(x)/v$, and a right observation to $T_R(x)=(x-G(x))/(1-v)$. The weighted mean of those two posteriors is $x$. This is Bayes' rule in cumulative-distribution coordinates.

To encode a point, start at $x=r^3$, $y=(1-\cos\theta)/2$ with the full exterior interval and unchanged longitude. For the worked example use $u=(3-\sqrt5)/2$, $v=1/(1+\rho)$. If $y<c(x)$, emit `L`, keep the left fraction $u$ of the exterior interval and update $(x,y)\gets(T_L(x),y/c(x))$. Otherwise emit `R`, keep the right fraction $1-u$ and update $(x,y)\gets(T_R(x),(y-c(x))/(1-c(x)))$. Both updates use the old $x$. To decode just the word, compose its $T_b$ on the prior threshold $r^3$; invert the resulting CDF at $0.05,0.5,0.95$ for the central interval and median. No true radius is available to the decoder.

### A necessary and sufficient test for almost-sure recovery

Assume a uniform volume percentile, independent uniform equal-area latitude and a continuous profile bounded strictly between zero and one. Let $D(x)=G(x)-vx$. If $D(a)=0$ at any $0<a<1$, both updates fix $a$. Starting at that prior threshold, the probability $P(X\le a\mid\text{word})=a$ forever. No estimator using only the word can recover that event with probability one. Conversely, if $D$ has no interior zero, then on any closed interval inside $(0,1)$ the magnitudes of both possible jumps are bounded away from zero. A bounded convergent martingale cannot stay there. The posterior for each threshold tends almost surely to zero or one; conditional variance then vanishes. Simultaneous recovery of rational thresholds gives the radius. This is the common-fixed-point criterion in this particular model, with precedent in posterior matching. [Shayevitz and Feder](https://arxiv.org/abs/0909.4828)

The test can also describe partial failure. If the zero set of $D$ is finite, each interval between consecutive zeros is invariant under both strictly increasing updates. A threshold starting in that interval converges to one of its two endpoints. The posterior mass of each interval remains exactly its prior length. Within each interval the limiting conditional CDF has a single step almost surely, as seen by applying monotonicity to a countable dense set of thresholds. Thus an infinite word can select one possible radius percentile per interval while leaving the choice of interval unresolved. The physical radius is the cube root of the percentile. This characterization uses the specified continuous radial law; it is a consequence of the update equations, rather than an assertion about all cameras.

### Three cuts and a control camera

| Construction | What the exterior sees under uniform bulk | What survives in the word |
| --- | --- | --- |
| Radial camera | Uniform area | Direction; no information about independent radius |
| Original $c(x)=v+(v-u)(3-4x^{1/3})$ | Golden interval lengths with plastic masses | Infinite word recovers radius almost surely |
| Folded $c(x)=v+(u-v)(6x^2-6x+1)$ | Exactly the **same** address-image law as the original | The median-volume bit stays a fair coin after every word |
| Equal-share control with exterior and bulk both $v$, $c(x)=v+0.30(1-x)(x-1/3)$ | Uniform area, exactly as in the radial camera | Infinite word recovers radius almost surely |

The folded camera cannot tell which side of the volume median the point is on. Integrating $6t^2-6t+1$ from $0$ to $x$ gives $2x^3-3x^2+x$, so $D(x)=(v-u)x(1-x)(2x-1)$. At $x=1/2$ this gives $G(1/2)=v/2$, and the two updates give $(v/2)/v=1/2$ and $(1/2-v/2)/(1-v)=1/2$. Every finite word is a composition of these two updates, so neither longer words nor another guess based on the same word improve on 50% accuracy.

The original cut changes that answer on the first left branch: its $D(x)=3(v-u)x(1-x^{1/3})$ gives a posterior of $1/2+3(v-u)(1-2^{-1/3})/(2v)$, different from $1/2$ when $u\ne v$. This control distinguishes the two cuts without changing their exterior or bulk shares. The [cube and tetrahedron cameras](../cameras/beyond-the-ball.md#two-polyhedra-with-explicit-coordinates) reuse the same percentile updates; they need a geometric argument for the input coordinates, not a second fixed-point proof.

Reflection gives another way to see the fold: $c(1-x)=c(x)$, and each posterior update commutes with $x\mapsto1-x$. At the same latitude and longitude the reflected percentiles generate identical words. In the equal-share control $D(x)=-0.30 x(1-x)^2/3$, strictly negative throughout the interior. The ordinary radial camera and this address camera both fill their exterior uniformly, yet only one encodes radius. A picture of point density cannot establish which experiment took place.

For the original and folded cuts, a particular word with $k$ left turns out of $n$ has probability $v^k(1-v)^{n-k}$ in either instrument. This is equal probability **across instruments for the same word**, not equal probability for all words.

The loss in the folded camera can be counted exactly. Let $W=2\min(X,1-X)$ for the uniform percentile $X$, and let $S$ record which side of the median contains $X$. Then $W$ is uniform, $S$ is a fair bit independent of $W$, and the cut makes the same choices for both signs at fixed original latitude. The channel on $W$ has updates $w\mapsto2T_b(w/2)$ and a gap with no zero on $(0,1)$. The threshold argument therefore recovers $W$ almost surely. Conditional on the ideal word, the two remaining percentiles are $W/2$ and $1-W/2$ with equal weights. One independent side observation resolving $S$ is both sufficient and necessary in the sense of conditional entropy (one bit). For instance, percentiles $1/8$ and $7/8$ correspond to physical radii $0.5$ and $\sqrt[3]{7/8}\simeq0.9565$. A model can remember distance from its volume median perfectly while forgetting which half contains the point. A single lost distinction has two very different physical consequences.

### When is one branch worth reading?

Choose a depth question before the reading. For a uniform volume percentile $X$, let “yes” mean $X\in A$ where $A$ has half the volume, and charge one unit for a wrong answer. Without a read either guess has error $1/2$. Give the decoder only the first branch of the known original or folded cut, on time and without error. Write $d=\int_A(c(x)-v)\,dx$. The four joint probabilities are:

| Answer | Left | Right |
| --- | ---: | ---: |
| Yes | $v/2+d$ | $(1-v)/2-d$ |
| No | $v/2-d$ | $(1-v)/2+d$ |

For each branch guess the answer in the larger cell. Summing the two larger cells gives accuracy $1/2+2\lvert d\rvert$. For an interval $A=[a,b]$, $d=D(b)-D(a)$. Integrating the profiles above gives $D_{\rm original}(x)=3(v-u)x(1-x^{1/3})$ and $D_{\rm folded}(x)=(v-u)x(1-x)(2x-1)$.

| What the decoder must decide | Original | Folded |
| --- | ---: | ---: |
| Inner half vs outer half ($A=[0,1/2]$) | 52.98% | 50.00% |
| Middle half vs both ends ($A=[1/4,3/4]$) | 50.69% | 51.81% |

Among all half-volume sets, taking the half with the highest values of $c$ maximizes $d$: swapping a lower-coverage piece for an equal-volume higher-coverage piece increases the integral. Its complement attains the opposite $d$, so either gives the best accuracy. The original profile decreases with $x$, making its best question inner versus outer. The folded profile peaks at the middle and decreases toward both ends, making its best question middle versus ends.

**Compare with guessing for free.** The read reduces expected loss by $2\lvert d\rvert$; buy only if that exceeds the fee, and stop on a tie. At a common fee of $0.01$ times the cost of one mistake, buy the original branch only for inner versus outer and the folded branch only for middle versus ends. The preferred read reverses with the question even though the infinite original word recovers radius almost surely. This prices an ideal branch, not a pixel, physical acquisition, or runtime.

### Which camera is installed?

Suppose the instrument is either the original or the folded cut, with equal prior odds. An unlabelled image of a fresh, volume-uniform point gives neither camera better odds: every address prefix has the same probability under both, and the independent longitude has the same law. Taking more independent pictures, even at ideal resolution, leaves the best identification rate at **50%**.

**Place one known point instead.** Set physical radius $r=1/2$ and equal-area latitude $y=7/16$. Read the first branch: left means $y<c(r^3)$. With $u=0.381966011\ldots$, $v=0.430159709\ldots$ and $\delta=v-u$, the two thresholds at $x=1/8$ bracket the probe:

$$
c_{\rm folded}(1/8)=v-11\delta/32\approx0.41359
<7/16<
c_{\rm original}(1/8)=v+\delta\approx0.47835 .
$$

Left identifies the original; right identifies the folded cut. At that radius either verdict tolerates a latitude error of $0.02$. At $y=1/4$ both say left: knowing the input is not enough unless the predicted readings differ. This identifies one of two specified instruments, not the radius of a subsequent subject.

**What if the point is random, but someone tags its volume half?** Pair that independently measured inner/outer tag ($X\le1/2$ or $X>1/2$) with the first branch. For the folded cut the probabilities of (inner,left), (inner,right), (outer,left), (outer,right) are respectively $v/2,(1-v)/2,v/2,(1-v)/2$. For the original they change by $(+d,-d,-d,+d)$, where integrating its coverage over the inner half gives $d=G_{\rm original}(1/2)-v/2=\tfrac32\delta(1-2^{-1/3})$. Guess original on (inner,left) or (outer,right), folded otherwise. Choosing the more likely camera in each cell succeeds with probability **$1/2+d\approx51.49\%$**, not certainty. Without the pairing the changes cancel in both margins.

#### One point, three cameras

Now include ordinary radial projection. Give all three cameras the [same readout](#camera-model): record which exterior band contains the image, repeatedly splitting the current band into a left fraction $u$ and a right fraction $1-u$. At **$r=1/2$, $y=19/40=0.475$**, with any longitude, the first three letters identify the camera:

| Camera | Address |
| --- | --- |
| Original cut | `LRR` |
| Folded cut | `RLL` |
| Radial projection | `RLR` |

**Why this point works.** At this radius, any $y$ strictly between $u+(1-u)u^2\approx0.472136$ and $c_{\rm original}(1/8)\approx0.478353$ gives the same three words. The lower endpoint is where the radial address changes from `RLL` to `RLR`; the upper endpoint is where the original first letter changes to `R`. The folded camera has already gone right, and its next two left cuts reach at least $c_{\rm folded}(1/8)+(1-c_{\rm folded}(1/8))u^2>0.49$. For the original camera, no cut occupies more than $M=u+4(v-u)$ of its parent latitude interval. Its `LRR` band therefore starts no later than $c_{\rm original}(1/8)[1-(1-M)^2]<0.40$. The probe tolerates an error of $\pm0.002$ in $y$ at fixed radius; it is not a unique point.

**Why two letters cannot suffice at one point.** Every left cut occupies a fraction between $u$ and $M$ of its current latitude interval. If the three first letters agree, only the second letter remains to distinguish three cameras. If the first letters differ, $u\le y<M$. A camera that went left must go right next: its `LL` band ends at or below $M^2<u$. A camera that went right must go left next: its `RR` band starts at or above $u+(1-u)u>M$. Only `LR` and `RL` are possible. Three successive letters are thus necessary and sufficient **if the probe must stay put**.

If the probe can move, two one-letter readings suffice. Keep $r=1/2$ and read first at $y=2/5$, then at $y=7/16$. The original says left both times, the folded says left then right, and radial projection says right both times. Both protocols identify a specified instrument; neither measures the radius of an unknown subject.

<a id="pixels"></a>
<a id="camera-pixel-control"></a>
### What a finite camera pixel can say

An image file stores pixels, not the word that produced them. A bin can mix several address intervals or cut through one and reveal finer choices. In an ideal equal-area cylindrical sensor divide the exterior latitude into $N$ equal bins. Longitude provides no extra radial information in this rotationally symmetric experiment. For each bin compute the joint probability that the image falls in that bin and the bulk point is in the inner half of the volume. The observer picks the more probable half conditional on the bin.

With 16 bins the first exterior cut $u\approx0.382$ lies inside $[6/16,7/16)$. The landing latitudes $0.38$ and $0.39$ therefore give the same pixel and different first letters. Both are possible at any fixed interior radius: varying the input latitude covers the corresponding exterior interval in each branch. This pixel ambiguity concerns individual points; [equal image histograms](../cameras/prior-art.md) are a separate failure to identify the camera. The [anchored zoom replay](../../../examples/anchored_zoom.rs) shows the same distinction for an affine map: the inverse recovers the exact coordinate, not the point that produced a rounded pixel.

For reproducibility, write $J_0(t,y)=P(R^3\le t,\ Y_\text{image}\le y)$. Follow the exterior address of bin edge $y$. On a right turn add the entire probability $P(\text{prefix})\,v\,F_{\text{prefix L}}(t^{1/3})$ of the passed left sibling below the radial threshold. On a left turn pass no sibling. Keep processing the residual latitude and the conditional threshold. After $N_b$ turns the omitted probability is bounded by $\max(v,1-v)^{N_b}$. Subtract adjacent edge probabilities to obtain bin masses. This sums a transport law rather than fitting a visual trend. The calculation uses 80 turns per edge, leaving a theoretical tail under $10^{-18}$ before floating-point rounding.

| Equal-area latitude bins | Original address camera, best error for inner/outer | Information about that yes/no event | Folded control, best error |
| ---: | ---: | ---: | ---: |
| 16 | 44.980% | 0.01124 bits | 50% |
| 256 | 43.558% | 0.01848 bits | 50% |
| 1,024 | 42.750% | 0.02367 bits | 50% |
| 16,384 | 41.361% | 0.03397 bits | 50% |

The screen can resolve where the image landed long before it can reliably distinguish the inner half from the outer half. At 1,024 bins the equal-share informative control gives 43.949% error despite its perfectly uniform marginal picture. The radial camera gives 50% at every resolution. [Why the histogram alone cannot distinguish the models](../cameras/prior-art.md)

#### Spend the same bits on a pixel, a prefix, or a shifted pixel

For one volume-uniform point, predict which half by volume contains it.
Charge one bit to identify the camera from the two agreed models, plus four
bits for the reading. Both ends know the two laws and derive $u,v$ from their
defining equations; this budget does not send a fitted profile or a calibration
table. That would cost extra. No longitude, sensor noise or shared random
seed enters this trial.

| Four reading bits | Original: best error | Folded: best error |
| --- | ---: | ---: |
| One of 16 equal latitude bins | 44.980% | 50% |
| First four address choices | 44.985% | 50% |
| Fair shift bit and one of eight latitude bins | 46.143% | 50% |

The last encoder draws a fresh independent fair bit, shifts the eight
equal bins by zero or half a bin (wrap at 1), and sends both the shift and
the index. The receiver minimizes error for each announced shift and
averages the two errors. Hiding the shift instead mixes the joint masses
before the decision and raises error to 46.589% on the original. This
tests one randomized encoder, not all random encoders. The pixel and the
prefix use different readouts of the same ideal camera: a pixel sensor
is not given the exact branch choices. The small numerical difference
does not justify changing a physical recorder.

For each report, sum the smaller of its inner and outer joint masses.
A whole address subtree contributes its bulk mass times its updated
median threshold; for a pixel, split only subtrees crossing its edges.
The folded median is fixed at $1/2$, so no longitude-free processing
of that image, randomized or not, resolves the half.

**Different input:** if radius itself is measured, 16 equal radial bins
give 3.638% error. The only mixed bin is $[12/16,13/16)$, and its smaller
mass is $(13/16)^3-1/2$. A comparator placed exactly at $2^{-1/3}$ needs
just one bit and makes no errors in this noiseless model. Neither can be
implemented by quantizing the latitude reading alone.

Replay with `cargo test --locked --offline --test research_witnesses finite_camera_bit_budget`.

<a id="try-one-point-at-four-depths"></a>
### What can the decoder recover from two example points?

Both cameras preserve longitude (here $35^\circ$). The radial camera reports latitude $\arcsin(1-2y)$. For the original cut, the [encoder](#controls) uses 24 choices to bound each landing. Both ends of each exterior band round to the latitude shown:

| Input radius $r$ | Area latitude $y$ | Radial | Address |
| ---: | ---: | ---: | ---: |
| 0.70 | 0.400 | 11.54° N | 20.03° N |
| 0.64 | 0.405 | 10.95° N | 21.40° N |

**No choices.** Under the uniform-volume prior, $P(R\le r)=r^3$. The median is **0.7937** and the central 90% interval is **[0.3684, 0.9830]**. The radial camera leaves both unchanged.

**One choice, first point.** At $x=0.7^3=0.343$, the cut is $c(x)=u+4(v-u)(1-\sqrt[3]{x})\approx0.4397984486$. Since $0.4<c(x)$, the letter is `L`. The child coordinates are $x'=T_L(x)\approx0.3775857461$ and $y'=y/c(x)\approx0.9095075285$. Keep both with `L` and the step reverses: solve the strictly increasing $T_L(x)=x'$ and return $(\sqrt[3]{x},y'c(x))=(0.7,0.4)$ up to rounding. Keep `L` alone and the answer is a distribution, $P(R\le r\mid L)=T_L(r^3)$.

**Twelve choices, second point.** Give the decoder `LRRRLRRLRRRR` and the known model. Its median radius is **0.8525** and the central 90% interval is **[0.4870, 0.9883]**. The input radius 0.64 is for comparison only. The interval contains 90% of the conditional mass, not necessarily any particular chosen radius.

```sh
cargo test --locked --offline --test research_witnesses two_picked_points -- --nocapture
```

**Precision.** This check uses binary64; all 24 comparisons for each point clear their cuts by more than 0.001 in the current latitude coordinate. It checks the computed landing, not pixel rendering or longer words.

For a longer prefix, take $r,y$ as exact millionths and enclose each quantity between multiples of $2^{-2048}$, rounding outwards. Bracket $u,v$ in $(0,1)$ by the signs of $u^2-3u+1$ and $(1-v)^3-v^2$; bound cube roots by cubing the proposed endpoints. Emit `L` only if the upper bound on $y$ is below the lower bound on $c(x)$, `R` only if the lower bound on $y$ reaches or exceeds the upper bound on $c(x)$. Otherwise stop. Propagate both coordinates with the [child updates](#controls), using monotonicity of $T_L,T_R$ to bound each updated percentile at the endpoints. This certifies branches for the chosen input. It adds no physical precision and gives the decoder no extra coordinates.

<a id="inference"></a>
## Recovery, precision and prior mathematical work

Each of the first four parts is worked out once, at the page linked; the line beside it is the result.

- [A split that survives its own recursion](../recursive/conditioning.md#a-split-that-survives-its-own-recursion). Replaying the curved cut inside each parent's own radial law makes every word of length $n$ with $k$ left choices receive bulk $v^k(1-v)^{n-k}$ and exterior $u^k(1-u)^{n-k}$ exactly. The words $LR$ and $RL$ have equal totals but different radial laws, so order is detectable.
- [What shrinks](../recursive/conditioning.md#what-shrinks). At depth $n$ the widest band in equal-area latitude has width $(1-u)^n$. Every physical band still spans at least one radius; each limiting sheet has Hausdorff dimension at most two.
- [Recovering radius from the order of the choices](../recursive/conditioning.md#recovering-radius-from-the-order-of-the-choices). For a point uniform by volume, an infinite address recovers radius almost surely. To choose the more likely half by volume, [order matters at seven choices but not at eight](../recursive/conditioning.md#when-can-a-decoder-discard-the-order).
- [Exactly how much radius information is in a prefix?](../cameras/prior-art.md#exactly-how-much-radius-information-is-in-a-prefix) For a point sampled uniformly by volume, $I(R;B^n)=nJ$. The mean gain per choice is $J\approx0.002833955492$ nats (0.004088533534 bits). The error bound below uses nats.

### A physical error floor for the address camera

If radius is the only quantity a host needs, what should it store? Here we can give a numerical answer that applies to **every decoder**, including a future one. Let $\widehat R$ estimate a radius from $n$ address choices and let $\epsilon=\sqrt{E[(R-\widehat R)^2]}$ under the uniform-volume prior. The radius has differential entropy $h_R=2/3-\ln 3$ in unit-radius coordinates. Indeed $p_R(r)=3r^2$ and $E[\ln R]=-1/3$. Conditional translation leaves entropy invariant, and a Gaussian maximizes entropy at fixed variance, giving
$$
h_R-nJ=h(R\mid B^n)=h(R-\widehat R\mid B^n)
\le h(R-\widehat R)\le \tfrac12\ln(2\pi e\,\epsilon^2).
$$
Thus $\epsilon\ge e^{2/3}e^{-nJ}/(3\sqrt{2\pi e})$. This is the Shannon lower bound applied to this physical radius and this particular encoder. For the original cut an RMS error of 0.01 requires **at least 972 choices**. At depth 1,024 the bound is **0.0086270**. In comparison, someone who can measure radius directly can store the index of one of 64 equal radial bins in **six bits**. Reporting the midpoint gives a worst-case error of $1/128=0.0078125$, already better than the address lower bound on average RMS error. The direct sensor has access to radius, while the constrained camera observes branch choices and simultaneously encodes angular information. The distinction decides when this extension pays for itself. [Polyanskiy and Wu, information theory lecture notes](https://ocw.mit.edu/courses/6-441-information-theory-spring-2016/pages/lecture-notes/)

The folded control admits an even sharper answer. Given its infinite word the two possible radii have equal posterior weight. The squared-error optimal estimate is their midpoint. Averaging their conditional variance over a uniform percentile $x$ yields
$$
\operatorname{MMSE}_{\mathrm{folded},\infty}
=\tfrac14\!\int_0^1\big[x^{1/3}-(1-x)^{1/3}\big]^2\,dx
=\tfrac12\big[3/5-\mathrm B(4/3,4/3)\big].
$$
Here $\mathrm B$ is Euler's beta integral. The best RMS error is **0.1870941** in the folded image, compared with **0.1936492** using the ordinary radial image and its prior alone. The original ideal address recovers the radius almost surely, so its optimal RMS error tends to zero by bounded convergence. The folded address also carries a positive amount of radius information per choice forever. It learns a continuous function of the radius ever more precisely while leaving one fair bit unresolved. That one bit accounts for nearly the entire physical error of the uninformed estimator. The same Beta function that composes radial blocks here evaluates precisely how costly a lost distinction is.

### What radius estimate can four choices actually deliver?

Suppose the **original cut is known**, the subject is uniform by volume in the unit ball, and the decoder gets the branch word, not a pixel or the true radius. For squared error it should report the conditional mean physical radius $m_w=E[R\mid w]$. The prior has mean $3/4$ and variance $3/80$. With one choice, the left branch weights the prior by $u+4\delta(1-r)$, so $E[R\,1_L]=3v/4-3\delta/20$. Put $b=3\delta/20$. Report $3/4-b/v$ on left and $3/4+b/(1-v)$ on right (about 0.73319 and 0.76269). The reduction in mean square error is the variance of those two reports: $b^2/[v(1-v)]$.

| Retained choices | RMS radius error of the conditional mean | Entropy lower bound for any decoder |
| ---: | ---: | ---: |
| 0 (prior only) | 0.193649 | 0.157098 |
| 1 | 0.193098 | 0.156654 |
| 4 (all 16 words, weighted by their probabilities) | 0.19145–0.19146 | 0.155327 |

These are ensemble errors in units of ball radius. Four choices improve on the prior, but the entropy bound is not an achieved error. Likewise **972 is a necessary depth, not a demonstrated depth for RMS 0.01**.

To reproduce the four-choice row, integrate $m_w=\int_0^1[1-F_w(r)]\,dr$. For each word apply its left/right updates to the prior CDF $r^3$. The trapezoid estimate on $K$ equal intervals misses $m_w$ by at most $h=1/(2K)$: the monotone left and right endpoint sums bracket the integral and differ by $1/K$. If $S$ is the probability-weighted mean of the squared estimated deviations from $3/4$, the error in the explained variance is at most $2h\sqrt S+h^2$ by Cauchy–Schwarz. Subtract the explained variance from $3/80$ to obtain the optimal mean square error. Reporting the numerical means themselves costs at most another $h^2$ in mean square error. These quadrature bounds do not include floating-point roundoff.

`cargo test --locked --offline --test research_witnesses four_letters_bound_the_conditional_mean_radius_error` evaluates [all 16 words](../../../tests/research_witnesses.rs#L42) on 16,384 intervals and checks both ends of the displayed RMS interval.

<a id="optimal"></a>
## Which interior law is canonical for a stated purpose?

- [Least possible change per unit radius](../cameras/optimal-profile.md#least-possible-change-per-unit-radius). The sharp envelope bound gives a unique least-steep coverage profile. For the golden exterior and plastic bulk shares in three dimensions it is the original curved cut, with slope $L_*=0.1927747910$, so **that cut was already the unique gentlest one**. Clipping first becomes necessary in dimension 12.
- [Maximum information under monotone coverage](../cameras/optimal-profile.md#maximum-information-under-monotone-coverage). A central core of full coverage switching at radius $0.4272275952$ reaches $0.1012757280$ bits per choice, 24.77 times the gentlest cut's rate. No positive lower bound exists from the two shares alone.
- [Exact information at a fixed slope budget](../cameras/optimal-profile.md#exact-information-at-a-fixed-slope-budget). For each slope budget the attainable rates form an interval: the most informative profile puts its ramp at the center, the least informative against the boundary.
