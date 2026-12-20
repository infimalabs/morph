# One heartbeat, two indistinguishable points, three ports

Both points send the same label through the first neighbor. Delivery leaves them indistinguishable. At the third ball, one view separates them by **phase** (angle); another uses only the **radial bin** (plastic ring label).

The two hand-picked points prove an ambiguity, not its frequency in a population. Distinguishing them without noise does not establish how well either detector works in the field.

[Walk the two points](#walk-the-two-points) · [Compare noisy readings at equal cost](#equal-budget-trial)

## Walk the two points

Freeze one of the two points $x_+=(3/5,0,2/5)$ and $x_-=(3/5,0,-2/5)$ in the same calibrated unit ball throughout a trial. Both have radius $\sqrt{13}/5$. A port is an ordered orthonormal pair $(a,b)$. Its signed disk reading is $(a\cdot x,b\cdot x)$. Port orientation sets its zero angle and handedness. In higher dimensions this port measures a two-plane and the “equator” is its great circle. A codimension-one equatorial hyperplane would be a different instrument.

For a squared disk radius $t$, the fraction of uniform three-ball volume inside that projected aperture is $V_3(t)=1-(1-t)^{3/2}$. The ordered plastic cut places cumulative boundaries at $\rho^{-3}$ and $\rho^{-3}+\rho^{-4}$, about $0.430160$ and $0.754878$, with $\rho^3=\rho+1$. The three cells are A, B and C in increasing order. The golden skin uses areas $(\phi^{-2},\phi^{-2},\phi^{-3})$ and carries the cell's *address*. Addresses A and B remain distinct even though their skin patches have equal area. [Measured cells and their interface](ring/ball.md)

| Where the observer looks | Signed disk for $x_+$ | Signed disk for $x_-$ | Observed phase | Bulk rank and radial bin |
| --- | --- | --- | --- | --- |
| First neighbor, $xy$ | $(0.6,0)$ | $(0.6,0)$ | $0$ for both | $0.488$, B for both |
| Third ball, $xz$ | $(0.6,0.4)$ | $(0.6,-0.4)$ | $+33.6901°$, $-33.6901°$ | $0.667446$, B for both |
| Third ball, axes $(e_x+e_z)/\sqrt2,e_y$ | $(1/\sqrt2,0)$ | $(1/(5\sqrt2),0)$ | $0$ for both | $0.646447$, B and $0.029849$, A |

1. **Present.** The first port maps either frozen point to radial bin B. That label crosses the sender's skin and the first neighbor's skin, reaching its core at stroke 3. The neighbor records B as 1 in its measurement trit.
2. **Look.** B returns to that neighbor's skin and crosses to the third skin and core, arriving at stroke 6. The arrival schedules a new measurement of the *same* source point. Delivery alone, even if acknowledged, gives the third observer the same B in both trials.
3. **Record.** At $xz$, the phase measurement records 1 for a positive second coordinate, 2 for a negative one and 0 for zero. The radial bin there records 1 in both cases. At the oblique port the radial bins give 1 and 0, but both phases measure zero.
4. **Return.** Reverse all six transfers: each transport word ends where it began, and the sender gets its original B. The two observers retain their measured trits separately. Rereading the observations and subtracting those trits modulo three erases them. The scheduled read marks a recorded zero as valid; without that read, phase is unavailable, not zero.

**Check the third port.** In the $xz$ view, squaring erases the sign: $t=(9+4)/25$ in both trials. On the tilted axis, add before squaring: $t=(3\pm2)^2/50$, giving $1/2$ and $1/50$. Their bulk ranks straddle the first cut. Forwarding B instead supplies neither projection, however the receiver turns its axes.

**Same deadline, same report width.** Start with the same B at stroke 3.
Allow one more acquisition and one two-bit report by stroke 6, with the
same right to view the frozen point from any of the three calibrated ports.
Reacquiring $xy$ uses the allowed read but gives `(B,B)` on both inputs;
forwarding uses no new read and gives the same transcript. Reading the $xz$
radius also gives `(B,B)`. Reading the sign of $xz$ phase gives `(B,+)`
versus `(B,−)`; reading the oblique radius gives `(B,B)` versus `(B,A)`.
Each report fits two bits; the first B, the port calibration and the
deadline are common. A late second reading leaves only B.

Four phase bins do not necessarily retain the sign. Center them on the
four axes: both $xz$ phases lie in the same forward bin $[-45°,45°)$.
The report fits the same slot but is compatible with both points, so
leave the pair unresolved. On this pair a sign boundary at $0°$ works;
it does not supply arbitrary angular precision. Replay the exact squared
apertures, label transcripts and the shared bin with
`cargo test --locked --offline --test research_witnesses mirrored_heartbeat`.

In this experiment the **pair identity costs one bit** once the two candidates are agreed. Recovering an arbitrary point is a different goal. At the $xy$ disk position $(0.6,0)$ the compatible bulk heights fill $[-0.8,0.8]$. The actual normalized chord coordinates are $h=\pm 1/2$. Sending $h$ and the disk coordinates reconstructs either point without a new view. Sending the single sign suffices only with a promise such as these two candidates or a known radius.

### Does a third reader change the receipt?

The next decision is which of the two promised points was present.
Start both runs with the sender's core holding B, the other transport
registers empty, and no receipts yet. The scheduled arrival permits a
read of the frozen source; it does not itself identify the point.
Give the readers $R_1,R_2,R_3$ the $xy$, $xz$, and oblique disks,
respectively. Each can keep only the bit “did my view land in B?”.

| Source | Copied first bit | Independent pair $(R_1,R_2)$ | Independent pair $(R_1,R_3)$ | Direct $z>0$ |
| --- | --- | --- | --- | --- |
| $x_+$ | $(1,1)$ | $(1,1)$ | $(1,1)$ | $(1,1)$ |
| $x_-$ | $(1,1)$ | $(1,1)$ | $(1,0)$ | $(1,0)$ |

Each row keeps the first bit and reports at most one more bit on the
next read. Charge one unit for a new read and one for the report bit.
Copying skips the read and costs less but fails. The two independent
pairs use equal budgets: their second squared radii are $13/25$ in
both runs versus $1/2$ and $1/50$. Only the oblique pair separates.
If a direct read of the source is permitted at the same unit price,
the central sign lookup ties it; giving that lookup free access would
change the comparison. With an $xz$ reader already allowed to record
the sign, change its observation instead of adding a reader.

No reader sees another's register or combines raw views: the decision
uses only the reported bits. Copying a bit is not another measurement.
Keep the separating read when the caller needs the sign, not a tensor
or a distance-based price. These are two exact histories and a fixed
read-and-report tariff, not a claim about latency, noise, or calibration.

### Can three readings identify the observation law?

The heartbeat above separates two specified, frozen points by changing the view. If the viewing laws are themselves unknown, the question is different: can repeated joint readings identify the distribution of each view within each hidden class?

[Allman, Matias and Rhodes, Corollary 2 and Theorem 4](https://arxiv.org/abs/0809.5032v2) distinguish two checks. With a known number $r$ of classes, positive mixture weights and three conditionally independent views, let $k_i$ be the largest number such that every set of $k_i$ rows of view $i$'s conditional-probability table is independent. If $\sum_i k_i\ge 2r+2$, the joint law determines the mixture weights and the tables up to a common permutation of class labels. For more than three finite-alphabet features independent given the class, group them into three nonempty sets with product alphabet sizes $m_i$. The size condition $\sum_i\min(r,m_i)\ge 2r+2$ gives **generic** identifiability, not a test of the rank at a particular parameter value.

For a fair hidden sign $S$, let $X_i\in\{-1,1\}$ be independent given $S$ with mean $a_iS$. Averaging the product of the three conditional point probabilities gives

$$
\Pr(X=x)=\frac{1+a_1a_2x_1x_2+a_1a_3x_1x_3+a_2a_3x_2x_3}{8}.
$$

The two pairs $(a_1,a_2)=(1/2,1/2)$ and $(1/3,3/4)$ have the same unbiased two-bit law with correlation $1/4$. A third sensor with $a_3=0$ adds a fair independent bit, leaving the entire law unchanged: its two conditional rows coincide, so the rank sum is $2+2+1=5$. With $a_3=1/2$ all three tables have independent rows and the rank sum reaches 6. The first–third correlation becomes $1/4$ versus $1/6$, separating the laws.

Use the criterion to decide whether the joint distribution can identify a calibration, not whether a read reveals the sign on a particular trial. Even with three informative sensors here, every reported triple has positive probability under either sign. For the heartbeat's fixed-point question, keep the direct projection test; a forwarded label is not another independent sensor, and the theorem prices neither acquisition nor delivery.

**Three draws, not three copies.** [Anandkumar et al.](https://jmlr.org/papers/v15/anandkumar14b.html)
factor the population cross moments under conditional independence
(Theorem 3.1 for equal emission laws; Theorem 3.6 first aligns differing
views). Condition 4.1 asks for positive weights and linearly independent
component means. Whitening the pair moment then makes
$v_i=\sqrt{w_i}W^\top\mu_i$ orthonormal; the third moment has coefficients
$1/\sqrt{w_i}$ on $v_i^{\otimes3}$ (Theorem 4.3). Section 5.1's normalized
contraction converges to the component with uniquely largest initial
$|\lambda_i v_i^\top\theta|$. These are population hypotheses, not tests
that an observed channel was independent.

Take a fair mixture of Bernoulli probabilities $1/4,3/4$ and draw three
bits independently given the component. The one-hot pair moment is
$\left(\begin{smallmatrix}5&3\\3&5\end{smallmatrix}\right)/16$.
Whiten a bit $b$ to $(1,2(2b-1))$. Its whitened cross moment is the
identity; the cubic has orthogonal directions $(1,\pm1)/\sqrt2$, both
with coefficient $\sqrt2$. Undoing the whitening recovers the two
probabilities and their common weight, regardless of which component
is named first. The [population replay](../../../tests/research_witnesses.rs)
enumerates all four draws, fits only the first three and checks fourth-bit
predictions for every prefix. After `111`, the fresh bit has probability
$41/56$, below a $3/4$ action threshold.

Copying one observed bit into all three slots also gives a full-rank
pair moment and a whitenable cubic. It fits a **different** model:
one component always zero and one always one. On `111` this fit predicts
one with certainty; with just one actual draw the fresh-bit probability
is $5/8$, and the action should still be refused. Rank and good training
fit cannot certify independent acquisition. Here exact count tables
check the decision directly; the replay does not justify deploying a
tensor estimator or assuming a finite-sample accuracy.

## How many views?

For $d\ge2$, fix common origins, units, orientations, and the acquisition time. The table counts independent two-plane measurements of one source. One observer with a steerable port can take several views. Several observers can duplicate the same view.

| Observable and requested output | Exact count or criterion |
| --- | --- |
| Signed disk, distinguish a specified distinct pair | One chosen plane containing the difference suffices in any dimension. For preselected planes, at least one must see a nonzero component of the difference. |
| Signed disks, recover every bulk point | $\lceil d/2\rceil$ well-chosen fixed views, necessary and sufficient. A single signed scalar channel instead needs $d$ independent rows. |
| Angles only, recover direction with a known nonzero pivot coordinate | $d-1$ fixed pivot planes recover its signed ratios. A fixed pivot works for almost every direction. |
| Angles with explicit zero-projection output, recover every nonzero direction adaptively | $d-1$ views in the worst case, allowing the next plane to depend on earlier readings. |
| Angles, fixed coordinate-pair planes, recover every nonzero direction | Exactly $\binom d2$. An omitted pair gives an explicit counterexample. |
| Angles and dark flags, arbitrary fixed calibrated planes, recover every nonzero direction | For $d\ge3$, take the largest $q=2^r+1\le d$. Between $d+q-3$ and $2d-3$ views. Exactly four in dimension four, seven in dimension five and [eight in dimension six](#eight-fixed-views-in-six-dimensions). |
| Angles, recover an unknown bulk radius | Every positive multiple gives identical angles and dark flags. One independent scale measurement suffices after direction recovery. |
| Ring ranks alone, recover a general point | Every centered port assigns the same rank to $x$ and $-x$. With $m$ ternary labels there are at most $3^m$ distinct transcripts for a fixed acquisition policy. |

### Reconstruct a point from the two actual detectors

Suppose B shares its *full* $(x,y)$ recording. C keeps the $x$ axis and tilts its other detector axis from $y$ toward $z$ by $\tau$. It reads $(x,v)$ with $v=y\cos\tau+z\sin\tau$. The pooled inverse is

$$
z=\frac{v-y\cos\tau}{\sin\tau} .
$$

At $90°$, C reads $z$ directly. Together the two disks now determine any point of the solid ball. At $0°$ the second equation repeats the first and every compatible depth survives. When both $y$ and $v$ have absolute error at most $\eta$, their contribution to the depth error is at most $\eta(1+|\cos\tau|)/|\sin\tau|$ for a known nonzero sine. An almost parallel view can thus have an exact inverse and still make a poor depth sensor. In the heartbeat above B keeps only the radial bin it recorded. Pooling two full disks would require a richer message. A promised choice between the two displayed sources needs only a single distinguishing bit.

### What the inverse sees

Stack the two rows from each signed port into a matrix $M$. Twins $x,y$ can be separated exactly when $M(x-y)\ne0$. From a reading $b=Mx$, let $x_0$ be its minimum-norm preimage. The entire possible bulk is $(x_0+\ker M)\cap B^d$. With rank $k<d$ and $\|x_0\|<1$, this is a $(d-k)$-ball of radius $\sqrt{1-\|x_0\|^2}$. On a known unit sphere just the boundary $S^{d-k-1}$ remains. Rank $d-1$ generally leaves two choices even on that sphere. At tangency the fiber is a single point. Full rank gives a unique inverse, and grouping coordinate axes in pairs attains the count above, reusing one axis for odd $d$. If the source lives in a known linear subspace, restrict $M$ to that subspace before computing rank.

An angle reader divides by the projected length. If a lit port reports $(c,s)=(\cos\theta,\sin\theta)$, every candidate $z$ must satisfy

$$
(c b-s a)\cdot z=0,\qquad (c a+s b)\cdot z>0 .
$$

A dark port contributes $a\cdot z=b\cdot z=0$. With at least one lit port, the feasible directions form one positive ray exactly when these equality rows have rank $d-1$. Otherwise the strict inequalities leave a relatively open neighborhood in a higher-dimensional kernel. With *every* port dark, both signs of each compatible direction survive. A random plane distinguishes two fixed linearly independent vectors by phase with probability one in exact arithmetic. The projected determinant vanishes only on the zero set of a nontrivial polynomial in a random plane basis. Opposite vectors also differ in phase wherever lit. Phase-only signal reconstruction and its rank tests have an established literature. [Chen and Ng](https://doi.org/10.1137/21M1432077) · [Jacques and Feuillen](https://arxiv.org/abs/2011.06499)

These phases are measured from a known center. With [bearings between unknown positions](https://arxiv.org/abs/1408.6552), translating the entire configuration also preserves the readings.

### Adaptive and fixed angles

**Adaptive coordinate pairs.** Scan disjoint coordinate pairs until a pair is lit. Its signed ratio fixes a nonzero pivot, and earlier dark pairs have already proved their coordinates zero. Read each remaining coordinate against that pivot. If an odd last coordinate alone survives, one more comparison against a known zero gives its sign. The worst case uses $d-1$ views. For the lower bound, follow any adaptive policy and retain a relatively open cone in the current equality subspace. If a proposed port annihilates that whole subspace, its dark output costs no dimension. Otherwise choose a lit outcome in the cone. One linear equation and an open sign condition lower the dimension by at most one. With fewer than $d-1$ views there is a transcript consistent with at least two unit directions.

**Fixed coordinate pairs.** If pair $(i,j)$ is omitted, the two directions proportional to $e_i+e_j$ and $e_i+2e_j$ produce identical phases in every permitted plane, dark flags included. With all pairs available, read the signed ratios against any observed nonzero coordinate. For $d=3$ even two *arbitrary* fixed planes can fail. In the span of their independent normals, each projection lies on a fixed line. Two sign tests leave open sectors of indistinguishable directions. Repeated planes reveal still less.

**Fixed arbitrary planes.** Represent $x$ by $f(s)=\sum_{j=0}^{d-1}x_{j+1}s^j$. At each of $2d-3$ distinct real numbers, take the row plane of $f\mapsto(f(s),f'(s))$. An orthonormal basis in that plane changes the readout by an invertible two-dimensional calibration and preserves equality of signed rays. If two signals $f,g$ give the same readings, $fg'-f'g$ vanishes at every sample, including dark samples. Its degree is at most $2d-4$ by cancellation of the leading term. Hence it vanishes identically, so $g/f$ is constant. A nonzero $f$ cannot have double roots at all sample sites. At least one lit phase fixes the sign of that constant. This gives one plane for $d=2$, three for $d=3$, and five for $d=4$. The row planes are the tangent lines to the projective moment curve. This geometry and its count already appear in subspace-design theory. Large monomial powers can be poorly conditioned. The construction proves existence. A physical bank also needs a noise budget. [Fancsali and Sziklai, Theorem 20](https://doi.org/10.37236/4149)

**Four real dimensions need exactly four fixed planes.** Write $z_1=x_1+i x_2$ and $z_2=x_3+i x_4$. Observe the phases of $z_1,z_2,(z_1+z_2)/\sqrt2,(z_1+i z_2)/\sqrt2$. The row pairs of each sensor are orthonormal. The first two phases give the directions of both complex entries and detect a zero. If both are lit, at least one of $z_2,i z_2$ is nonparallel to $z_1$. In that view the direction of the sum of two nonparallel known directions determines their unique positive amplitude ratio by resolving the sum in that basis. One lit entry already determines the direction when the other vanishes.

### When the fixed view count is sharp

A fixed bank fails on some direction **exactly when a real two-plane $T$ projects with rank at most one at every port**. Two independent inputs with identical phases span such a plane. Opposite directions can agree only if every port is dark; then any plane containing that common null direction works. Conversely, on such a $T$ each port is either always dark or reads just the sign along a fixed line. Finitely many sign boundaries leave an open arc of unit directions with identical readings.

In real projective dimension $d-1$, each row pair spans a line. With fewer than $\lfloor 3(d-1)/2\rfloor$ lines, a common codimension-two flat meets them all [by Fancsali and Sziklai, Lemma 13](https://doi.org/10.37236/4149). The orthogonal complement of its underlying vector space is such a $T$: at each port some nonzero combination of the rows vanishes on it. In particular three ports cannot suffice in dimension four.

**For $d=2^r+1$, $r\ge1$, even $2d-4$ ports fail.** Write $T$ in projective coordinates as $p=x\wedge y$ for a basis $x,y$. At port $(a,b)$ the projected determinant is $\langle p,a\wedge b\rangle$. Its vanishing cuts the Grassmannian $G(2,d)$ by a real hyperplane. The complex Grassmannian has dimension $2d-4$ and [degree given by Schubert’s formula (Eremenko and Gabrielov, Theorem A)](https://www.math.purdue.edu/~gabriea/wronski.pdf):

$$
C_{d-2}=\frac{1}{d-1}\binom{2d-4}{d-2}.
$$

For $n=d-2=2^r-1$, the Catalan number $C_n=\binom{2n}{n}-\binom{2n}{n-1}$ has the parity of $\binom{2n+1}{n}$. Modulo two, $(1+t)^{2n+1}=\prod_{j=0}^{r}(1+t^{2^j})$; the binary expansion of $n$ gives exactly one term of degree $n$.

Thus $2d-4$ generic real hyperplanes meet the Grassmannian in an odd number of complex points. Nonreal points come in conjugate pairs, so a real plane survives. Approximate the specified constraints by generic real hyperplanes and take a convergent subsequence of those planes in the compact real Grassmannian. The limit satisfies every original determinant equation. Only the **limiting** hyperplanes need to come from ports. Pad a smaller bank to the same count to obtain the same obstruction. Together with the polynomial construction this proves the minimum $2d-3$ for exact direction recovery. Even degree alone gives no such lower bound.

### Eight fixed views in six dimensions

**Exactly eight.** Changing the planes saves one measurement over the
nine tangent views. No choice of seven works.

**Why seven fail.** Restrict inputs to the five-dimensional hyperplane
perpendicular to **one row** of the first view. That view now has rank at
most one. The other six give at most six determinant equations on $G(2,5)$.
By the [odd-degree argument](#when-the-fixed-view-count-is-sharp), $C_3=5$
forces a real two-plane satisfying them all. A restricted row pair that
becomes dependent imposes no equation; pad with arbitrary hyperplanes
if needed. On this two-plane each of the seven views is dark throughout
or changes sign across one line. Two distinct unit vectors inside the
same open sector therefore agree on every phase and dark flag.

The same restriction gives a lower bound in any dimension $d\ge q=2^r+1$
with $r\ge1$. Choose one row from each of $d-q$ views. Their common kernel
contains a $q$-dimensional subspace, where $2q-4$ further views still fail.
Thus at least $d+q-3$ views are necessary.

**Why eight work.** Group the six real coordinates into three complex coordinates $z_1,z_2,z_3$.
Take the phase and dark flag of each of these complex linear forms:

$$
z_j+z_3,\quad z_j-z_3,\quad z_j+i z_3\quad(j=1,2),
\qquad
3z_1+4z_2+5z_3,\quad 3z_1+4i z_2+5z_3 .
$$

The real and imaginary rows of each form are orthogonal with equal norm;
divide by that norm for calibrated unit rows. For a proposed rank-one-or-less
projection on a real plane spanned by independent $x,y$, put
$H=(xy^*-yx^*)/(2i)$, treating the vectors as complex columns. The projected
determinant of a row $c$ vanishes exactly when $cHc^*=0$. The first six
equations give $H_{11}=H_{22}=-H_{33}$ and $H_{13}=H_{23}=0$:
the sum of each plus/minus pair fixes the diagonal sum, their difference
fixes the real part, and the $i$ form fixes the imaginary part. The last
two equations then give $\operatorname{Re}H_{12}=\operatorname{Im}H_{12}=0$
since $3^2+4^2=5^2$. Thus $H$ is a multiple of
$\operatorname{diag}(1,1,-1)$. A nonzero multiple has rank three, whereas
$H$ has rank at most two. Also $H=0$ implies $y$ is a real multiple of $x$:
the two outer products first force the same complex line, and equality then
forces the proportionality constant to be real. So there is no nonzero
real decomposable bivector in the common kernel.

Drop the last row plane and $(1,1,0)$ and $(1,2,0)$ in complex coordinates
give the same remaining signed phases. In real coordinates this is also
the omitted-coordinate-pair control on axes 1 and 3. One dark flag alone
does not cause this ambiguity; **all** dark flags cannot distinguish the
opposite signs of a common null direction.

**At 72 bits, do not infer a noise guarantee from the exact result.**
Spend 9 bits per view for eight views and 8 bits per view for nine tangent
views at $s=-1,-3/4,\ldots,1$. Reserve one code for dark and use the other
$2^b-1$ equal circular phase bins. For unit inputs at least $30°$ apart
in the trial, take the same additive disk error $\eta=1/10$ in each
orthonormal view. Use a port only if both predicted radii exceed $2\eta$.
For radii $r,r'$, certify separation when the smaller angular distance
exceeds $\arcsin(\eta/r)+\arcsin(\eta/r')+2\pi/(2^b-1)$: the two
possible angle arcs then cannot meet even within one bin.
Both banks certify $e_1$ versus $e_2$. For $e_3$ versus
$(e_3+e_4)/\sqrt 2$ ($45°$), the eight-form bank clears its best
port's bound by more than $0.48$ radians; the tangent bank has no eligible
port with nonoverlapping error arcs. Leave an overlap or a near-dark
comparison unresolved unless another port certifies it. This is a pair
comparison, not a guarantee for every pair above the stated angle.

Replay the exact row ranks, losing controls and equal-budget pair checks:
`cargo test --locked --offline --test research_witnesses fixed_angle_views`.

### What if one exact phase report is replaced?

**Ten fixed views suffice, and nine cannot guarantee recovery.** Each report
is an exact signed ray in its calibrated plane, or a distinct dark symbol.
Append the forms with complex rows $(2+2i,i,3)$ and $(i,2+2i,3)$ to the eight
above. Both satisfy $cJc^*=0$ for $J=\operatorname{diag}(1,1,-1)$ since
$8+1=9$. The replay checks rank eight modulo 101 for the integer Hermitian
rows of all 45 eight-view subsets. A nonzero minor modulo 101 is nonzero
over the reals; normalizing each view only scales its row by a positive
factor. Thus each subset has Hermitian kernel exactly $\mathbb R J$.

If two directions agree on such a subset, the projected determinants
vanish there, including at dark views. As above, $H=(xy^*-yx^*)/(2i)$
cannot be a nonzero multiple of $J$, so $x,y$ are real proportional. They
cannot be opposite rays with identical signs: a nonzero vector dark at
every surviving view would put its rank-one $xx^*$ in the same kernel.
Every eight reports therefore identify a direction. The ten-report words
of distinct directions differ in at least three positions, so a word
with one replaced report has at most one valid explanation.

For any nine views, some seven have a collision by the clean lower bound
above. The two words then differ in at most two positions; a received
word can be within one replacement of both. On this bank's first nine,
take the two rays $(1,1,0)$ and $(1,2,0)$: keep the first eight reports
from one and use the ninth from the other. Both explanations require
exactly one replacement.

The same ten views tolerate two *marked* erasures, not one erasure plus
one arbitrary replacement in general. As with
[winner reports](../handbook/checkpoints.md#how-many-damaged-winner-reports-can-identify-the-opening),
each replaced position costs two units of distance and each marked
erasure one. A fault capable of changing several views in one acquisition
does not obey the one-position contract. The certificate is digital; it
does not bound noise, quantization or sensitivity near darkness.

Replay:
`cargo test --locked --offline --test research_witnesses fixed_angle_views_correct_one_replaced_report`.

### When does a finite phase word separate distant directions?

**13 bits per view suffice to separate unit directions at least $30°$
apart**, with additive disk error of norm at most $\eta=2^{-24}$ in each
unaltered reading of the ten calibrated views above. That is 130 bits
before framing, down from the original 240-bit sufficient bound without
adding views. Reserve one code for a measured zero disk (dark); use
the other $2^{13}-1$ codes for equal circular phase bins.

The certificate holds for each set of eight surviving views. Two marked
erasures leave eight reports. If each of two explanations differs from
the received word in at most one position, their disagreements with it
together cover at most two positions, leaving at least eight common
unaltered reports. This does not certify a replacement combined with an
erasure. A dark report is delivered data, not an erasure.

#### Weight each view by its own dual norm

For normalized row $c_i$, let $P_i=c_i^*c_i$ and
$G_{ij}=\operatorname{tr}(P_iP_j)=|c_ic_j^*|^2$. On each survivor set the
eight $P_i$ form a basis of $J^\perp$. For
$H=(xy^*-yx^*)/(2i)$ write $K$ for its orthogonal projection there.
The readings $d_i=\operatorname{tr}(P_iH)$ are the signed noiseless disk
determinants up to orientation. If $K=\sum_i a_iP_i$, then $Ga=d$.
Consequently $\|K\|_F=\sqrt{d^\top G^{-1}d}$, and the triangle inequality
on the columns of $G^{-1/2}$ gives

$$\|K\|_F\le \sum_i \ell_i |d_i|,\qquad
\ell_i=\left\lceil\sqrt{(G^{-1})_{ii}}\right\rceil.$$

For $N_i=\|c_i^{\rm raw}\|^2$, the inverse diagonal is
$N_i^2 C_i/\det G_{\rm raw}$, where $C_i$ is the corresponding
principal cofactor of the raw integer Gram. The replay checks
the ceilings, $\sum_i\ell_i\le390$ and $\sum_i\ell_iP_i<236I$ on
all 45 sets, the latter by Sylvester's
criterion after clearing denominators. Separate trace checks still
bound $\operatorname{tr}(G^{-1})$ by $2^{20}$ and
$\operatorname{tr}_{\mathbb R}((\sum_iP_i)^{-1})$ by eight.

For the real angle $\theta$ between $x$ and $y$,
$\|H\|_F^2=[1-\operatorname{Re}((x^*y)^2)]/2\ge\sin^2\theta/2$.
Since $H$ has rank at most two and $\|J\|_{\mathrm{op}}=1$,
its two possible nonzero eigenvalues give
$|\operatorname{tr}(HJ)|\le\sqrt2\|H\|_F$. Projecting off
$J$, with $\|J\|_F^2=3$, leaves $\|K\|_F\ge\sin\theta/\sqrt6$.

#### Rule out matching reports

Write $a=2\eta+\eta^2$ and $h=7/(2^{13}-1)>2\pi/(2^{13}-1)$.
The noiseless disks have norms at most one. Expanding the perturbed
determinant changes it by at most $a$. If measured disks $u,v$ share an
angle bin, their shorter circular separation is below $h<\pi/2$,
including at the circular seam. Thus their dot product is nonnegative and
$|\det(u,v)|\le h\|u\|\|v\|$. Two matching dark reports give $u=v=0$
and satisfy the same inequalities; a dark and an angle code cannot match.

* **$30°\le\theta\le90°$.** Use
  $\|u\|\|v\|\le(\|u\|^2+\|v\|^2)/2$ and the weighted projector
  bound. A measured squared length exceeds its noiseless counterpart
  by at most $a$. Matching reports give
  $\|K\|_F\le390a+h(236+390a)<1/\sqrt{24}$, below the lower
  bound at every angle in this range.
* **$\theta>90°$ and $s=\|x+y\|\ge1/16$.** The nonnegative dot
  product gives $\|u\|\|v\|\le\|u+v\|^2/2$.
  The error in $u+v$ is at most $2\eta$; the noiseless sum
  has length $|c_i(x+y)|\le s$. Summing, dividing by $s$ and
  using $s\le\sqrt2<3/2$ gives
  $\|K\|_F/s\le16\cdot390a+h[177+390(2\eta+32\eta^2)]<1/\sqrt{12}$.
  But $\sin\theta/s=\|x-y\|/2\ge1/\sqrt2$.
* **$s<1/16$ (including antipodes).** The real coverage trace bound
  implies $\sum_i|c_i x|^2\ge1/8$; at least one of the eight
  noiseless disks has length at least $1/8$. On that view
  $\|u+v\|\le1/16+2\eta<1/8-\eta\le\|u\|$.
  Their dot product is therefore negative. Neither disk is zero, and
  the two cannot share a bin.

The arithmetic replay uses $a<3\eta$ and $2\eta+32\eta^2<3\eta$,
then squares the two positive bounds and compares integers. At 12 bits
the same sufficient estimates fail both determinant tests; this is
not a collision or a lower bound. The earlier 72-bit experiment
compares selected pairs at error $1/10$, a different budget and error.
No decoder, minimum width or hardware calibration follows.

The separate dual weights and weighted frame bound come from the
external field notes *What survives a morph?*, §5 (analysis at
[`a2a97c3`](https://github.com/infimalabs/morph/tree/a2a97c3ed23430ec56f24544fd173b19f8cbdbba)).
The replay derives the finite certificate from the calibrated rows.

**Full exact rank can still lose a clean 72-bit pair.** Keep the original
eight acquisitions and replace their last row by
$(3,4e^{i\epsilon},5)$ with $\tan(\epsilon/2)=1/1024$. The Hermitian
rows still have rank eight, but the normalized directions along
$(2,1,0)$ and $(1,2,0)$ make an angle $\arccos(4/5)>30°$ and both
give the same eight nine-bit codes, without any noise. Their last
disks have different exact phases strictly inside the same first bin;
the other disks are on its included positive real endpoint. The
replay forms the two disks independently and checks bin membership
without relying on a floating-point rank or on rounding at the endpoint.

Replay:
`cargo test --locked --offline --test research_witnesses fixed_angle_views`.

### When should a phase reader change the view rather than the width?

Run `cargo run --locked --offline --example phase_read -- --view-action`.
Keep the opening word and change the job: instead of deciding whether
the third coordinate is zero, decide whether the first exceeds the
second. The directions along $(2,1,0)$ and $(1,2,0)$ agree at the
opening view and need opposite new answers. That view gives its first
two coefficients the same value, so the two *disks*, not just the
two words, agree. No precision increase can separate them there.

The tilted view instead gives slopes $49/96$ and $50/96$. Both are
below the original $\pi/4$ cut; a finer bin boundary of slope
$33/64$ separates them. The alternate view gives raw coordinates
$(6,4)$ and $(3,8)$, so one phase bit is enough at the original
$\pi/4$ cut. After unit-direction and form normalization, the nearer
disk center has squared distance $2/125$ from that ray. The squared
error $1/2048^2$ is strictly smaller. At error squared $2/125$ the
first disk touches the included ray at raw $(5,5)$ and the two
possible words overlap. Words are half-open sectors; only the
sector on the increasing-angle side owns the boundary.

The receiver intersects compatible directions using the stamped
words and the declared disk radius, not the hidden direction. The
alternate costs 2 for the read and 1 for setup, against loss 7 for
holding; the steady decision costs nothing beyond the retained
word. A denied read sends nothing, darkness is not a phase word,
and a late word is billed without changing the verdict. The
direct-vector control sends three exact coordinate counts under
the same issue and deadline. Payload bits and actual stamped
packet bytes are reported separately. These are finite-catalog
guarantees for a synthetic calibrated instrument, not a general
inverse, an error bound for hardware, or fault correction.

`cargo test --locked --offline --example phase_read view_action`
checks the sectors by independently forming the normalized disks.

### Can a pilot leave enough time to issue the route?

**A booked pilot can settle a route when a last-slot read cannot.**
Booking pays in the changed-gain fixture, not on an already separated
scene. Run `cargo run --locked --offline --example phase_read -- --gain-action`.
The view is fixed, in the positive quadrant. With stable positive gains
\(g_x,g_y\), known zero offsets and a same-epoch equal-coordinate pilot
of positive amplitude \(p\), the pre-normalization counts satisfy
\(S=(g_x x,g_y y)\), \(P=(g_x p,g_y p)\). The sign of
\(S_yP_x-S_xP_y = g_xg_y p(y-x)\) decides the side of \(\pi/4\) without
estimating either gain or dividing.

For positive count intervals, the lower determinant uses the two lower
ends in the first product and the two upper ends in the second; the
upper determinant reverses those choices. Strictly positive or negative
bounds certify a stroke; the point interval zero certifies a tie and
abstains. Any other interval containing zero leaves the side unresolved.
The rectangular bound can be conservative when several counts share a
gain. Without a same-epoch pilot, use the host's gain band, here
\([1,2]\) per axis with unit pilot amplitude.

The exact scene `(6,4)` can be true `(6,4)` at gains `(1,1)` or true
`(3,4)` at gains `(2,1)`. Finer counts cannot distinguish the two
equal observations. The pilot does distinguish them: `(1,1)` versus
`(2,1)`. But if offset `(1,0)` is allowed, gains `(1,1)` and true
`(5,4)` emit the same pilot `(2,1)` and scene `(6,4)` as the second
world, with the opposite route. Neither fit proves a zero offset or
the epoch of a reading.

The two runs share the same valid opening and booking decision. A booked
pilot samples the new epoch at tick 1. Ordering at tick 2 can return the
same pilot immediately but consumes the only tick-2 command slot; a
tick-3 reply is already late. An old pilot must match the current
epoch, and a new one must also match the job and strobe. Reservation
alone supplies no counts. The actuator adds the issued stroke to its
independent motion and settles at tick 3. On the gain change the booked
arm costs 3 and reaches zero; the shared-slot arm costs 8 and misses
despite knowing the side. On the already separated steady case the
retained arm costs 1 and also reaches zero, so booking loses.

A scene or pilot report carries nine bytes including kind, job, epoch,
sample and error allowance. Finer measurement costs a separate read,
not necessarily a longer word. The direct side instrument is a separately
permitted parallel read, not a side inferred from the scene. Byte
counts through drain, reservation, exposure, issue and settlement have
distinct columns; prices are fixture units, not per-byte charges.
Check the literal grid and the timing and price controls with
`cargo test --locked --offline --example phase_read gain_action`.

### When can one steerable sign route every scene?

**The distance from the signed scene hull to the polar cone is the
positive action margin.** A scene \(p_i\) requires action
\(a_i\in\{-1,+1\}\). In the wired convention write \(q_i=a_i p_i\).
For a unit normal \(w\) in the closed convex cone \(K\), a mandatory
action survives every additive error in \([-e,e]\) exactly when
\(w\cdot q_i>e\) for every scene. Touching zero is refusal. This is a
test of one common read, not a test of how well all the coordinates
could be recovered.

Let \(C=\operatorname{conv}\{q_i\}\) and
\(K^\circ=\{z:w\cdot z\le0\ \text{for every }w\in K\}\). For any
\(c\in C,z\in K^\circ\) and unit \(w\in K\),
\(\min_i w\cdot q_i\le w\cdot c\le \lVert c-z\rVert\). Choose a nearest
pair \(c_*,z_*\). Projection onto the two convex sets gives

\[
u=c_*-z_*,\qquad
u\cdot(c-c_*)\ge0,\qquad u\cdot(z-z_*)\le0.
\]

Taking \(z=0,2z_*\) gives \(u\cdot z_*=0\); the polar inequality
then gives \(u\in (K^\circ)^\circ=K\). If the distance is positive,
\(u/\lVert u\rVert\) attains it. Thus the exact test is
\(\operatorname{dist}(C,K^\circ)>e\). When the distance is zero there
is no positive-margin read; the best *unit* margin may be negative
(e.g. one scene opposite the only permitted normal), or undefined
if \(K=\{0\}\). The distance is the margin clipped at zero, which
is attainable on the closed unit ball by the zero vector. Global
inversion tests \(C\) and \(-C\) separately and chooses one polarity
before the read. Neither per-scene inversion nor a hull of both is
the same decision.

**At most \(d+1\) scenes witness failure at fixed polarity.** In the
unit ball of \(K\), take the intersection of the open halfspaces
\(w\cdot q_i>e\); a feasible vector scales to unit length because
\(e\ge0\). An empty intersection has an empty subfamily of at most
\(d+1\) by Helly's theorem, treating the ball and cone as common to
all constraints. A signed regular simplex around the origin is
sharp at zero error even if the scene labels use both actions: the
full set fails and every facet separates strictly. Permitting a
constant act when all labels agree invalidates a homogeneous
obstruction by itself. For a mixed catalogue and fixed polarity the
same \(d+1\) bound still holds. If the first witness is homogeneous,
fix one scene of the other label. Scale candidate normals to
\(w\cdot q_{\rm anchor}=1\). The common domain now also requires
\(1>e\lVert w\rVert\); the homogeneous witness contributes
\(w\cdot q_i>e\lVert w\rVert\). These convex constraints live in
dimension \(d-1\), so at most \(d\) of the homogeneous scenes plus
the anchor still fail.

**Free global polarity changes the sharp failure count.** For
\(d\ge2\), the worst-case smallest witness has
\(\max(d+1,2d-2)\) scenes if a probe is mandatory, or \(2d-1\)
if the host also accepts a constant action on a homogeneous support.
A certificate must rule out both \(K\) and \(-K\) for the *same*
catalogue. Convexifying their union can authorize a nonexistent read.

Take an inclusion-minimal failing catalogue. If even the whole
sphere fails, use the fixed-polarity bound above with \(K=\mathbb R^d\):
without the constant option at most \(d+1\), and with it at most
\(d+1\) including both labels. Otherwise all the scene constraints
are jointly feasible before imposing the instrument cone. For any
anchor scene \(q_a\), normalize an effective normal to the affine
chart \(q_a\cdot v=1\). Such an anchor is nonzero by whole-sphere
feasibility, so the chart has dimension \(d-1\).
In the common domain \(e\lVert v\rVert<1\), each remaining scene
imposes \(q_i\cdot v>e\lVert v\rVert\), a convex constraint even for
positive noise. The chart is equivalent to unit feasibility by
normalizing \(v\) back to unit length. Put the chosen polarity slice
in Helly's family as *one* convex set, and intersect each member with
the common domain. An empty subfamily has at most \(d\) members.
It must include the slice: without it the sphere gave a common
solution. Thus a given polarity has a certificate consisting of
the anchor and at most \(d-1\) other scenes.

Assign each deletion to a polarity that succeeds after it, when there
is one. Every deletion assigned to a polarity must remove a scene
in its certificate; otherwise that certificate survives the deletion.
If both groups are nonempty, choose the anchor for each polarity
from the opposite group. Each group then has size at most \(d-1\).
If there is only one group, any anchor gives a bound of \(d\).
With the constant option, a deletion can instead leave a homogeneous
support. For three or more scenes this happens only when the deleted
scene alone has its label. Use that scene as the shared anchor:
both groups of remaining deletions exclude it, giving at most
\(1+2(d-1)\) scenes. Two scenes already fit the bound.
Neither argument presupposes a positive margin inside the physical
cone. For \(K=\{0\}\) no unit direction exists; for a line its two
unit normals are already both available without reversal.

Two families attain the bounds with strictly positive noise:

- On the whole sphere, use the signed simplex with rows \(e_i\) and
  \(-\mathbf{1}\). Their sum is zero, so no direction gives strict
  positive projections. When deleting the last row use the all-ones
  direction; when deleting \(e_i\) replace component \(i\) of that
  direction by \(-d\). Every remaining projection is at least
  \(1/\sqrt{d^2+d-1}\) after normalization, clearing \(e=1/(d+1)\).
  Assign the last row the opposite label, using \(\mathbf{1}\) as its
  unsigned scene.
- Write \(m=d-1\) and use \(2m\) signed rows \((1,\pm e_j)\) with
  \(K=\{(z,x):\sum_j x_j\ge m|z|\}\). Their strict inequalities
  require \(z>0\) and \(|x_j|<z\), so neither polarity works even
  at zero noise. Delete row \((1,s e_j)\); the effective normal
  \((1,-s m e_j)\) is on the boundary of one of the two cones.
  Its remaining normalized projections are at least
  \(1/\sqrt{1+m^2}>1/(m+1)\). The whole sphere succeeds already
  along the first axis. Give all rows one label, then add the
  signed row \((1,0)\) with the opposite label. This extra row
  cannot fix the probing impossibility and is cleared by each
  cube deletion's normal at the same noise. Deleting only the
  extra row leaves the original probing failure but permits the
  host's constant action. Thus the mixed obstruction has \(2m+1\)
  indispensable scenes under that contract.

In the plane, positive scenes \((2,0),(0,2)\) and negative scene
\((1,1)\) pass every pair at error \(1/4\) but fail jointly even at
zero. Moving the negative scene to \((-1,1)\), outside the original
positive cone, gives exact squared margin \(2/5\) along the normal
\((3,1)/\sqrt{10}\). The two active signed projections agree there;
their segment meets that normal at \((3/5,1/5)\), proving optimality
also by the hull distance.

Changing the instrument rights changes the prediction. Positive
\((2,0)\) and negative \((1,0)\) fail for a through-origin sign but
allow the threshold \(3/2\) along the first axis, for \(e<1/2\).
Positive \(e_1\) and negative \(-e_2\) are robust at \(e=1/4\)
on the positive quadrant's diagonal, but neither positive
coordinate axis alone can route both. The two-ray menu is not
convex. Negate those two scenes and the quadrant needs a global
polarity reversal. A dark scene cannot be routed by a mandatory
through-origin sign even in zero noise. A homogeneous support can
still take its permitted action without reading.

```sh
cargo run --locked --offline --example phase_read -- --sign-action
cargo test --locked --offline --example phase_read sign_action
```

The replay compares exact positive margins on small integer
catalogues with literal angular acceptance ranges and checks both
error endpoints. A successful sign arriving in the only remaining
command slot still cannot issue the action. On the unchanged
catalogue the fixed diagonal delivers the same route with no
steering fee. These slot and fee controls are separate from the
geometric guarantee.

## Angular resolution as dimension grows

Tilt the $xy$ plane about its $x$ axis by $\tau$. The two disk readings differ by $0.8|\sin\tau|$. Suppose the Euclidean error in each reported disk is bounded by $\eta=0.1$ independently of orientation. The two closed error disks are disjoint exactly when $0.8|\sin\tau|>0.2$. Between $0°$ and $90°$ the tilt must exceed $14.477512°$. At equality the disks touch. The same planned $xz$ view works after padding both points with arbitrarily many zeros.

For an independently uniform random two-plane and fixed difference $\Delta$ of length $G$, rotational invariance gives $\|P\Delta\|^2/G^2\sim\mathrm{Beta}(1,(d-2)/2)$ for $d>2$. This follows by normalizing independent standard Gaussians and grouping the first two squares. With $0<2\eta<G$, the probability of disjoint disks is $p=(1-(2\eta/G)^2)^{(d-2)/2}$. Across $m$ independent planes, the probability that at least one certifies this pair is $1-(1-p)^m$. All logarithms used to solve for $m$ are natural. [Derivation and single-equator resolution model](angular-budget.md)

| Dimension | 3 | 8 | 32 | 64 | 128 |
| --- | ---: | ---: | ---: | ---: | ---: |
| One random view, $G=0.8$, $\eta=0.1$ | 96.82% | 82.40% | 37.98% | 13.52% | 1.71% |
| Independent random looks for at least 95% | 1 | 2 | 7 | 21 | 174 |

These are extra looks after the first known blind $xy$ reading. The probability is over chosen planes. The noise bound is adversarial within each disk. For recovery of a general point from full-rank signed readings with stacked additive error $e$, least squares gives $\|\hat x-x\|\le\|e\|/\sigma_{\min}(M)$. Nearly repeated viewing planes can give a small minimum singular value despite exact injectivity. For angle-only readers an arbitrarily small projected length likewise makes phase unstable. Gold and plastic set the chart and decision thresholds in the worked trace. Orientation, the sensed observable, and precision determine what additional information crosses the interface.

## Equal-budget trial

### One bit for a known sign

The sources are equally likely, with $h=\pm0.4$ about the shared center. Let $g=\|P e_z\|$. After subtracting the center and projecting onto the in-plane depth direction, the sufficient observation is $g h+N(0,\sigma_E^2)$. The direct reader gets $h+N(0,\sigma_D^2)$. Both send the sign of their observation. If the view is blind, either guess has error $1/2$. Otherwise the best sign errors are $\Phi(-0.4g/\sigma_E)$ and $\Phi(-0.4/\sigma_D)$. A single bit attains the full-observation decision for this loss.

Compare errors only at the same exposure and bit budget. A lower error for one assumed noise ratio is not an observation of that ratio at a real receiver.
