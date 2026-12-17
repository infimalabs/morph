# Where the three-sphere opens into rotations

A **single half-turn can aim an arrow anywhere on the sphere**. A **pair of half-turns can orient an entire three-dimensional frame**. The difference is the twist about the arrow: [reversing two turns](#one-half-turn-aims-an-arrow-two-orient-a-frame) can send $i$ to $-j$ instead of $j$ while returning $k$ to itself. [Quaternion description of the Hopf map](https://nilesjohnson.net/hopf-production.html)

**Evidence limit.** For a pure unit quaternion $q$ with axis $n$, $qvq^{-1}=2(n\cdot v)n-v$. This checks the signed arrow from the specified axis, not a sensor under changing inputs.

## Pure direction, full rotor, and the real coordinate

Write a quaternion $q=w+xi+yj+zk$. Pure quaternions have $w=0$, so their vector space is exactly $\mathbb R^3$. A nonzero one can be a **position**, in which case its length matters. It can also act by conjugation, $v\mapsto qvq^{-1}$, in which case its length cancels. As a unit rotor it lies on $S^3$, the sphere $w^2+x^2+y^2+z^2=1$ in four real coordinates. Its intrinsic dimension is three. Unit *pure* quaternions lie on its equatorial $S^2$.

For an oriented unit axis $n$, with $n^2=-1$, the unit quaternion for turning a physical angle $\theta$ is
$$q(\theta)=\cos(\theta/2)+n\sin(\theta/2).$$
At zero it is 1, at a half-turn it is pure $n$, at one full turn it is $-1$, and after two full turns it returns to 1. The physical action has already returned after one full turn because $q$ and $-q$ give the same conjugation. A single measured orientation cannot tell how many turns a path has made. Tracking its continuous lift from the identity distinguishes the sign of the endpoint, or the parity of full turns in a loop. Tracking a commanded angle about one fixed axis can separately keep an integer winding count. [Sampling and double covering in rotation space](https://pmc.ncbi.nlm.nih.gov/articles/PMC2896220/)

There is a genuinely three-dimensional *local* opening here. The tangent space at the identity of $S^3$ is exactly $\operatorname{Im}\mathbb H$. Differentiating $w^2+x^2+y^2+z^2=1$ at $(1,0,0,0)$ forces the instantaneous real component to vanish and leaves three free imaginary velocities. For a pure rotation vector $v$, exponentiation gives
$$
q_v(t)=\exp(tv/2)=\cos(t|v|/2)+\frac{v}{|v|}\sin(t|v|/2),\qquad q_0(t)=1 .
$$
The direction of $v$ selects the axis and its length sets angular speed in radians per unit time. Starting from the identity, every rotation can be reached this way. The radius-$\pi$ sphere of rotation vectors at time one lands on the half-turns, with opposite points representing the same physical turn. At small angles the three coordinates really are independent infinitesimal turns. For pure $u,v$ the commutator $uv-vu=2u\times v$ stays pure, even though their ordinary product also has a real part. These are the local rotation generators that form the Lie algebra of the unit quaternions. A vector tangent to unity, a unit pure rotor giving a half-turn, and a pure position in a camera are three distinct uses of the same vector space. [Quaternionic description of the group and sphere](https://www.seas.upenn.edu/~jean/diffgeom-spr-I.pdf)

Projectivize the real four-vector to $[w:x:y:z]$, identifying nonzero real multiples. This is an exact model of $SO(3)\cong\mathbb {RP}^3$. For $w\ne0$ its ordinary affine coordinates are $(x,y,z)/w=n\tan(\theta/2)$. A half-turn has $w=0$, so it lies on the **projective plane at infinity** of this chart. This realizes the hunch about using the real component projectively: it tells you exactly where a finite-coordinate parameterization fails while the physical rotation remains smooth. Unit pure representatives $n$ and $-n$ induce the same turn. The half-turn locus is $S^2/(n\sim-n)=\mathbb {RP}^2$, of dimension two. It has Haar measure zero in the three-dimensional rotation group. Assigning it a separate normalized area for an experiment is an explicit second measure.

Stereography gives a different pure coordinate $p=\operatorname{Im}q/(1+w)$. Inverting,
$$q(p)=\frac{1-|p|^2}{1+|p|^2}+\frac{2p}{1+|p|^2}.$$
All of pure $\mathbb R^3$, plus a point at infinity, gives the full $S^3$. The closed unit ball $|p|\le1$ covers one hemisphere, with $|p|=1$ giving the unit pure half-turns. For physical rotations identify antipodes on that boundary. Here radius is $|p|=\tan(\theta/4)$ for the principal angle $0\le\theta\le\pi$. An ordinary point at $p=k/2$ gives rotor $0.6+0.8k$, a physical turn of $106.2602^\circ$. Feeding the raw pure quaternion $k/2$ directly into conjugation would give a $180^\circ$ turn. Both are coherent representations of the same three numbers with different actions.

## Does a mirror change a stored quaternion?

**Mirror the scene and its frame together and nothing changes in the record.** For an orthonormal frame $B$, an arrow $x$ and any orthogonal $M$, the coordinates are $(MB)^\top Mx=B^\top x$. But mirror the arrows **relative to** a fixed frame with $ij=k$. The arrow $k$ and the product $ij$ start with the same four numbers. Reflect across the $ij$ plane: $k$ becomes $-k$ while $ij$ stays $k$.

For a product of signed arrows, keep one extra bit: **odd or even number of factors**. Write $\sigma=\det M$. The proper rotation $\sigma M$ acts by a unit quaternion $q$, so $Mx=\sigma qx\bar q$ on pure arrows. Adjacent $\bar q q$ cancel:
$$
(Mx_1)\cdots(Mx_n)=\sigma^n q(x_1\cdots x_n)\bar q .
$$
The bit adds modulo two when products join. It is not the sign of $q$. On four coordinates $(w,v)$ the even rule gives $(w,\sigma Mv)$, the odd rule $(\sigma w,Mv)$. Both preserve four-dimensional orientation. Only the even rule always preserves quaternion multiplication: the odd rule sends $1$ to $-1$ in a mirror.

**When do four numbers become eight?** Allow real linear combinations of products. Store their two values $P_+,P_-$ on the original arrows and on their negatives. Multiply pairs componentwise. A mirror swaps the two values and conjugates both by $q$; a proper turn only conjugates. If the arrows lie in a known plane through zero, a half-turn about its normal negates them all, so $P_+$ already determines $P_-$. Two independent arrows in that plane give all four coordinates: choose orthonormal $i,j$ in their span and use $1,i,j,ij$.

With three independent arrows choose $i,j,k$ in their span. The even products $1,jk,ki,ij$ and the odd products $ijk,i,j,k$ each span $\mathbb H$. Thus $P_\pm=E\pm O$ for independently arbitrary even and odd parts $E,O$. This is the associative [Clifford algebra](../../math/representations.md#where-do-the-classifications-place-these-carriers) on three generators of square $-1$: they anticommute, so at most eight ordered products are needed. It is neither octonion multiplication nor evidence of extra spatial axes.

For the [plastic clock](../../math/recurrences/rulers.md#the-hankel-volume) $T(a,b,c)=(b,c,a+b)$, the fourth coordinate itself tests the threshold. Since $xy=-x\cdot y+x\times y$ on pure arrows,
$$
\operatorname{Re}\big(s\,(Ts)\,(T^2s)\big)=-\det[s,Ts,T^2s].
$$
For $s=i$ this reads $\operatorname{Re}(ikj)=1$. A receiver given only this signed scalar and the nonzero source sign can tell the relative hand. At zero determinant, $T^3=T+I$ keeps every later arrow in the same plane or line. Then **no** real part of any such expression can tell the hands apart: the half-turn above preserves real parts.

## Can one frame match every octonion input and output?

**With six independent arrows, pairs and triples suffice. With four they can fail.** Compare two labelled lists of imaginary **ordinary** octonions. We want one change of frame $g$ carrying each arrow to its partner with $g(xy)=g(x)g(y)$. Then every intermediate result and final output matches in that frame, with the same parentheses on both sides. This is an octonion automorphism, not an arbitrary [seven-dimensional rotation](algebra-atlas.md#the-centered-split-is-stereography).

For general octonions first match the real parts, which $g$ fixes, then apply the test to the imaginary parts.

Compare all the signed scalar readings
$$
\langle x,y\rangle,\qquad \varphi(x,y,z)=\langle xy,z\rangle .
$$
They are necessary since automorphisms preserve the inner product. Here is why **only span dimension four** can need one more sign.

1. The pair readings let us take the same orthonormal combinations $i,j$ on both sides. Put $k=ij$. Triples give every projection on $k$. If all inputs lie in $H=\operatorname{span}(1,i,j,k)$ we are done: complete both frames by any unit $\ell\perp H$. Ranks zero and one work by completing the missing axes too. Matching two such [basic triples $i,j,\ell$](https://math.ucr.edu/home/baez/octonions/node14.html) gives an automorphism.
2. Otherwise choose a third unit combination $z\perp i,j$ outside $H$. Write $z=ak+b\ell$ with $a=\varphi(i,j,z)$ and $b=\sqrt{1-a^2}>0$. We now know six coordinates of every input: along $i,j,k,\ell,i\ell,j\ell$. The last two follow by expanding $iz=-aj+b\,i\ell$ and $jz=ai+b\,j\ell$. Subtract these six contributions from the pair readings. What remains is the table of products of the coordinates along $n=k\ell$, fixing them up to one common sign.
3. Suppose the two signs differ. In the first span $W$, choose $x$ with nonzero $n$ coordinate and put $U=W\cap n^\perp$. Equal triples on $x,u,v$ for $u,v\in U$ force $\langle nu,v\rangle=0$. Thus $U$ and $nU$ are orthogonal in the six imaginary directions perpendicular to $n$. Multiplication by $n$ preserves lengths, so $\dim U\le3$. But $i,j,z\in U$, hence $\dim W=4$.

At rank four, $\langle(ij)z,x\rangle=b\langle n,x\rangle$ settles the sign if any residual is nonzero. The lists $(i,j,\ell,\pm n)$ agree on every pair and triple but give $+1$ and $-1$ on this reading. [Replay](../../../examples/pump_entry/octonion/probes.rs): `cargo test --locked --offline --features experimental --example pump_entry octonion_frame`.

**What if we negate every arrow?** Exactly the spans with $\varphi=0$ throughout admit a common frame change. Negation reverses every triple but preserves the four-factor reading. Geometrically these spans lie in the perpendicular complement of a quaternion algebra. Indeed, in the construction above $a=0$, so $\ell=z$ and $W$ is perpendicular to $1,k,i\ell,j\ell$ (complete missing inputs for ranks below three). These four form a quaternion algebra since $k(i\ell)=-j\ell$. Conversely [doubling](https://math.ucr.edu/home/baez/octonions/node5.html) fixes that algebra while allowing its entire complement to change sign. Thus $i,j,\ell$ can reverse together, $i,j,ij$ cannot, and no five independent arrows can.

### Can one clock supply a sign the other misses?

**Yes, with one tick of memory.** Take the six axes $i,j,\ell,n,p=i\ell,q=j\ell$ above. Keep $j$ as a shared reference. Start two clocks at
$$
(X_0,X_1,X_2)=(i,\ell,\sigma n),\qquad (Y_0,Y_1,Y_2)=(i,p,\tau q),
$$
with independent signs $\sigma,\tau$. Both use $X_{t+3}=X_t+X_{t+1}$, so with the same coefficients
$$
X_t=a_t i+b_t\ell+\sigma c_t n,\qquad Y_t=a_t i+b_t p+\tau c_t q .
$$
Each clock separately, even with $j$, lies in a four-plane with vanishing triples ($kp=-q$). No internal pair or triple detects its sign. Now transmit the pairs and triples of $(j,X_t,Y_t)$ at each tick, discarding the arrows. The pairs still miss both signs. Since $j\ell=q$ and $jn=-p$, the mixed triple is $(\tau-\sigma)b_t c_t$. Thus $(+,+)$ and $(-,-)$ match **every snapshot**, but not in one frame for the whole history.

The sensor need only hold $X_t$ **in the same frame** until $Y_{t+1}$ arrives. Saving two reduced snapshots cannot do this. If four-factor readings are available locally, each clock can instead recover its own sign as above. With the delay, the mixed triple
$$
\chi_t=\langle jX_t,Y_{t+1}\rangle=\tau b_t c_{t+1}-\sigma c_t b_{t+1}
$$
gives $\chi_1=\tau$ and $\chi_2=-\sigma$. With calibrated magnitude, $\chi_5=\tau-2\sigma$ alone separates all four choices.

For equal signs this reading takes **both signs infinitely often**. It is a signed two-row determinant of successive $(b_t,c_t)$; expanding with the recurrence gives $\chi_t=\chi_{t+2}+\chi_{t+3}$. An eventually nonnegative integer sequence obeying this law would settle on each parity by monotonicity, then be zero. Running backwards contradicts $\chi_1\ne0$. Negate the sequence to exclude eventual nonpositivity. The measured sign reverses while both source signs stay fixed.

**Price the next read, not just the scalar it returns.** Fix all four
histories and a deadline at tick 6. Allow one mixed reading
$\langle jX_s,Y_t\rangle$ at the arrival of the later arrow for any
$0\le s,t\le6$, plus the two local four-factor readings if the sensors
already supply them. Each measurement has independent bounded absolute
error at most $\epsilon$. A schedule separates two histories only if at
least one of their readings differs by more than $2\epsilon$: otherwise
the two boxes of possible readings intersect.

At $\epsilon<1$, just four of the 49 mixed reads suffice on their own:
$(s,t)=(4,6),(5,6),(6,4),(6,5)$. All four return $-3,-1,1,3$ in some
order. None makes it before tick 6. The two earlier forward delays
$\chi_1,\chi_2$ suffice by tick 3; allowing the hold on either side
gives both signs by tick 2 via $(1,2)$ and $(2,1)$. Neither earlier
schedule spends fewer than two observations.
At $\epsilon=1$ neighbouring intervals touch, for example both
$[-2,0]$ and $[0,2]$ contain zero. No single read on this menu now
suffices. Only $(2,6)$ and $(6,2)$ separate the two equal-sign histories
at this error, so at least one four-tick hold is needed. Keep $(2,6)$,
which returns $-2\sigma$, and add the current $(6,6)$ read
$2(\tau-\sigma)$; together they still separate at the deadline.

Count one frame alignment for a mixed sensor, $d$ coordinate-ticks
per held arrow per tick, and one observation per scalar read. Here $d$
is the raw arrow record size: seven in the ambient imaginary frame,
or three when a marked subspace chart is already shared. Put the decoder
at $Y$; if the inputs are remote, a mixed read brings an $X$ arrow
there while a local four-factor sensor sends its scalar result. Charge
one word per coordinate or scalar in this accounting, not one word per
mixed **output**:

| Schedule at $\epsilon<1$ | Alignment | Coordinate-ticks | Words to decoder | Reads |
| --- | ---: | ---: | ---: | ---: |
| $X_5,Y_6$ (or $X_6,Y_5$) | 1 | $d$ | $d$ | 1 |
| Both local four-factor reads, with their marked inputs already available | 0 | 0 | 1 | 2 |

Any successful mixed-only schedule must compare unequal times, since
the entire same-tick tape ties the two equal-sign histories. It needs
at least one alignment, one arrow-tick, one arrow transmission and one
observation, so no longer mixed-only schedule can lower those costs
under this deadline. With resident local probes, any schedule of two
or more reads is matched or beaten by the local pair: one local read
cannot separate both signs, and a mixed read already costs at least
one message. The local pair trades one more observation for avoiding
alignment and arrow storage. It does not assume free acquisition of
its marked inputs if those are not already present. Co-locating both
streams removes the listed transmission costs. This is a comparison
of the declared sensors, not a lower bound on bits for arbitrary
encodings of the four histories.
[Replay all mixed reads and both local controls](../../../examples/pump_entry/octonion/probes.rs):
`cargo test --locked --offline --features experimental --example pump_entry octonion_frame_one_tick_link`.

**When is the held arrow cheaper?** Let $a$ be the price of the shared
alignment, $s$ rent per coordinate-tick, $w$ the price per transmitted
word, and $m$ the price per observation, all nonnegative. Let $r$ be
the extra price of restoring that alignment after a reset through the
hold, zero when no reset intervenes. This presumes a calibrated
transform that still meets the same error bound. For $\epsilon<1$,
compare the one-tick hold at $a+ds+dw+m+r$ to the resident pair at
$w+2m$. Buy the hold only if

$$s<\frac{m-a-r-(d-1)w}{d}.$$

Equality is a tie; a nonpositive numerator gives no strictly cheaper
hold at nonnegative rent. Co-location sets $w=0$. For example, with
$d=3$, $m=6$, $a=w=1$, the tie is $s=1$ without a reset and $s=2/3$
if a known rebase costs one more. At $d=7$ with those same prices,
even a free hold loses.

**Check feasibility first.** Faster repetitions of the same-tick
reads at the available ticks never distinguish the equal-sign pair.
Measuring at new times would require a model for intermediate arrows.
An unalignable reset just before tick 6 invalidates all four one-read
winners; an earlier two-read schedule can still finish by tick 2 if
already armed and its decoded signs survive. At $\epsilon=1$ the
resident pair no longer qualifies either. A four-tick hold plus the
current read still works with a shared frame, but the one-tick price
comparison no longer applies.

## One half-turn aims an arrow; two orient a frame

For unit pure $n$ and pure $v$, split $v$ into components parallel and perpendicular to $n$. Conjugation by $n$ acts as
$$H_n(v)=nvn^{-1}=2(n\cdot v)n-v.$$
For a desired arrow direction $d\ne-k$, choose the axis $n=(k+d)/|k+d|$. Substitution gives $H_n(k)=d$. The unoriented axis is unique. If $d=-k$, every horizontal axis works. Thus viewing just the image of $k$ collapses a whole projective line of half-turn axes at one direction. This is a concrete map $\mathbb{RP}^2\to S^2$ on which a proposed inverse can be tested. For full rotors the map $q\mapsto qkq^{-1}$ has a circle of preimages above *every* direction. Right multiplication by $\cos t+k\sin t$ spins around the reference axis before aiming it and leaves its image fixed. That circle is a Hopf fiber. [Johnson's construction](https://nilesjohnson.net/hopf-production.html)

Take the first half-turn about $i$ and the second about $(i+j)/\sqrt2$. Their rotor product in application order is $-(1+k)/\sqrt2$, a $+90^\circ$ turn about $k$. Reverse the order and $-(1-k)/\sqrt2$ turns by $-90^\circ$. Both leave the normal $k$ fixed. Rewriting that reading in quaternion coordinates cannot tell the turns apart. Observing the transverse arrow $i$ can: it lands at $j$ or $-j$.

There is a short proof that this works for any rotation. Given $q=w+u$ on $S^3$, choose a unit pure $n$ perpendicular to $u$. The quaternion $s=q(-n)$ is pure because its real part is $u\cdot n=0$, and its norm is one. Now $q=sn$. At a generic target the initial axis can vary around a circle while the second follows it. This freedom explains how two continuous choices of unoriented axes, each two-dimensional, can produce the three-dimensional family of rotations. Restricting the choices to the three coordinate axes instead produces just the identity and three distinct half-turns in physical space.

## A half-turn that reads the Morph split

Take positive odds $m$, or equivalently two positive weights with ratio $m$. Set $a=m/(1+m)$ and $b=1/(1+m)$. Resolve a pure unit axis into the parallel and perpendicular components
$$n=\sqrt a\,k+\sqrt b\,(i\cos\alpha+j\sin\alpha).$$
The squared components are the *actual conserved shares* $a+b=1$. Perform the half-turn on $k$. Its resulting vertical coordinate and horizontal component are
$$H_n(k)=(a-b)k+2\sqrt{ab}\,(i\cos\alpha+j\sin\alpha).$$
The vertical coordinate is exactly Morph's centered difference, $z=a-b=\tanh((\ln m)/2)$. The horizontal radius is $\sqrt{1-z^2}=2\sqrt{ab}$. A height sensor alone can recover the odds by $m=(1+z)/(1-z)$ in exact arithmetic for $-1<z<1$. Longitude $\alpha$ is available in the full vector. The physical rotation angle is always $180^\circ$ in this encoding. It is the inclination of the **axis** that stores the scale. If the sensor saturates at a pole, inversion is ill-conditioned since $dm/dz=2/(1-z)^2$.

| Odds $m$ | Parallel budget $a$ | Height after the half-turn | Meaning |
| --- | ---: | ---: | --- |
| Unity | 0.500000 | 0 | The aimed arrow lies on the equator |
| Plastic | 0.569840 | 0.139681 | The vertical reading reconstructs $\rho$ |
| Golden | 0.618034 | 0.236068 | The vertical reading reconstructs $\phi$ |
| Reciprocal plastic | 0.430160 | −0.139681 | Swapping the two budgets reflects height |

This is also an explicit lift to $S^3$. Write a unit pair of complex amplitudes $(z_1,z_2)$ with $|z_1|^2=a$ and $|z_2|^2=b$. In one convention its Hopf image has complex horizontal coordinate $2z_1\bar z_2$ and height $|z_1|^2-|z_2|^2$. Relative phase sets longitude. A common phase cancels. For fixed positive shares the possible phase pairs form a torus in $S^3$. At unity it is the equal-radius **Clifford torus**. Its image is the equator on the output $S^2$. The quaternion equation $\operatorname{Re}q=0$ defines a different surface in $S^3$, the great two-sphere of pure rotors. Distinguishing the real part of a rotor from the height of its Hopf image explains how equal allocation and a physical half-turn can vary independently. [Hopf maps in complex coordinates](https://www.seas.upenn.edu/~jean/diffgeom-spr-I.pdf) · [Hopf tori](https://www.ugr.es/~crosales/papers/calibration_sphere.pdf)

In the projective chart $z_2\ne0$, the complex ratio $z_1/z_2$ has modulus $\sqrt m$. Changing log odds by $t$ can be implemented by multiplying $z_1$ by $e^{t/4}$ and $z_2$ by $e^{-t/4}$ and then normalizing. The odds multiply by $e^t$, and two such updates compose by adding $t$. This action supplies a specific interface from the scalar kernel to the Hopf sphere. A host that can observe only height has no need to retain common phase. A host that composes rotors and later measures frame twist can have a reason to retain it.

## Repeating golden and plastic

At a common azimuth, the [pair axis](paired-turns.md#what-changes-when-the-observer-changes) returns after every pair. After 64 pairs the north arrow and frame [miss by about $0.014171^\circ$](paired-turns.md#a-pair-is-two-reflections-on-one-meridian). Change only the relative azimuth for [three revolutions in 64 pairs](paired-turns.md#azimuth-closure): the frame returns exactly but the signed rotor is $-1$. The [scaled orbits](paired-turns.md#what-do-the-scaled-orbits-measure) answer a different question: golden gives unit orbit radius, plastic unit distance to the orbit plane.

## A local cubic measurement on the round three-sphere

Take a round $S^3$ of curvature radius $A$ and let $s$ be geodesic distance from one point. Writing its embedding as $A(\cos(s/A),\sin(s/A)n)$ gives a distance sphere of ordinary radius $A\sin(s/A)$ in the transverse three coordinates. Its area is $4\pi A^2\sin^2(s/A)$. Integrating from 0 to $s$ gives
$$V(s)=2\pi A^2s-\pi A^3\sin(2s/A)
=\frac{4\pi}{3}s^3\left[1-\frac{s^2}{5A^2}+O((s/A)^4)\right].$$
The leading volume is cubic, exactly as in flat three-space. The **fifth-order correction** distinguishes positive curvature from the Euclidean model. A half-sphere has volume $\pi^2 A^3$ and a full three-sphere $2\pi^2 A^3$. The three-sphere has no boundary itself. A hemisphere chosen as a domain has a two-sphere boundary on which a golden area allocation can be defined.

For the uniform hemisphere let $\chi=s/A\in[0,\pi/2]$. Its radial percentile is $F(\chi)=(2\chi-\sin 2\chi)/\pi$. Use that percentile instead of a Euclidean $r^3$ when applying the two-camera recursion; the posterior-matching and conservation proofs go through. In the stereographic coordinate at $|p|=1/2$ the Haar-volume fraction is more than twice the flat volume fraction at radius $1/2$ ([both figures](../identities/ball.md#π-enters-once-per-turned-plane-and-cancels-from-shares-of-one-flat-ball)). A pointwise stereographic bijection by itself does not preserve a uniform prior. That numerical difference is one practical way to tell which three-dimensional geometry a host is measuring.
