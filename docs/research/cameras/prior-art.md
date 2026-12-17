# What the two pictures establish

Both cameras take a point chosen uniformly by volume in the unit ball and retain longitude. The ordinary camera keeps its original latitude. The address camera reads the sequence of cuts containing the point, then locates the exterior latitude with that same sequence. The ball supplies a geometric realization of an existing feedback-coding principle. This distinction matters for a public account of where the result comes from.

## How an exterior coordinate can encode radius

Write $R$ for the radius, $Y=(1-\cos\theta)/2$ for equal-area latitude, and $B^n$ for the first $n$ branch choices. In the uniform ball, $R^3$ and $Y$ are independent and uniform on $[0,1]$. Let $u=\phi^{-2}$ be the small child's exterior fraction and $v=\rho^{-3}$ its volume fraction. After observing a prefix, put $x=F_{B^n}(r)$, the posterior fraction of radii below $r$. The probability of a left choice given the true radius and the prefix is

$$c(x)=u+4(v-u)(1-x^{1/3}).$$

This works because latitude, normalized within the current band at fixed radius, is again uniform. The posterior quantile of the true radius is also uniform given the prefix. The resulting binary-output channel has conditional success probability $c(x)$ and unconditional success probability $v=\int_0^1 c(x)\,dx$. The next posterior CDF is obtained by composing the current one with $T_L(x)=G(x)/v$ or $T_R(x)=(x-G(x))/(1-v)$, where $G(x)=\int_0^x c(z)\,dz$.

This is the **posterior matching** recursion for a uniform-input channel. [Shayevitz and Feder, §III, Theorems III.1–2](https://arxiv.org/pdf/0909.4828), use the message’s posterior quantile after noiseless feedback, then the inverse input CDF to give the next input the prescribed law. The inverse CDF is the identity for a uniform input. Their memoryless channel has fresh conditional outputs; the ball instead realizes those outputs by restricting one independent latitude to successively smaller intervals. Conditional CDF coordinates also have classical precedent in [Rosenblatt, 1952](https://doi.org/10.1214/aoms/1177729394).

For the chosen profile, $G(x)-vx=3(v-u)x(1-x^{1/3})$ is strictly positive in the interior. For each fixed radial threshold the posterior CDF is a bounded martingale. Its two possible jumps have magnitudes bounded away from zero on every compact subinterval of $(0,1)$. A convergent trajectory must therefore approach an endpoint. Conditional expectation then identifies its limit with the actual threshold indicator, almost surely. Applying this to all rational thresholds recovers $R$. One can describe this behavior as polarization of a posterior probability. Arıkan's channel polarization uses a different recursive coding construction with synthesized channels. [Ball-specific proof](../recursive/conditioning.md) · [Arıkan, 2009](https://arxiv.org/abs/0807.3917)

**The ideal address picture has an almost-sure measurable inverse on the sampled ball.** Its exterior latitude identifies the infinite address except at countably many interval endpoints, all of zero mass. That address determines $R$ almost surely. At that radius the physical latitude belongs to a nested sequence of intervals of width at most $(1-u)^n$; their common point recovers $Y$. Longitude is present in the picture. The polar axis, the center, and the almost-sure exceptions have zero volume. Indeed an entire polar ray can have one address. The inverse statement applies to the specified probability measure, at unbounded precision. It supplies no finite-pixel or uniform pointwise inversion guarantee.

A complementary fact is that the address camera's image measure is exact-dimensional with dimension $1.992952893$. Latitude is a two-map self-similar measure with weights $(v,1-v)$ and interval lengths $(u,1-u)$. The intervals share one endpoint but have disjoint interiors, satisfying the open set condition. Longitude supplies another dimension off the null polar set. Address preservation between fractal systems and entropy divided by log contraction are established constructions. The source-side recursion here has physical sheets of nonvanishing diameter, so treating the *entire ball* as a shrinking point-coded IFS would misapply that literature. Measurable inversion and metric dimension loss are compatible. [Barnsley on fractal transformations](https://arxiv.org/abs/math/0703398) · [Feng and Hu on dimension](https://arxiv.org/abs/1002.2036)

## Exactly how much radius information is in a prefix?

Use natural logarithms. Set $h(p)=-p\ln p-(1-p)\ln(1-p)$. For every prefix the next choice has marginal entropy $h(v)$ nats. Once the true radius is given as well, its conditional entropy, averaged over that prefix's radius law, is $\int_0^1h(c(x))\,dx$. The difference is independent of the prefix. The mutual-information chain rule therefore gives the exact finite-depth identity

$$I(R;B^n)=nJ,\qquad J=h(v)-\int_0^1 h(c(x))\,dx.$$

Here $J=0.002833955492$ nats, or **0.004088533534 bits per choice**, for a uniform bulk point. At depth 12 this is 0.04906 bits about the *entire radius*. The earlier 0.03104 bits at depth 12 refer to the yes/no event that the radius is below its volume median. Each realization can give a different credible interval, and adding one choice can widen the interval for a particular word. The formula gives an ensemble mean. It constrains neither the error at every picked point nor the information in a quantized image.

The complete word has entropy $nh(v)$. Its deterministic dependence on $(R,Y)$ gives a useful accounting identity. First credit the stand-alone radius information $nJ$. The information from latitude conditional on known radius is then $n\int h(c(x))dx$. These quantities sum to the word entropy, and the order of attribution is part of the statement.

The information budget also has a geometric proof. Use the parent's volume percentile $x$ and its normalized equal-area latitude $y$, which together fill a unit square uniformly. In the left branch the residual coordinates become $(T_L(x),y/c(x))$. In the right branch they become $(T_R(x),(y-c(x))/(1-c(x)))$. Each branch maps onto the entire square. For the smooth interior profiles here, the Jacobian is triangular, with determinant exactly $1/v$ on the first branch and $1/(1-v)$ on the second. The radial derivative on the first branch is $c(x)/v$, and on the second it is $(1-c(x))/(1-v)$. Averaging its natural logarithm gives $J$. Averaging the log latitude derivative gives $h(v)-J$. The two contributions add to the mean log area expansion $h(v)$. This derivative is taken within the realized branch, away from its cut. Individual radial derivatives can be less than one even when their mean logarithm is positive.

Natural logs give nats. Dividing nats by $\ln2$ gives bits, which is how the implementations obtain them. The projected-dimension formula uses a ratio of logarithmic quantities and is independent of the common base. Previous dyadic entropy fits and tables explicitly reported in bits use base two. Counting modes or taking the integer form of the peak statistic needs no logarithm.

## Two identical address histograms can hide different physics

Keep the same golden exterior and plastic bulk fractions. Change only the inside-shell profile, expressed in the parent's quantile, to

$$\widetilde c(x)=v+(u-v)(6x^2-6x+1).$$

This stays between zero and one and has $\widetilde c(1)=u$ and integral $v$. The same recursive construction conserves both shares at every depth. Its binary word law, distribution of exterior pixels under the address camera, and projected-measure dimension are identical to those of the original model for a uniform bulk sample. The joint distribution of the two pictures can differ.

The integral of $6x^2-6x+1$ vanishes over $[0,1/2]$. Thus both posterior updates fix $1/2$ exactly. The prior probability that $R\le 2^{-1/3}$ remains one half after *every* address, including the infinite address. This scalar control exhibits the fixed-point obstruction in the posterior-matching literature inside a ball with the same two conserved quantities. An experiment intended to infer how a camera works must preserve ground truth or pair its images. A histogram of address pixels cannot distinguish these models. [Shayevitz and Feder, §VII-A](https://arxiv.org/pdf/0909.4828)

Their Lemma VII.1 applies to the baseline recursion when an interior point
is fixed for almost every output. It rules out positive rate for that
scheme's interval decoder, not all schemes and not all information about
the input. The same distinction matters here: test the median label with
paired ground truth, not a comparison of unpaired pictures or a channel
capacity calculation. Theorem V.1 is an asymptotic rate result for its
specified input/channel classes and decoders. It supplies no guarantee
of recovery from a finite address or a pixel bin.

## The maxima and the boundary in the path counts

Every count from zero to $n$ is possible under either weighting. For $m=\phi$ or $\rho$ the chance of the smaller-child turn is $p_m=1/(1+m)$. Relative to equal counting of words, each additional small turn costs a factor $1/m$. In the large-depth limit, for $k/n\to t$, the normalized log probability of count class $k$ is

$$\lim_{n\to\infty}n^{-1}\ln P_{m,n}(k)
=h(t)-t\ln m-\ln(1+1/m)=-D_{\rm KL}(t\Vert p_m).$$

The function has a unique maximum at $t=p_m$. This gives a precise meaning to **two different maxima**. The exterior's most probable fraction tends to 38.1966%, and the bulk's to 43.0160%. For equal priors, the likelihood decision between the two sampling laws changes at

$$t_*=
\frac{\ln[(1-u)/(1-v)]}{\ln[v(1-u)/(u(1-v))]}=0.405911754342\ldots.$$

A greater small-child frequency favors bulk, and a lower one favors exterior. This is a boundary for inference on where the sample came from. The counts alone discard order, which carries radius information. Both likelihood-rate functions at the crossing equal $-0.001205376624\ldots$ nats per choice. [Chernoff on likelihood testing and exponents](https://www.jstor.org/stable/2236576)

Let $H_n$ be the peak probability of the path-count histogram and $\sigma_n$ its standard deviation. [Stirling's formula](../recursive/spectral.md#a-limit-computed-without-angles) gives $1/(\sigma_n H_n)^2\to 2\pi$ for every fixed $0<p_m<1$. This statistic does not distinguish golden or plastic from other fixed biases.

