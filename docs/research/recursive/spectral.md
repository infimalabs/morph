# Counting the leaves recovers a full turn

Take the larger golden surface share and the larger plastic volume share into the same child at every cut. Their two smaller shares go into its sibling. A point chosen by exterior area, a point chosen by volume, and a leaf chosen by count each see a different histogram of smaller-child choices. If its peak probability is $H_n$ and its standard deviation is $\sigma_n$, then $1/(\sigma_n H_n)^2$ tends to a full turn, $2\pi$, as depth grows. Any fixed bias strictly between zero and one gives the same limit.

## What the two measurements remember

Write $φ=(1+√5)/2$ and let $ρ>1$ solve $ρ^3=ρ+1$. Label the larger child 0 and the smaller child 1. The fractions of original exterior area in the two children are $A_0=φ^{-1}$ and $A_1=φ^{-2}$. The volume fractions are $V_0=ρ^{-2}$ and $V_1=ρ^{-3}$. Both pairs sum to one. Internal cut faces have their own area and would require separate accounting.

If an address of length $n$ takes the smaller child $k$ times, direct multiplication gives

$$A=φ^{-(n+k)},\qquad V=ρ^{-(2n+k)}.$$

Each level conserves both totals. The two measurements also recover two integers. Put $u=-\log A/\log φ$ and $v=-\log V/\log ρ$. Then $n=v-u$ and $k=2u-v$. For example, $A=φ^{-3}$ and $V=ρ^{-5}$ identify depth two and exactly one smaller-child choice. Both 01 and 10 fit. With one measurement and the depth in hand, the other is determined by $V=ρ^{-n} A^{\log ρ/\log φ}$. Pairing the small surface share with the large volume share would change these identities.

### What survives when two branches reach the same scale?

**Equal volume need not mean the same place, the same number of cuts or the same action on a payload.** Call the larger branch $L$ (digit 0, cost 2) and the smaller $S$ (digit 1, cost 3). The first tie is $LS,SL$ at cost five: both measurements above agree. The first tie across depths is $LLL,SS$ at cost six: both volumes are $\rho^{-6}$ but the exterior shares are $\phi^{-3}$ and $\phi^{-4}$. Reading only cost $t$ leaves exactly the [number of ordered messages](renewal.md#which-clock-does-a-recursion-use) finishing at $t$. With both measurements, only their order remains unknown.

**Place.** In the [ordered interval chart](heartbeat.md#what-the-golden-surfaces-actually-do), put the larger child first at every split. Given $t$, one position in the original chart identifies the word: descend until the cost is spent. A position measured only within the final child cannot do this. If every word marks the same interior fraction of its own interval, the sharp minimum separation of marks is

$$
\begin{cases}
1-\rho^{-6} & t=6,\\
\rho^{-t} & t=5\text{ or }t\ge7.
\end{cases}
$$

Indeed equal-cost words cannot extend one another. Their intervals are disjoint with width $\rho^{-t}$. The only two at six occupy opposite ends. At five the two intervals touch at the first cut; prefix both words by any word of cost $t-5$ to repeat that contact. Every integer at least two is a sum of twos and threes. Thus a worst-case absolute error must be **strictly below half** the separation for guaranteed decoding: at equality the midpoint ties. This concerns an agreed mark, not an arbitrary unknown offset.

**Action.** Let $L,S$ also denote the two independently supplied updates on a common state space. A receiver may replace every route by its cost exactly when these two comparisons pass **as maps**:

$$LS=SL,\qquad L^3=S^2.$$

They are necessary by the two ties. They suffice: sort the letters, then replace triples of $L$ by pairs of $S$ until fewer than three $L$ remain. Cost modulo three now fixes the number of $L$, hence the whole reduced word. For reversible updates there is even a unique single tick $U=SL^{-1}$ with $L=U^2,S=U^3$. This is about the state after arrival, not observations during the route.

### Can the product agree while its inputs remember the route?

**Yes, by at most one bit for octonions.** Let each update be a [triple of invertible real linear norm isometries](../../math/representations.md#which-hand-carries-the-volume) with $(Ax)(By)=C(xy)$ on ordinary or split octonions. Suppose both cost comparisons pass on the output maps $C$. The full input maps then agree on $LS,SL$ automatically. On $LLL,SS$ they either agree or **both change sign**. Compare one nonzero signed input after the two routes to decide which. Even testing every product cannot see that simultaneous reversal.

To see the limit, compose triples port by port. A triple fixing every output has $(Ax)(By)=xy$. Set $a=A1$. Substituting the unit on each side and using the norm-one inverse gives $Ax=xa$, $By=\bar a y$. Put $y=az$ to get $(xa)z=x(az)$ for all $x,z$. This forces $a$ real: in [quaternion doubling](../../math/representations.md#what-does-the-plastic-root-volume-split) write $a=p+qw$. Quaternion $x,z$ require $q(x\bar z-\bar z x)=0$, so $q=0$; taking $z=w$ then requires $xp=px$ for every quaternion $x$. Thus the only possibilities are identity and $D=(-I,-I,I)$.

Now form $U=SL^{-1}$ on **all three** ports. Its output powers two and three match the outputs of $L,S$, respectively. So $L=D^e U^2$ for a bit $e$, and $S=UL=D^e U^3$ since the sign commutes with every linear step. A word of depth $n$ and cost $t$ acts by $D^{en}U^t$. At fixed cost the only possible extra information is therefore the parity of the number of cuts. The exterior share recovers it. Both parities occur at six and every cost from eight on (prefix the six-cost tie), but not at seven.

For a sharp example take $L$ idle and $S(x,y,xy)=(hx,yh,(h(xy))h)$ with $h^2=-1$ of norm one. The [Moufang identity](../../math/recurrences/steps.md#can-seven-volume-readings-recover-the-marked-plane) gives the required product; $S^2=D$. In contrast, on quaternions every unit $g$ works in $(xg,\bar g y,xy)$. Use $g=(1+i+j-k)/2$ for $L$ and $i$ for $S$: the cube and square both give $-1$, yet swapping the order changes the first input even up to sign. The product stays fixed.

Replay `cargo test --locked --offline --example clock_packet plastic_ancestry` for the positions and cut counts, and `cargo test --locked --offline --features experimental --example atlas plastic_ancestry` for the three ports.

## A limit computed without angles

Group the $2^n$ leaves by $k$. Group $k$ contains $\binom{n}{k}$ leaves. Weighting each leaf by its count, its surface or its volume gives three probability laws for $K$, the number of smaller choices. All are binomial,

$$P(K=k)=\binom{n}{k}p^k(1-p)^{n-k},\qquad p\in\{1/2,φ^{-2},ρ^{-3}\}.$$

The first weighting counts leaves equally. The other two sum their shares. For each histogram, measure its peak fraction $H_n=\max_k P(K=k)$ and its variance $σ_n^2=np(1-p)$. The binomial mode is within one integer of $np$. Stirling's formula applied to its exact binomial mass gives $H_n\sqrt{np(1-p)}\to 1/\sqrt{2π}$. Consequently the dimensionless statistic **$1/(σ_n^2 H_n^2)$ tends to $2π$** for every fixed $0<p<1$, as [ordinary weights confirm](../identities/ball.md#π-enters-once-per-turned-plane-and-cancels-from-shares-of-one-flat-ball). For $p=0$ or $1$ the statistic is undefined, and a $p$ that varies with depth changes the assumptions; golden and plastic select only the sampling tilts and their peaks. This is the local Gaussian approximation, which controls the probability of one integer outcome. A central limit statement about cumulative probability alone would be insufficient. [De Moivre's original account](https://www.york.ac.uk/depts/maths/histstat/demoivre.htm) · [Stirling's formula](https://dlmf.nist.gov/5.11.E3)

| Depth | Equal leaf count | Exterior-area weighting | Volume weighting |
| ---: | ---: | ---: | ---: |
| 16 | 6.482504 | 6.475167 | 6.535399 |
| 256 | 6.295469 | 6.306630 | 6.295566 |
| 4,096 | 6.283952 | 6.285040 | 6.284057 |

For equal counts at even depth this can be calculated entirely with integers before the final division. The expression is $4\cdot4^n/[n\binom{n}{n/2}^2]$. The weighted computation uses only ratios of adjacent histogram bins and normalization. A round boundary, a rotation angle and a preassigned fractal dimension play no role. The same limit occurs for any fixed $0<p<1$ in a homogeneous binary split. Golden and plastic determine where the two weighted peaks sit, about $0.382n$ and $0.430n$ turns down the smaller branch. On an infinite address, the strong law gives $K/n\to p$ almost surely under its respective weighting. The two different limits describe disjoint sets of typical addresses. Thus area and volume give mutually singular measures on the address space even though every finite piece carries positive shares of both.

## What determines a dimension

On infinite addresses choose two child diameter ratios $c_0,c_1$ in $(0,1)$. The distance between distinct addresses is the product of the ratios along their longest common prefix. Identical addresses have distance zero and the empty product is one. Every prefix cylinder has that product as its diameter. The resulting Hausdorff dimension $D$ is the positive root of $c_0^D+c_1^D=1$.

This dimension has a short direct proof. Assign each child mass $c_i^D$ times its parent's mass. Every cylinder has mass exactly equal to its diameter to the power $D$. A closed ball of radius $0<ε<1$ is the first cylinder along its center's address whose diameter is at most $ε$. Its diameter is larger than $ε\min_i c_i$, so its mass lies between $(ε\min_i c_i)^D$ and $ε^D$. This gives the lower dimension bound by covering mass one with small balls. Taking all cylinders at depth $n$ gives covers with total $D$-cost one and maximal diameter tending to zero, giving the upper bound. This construction takes place on the address space. A Euclidean realization has its own distances, intersections and possible overlaps. [Hutchinson, *Fractals and Self-Similarity*, §5](https://maths-people.anu.edu.au/~john/Assets/Research%20Papers/fractals_self-similarity.pdf)

Reading area as a squared length gives child diameters $\sqrt{A_i}$ and dimension 2. Reading volume as a cubed length gives diameters $\sqrt[3]{V_i}$ and dimension 3. No common pair of contractions has both properties because $c_0^3+c_1^3<c_0^2+c_1^2$ for $0<c_i<1$. On the same tree one can interpolate with $c_i(λ)=A_i^{λ/2}V_i^{(1-λ)/3}$. As the boundary weight $λ$ increases from 0 to 1, both child diameter ratios strictly decrease and the dimension decreases continuously from 3 to 2. Equal weights give **2.395888554**. The user of the model has to supply a distance measurement to select any one value.

## The phase of a scale measurement

Sum the complex powers of cylinder diameters over all finite words, including the empty word. Grouping by depth gives a geometric series for $\operatorname{Re}s>D$ and its continuation

$$Z(s)=\frac{1}{1-c_0^s-c_1^s}.$$

This function counts cylinders. Its poles describe recurrence in logarithmic scale. A drum or Laplacian spectrum would require an operator and boundary conditions. The same denominator occurs in the geometric zeta functions of separated self-similar fractal strings. [Lapidus and van Frankenhuijsen, theorems 3.1–3.2](https://www.esi.ac.at/preprints/esi673.pdf)

A smooth change of coordinates on a fixed string can change residues but cannot move a pole continuously. A [material strip in a shear](material-poles.md) measures a different distance: two poles exchange places while the leading layer law stays the same. To tell that exchange from a returning unordered pair, keep a [bound phase record](pole-exchange.md); tube readings and paired phase readings need not distinguish the same histories.

At $s=D+it$ the two terms in the denominator's sum have positive magnitudes adding to one. Their sum equals one precisely when both phases return to zero. Thus $t\log c_j$ must be an integer multiple of $2π$ for each child. The following spacings use natural logs and angular frequency.

| Diameter convention | Dimension | Positive spacing along the line $\operatorname{Re}s=D$ |
| --- | ---: | --- |
| $c_i=\sqrt{A_i}$ | 2 | $4π/\log φ=26.1140104\ldots$ |
| $c_i=\sqrt[3]{V_i}$ | 3 | $6π/\log ρ=67.0326616\ldots$ |
| $c_i=A_i^{1/4} V_i^{1/6}$ | 2.395888554… | The only pole on this line is at $t=0$ |

For the mixed case the two log costs are $a+2b$ and $2a+3b$ with $a=\log φ/4$ and $b=\log ρ/6$. The coefficient matrix has determinant $-1$, so a common phase return forces $ta$ and $tb$ separately into $2π\mathbb Z$. The ratio $a/b$ is irrational. Otherwise positive integer powers of $φ$ and $ρ$ would agree in the intersection of their degree-two and degree-three number fields. This intersection has degree dividing both two and three, hence is rational. A positive power of $φ$ cannot be rational, since its conjugate $(-1/φ)^m$ has different absolute value. The proof concerns exact returns on the leading line. Nonlattice scaling functions can still exhibit near returns. [Lapidus, van Frankenhuijsen and Voskanian on quasiperiodicity](https://arxiv.org/abs/2009.03493)

Keeping the two log scales in separate coordinates preserves more information. In integer exponent coordinates the step vectors $(1,2)$ and $(2,3)$ generate all of $\mathbb Z^2$ as a group, even though forward walks visit only a cone of nonnegative combinations. An independent probe of each exponent is therefore periodic by $2π$ in each angular coordinate. This spectral appearance of a full turn follows from using complex phase. The binomial peak statistic above gives a separate way to recover the same constant using counts alone.

### Tuning an exact return

For any mixed weight $0<λ<1$, let $a=λ\ln φ/2$ and $b=(1-λ)\ln ρ/3$. Write the two log costs as $L_0=a+2b$ and $L_1=2a+3b$. The inverse has integer coefficients in $a=2L_1-3L_0$ and $b=2L_0-L_1$. A positive angular frequency $t$ returns both child phases precisely when $ta$ and $tb$ are integer multiples of $2π$. Such a frequency exists **if and only if** $a/b$ is rational.

For a positive reduced ratio $p/q$, solve $a/b=p/q$ to obtain

$$λ=\frac{2p\ln ρ}{3q\ln φ+2p\ln ρ},\qquad h=\frac{a}{p}=\frac{b}{q}.$$

The two costs are $(p+2q)h$ and $(2p+3q)h$. Their integer coefficients have greatest common divisor one by the inverse above. The group of log costs has primitive increment $h$, and the least angular return is

$$Ω=\frac{2π}{h}=p\frac{4π}{\ln φ}+q\frac{6π}{\ln ρ}.$$

The poles on the leading line occur at $D+i k Ω$ for integer $k$. In the coordinate $x=-\ln(\mathrm{diameter})$, the fundamental harmonic $e^{iΩx}$ has wavelength $h$. A wavelength advances by a multiplicative factor $e^{-h}$ in diameter. All positive rational ratios occur, so the resonant mixed weights are countable and dense. Any bounded frequency window reaches only finitely many. For example, $Ω<300$ permits $q=1,2,3,4$ with $p$ at most $8,6,3,1$ respectively. Keeping only coprime pairs leaves **14** distinct weights: $8+3+2+1$.

The lowest mixed frequency occurs at $p=q=1$. Its weight is $λ=0.2803536599$, and the two child costs are $3h$ and $5h$ with $h=0.0674547482$. The diameter multiplier per log wavelength is $0.9347700197$. At $Ω=93.14667207$ the child phases make three and five full turns. At $Ω/2$ they both point backwards and the zeta denominator is 2. An independent dimension check sets $z=e^{-hD}$ and solves $z^3+z^5=1$, giving $D=2.626813021$.

A near return from a rational approximation is not an exact period. Exact simultaneous return requires commensurable log costs, as in the construction above. The binomial limit applies to every fixed interior weight; it does not select a special ratio.

## Which harmonies does a sampled beam identify?

The [tone-prism replay](../../../examples/harmonic_read/tone_prism.rs) starts
with a different read: 1,024 uniformly spaced complex samples of a sum of
tones, not a diffraction pattern or a list of observed scale returns.
Each tone has frequency $(a+br)/128$ cycles per sample, where $r$ is a
declared ladder root. Scaling and the integer offset $a$ are part of the
instrument convention. This is a 14-atom dictionary, not a search of
all of $\mathbb Z[r]$ at a given coefficient height.

| Family | Law of $r$ | Degree of its labels | Atoms in the dictionary | With golden plus the rational pilot |
| --- | --- | ---: | --- | --- |
| Rational pilot | $x-1$ | 1 | $a=16,28$; $b=0$ | Retained |
| Golden | $x^2-x-1$ | 2 | $a=5,8$; $b=1$; also their second harmonics | Retained |
| Plastic | $x^3-x-1$ | 3 | $a=36,39$; $b=1$ | Residue |
| Supergolden | $x^3-x^2-1$ | 3 | $a=56,59$; $b=1$ | Residue |
| Supersilver | $x^3-2x^2-1$ | 3 | $a=72,75$; $b=1$ | Residue |
| Lehmer | $x^{10}+x^9-x^7-x^6-x^5-x^4-x^3+x+1$ | 10 | $a=95,99$; $b=1$ | Residue |

The quadratic and cubics have no rational root. For the degree-ten
irreducible law see [McMullen's Coxeter and Salem analysis](https://www.numdam.org/item/PMIHES_2002__95__151_0.pdf).
The affine labels with $b\ne0$ generate the same number field as $r$.
Thus degree ten describes the exact label's field, not ten independent
tones, ten independent sources, or a rank estimate from one observed line.

For each fixed atom, multiply by its conjugate carrier and average.
Select the largest unexplained correlation across the taps and jointly
refit the selected amplitudes, as in
[orthogonal matching pursuit](https://doi.org/10.1109/TIT.2007.909108).
The replay fixes a correlation threshold of 0.20 and a total tap-space
RMS noise budget $\epsilon=0.045$. The geometric-series correlation bound
and integer root intervals bound every off-diagonal Gram entry. If
$\lambda$ is the resulting Gershgorin lower bound, any two fits to the
same bank within noise $\epsilon$ have coefficient distance at most
$2\epsilon/\sqrt\lambda$. Certify a component above 0.20 only when its
fitted amplitude exceeds 0.20 by that margin. Unselected components can
still exist below threshold. If the residual fails the noise
budget, fitted lines are provisional; report unexplained sampled power
$\|\text{residue}\|^2/\|\text{beam}\|^2$, not a new clock.

Degree and relation checks happen *after* label admission. Enumerate
integer coefficients of absolute value at most two, and bound their
linear combination of the admitted frequencies using rational root
intervals. If an interval excludes every integer it cannot be a
relation modulo the sampling frequency. Exact cancellation identifies
$2f_{\rm golden}-f_{2\,\rm golden}=0$ and its negative. This is not
PSLQ applied to rounded estimates, nor a claim that the bounded list is
a basis of every possible relation. Like the
[finite-aperture read](../../proofs/frame/patterns.md#which-fourier-probes-distinguish-golden-and-plastic-point-sets),
it does not make structure unique outside the declared candidate set.

The replay uses 20 seeded beams (MT19937 integer seeds 0–19), with one randomly chosen atom per
family, its golden harmonic, independent random phases, amplitudes
between 0.45 and 0.90, and complex white noise rescaled to RMS 0.044775
(31.39–33.15 dB scalar SNR in the replay).
The reader gets neither the selected labels nor their count. It must
recover the exact folded-frequency label and source amplitudes within
0.05, and normalized squared-amplitude shares within 0.03. Only the
rational pilot and golden atoms survive the restricted dictionary on
these same beams. An extra outside tone at 0.86737 cycles/sample stays
unexplained, rather than becoming the nearest ladder label. On seed 0
the residual is 0.5516 RMS, or 6.8% of measured power. White noise,
centered logistic-map iterates at parameter 4, and a time-shuffled copy
of each beam produce no admitted atom at the same input RMS. These
controls are not a distribution-free false-positive bound.

For three taps the same seven lines drive three buses and an unknown
invertible mixing matrix. Frequency separates the lines before gain
calibration: each fitted tap vector is a scalar source amplitude times
the corresponding mixing column. Its norm gives the source amplitude
only when that column's norm is known. The fixture uses independent
unit-norm calibration and leaves the column directions unknown. This
uses the same distinction between a combined observation and source
recovery as a multi-channel recurrence read, but uses Fourier projections,
not that read's recurrence equations. Without gain information, doubling
a column and halving its source leaves every sample unchanged. Only the
tap amplitudes and label evidence are then observable, not source shares.

For the close-pair control use the same 1,024 samples and noise budget
with the compressed read $f=0.33+r/2^{18}$. Supergolden versus supersilver
and each irrational law versus its reciprocal all allow two distinct
one-tone hypotheses fitted to the same midpoint observation. The reader
abstains; it does not promote a taller peak to a unique answer. A separated
one-tone control admits one candidate. Integer translates of a frequency
are exactly indistinguishable on the sample grid, regardless of aperture.

```sh
cargo run --locked --offline --release --features experimental --example harmonic_read -- --tone-prism
```

This demonstrates a
finite dictionary readout with an explicit refusal boundary. It does not
show blind discovery of an unknown law, an arbitrary input separator,
or a physical effect of probing the beam.
