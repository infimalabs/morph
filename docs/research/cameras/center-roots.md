# Inside the 72-root center

One [equator](algebra-atlas.md#seven-centers-on-one-root-plane) makes 72 unit roots of $E_8$ look identical. They span six real dimensions and form the [$E_6$ root system](https://math.ucr.edu/home/baez/twf_dynkin.pdf). A third observer C can identify all 72 locally with a calibrated view of the **original root**. A receiver with only the center reading and C’s two-bit reply can guess correctly on at most four of the 72. Two replies can attain that limit yet preserve different distinctions.

## One trip through the third ball

1. Freeze either root $x=(0,1,-1,1)/\sqrt3$ or $-x$ in the original four complex coordinates. The first component vanishes for both. Their entire first disk readings and the trigger sent to C agree.
2. Use the remaining Eisenstein coordinates in the signed convention $(u,v,w)=(z_1,-z_2,z_3)$ **before** dividing the source by $\sqrt3$. Put $\lambda=e^{2\pi i/9}$. C’s signed disk position is $L=(u+\lambda^{-1}v+\lambda^{-2}w)/3$. The normalization combines the source norm and the unit detector row. Its real and imaginary parts are orthogonal calibrated readings.
3. For the first root $(u,v,w)=(1,1,1)$. C sees radius $0.844030$ at $-40^\circ$. For the second root it sees the opposite tip at $140^\circ$. C knows which one arrived. Both get the outer-ring reply **11**. At the receiver they remain two of the same 18 candidates. Returning the transport registers home leaves whatever local observation and remote receipt were retained.
4. Keep the detector. Send **1** for the outer pair of rings (**0** for the inner pair), then **1** if $Y\cos 5^\circ-X\sin 5^\circ>0$ for $L=X+iY$, **0** otherwise. The dividing **line** is tilted $5^\circ$ from the real axis. The tips at $-40^\circ$ and $140^\circ$ now give **10** and **11**. No root lies on the line, so antipodal symmetry leaves 18 candidates per word. If C sees only the first center reading, no reply can separate the pair.

## Where the four regular polygons come from

Write $\omega=\lambda^3$. The symmetry $T(u,v,w)=(v,w,\omega u)$ preserves the source roots and gives $L(Tx)=\lambda L(x)$. Applying $-T^5$ advances the detector angle by $20^\circ$. Four orbits of this operation exhaust the 72 roots.

| Reply | Disk radius | Actual 18 roots in the six-dimensional source |
| --- | ---: | --- |
| 00 | 0.293128 | Three regular hexagons on nonorthogonal complex lines |
| 01 | 0.449099 | A congruent set of three hexagons |
| 10 | 0.577350 | Three mutually orthogonal regular hexagons, a root system of type $A_2^3$ |
| 11 | 0.844030 | A third copy of the nonorthogonal configuration |

Each ring contains antipodal pairs. For a uniform source its label conveys two bits about radius but leaves the mean source vector at zero.

### What the detector loses before the reply

Write $u=a+b\omega$, $v=c+d\omega$ with integer coefficients. Group the [18 axial and 54 mixed roots](#what-the-neutral-cubic-can-generate) by the pair $(i,j)$ below. Each of the two root-spanned planes gives only **13 local positions**:

| Plane | $(i,j)$ | Disk position | Roots at each position |
| --- | --- | --- | --- |
| Hexagonal | $(-a,-b)$ | $(i/2,(j-i/2)/\sqrt3)$ | 12 at the center, 9 at each of six inner sites, 1 at each of six tips |
| Orthogonal | $(-a,c)$ | $(i/2,j/2)$ | 12 at the center, 6 at each of four diagonal sites, 8 at each of four inner axial sites, 1 at each of four tips |

On the hexagon, group the center with all six tips and pair the inner sites. Adjacent and opposite pairs both give four lists of 18, but only the latter hide the sign of every inner site. On the orthogonal plane, group the center with one diagonal, the other three diagonals together, and the four axial sites on each axis together. Again each list has 18 roots. No number of replies from one unchanged position separates roots already merged there.

## A four-way reply whose pieces all have the same shape

There is a second factorization of these same 72 points into **four bases, three complex lines per basis, and six phases per line**. Take the three coordinate axes as one basis. For each $t=0,1,2$, take the three unit vectors
$$
(1,\omega^a,\omega^{t-a})/\sqrt3,\qquad a=0,1,2.
$$
Within one basis, distinct inner products vanish by $1+\omega+\omega^2=0$. Across bases, every squared Hermitian overlap is $1/3$. This is the established geometry of mutually unbiased bases in complex dimension three. The six actual phases on a coordinate axis include its fixed Witting phase offset. [Wootters and Fields](https://doi.org/10.1016/0003-4916(89)90322-9)

C can transmit the basis number using its injective detector and a shared lookup. **All four preimages are now three orthogonal hexagons.** Only the coordinate-basis packet is also a single disk ring. Each other basis packet takes six roots from each of the three mixed rings. A named basis leaves exactly a choice of three lines and six phases. A receiver that treats global complex phase as irrelevant has only three possible lines left.

## What “best” means for a two-bit reply

Assume a uniform conditional prior on these 72, one public fixed-length packet, no side channel and a noiseless fresh reading. Any four symbols partition the source into at most four nonempty sets. Uniformity gives one correct guess per nonempty set out of 72. The largest set has at least 18 members. A $4\times18$ partition attains the best one-guess success **$1/18$**, smallest worst-case list **18**, and maximum information **two bits** simultaneously. The remaining entropy is $\ln18$ nats, or $\log_2 18$ bits. Biased priors change guessing odds. If C retains its injective reading and the receiver must eventually name the root without error, three two-bit packets can encode only 64 identities. Four packets suffice in the worst case.

**The side bit improves the vector estimate.** The best estimate under squared error is the centroid $\mu_w$ of the list for word $w$. For unit roots the mean squared error is $1-\sum_w p_w\|\mu_w\|^2$. Sending just the ring gives error **one**. The [same two bits spent on the pair and side](#one-trip-through-the-third-ball) give **$70/81$**, with no change in one-guess success.

To check the difference, sum the signed triples $(u,v,w)$ before dividing by $\sqrt3$. On the positive side of the cut, the inner pair sums to $(2+4\omega,-2+2\omega,-6)$ and the outer to $(4+10\omega,-4+6\omega,-6+2\omega)$. Their squared norms are $60$ and $204$ by $|a+b\omega|^2=a^2-ab+b^2$. The other side negates each sum. Divide each by $18\sqrt3$ for its centroid and average over the four words: $1-(60+204)/(2\cdot18^2\cdot3)=70/81$.

For a worst-case planar error bound, nearest-point identification needs error below half the minimum distance between distinct projected roots. Recovering a label needs only separation between roots with different labels. Neither guarantee follows from counting bits.

These are counts in one finite codebook, not 72 independent field trials.

## What the neutral cubic can generate

At $q=0$ the forward family $T^3-qT-1=0$ gives $T^3=1$. Suppose a channel carries an **integer polynomial address** modulo $T^3-1$. Reading it at $1$ gives an integer $N$. Reading it at $\omega=e^{2\pi i/3}$ gives an Eisenstein integer $z=a+b\omega$. These two readings together recover the entire address. The compatibility condition and inverse are

$$
N\equiv a+b\pmod 3,\qquad
f(T)=a+bT+\frac{N-a-b}{3}(1+T+T^2).
$$

Indeed, adding $1+T+T^2$ shifts the integer reading by three and leaves the phase coordinate fixed. This is the classical Rim square for the cyclic group of order three. [Neutral cubic](../phase/README.md) · [Weibel, III, Exercise 2.2(a)](https://sites.math.rutgers.edu/~weibel/Kbook/Kbook.III.pdf#page=15)

Now ask $d$ channels to share the **same** $N$, allowing its value to vary between messages. Their attainable phase tuples are precisely those whose $a_i+b_i$ agree modulo three. Give independent complex coordinates equal weight, so squared length is $\sum_i |z_i|^2$, with $|a+b\omega|^2=a^2-ab+b^2$. Since $a^2-ab+b^2\equiv(a+b)^2\pmod 3$, any nonzero coordinate of residue zero has squared length at least $3$. The six unit multiples of $1+2\omega$ attain it. One active coordinate suffices. In either nonzero sector every coordinate must be active, and a unit attains the minimum in each, giving squared length $d$. The two minima coincide **exactly at $d=3$**. These are three coordinates of one source.

At that tie the zero-residue sector contributes $3\cdot6=18$ axial roots. Each other residue admits three units per coordinate and supplies $3^3=27$ mixed roots. Allcock identifies this equal-residue lattice with $E_6$ scaled by $\sqrt{3/2}$. The raw roots have squared length $3$ and the disk experiment uses them divided by $\sqrt3$. Ohta and Sakurai give the twelve representatives in four triples in their equation (41) and recover all 72 using six phases after equation (43). [Allcock, §3](https://web.ma.utexas.edu/users/allcock/research/reflec.pdf#page=6) · [Nebe and Sloane’s coordinate enumeration](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/E6.html) · [Ohta and Sakurai, §7.2](https://arxiv.org/pdf/2506.11725#page=19)

For example, the addresses $(-T,-1,-T^2)$ give signed coordinates $(-\omega,-1,-\omega^2)$ with shared reading $N=-1$. Adding $1+T+T^2$ to each produces the **same root** with $N=2$. Four two-bit packets from the injective detector can recover the root, not the integer lift of its shared residue.

**Control.** Give the three channels independent integer readings. Every Eisenstein triple is now accessible. Its shortest shell has squared length $1$ and only 18 points. The morphic family supplies the neutral cubic. Integral addresses, a common reading at unity and the equal-weight metric select the 72-root shell in this construction. The same calculation runs with both golden and plastic scales omitted. A derivation from their coupled dynamics would have to explain why those dynamics impose these premises.

## Counting the same points at three depths

Take a point in the recursive ball and write the first three completed ternary splits in its address, for instance ABC. For a batch of points, record three histograms, one for each letter position. Each histogram sums to the same integer $N$ because each point supplies one letter at each position. All 27 three-letter addresses have positive mass. Any three proposed histograms with the same nonnegative total can occur together: make three columns with the specified multiplicities and read the rows as addresses.

For counts $(a,b,c)$ at one depth, set $f(T)=a+bT+cT^2$. Then $f(1)=a+b+c=N$ counts the points. Its other reading, $z=f(\omega)=a+b\omega+c\omega^2$, adds three arrows 120 degrees apart. Perfect balance gives zero. In this picture, $|z|^2$ equals $3/2$ times the sum of squared deviations of the counts from $N/3$. Adding the three depths’ squared errors gives an operational reason to choose the equal-weight metric if all labels and depths cost the same. Label-dependent costs or a different selection of depths give a different question.

In that metric the 72 shortest nonzero changes in the three summaries have familiar causes. Adding one point gives 27 possible changes, one per address. Removing one gives their 27 opposites. Moving one point between two labels at one depth gives $3\cdot3\cdot2=18$ more changes. Starting from empty counts, the three sectors can already be realized with batches of one, two and three points, respectively. The second sector occurs because two distinct arrows sum to the negative of the third. At batch size three, the shortest nonzero reading has two perfectly balanced depths and one depth with counts $(0,1,2)$ in some order. The three sets agree coordinate for coordinate with the 72 roots in the earlier construction.

Equal thirds, golden skin and plastic bulk all yield this same set of possibilities. Their **frequencies** differ. Under repeated sampling from the corresponding normalized measures, the probability ratio of AAA to CCC is $1$ for equal thirds, $\phi^3\simeq4.24$ for the golden skin and $\rho^6\simeq5.40$ for the plastic bulk. One limitation matters even with all three histograms and their shared count available. The point batches {AAA, BBB} and {ABA, BAB} agree at every depth. Recovering the original addresses requires knowing which letters belonged to the same point. [Recursive cell masses](../recursive/ring/ball.md#give-every-physical-piece-its-golden-exterior-and-plastic-bulk)

## Do the golden and plastic totals determine the unity reading?

Take the actual binary split on a full tree of known depth $n$. Give edge 0 weight $1/(1+m)$ and edge 1 weight $m/(1+m)$ at every level. Mark some leaves. If $a_k$ marked paths have $k$ ones, their measured mass is $P(m)/(1+m)^n$, where $P(t)=\sum_k a_k t^k$. The mark count is $N=P(1)$. A balanced reader measures $N/2^n$. This experiment gives each channel two exact totals, one at golden odds and one at plastic odds.

| Marked leaves at depth five | Golden mass | Plastic mass | Balanced mass |
| --- | ---: | ---: | ---: |
| 00000, 10000, 01000, 11111 | 0.1246117975 | 0.1138344537 | 4/32 |
| 11110, 11100, 11010 | 0.1246117975 | 0.1138344537 | 3/32 |

The two agreements are exact. The difference of the numerator polynomials factors as
$$
t^5+2t+1-(t^4+2t^3)=(t^2-t-1)(t^3-t-1).
$$
Both factors take value $-1$ at unity, so the counts differ by one. **Depth five is the first possible count ambiguity for Boolean marks at a common depth.** The difference has integer coefficients. If it vanishes at both odds, their distinct irreducible minimal polynomials both divide it. A nonzero multiple has degree at least five. Shallower fields can still differ in *which* leaves they mark. This count guarantee uses integer coefficients and exact readings. With unrestricted real leaf values, a difference proportional to $(t-\phi)(t-\rho)$ is already possible at depth two and gives different unity totals. Multiplying that difference by a sufficiently small constant allows both fields to take values in $[0,1]$.

Adding the two reciprocal odds postpones the first count ambiguity to depth ten. Their minimal polynomials add the factors $t^2+t-1$ and $t^3+t^2-1$. The product of all four has coefficients $(1,1,-4,-6,3,11,3,-6,-4,1,1)$ in ascending powers. Each coefficient fits within its layer of $\binom{10}{k}$ leaves. Mark the positive counts in one field and the absolute negative counts in a second. All four totals agree for 21 marks versus 20. Distinct irreducible factors again give the depth lower bound.

The paired fields are exact counterexamples, not convincing evidence of a collision rate for observed trees.

Three channels carrying the first five-level pattern would have counts $(4,4,4)$. Change the third channel to the second pattern and the counts become $(4,4,3)$. All six golden/plastic totals stay the same, while even their shared residue modulo three disappears. Thus these totals alone cannot enforce the shared reading used in the lattice construction. A retained path, a mixture of measures across levels, an explicit count or a restricted source law gives the receiver different evidence. Positivity of these two scales by itself supplies neither a channel count nor a metric on phase coordinates. [What independent level measurements recover](../recursive/coupling.md#which-paths-disappear-under-recursion)
