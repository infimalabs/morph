# What the seven-dimensional picture would mean

Two operations in this project go by the name “projection.” The camera follows a bulk point's radius or symbolic address onto an exterior sphere. Stereography represents a sphere in a flat coordinate chart. The Witting configuration introduces a third operation, identifying vectors on the same projective ray. The amount of information lost depends on which map is actually applied.

The cubic examples below test what a specified map retains: exact recovery on a bounded box, or a collision after rounding. Neither a perfect round trip nor a few chosen charge tapes are convincing evidence of performance on changing measurements.

[Equal-area bands and the antipodal control](../response.md#from-an-interval-to-a-sensor-decision) distinguish a sphere’s surface measure from a pair of points’ repulsive energy.

## The centered split is stereography

Let $m=w+v$ be a complex number, quaternion, or octonion, with real part $w$ and pure imaginary part $v$. Define $a=m(1+m)^{-1}$ for $m\ne-1$. Conjugating the denominator gives an identity valid in all three algebras,

$$a=\frac{m+|m|^2}{|1+m|^2},\qquad 2a-1=\frac{|m|^2-1+2v}{|1+m|^2}.$$

Each operation in this identity takes place in the span of $1$ and the particular imaginary direction of $m$. That span is a copy of the complex numbers for every nonreal $m$. This explains why the inverse $m=a(1-a)^{-1}$ works even when the ambient multiplication is nonassociative. For $|m|=1$, $X=2a-1=v/(1+w)$ is pure. Inverting this chart gives $m=(1-|X|^2+2X)/(1+|X|^2)$. This is classical stereographic projection from $-1$. The map sends the identity to zero and inversion on the unit sphere to $X\mapsto-X$. In the quaternion rotation convention $X=\hat n\tan(\theta/4)$, the modified Rodrigues parameter. Recovering it from a conserved split is an interpretation of an existing formula. [Shuster, *A Survey of Attitude Representations*](https://malcolmdshuster.com/Pub_1993h_J_Repsurv_scan.pdf) · [Baez, *The Octonions*, §2](https://arxiv.org/abs/math/0105155)

| Input interpreted as | Centered output | Information kept |
| --- | --- | --- |
| Unit complex ratio | A point on the imaginary axis | Every finite chart point recovers its input |
| Unit quaternion | A pure quaternion, with three real coordinates | One-to-one on the sphere away from the pole |
| Physical rotation | A pure quaternion of norm at most one, with antipodal boundary points identified | Hemisphere convention divides out the double sign of a rotor |
| Unit octonion | A pure octonion, with seven real coordinates | One-to-one on the unit 7-sphere away from the pole |

The third row uses a property specific to rotations of ordinary space. Unit quaternions form a group, and conjugation on the three imaginary coordinates gives all rotations, with kernel $\{1,-1\}$. The unit octonions form a Moufang loop. Three general factors require a specified bracketing. Unit octonions up to sign have seven parameters, whereas $\mathrm{SO}(7)$ has 21. Octonion automorphisms form the group $G_2$ and preserve multiplication. For an elementary control, take the proper seven-dimensional rotation which changes the signs of two coordinate axes $e_1,e_4$ and fixes the others, with $e_1e_2=e_3$. It takes $e_1e_2$ to $e_3$, while the product of the rotated inputs is $-e_3$. A seven-coordinate chart needs only Euclidean geometry. An octonion product adds a testable extra structure. [Baez, §§2 and 4](https://arxiv.org/abs/math/0105155)

A real-coefficient polynomial evaluated at one quaternion or octonion also stays in one complex slice. The nonreal plastic roots $x\pm iy$ consequently lift to $x+yh$, where $h$ is any unit imaginary direction. That set is a 2-sphere in the quaternions and a 6-sphere in the octonions. Its radius and the real positive plastic scale remain fixed. Multiple directions matter when subsequently combining inputs from different slices.

### Can the nine scalar actions supply the sphere and its pole?

**Unity can be the pole of a reversible representation. It need not be a ninth dimension.** A unit octonion $P=(w,v)$ has eight real coordinates with one constraint $w^2+\lVert v\rVert^2=1$. It is on the seven-dimensional *sphere* $S^7$, not in the seven-dimensional *ball* $B^7$. The ball includes its interior and has boundary $S^6$. For a pole $p=+1$ or $-1$, use

$$X=\frac{v}{1-pw},\qquad P=\frac{(p(\lVert X\rVert^2-1),\,2X)}{1+\lVert X\rVert^2}.$$

Exactly one point is omitted: $P=(p,0)$. One explicit infinity tag completes the chart; the opposite pole has $X=0$. At $P=(3/5,(4/5)e_1)$ the two charts read $2e_1$ and $e_1/2$ for **the same point**. Unity as an *action* is not missing: for any positive factor $m$, the dilation $X\mapsto mX$ fixes both zero and infinity; $m=1$ fixes everything. This construction represents composition and undo faithfully on a marked nonpole ray. It works on a one-dimensional chart too: it does not select seven dimensions.

**Label test.** The five cubic charges give four distinct inverse pairs and unity. They are not a multiplication table: $\phi^2>2.59$ exceeds every single named factor (the largest is below $2.23$). Products of scalar actions commute and associate. Assign unity to the $+1$ pole and the four pairs to $\pm e_i$ in the chart, $i=1,\dots,4$. This preserves reciprocation as conjugation, and both charts recover all nine labels with their pole tag. Assign the same pairs instead to $\pm i e_1$ for integer $i=1,\dots,4$. Again all nine round-trip, yet the first placement puts eight labels at real height zero and the second puts only two there. Neither geometry follows from the labels. Nor does the octonion product: $e_1e_2=-e_2e_1$ for distinct imaginary basis units, whereas the scalar labels commute.

The $E_8$ lattice is a discrete set with a specified metric and integrality conditions; its 240 shortest vectors are one shell. The [root-pole counts below](#one-finite-configuration-worth-actually-counting) test those stronger assumptions, not just inverse pairing. A choice of axes, multiplication table and lattice can realize a model; they are extra input until some observation predicts them.

**Does only a flip show?** Fix a traveler at $9/20$ on a labeled interval. An outside reader reports the two lengths without labels. Swapping labels at a cut of $2/5$ leaves the outside reading unchanged but changes the traveler's label from B to A. At $1/2$ even the *named lengths* remain equal after swapping labels; the traveler still sees A become B. Conversely, sliding the cut from $2/5$ to $1/2$ without relabeling also changes B to A and this time changes the outside lengths. A single change of label is not evidence that a flip caused it.

A height-only reader misses conjugation everywhere; a direction-sensitive reader distinguishes it away from the poles. Doubling the chart radius at the example point changes height without a flip ($3/5\to15/17$), and no dilation moves a traveler at the exact pole. Near $+1$ the chart radii 100 and 101 differ by one, but the squared chord distance is only $2/51015101$. Coordinate gain is not evidence of a large intrinsic displacement. A claim of maximal sensitivity needs a perturbation metric, an observable and its resolution.

## Several ways seven can occur

The earlier radial construction of dimension $2\pi$ used a Cantor family of radii in an ordinary **seven-dimensional ambient space** with one full 6-sphere at every retained radius. Its pictured central planar section has dimension $1+(2\pi-6)$. Equipping that ambient $\mathbb R^7$ with an isometry to the imaginary octonions is possible. Its purely radial density and its rotations leave many choices for the octonion multiplication compatible with the same measurements. [Original construction](../phase/README.md)

A single $S^7$ has several concrete models. The unit octonions in $\mathbb O$ give its stereographic chart in $\operatorname{Im}\mathbb O$. A unit vector in $\mathbb C^4$ gives the same round sphere, and quotienting by a common complex phase gives $\mathbb{CP}^3$, with circle fibers. A unit pair in $\mathbb H^2$ also gives $S^7$, and its quaternionic Hopf map goes to $S^4$, with $S^3$ fibers. For a normalized pair $(x,y)$ the components of one Hopf convention are $(|x|^2-|y|^2,2x\bar y)$. The output has norm one because $(A-B)^2+4AB=(A+B)^2$. The octonionic Hopf map instead starts with a unit pair in $\mathbb O^2$, so its domain is $S^{15}$ and its target is $S^8$, with $S^7$ fibers. Unlike the stereographic round trip, each Hopf image forgets a whole fiber. In the octonionic case an arbitrary simultaneous right multiplication of both entries need not preserve the image; the familiar quaternion group-action argument uses associativity. [Dray and Manogue, Hopf bundles](https://sites.science.oregonstate.edu/coursewikis/GO/book/go2/hopfn.html)

### Does a saturated area tell us which plane is occupied?

**Yes in three channels, not in seven. In five, the direction decides.** The distinction comes from what the receiver saves. Keep the [signed area of every pair](../recursive/dimension-dial.md#a-quadratic-three-ball-shadow-of-the-six-sphere) and a nonzero area table already spans the occupied plane. Here the receiver combines those entries into **one vector** before choosing any outside measurements.

Take one coherent signal $z=u+iv$ of unit total power. Mark the channels as orthogonal imaginary octonion axes, and fix the multiplication table. Save
$$Q=2u\times v,\qquad x\times y=\operatorname{Im}(xy).$$
Equivalently, weight each signed pair area $2(u_i v_j-u_j v_i)$, $i<j$, by the cross product of its two axes and sum. A common phase rotates the pair $(u,v)$ but leaves $Q$ unchanged. An independent phase reference can read a signed scalar projection of $u$ on the same held signal. A reference turning with the pair cannot reveal that turn.

Saturation means $|Q|=1$. Since $|Q|\le2|u||v|\le1$, the arrows $x=\sqrt2u$ and $y=\sqrt2v$ are then orthonormal. In the quaternion algebra they generate, $Q=xy$ and $y=Q\times x$. Conversely **any** unit $x\perp Q$ works provided both $x$ and $Q\times x$ lie in the allowed channels. These identities use [ordinary octonions and alternativity](https://arxiv.org/abs/math/0105155), not the split product.

| Allowed channels | Possible $x$ at fixed saturated $Q$ | Outside scalar readings needed in the worst case |
| --- | --- | ---: |
| Three imaginary axes of a quaternion algebra | Unit circle in the plane normal to $Q$ within those axes | 2 |
| Five, omitting orthonormal axes $a,b$ | Unit circle, except on the sphere below | 2, or 4 on that sphere |
| All seven | Unit sphere in the six-space $Q^\perp$ | 6 |

**The five-channel switch.** Retain all seven outputs, including components along the omitted inputs. Put $c=a\times b$, $H=\operatorname{span}(a,b,c)$ and write $x=\alpha c+p,\ y=\delta c+r$ with $p,r\in H^\perp$ in the imaginary space. Multiplying by $c$ preserves this four-space, while $p\times r$ lies in $H$ by the [quaternion doubling rule](https://math.ucr.edu/home/baez/octonions/node5.html). So the component of $Q$ outside $H$ gives an arrow **in the signal plane**:
$$Q_\perp=c\times(\alpha r-\delta p),\qquad c\times Q_\perp=\delta x-\alpha y.$$

The squared length of this arrow is $|Q_\perp|^2=\delta^2+\alpha^2$. If nonzero, normalize it. It and its cross product with $Q$ give a basis of the plane. If $Q\in H$, both coefficients vanish. Every unit $x$ in the four-space now works since multiplication by $Q$ preserves it. Even perpendicular planes can agree.

There is no stable choice of plane across this switch. For any unit $p\perp H$, let $Q=c\cos\theta+p\sin\theta$. For small positive $\theta$ the plane contains $c\times p$ and tends to $\operatorname{span}(p,c\times p)$ as $\theta$ falls to zero. Different approaches to the same $c$ give different planes. Keep two independent columns of the original area table if the direction is unresolved.

The counts are sharp. Measure $x$ along a basis of the remaining space, then recover $y$. With fewer signed linear readings, follow the branch on which every answer is zero. A unit vector and its negative still fit, even if each probe depends on earlier answers. This counts real readings, not reference sources.

[Exact replay](../../../examples/pump_entry/octonion/probes.rs): `cargo test --locked --offline --features experimental --example pump_entry saturated_area`.

### Can a plastic step reveal the missing phase?

**Two copies cannot. A vector and its dual can, up to a simultaneous sign.** Start with the saturated three-channel pair above. Apply $T(a,b,c)=(b,c,a+b)$ to both arrows. This commutes with rotating the pair by a common phase, so no later area can distinguish those rotations.

Change the meaning of the second arrow. Adjoin a fixed fourth axis to the plastic three-space. Its [eight even exterior coordinates](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) are a scalar, three faces containing the new axis, three complementary faces and a four-volume. With **Zorn's split product**, the two triples move by $T$ and $T^{-\mathsf T}$. This preserves multiplication; it cannot preserve the ordinary octonion norm since $T$ has a growing eigenvalue. The extra axis and product are choices.

Use a fixed Euclidean frame to identify the dual with a vector and read $2x\times y/(|x|^2+|y|^2)$. This is an **outside measurement**, not the split norm. For example $(e_1,e_3)$ and $(e_3,-e_1)$ differ by a quarter turn of phase. Both start at $Q=-e_2$ and both give $-e_1$ after two copies of $T$. As split elements $(0,x,y,0)$ both square to zero, yet after one paired step they read $-e_1$ and $-2(e_1+e_3)/3$. Do not discard the phase before deciding which law will act.

**One more direction suffices if we choose when to read it.** Put $P=Q^\perp$, $A=T^j$, $S=A^{-\mathsf T}$. The new arrows $Ax,Sy$ stay perpendicular since their pairing is unchanged. Their observed normal $n$ gives two linear conditions on the old $x$:
$$n\cdot Ax=0,\qquad n\cdot S(Q\times x)=0,\qquad x\in P.$$
If $AP\ne SP$, at least one condition cuts the plane to a line: otherwise $n$ would be normal to both planes. Unit length leaves just the two signs, indistinguishable by any area. One signed outside reading along that line selects the sign.

If $AP=SP$, even the new radius is blind. In that common plane $Sy$ is perpendicular to $Ax$ and pairs to one with $Ay$. Thus $|Ax|/|Sy|$ is the area gain of $A$ on $P$, independent of phase, and $Ax\times Sy$ has the direction of $Ax\times Ay$.

The planes agree exactly when $Q$ is an eigenvector of $G_j=A^\mathsf T A$, since $A^\mathsf T$ sends the two planes to $G_jP$ and $P$. Every fixed time has blind directions, but the first two share none:
$$G_1=\begin{pmatrix}1&1&0\\1&2&0\\0&0&1\end{pmatrix},\qquad
G_2=\begin{pmatrix}1&1&0\\1&2&1\\0&1&2\end{pmatrix}.$$
The first has eigenvectors along $e_3$ or $(a,b,0)$ with $b\ne0$; the second moves each out of its line. Choose the tick with larger $|Q\times G_jQ|$ from the initial reading. This avoids exact blindness but gives no error guarantee for a noisy instrument.

[Exact paired-step replay](../../../examples/atlas/frame.rs): `cargo test --locked --offline --features experimental --example atlas saturated_area`.

## One finite configuration worth actually counting

The [Witting construction](../../math/ladder/lattice.md#one-third-turn-gives-four-complex-coordinates) supplies this camera's unit-normalized $E_8$ shell on $S^7$; identifying its vertices does not specify an [octonion multiplication](https://math.ucr.edu/home/baez/octonions/integers/).

Choose any root as the real identity direction, its opposite as the stereographic pole, and sample the other root vectors with the centered split. For a unit vector making real inner product $w$ with the chosen identity, $|X|^2=(1-w)/(1+w)$. Exact enumeration gives the following camera-independent prediction.

| Real inner product $w$ | $+1$ | $+1/2$ | $0$ | $-1/2$ | $-1$ |
| --- | ---: | ---: | ---: | ---: | ---: |
| Root count | 1 | 56 | 126 | 56 | 1 |
| Stereographic radius | 0 | $1/\sqrt3$ | 1 | $\sqrt3$ | Pole |

The counts hold for all 240 choices of root pole. They depend on aligning the projection to a root. A generic pole has a different set of latitudes. This gives a finite reference standard for testing a seven-coordinate stereographic implementation and an example of what the two camera operations *could* test in a different model. The existing ball experiment samples continuous three-dimensional volume.

Golden numbers have a documented route to $E_8$ through the binary icosahedral group and the icosian ring with quaternion coefficients in $\mathbb Q(\sqrt5)$. In the Moody–Patera construction, recording the two number-field coordinates of each of four quaternion components supplies eight rational coordinates and a lattice. A fivefold rotation also yields $2\cos(\pi/5)=\phi$. The plastic number lies outside both the golden field and the real parts obtained as $2\cos(2\pi k/n)$ with integers $k,n$. Every algebraic conjugate of such a cosine expression is real. Plastic's irreducible cubic has two nonreal conjugates. This excludes one particular proposed mechanism for generating plastic from a finite rotation. An independently specified characteristic polynomial of another operation could still generate plastic. The root-shell stereographic radii above select neither of the two morphic scales. [Moody and Patera, *Quasicrystals and icosians*](https://doi.org/10.1088/0305-4470/26/12/022) · [Baez, *From the Icosahedron to E8*](https://arxiv.org/abs/1712.06436)

### Seven centers on one root plane

Six equal disks can touch a seventh in the plane. Neighboring contact directions must be at least $60°$ apart, and a regular hexagon attains equality. This configuration occurs on an $A_2$ root plane inside $E_8$. Keep just the first complex coordinate of each unit Witting vertex. Exactly six roots lie in the plane. Together with the origin they form seven possible centers at minimum separation one. Projecting all 240 roots gives **13** disk locations. The origin receives 72 roots, six vertices at radius $1/\sqrt3$ receive 27 each, and six at radius one receive one each. A center reading thus leaves 72 compatible source roots. The ambient kissing number is 240 in $\mathbb R^8$. The unit sphere $S^7$ also admits seven independent tangent fields everywhere via octonion multiplication. This counts directions in a continuously chosen frame. In the Witting coordinates the 24 axial roots give 18 origins and six singletons here. Of the 216 three-coordinate roots, 54 omit this coordinate and 162 contribute to the six inner sites equally by phase symmetry. [Odlyzko and Sloane on kissing numbers](https://neilsloane.com/doc/Me66.pdf) · [Adams on vector fields on spheres](https://www.math.ens.psl.eu/~benoist/refs/Adams.pdf)

If the root is uniform and both ends know its exact disk location, a source with access to the root identity can send its local index. Within a fiber of size $n$, a $b$-bit supplement allows at most $\min(n,2^b)$ correct guesses, achievable by a fixed codebook. With two bits the best mean success rate is $(4+6\cdot4+6)/240=34/240$. An outer vertex needs zero extra bits for certain identification, an inner vertex needs five, and the center needs seven. On the 72-way center fiber a [fresh equator](center-roots.md#one-trip-through-the-third-ball) shows four regular 18-gons. A [two-bit basis reply](center-roots.md#a-four-way-reply-whose-pieces-all-have-the-same-shape) records one of four congruent unions of three hexagons.

<a id="what-could-the-missing-3-and-3-mean"></a>

### What changes when charge reaches ±3?

Charge selects a cubic, power selects an iterate, and a disk contact counts neighbors. Their integer labels do not have the same units.

**Charge: seven samples, thirteen scalar actions.** Keep the [shipped domain](../../proofs/cubic.md) at $-2\le q\le2$; for this calculation only, extend the same positive real solution $r^3-qr=1$. At $q=-3$ it gives $r=0.322185355\ldots$; at $q=+3$ it gives $r=1.879385242\ldots$. They are neither equal nor reciprocal. Neither is a transition of the positive branch: $q=r^2-1/r$ increases strictly for every $r>0$. The discriminant $4q^3-27$ changes sign **between** charges one and two, where the other two roots meet at a negative value.

There is an exact count without comparing rounded decimals. Seven integer charges times two orientations give fourteen labels. Forward roots at different charges cannot coincide. For a forward root at charge $q$ to be the reciprocal of another forward root at integer charge $p$, substitution requires $p=-q/r$. Unless $q=0$, that makes $r$ rational. A rational root of the monic integer cubic with constant $-1$ must be $1$ or $-1$; the positive one requires $q=0$. Thus only the unity labels coincide, giving **thirteen** distinct factors. This argument works for any finite set of integer charges containing zero; there is no seven-charge ceiling.

**Triple angle: when is a real coordinate enough?** Write $z=e^{i\theta}$ and $x=z+z^{-1}=2\cos\theta$. Then $x^3-3x=z^3+z^{-3}=2\cos(3\theta)$. Taking $\theta=\pi/9$ gives $2\cos(\pi/3)=1$, so **$r=2\cos(\pi/9)$ is exactly the positive scale at $q=3$**. In the known forward family, that one real number suffices to recover the charge, the cubic, and hence its set of roots. It is not a lossless record of a directed phase: $\theta$ and $-\theta$ give the same $x$. Retaining only $x^3-3x=1$ loses more: $20^\circ$, $100^\circ$ and $140^\circ$ produce three distinct real roots with the same output. Selecting the positive root resolves that ambiguity for a scale. No circle packing is needed for the identity.

| Other reading of “three” | What survives the observation? |
|---|---|
| Power index $k$ in $a^k$ | $\phi^2=\phi+1$ and $\rho^3=\rho+1$ give $1=\phi^{-1}+\phi^{-2}=\rho^{-2}+\rho^{-3}$. To display the exponents of **both identities and their divided forms** on a symmetric integer dial, $[-3,3]$ is the smallest such range. It is not the largest allowable range. For either base $a>1$, $a^{-3}$ and $a^3$ are different. [Counting clocks](../recursive/renewal.md#which-clock-does-a-recursion-use) |
| Signed steps on a six-position circle | $-3\equiv+3\pmod 6$. From one start the two half-laps reach **one** opposite vertex by opposite paths. The seven step labels from −3 to +3 yield six endpoints, not seven. An endpoint-only read loses the direction. |
| Signed changes of a worker setting | The [response replay](../recursive/response.md) has five grades $0,\pm3,\pm6$ or seven grades $0,\pm2,\pm4,\pm6$ in doubled units. Adding grades re-spaces the same range; it removes ±3 in this example. Opposite commands are not identified modulo a turn. |
| Centers of equal non-overlapping disks touching one equal central disk | Neighbor centers lie at distance $2R$ from the center. Two separated by angle $\alpha\le\pi$ have distance $4R\sin(\alpha/2)$, which must be at least $2R$. Adjacent directions must therefore be at least $60^\circ$ apart. Six fit exactly; **seven includes the central disk**, not seven neighbors. Coincident projections need not satisfy this separation at all. |

Number the six neighbors around a regular hexagon, and the six-position circle is a useful model for stepping **around its rim**. Its zero step stays on the starting neighbor, not at the center. An extra choice can name the center, but that is an added rule, not a correspondence supplied by the cubic or a maximum feedback depth.

### What do the other two roots do at each charge?

For each integer charge from −3 through +3 solve the two displayed cubics. For each root $m$ the modulus and argument give the gain and angle, and the centered split is $(m-1)/(m+1)$. At $m=-1$ this last read has a pole.

| Seed charge | What changes? |
|---|---|
| −3, −2, −1 | One positive scale below one. The other two roots form a conjugate pair: repeated multiplication by either turns and expands. Their moduli are about 1.762, 1.485 and 1.211 respectively. |
| 0 | All three roots lie on the unit circle, but only one **is** unity. The other two turn by opposite thirds of a revolution. |
| +1 | The positive scale is plastic, about 1.324718. Multiplication by either conjugate now turns and contracts: its modulus is about 0.868837. |
| Between +1 and +2 | The conjugates meet on the negative real axis and separate into two real roots. The positive scale does not merge. |
| +2 | The cubic factors as $(m+1)(m^2-m-1)$. Its roots are golden, negative inverse golden, and $-1$. Only $-1$ is a pole of the split. |
| +3 | All three roots are real, and **none is a pure rotation**. They are the traces $2\cos\theta$ for $\theta=20°,140°,260°$. It is $e^{i\theta}$, not its trace, that has unit modulus. |

**What is exact.** The product of the three roots is one by the constant term. While the other two are conjugates, their common modulus is therefore $1/\sqrt r$, where $r$ is the positive root. At a merger, the cubic and its derivative both vanish: $q=3m^2$ and $m^3=-1/2$, hence $q^3=27/4$. The discriminant $4q^3-27$ changes sign there. Substituting $-1$ into $m^3-qm-1$ gives $q-2$, so the split's pole occurs at exactly one charge.

**Changing which power carries the charge.** If $m$ solves the seed equation at **$-q$**, then $x=1/m$ solves $x^3=qx^2+1$. That accounts for the entire second table: the product stays one; reality and unit modulus are preserved at the reflected charge; growth and decay exchange; and $C(1/m)=-C(m)$ wherever defined. The merger moves between −2 and −1 and the pole moves to −2. At +1 the positive root is **supergolden**, about 1.465571, not plastic; its conjugates have modulus about 0.826031. These are statements about roots and their powers, not evidence that a throttle should add a station or a level.

### Can −3 be an entry into a phase-only mode?

**Yes as a sensor view; no as a unit-modulus root of the seed cubic.** At $q=-3$, a real coefficient state has one direction that contracts by $r=0.322185355$ per step. In the conjugate-plane coordinate the upper root $z$ turns by **+95.246364°** and multiplies radius by **1.761761449**; the lower root turns the other way. Four steps multiply radius by 9.633596. The whole map preserves oriented volume, $r|z|^2=1$, **not** length or pressure. A genuine rotation is available: use $z/|z|$ on the plane. This normalization is a choice of what to carry; it is not the raw station. At $q=0$, by contrast, the conjugates already have unit radius.

On coefficients the charge-$q$ step is $(a,b,c)\mapsto(c,a+qc,b)$, with integer inverse $(X,Y,Z)\mapsto(Y-qX,Z,X)$. Every known charge sequence therefore admits exact reversal in reverse order. Merely setting the dial back is not that inverse. The shipped charge range remains $[-2,2]$.

**What the phase sensor can do.** In the fixed −3 frame, write $P(t)=a+bt+ct^2$. Its two readings are a signed real coordinate $P(r)$ and a complex plane coordinate $P(z)$. While −3 is held they evolve independently, multiplying by $r$ and $z$ respectively. Once a nonzero $P(z)$ is observed, its angle alone suffices to predict its next turn. This deliberately forgets amplitude: starts $(1,0,0)$ and $(2,0,0)$ have identical observed angles throughout the tape, but finish with radii **27.181115 and 54.362229**. Inverting a unit rotation recovers the previous *angle*, not the original signal.

**Why exit can need an extra reading.** On real coefficient states, $K=(1/r,r,1)$ has polynomial $(t-z)(t-\bar z)$: it is nonzero, but its plane reading is exactly zero. There is no phase on that line. Add $K$ to $(0,1,0)$ and the two states have the *same whole plane reading*, not just the same angle. Change the charge once to +1 and keep observing in the original −3 frame: their angles now read **−169.507273° and +119.806768°**. The changed update feeds a previously invisible direction into the measurement. No reader of the old plane alone could predict both.

**Return ticket:** in addition to angle, retain the plane radius and the signed axial reading, in the same frame. Radius zero encodes a zero plane component without needing an angle. Given $P(r)$ and $P(z)$, a real polynomial of degree at most two is unique: conjugation supplies its value at the third, distinct root. That's **two extra real coordinates**, not two bits; it excludes quantization and noise. Phase is therefore a useful reduced state for continued turning. The *observation* can be one-way; the full transition is not.

### What can three sensors read at +3?

At +3 the same companion step has **three real gains**: $+1.879385242$, $-1.532088886$, and $-0.347296355$. A negative gain reverses a nonzero reading's sign every tick. Two ticks restore its sign, **not its amplitude**: one of those channels grows, the other shrinks. Their product with the positive gain is one. This is conservation of oriented volume, not of the length of a signal. Unlike the −3 conjugate plane, there is no rotating eigenplane here. The $20°$ phasor below generates a root by its real trace; conjugating it reverses the auxiliary angle but leaves that root unchanged. Neither phasor is a gain of the companion map.

For each root $r$ the sensor reads $y=P(r)$ in the same fixed +3 frame, including while the charge changes. When +3 is held, each forward step multiplies $y$ by $r$; its inverse divides by $r$. What a caller can keep:

| Reading | What survives a held +3 step and its inverse | What the reader loses |
|---|---|---|
| One signed amplitude | Sign and magnitude of this channel, including zero. | Other real-coefficient directions can be invisible until a charge change. |
| All three absolute amplitudes | Each magnitude scales by $\lvert r\rvert$ forward and its reciprocal backward. | A state and its negative remain indistinguishable on **any** charge tape. |
| All three signs | The two negative-gain channels alternate when nonzero. Zero stays zero at held charge and has no orientation. | A state and twice that state have identical signs. Forward and backward both flip the negative channels: parity alone does not tell time direction. |
| All three signed amplitudes | Unique real polynomial $P$ of degree at most two by interpolation, also when a reading is zero. | No coefficient is discarded in exact arithmetic. Returning to an earlier state still requires the charge history. |

**Why the exit matters.** For an arbitrary next charge $q$, the old +3 reader sees $y'=ry+(q-3)cr$, where $c$ is the quadratic coefficient. Compare the zero polynomial with $P(t)=t(t-r)$ for the positive root. Both give zero on that channel through two +3 steps. One −3 exit gives **0 versus −33.828934** on the same reader. This collision is for real coefficients. With integer coefficients and *exact algebraic* output, even one $P(r)$ uniquely encodes the triple: the cubic has no rational root and hence no nonzero rational polynomial of lower degree vanishes at $r$. That is not a promise about a finite-precision sensor.

Each charge step has an integer inverse, so applying the inverses in reverse order restores every integer coefficient frame exactly. This is multiplication in the cubic frame, not the [driven Newton update](../phase/pump/drive.md); its reversibility says nothing about Newton basins.

#### How many bits does that one reading cost?

An exact algebraic value and a finite sensor word are different promises. Run `cargo test --test research_witnesses rounded_mode_needs_more_bits_than_a_direct_index`. Keep the positive +3 reader $P(r)=a+br+cr^2$ but give the caller only a bin number. Assume known integer bounds $|a|,|b|,|c|\le B$. The bins have equal width on $[-7B,7B)$, with each boundary assigned to the bin on its right. This range includes the whole box: $1+r+r^2<7$. The command encloses every value using rational bounds on $r$ and $r^2$ and requires both ends to give the same bin. No decision rests on a rounded floating-point root.

| Coefficient bound $B$ | Possible triples | Bits to index a triple directly | First collision-free uniform read | Distinct bins used at one fewer bit |
|---:|---:|---:|---:|---:|
| 1 | 27 | 5 | 7 bits | 23 |
| 2 | 125 | 7 | 11 bits | 123 |
| 4 | 729 | 10 | 12 bits | 634 |
| 8 | 4,913 | 13 | 16 bits | 4,805 |

The direct index numbers the triples in a known order; it attains the counting lower bound without sensing $P(r)$. The uniform reader spends some codes on empty intervals while close readings still collide. Adding a bit halves every interval, so the failed preceding row of bins and the successful enumeration certify the minimum for **this range and binning**. A collision-free code determines the original triple by lookup over the box, not by an unpriced infinite-precision inverse.

**A changed question exposes the loss.** At $B=2$, retain seven bits with the same range $[-14,14)$ before and after the next command. The states $(-2,2,-2)$ and $(2,-2,-1)$ both give bin **39**. Holding +3 for one tick gives bin **18** for both. Instead switch directly to −3 from those same starting states: the still-fixed +3 reader gives **121** for the first, **70** for the second. None of these readings hits a rail; the experiment does not clip. Recording bin 39 cannot tell the caller which next bin to expect on that switch. A *new measurement* can tell those two cases apart; it doesn't retroactively make the original sensor lossless. This prices storage at one snapshot, not read noise, lookup memory, or an unbounded history.

### Can a unit complex number carry an unacted fraction?

**Yes, if the fraction is a phase modulo one turn.** At charge $q=3$, let $z=e^{i\pi/9}$. Its real trace $r=z+z^{-1}$ gives the positive cubic scale but does not distinguish $z$ from its conjugate. The unit number distinguishes the two *endpoints* at $+20°$ and $-20°$; it does not record the path or the number of laps. Here $z^3$ is one positive hexagon step, $z^9=-1$ and $z^{18}=1$. “Unit” means magnitude one, not purely imaginary. A purely imaginary argument cannot solve this real cubic: its cube minus three times itself has zero real part, not one.

**Which pole?** For a split input $m$, the centered coordinate is $2m/(1+m)-1=(m-1)/(m+1)$. On the unit circle it is $i\,\operatorname{Im}(m)/(1+\operatorname{Re}(m))=i\tan(\theta/2)$ away from $m=-1$. At $q=2$, $(-1)^3-2(-1)=1$: a **negative** cubic root is precisely the excluded split input. Thus the chart and split have the *same denominator zero at the same input*, not a singularity of the positive scale. At $q=3$ neither $r$ nor its phasor $z$ is that pole. Nine steps of this phasor can **reach** the pole without its length ever diverging. The next nine return to unity. Neither charge is a command to widen Morph's default.

Run `cargo run --offline --release --example phase_leftovers`. The [trial](../../../examples/phase_leftovers.rs) uses exact integer pairs $a+b\omega$, where $\omega^2+\omega+1=0$. Multiplication by $1+\omega$ advances one sixth-turn. Three steps in either direction give $(-1,0)$. Multiplying phases adds angles modulo a turn; adding vectors measures alignment. The fractions $1/6$ and $5/6$ average to $1/2$, but their vectors sum along the positive real axis: the shorter arc is centered at zero.

Six sites each report an endpoint per tick. A shared positive shift of one sixth at every site is sub-unit locally but sums to one turn. Each detector gets the **same consecutive endpoints**. One subtracts raw representatives in $[0,1)$; one subtracts modulo one and chooses the shortest signed step; one adds the six relative vectors $z_{\rm new}\overline{z_{\rm old}}$. For allowed steps $-1,0,+1$ sixths the vector's $\omega$ coefficient is exactly the signed step, so the last two detectors agree *on every reading*. A scalar label in $\{0,\ldots,5\}$ can be lossless here; the naive readout, not the storage type, loses.

Across all 64 interior starting panels, all three detect the common pulse on its first tick. Near the wrap, raw subtraction detects **1/64** such pulses; the wrapped fraction and vector both detect **64/64** immediately. On a lasting change raw subtraction eventually detects all, with mean delay $63/64$ of a tick. On canceling changes it gives 22 false alarms where the other two give none. These are exact counts on constructed panels, not estimates from independent field trials.

#### How many whole turns did the sites make?

The same command prints a counterexample: after six ticks, six sites that stayed still and six sites that each advanced a sixth-turn per tick give **identical final points**. Their signed totals are zero and six full turns. The points encode position within a turn, not distance traveled or net winding.

**For a snapshot, one shared signed counter suffices for the total**, but not for who moved. Starting at zero, write each site's displacement in sixths as $6k_i+e_i$, with $0\le e_i<6$. A source that knows its signed move can report each seam crossing, including backward crossings. Sum these reports into $K=\sum_i k_i$. The receiver recovers the total as $6K+\sum_i e_i$; a mixed example gives $6(-4)+17=-7$. For fixed endpoints every integer $K$ is possible over unrestricted histories, so exact recovery requires distinguishing that many alternatives. Exchanging a whole lap between two sites leaves $K$ unchanged. Separate counters recover the local totals too.

**For a history, sampling can replace crossing reports.** With a known initial state and a reading from *each site* every tick, the observed difference specifies the signed change modulo six. Among $-2,-1,0,1,2$ the residues are distinct. At the next symmetric bound, $+3$ and $-3$ both read as a move from 0 to 3, yet their totals differ by one full turn. Thus two sixths is the largest safe symmetric step on this grid; with continuous exact phases the condition is **strictly less than half a turn per reading**, not “at most half.” Lost readings require the bound over the entire gap. This proves identifiability of signed net motion, not of the path between samples. No gain in throttle service, transport cost or floating-point accuracy was tested.

#### What if the phase picture is chosen after the walk?

Even **one pair of local defects**, placed after the walk, raises the price
from two counters to **one more counter than sites**. Take a rectangular
grid with both axes periodic, each at least three sites long. Start at a
known origin and keep the current vertex. The reader wants the signed
change of phase along the walk, in sixths modulo $6L$, for $L\ge2$. Each
site has one fixed hexagon reading in the chosen picture. Use the unique
short step on each edge; [reject antipodes](../identities/turns.md#on-a-circle-of-six-a-half-turn-hides-its-direction).

Call a picture **flat** if the four signed steps around every square sum
to zero **as integers**. Then crossing a square by either route costs the
same. Cut both seams. On the rectangle, interchange adjacent horizontal
and vertical moves and cancel backtracks: every path to $v$ gives the
same height $H(v)$ above the origin. Parallel row circuits have equal
sum by adding the intervening squares; likewise for columns. Write those
sums as $6p,6q$. For net seam crossings $a,b$ the answer is

$$H(v)+6(pa+qb).$$

Thus one height on the uncut grid exists exactly when the squares close
and **both** periods vanish. These are checks on the readings, not extra
sensors. Advance by two sixths on the first three edges of each row and
then hold: every square closes, yet returning to the origin gains a turn.
The column version is independent.

* **Picture known, flat:** only $pa+qb\bmod L$ matters besides the vertex.
  Whole laps realize exactly $L/\gcd(L,p,q)$ values, all distinguishable
  on resuming. No counter is needed when both periods vanish.
* **Any flat picture later:** keep $a,b\bmod L$. The two pictures above
  can ask for either residue, so all $L^2$ states are necessary.
* **Any picture later:** on $V$ sites keep the net crossings modulo $L$
  of the $2V-(V-1)=V+1$ edges outside a spanning tree. Compute $H$ along
  the tree. For each saved edge $u\to v$ add its count times
  $H(u)+\mathrm{step}(u,v)-H(v)$ to the final tree height. These corrections
  are whole turns; the height differences telescope along the actual walk.

For necessity, put $+2,-2$ at the ends of **one** chosen edge and zero
elsewhere. Only there does the short step differ from ordinary subtraction:
it is $+2$ instead of $-4$. Just the two incident squares fail, by opposite
turns. Reset either end to zero and both defects disappear. Thus a late
picture can ask for **any one edge count** on a closed walk. Reach that
edge by the tree, cross it and return by the tree. Concatenating these
loops realizes all $L^{V+1}$ independent answers at the same vertex.
Two phase values alone cannot do this: their allowed short difference
already assigns a consistent height everywhere.

Replay `cargo test --locked --offline --example phase_leftovers torus`.
On a $3\times3$ grid the [test](../../../examples/phase_leftovers.rs)
checks every picture with levels $0,2,4$ anchored at zero, then resumes
every binary crossing record and compares with direct hexagon rotations.

#### What area can every phase picture miss?

**The order of two laps.** On a $W\times H$ grid, go once around a row
then once around a column, or reverse their order. Every directed edge
count agrees. But follow the unit steps on the unwrapped plane and close
by a straight chord: the doubled signed areas are $WH$ and $-WH$.
Joining the displayed points instead would measure a different path.

To keep this area modulo $L$ as well as every late phase answer, allow
exactly $d=L/\gcd(L,2WH)$ possible order readings per crossing record,
even when stopped away from the origin.
For example on a $3\times3$ grid this costs nothing modulo six but two
bits modulo eight.

Cut the seams as above, using tree paths from zero up the first column
then across the row. Let $a,b$ count signed horizontal and vertical seam
crossings. Both are sums of saved counts. On a vertical seam step add
the **previous** $a$ times the sign of the step to $J\bmod d$. For two
consecutive chunks add counts and use
$$J_{12}=J_1+J_2+a_1 b_2\pmod d.$$
This is the cross term in the [Heisenberg product](https://en.wikipedia.org/wiki/Heisenberg_group):
each horizontal crossing in the first chunk precedes every vertical one
in the second. No division by two is needed.

To read out, insert a trip back to zero along the tree and its reverse
between steps. This leaves one based loop per non-tree crossing and a
final tree path to $(x,y)$. A forward horizontal seam loop in row $j$
has doubled area $-2Wj$; a forward vertical loop in column $i$, seam or
not, has $2i$. Reverse loops negate these values. Let $S$ be their sum
from the stored counts. By the [area join rule](../recursive/dimension-dial.md#what-must-survive-until-the-viewing-plane-is-chosen),
before reduction, horizontal laps before vertical ones contribute $WHJ$,
and the opposite order contributes $-WH(ab-J)$. The final tree path adds its own $-xy$
and a triangle against displacement $(Wa,Hb)$. Thus read

$$S+WH(2J-ab)+Way-Hbx-xy\pmod L.$$

Conversely follow the row-first walk by the reverse of the column-first
walk. This returns even the lifted endpoint, changes no net edge count
and adds $2WH$ to the area. Repeating it before any history realizes all
$d$ answers, distinguishable just by stopping. The phase probes already
separate all crossing records, so exactly $dL^{V+1}$ states are necessary
at each given vertex. The [torus replay](../../../examples/phase_leftovers.rs)
checks both readings after splitting an unfinished walk at every step.

#### How much must the recorder read while walking?

**Exactly $d=L/\gcd(L,2WH)$ active states, even for area alone.**
Start at zero and stop back at the same grid vertex, not necessarily
the same lifted point. Close the lift by its chord as above.
On each directed edge the recorder sees only that edge and its state.
It can replace the state and add to any number of commutative counters,
but cannot inspect those counters until the end. There is no clock.

Keep only $a\bmod d$ active. That suffices to write every increment of
$J$ above. For area alone, accumulate $S,a,b,J$ and combine at the end.
Even with all phase answers, this digit need not enlarge the checkpoint.
Replace one horizontal seam counter by the
carry of the digit modulo $L/d$: add one when it wraps forward, subtract
one when it wraps backward. At the end the carry and digit give $a\bmod L$;
subtract the other horizontal seam counts to recover the omitted one.
When $L$ divides $2WH$, even the digit disappears.

**Why irreversible updates cannot do better.** Use just the two forward
laps as commands. In the finite graph of active states, reach a component
that cannot be left and in which every state can reach every other.
Fix a state there. The winding pairs modulo $d$ of words returning to
that state form a subgroup $K$ of $(\mathbb Z/d)^2$: concatenate to add,
repeat $d-1$ times to negate.

Swap two such words with windings $u,v$. Each starts in the same state
at the same vertex in either order. Every counter receives the same sum,
but the doubled area changes by $2WH\det(u,v)$ by the join rule. Thus
all those determinants vanish modulo $d$. If the first coordinates of
$K$ are the multiples of $g\mid d$, pair a word with first coordinate
$g$ with any $(0,y)\in K$. Then $gy=0\bmod d$, leaving at most $g$
choices of $y$. Subtracting pairs with equal first coordinate gives
the same bound for every column. Hence $|K|\le(d/g)g=d$.

From the fixed state all winding pairs are possible. Two words reaching
one state can be followed by the same path back, so their windings
differ by an element of $K$. At least $d^2/|K|\ge d$ states are needed.
The torus replay restarts the writer at every split with only the digit
readable, then compares with joining two independently recorded pieces.

#### Can one wrong edge reading be corrected without a repeat?

**Yes.** Fix the local two-endpoint probes above before seeing a closed
walk. Each returns one bit, the parity of traffic across its edge. One
reply may be false, with no indication which. On an even-by-even periodic
grid of width $W\ge6$ and height $H\ge4$, the minimum number of readings is

| Later question | Fixed local readings |
| --- | ---: |
| Any flat picture | $3(W+H)$ |
| Any picture | $3WH/2$ |

**Just the global turns.** Any straight row or column loop must differ
from rest on at least three readings: with two differences a single
flip on each side can make the records identical. These loops partition
the edges. Conversely read three complete parallel cuts in each direction.
Their parities agree before the error, since a closed walk enters the
strip between two cuts as often as it leaves. Vote per axis. This price
is for *local* probes, not for directly measuring an entire winding.

**Every edge.** Each square loop now needs three readings, and each
reading serves two squares. Attain the bound by omitting the horizontal
edge going right from each site with $x+y$ even. Contract these disjoint
pairs. An honest walk leaves every pair even. A false reading leaves
just two odd pairs, identifying the bad edge:

* Each contracted row is a cycle of length $W/2\ge3$.
* Between neighboring rows, the two ends of a pair meet **different**
  pairs because the omissions are staggered. The rows above and below
  are distinct too.

So no measured edge joins a pair to itself and no two join the same
pairs. Correct the reading, then fill each omitted bit by making either
endpoint even. This checks long loops too. At width four the same
omissions still protect each square, but a whole row crosses only two
measured edges: the two odd pairs no longer say which reply to flip.

Replay `cargo test --locked --offline --example phase_leftovers one_wrong_local_picture`.
It compares [hexagon readings](../../../examples/phase_leftovers.rs) with
direct edge counts and tries every single flip on square and winding walks.

#### Can all three centers miss a common flip?

Give each writer one labeled antipodal pair on the regular hexagon. Each
either swaps that pair or leaves it alone, with all writes read from one
pre-state. Every batch preserves the exact unlabelled shell. The full
labelled Gram matrix agrees with the original only for no swaps or all
three swaps. It cannot distinguish those two batches.

Let each center read a different edge between the three marked
representatives. The sign change on edge $ij$ is the XOR of the two
writers' bits. Two edges determine the third; it is a consistency check,
not another bit. The eight batches therefore give four relative readings,
each shared by a batch and its complement. One bit from a fixed signed
pickup recovers all three writer bits. A co-moving pickup supplies no
such bit.

An intermediate read after just the first swap can distinguish it even
though the complete three-swap batch is blind. A torn write can move
only the antipode, breaking the shell while every relative center and
the pickup on the unmoved representative stay unchanged. The marked
pair's own dot product detects it. The fold is exact only for the
declared paired writes and read boundary.

Replay: `cargo test --locked --offline --example phase_leftovers hexagon_common_flip`.

#### Which second scan separates motion of the pickup from motion of the pattern?

**When the pattern returns between passes, one steering bit buys two
passes instead of three.** Recover a nonconstant binary pattern $x$
at time zero and its unknown constant velocity $v$ on a prime ring of
$p\ge5$ sites. As in a [rolling shutter](https://en.wikipedia.org/wiki/Rolling_shutter),
the pixels in a strip come from different times. Before each pass choose
its start site $a$ and speed $s$. Read one pixel per tick for $p$ ticks.

Now let the pickup lose time **between** passes. The true launch tick
of pass $j=0,1,\ldots$ modulo $p$ is an unknown polynomial $P(j)$ of
degree at most $k$, with $P(0)=0$. Any such residues are possible: wait
the forward difference modulo $p$ after each strip. The reader gets no
timestamps for those waits. Count whole passes, not elapsed time.

| Clock uncertainty | With feedback | Fixed in advance |
| --- | ---: | ---: |
| $0\le k\le p-5$ | $k+2$ | $k+3$ |
| $k=p-4$ | $p-2$ | $p-2$ |
| $k\ge p-3$ | $p-1$ | $p-1$ |

These are sharp worst cases. **Feedback stops helping one step before
the clock becomes dispensable.** On five sites even an unknown constant
delay per pass makes three fixed passes optimal.

**Track one point.** Local tick $t$ reads $x(a+(s-v)t-vP(j))$. A
flat strip means exactly $s=v$; otherwise every site occurs once.
The number of bright sites lies strictly between zero and $p$, so their
mean $m$ exists modulo $p$. In each nonflat strip mark the mean bright
tick $u$ and the pickup site $y=a+su$ at that tick. Then

$$q_j=y-vu=m+vP(j).$$

For $k=0$ the marks lie on one moving line. Stay at zero, then move
at speed one, **starting at one if the first bright tick sum is zero
modulo $p$, otherwise at zero**. The lines intersect at $-a$, never the
first marked time. Distinct marked times give $v$; a flat strip gives
it directly. Any three fixed lines with at least two speeds and no
common intersection work for the same reason.

**Why two fixed scans lose.** Parallel scans freeze on at most two
sites at matching velocity. For unequal speeds put a single bright dot
through their intersection. Every one of the $p-2$ remaining velocities
lights just that tick in both strips. This is the largest such class:
two nonflat strips exclude both scan speeds and each remaining velocity
determines at most one pattern. The same construction defeats three
concurrent scans; three parallel scans still miss at least two sites.
At $p=3$ two unequal speeds already suffice, since only one velocity
remains when neither strip is flat.

**Remove drift with one difference.** On $d+1=k+2$ passes with $d<p$
write $Dz=\sum_{j=0}^d(-1)^j\binom dj z_j$. This is a signed
[finite difference](https://en.wikipedia.org/wiki/Finite_difference).
Each subtraction lowers degree, so $Dq=0$, or $Dy=vDu$. Conversely
$Dz=0$ characterizes lists of degree at most $k$: interpolate the first
$d$ entries and the last is forced. Every coefficient is nonzero.

For $k\le p-5$, stay at zero for $d$ passes. On the last pass take
speed one and start at one iff the partial $Du$ is zero. Indeed, if
$Du=0$ on the completed list, the last $u$ must be zero exactly when
that partial sum vanished. The chosen $a$ then makes $a+u$ nonzero
in either case, contradicting $Dy=0$. Without feedback, end the
difference with a **stationary** look at site one, forcing $Dy\ne0$,
and reserve a moving scan as insurance. If the stationary scans were
flat then $v=0$ and the moving strip gives $x$ directly. Otherwise,
once $v$ is known the first strip gives $x$ since $P(0)=0$.

**Why fixed needs the insurance.** Equal speeds can freeze on at most
$k+2$ sites with $P=0$. For unequal speeds choose flash times $u$ with
$Du=D(a+su)=0$. These equations are independent since the weights of
$D$ are nonzero and the speeds are not constant. At least two nonzero
velocities were not tried. For each, $q=a+(s-v)u$ has degree at most
$k$. Put one dot at $q_0$ and use clock $(q-q_0)/v$. Every strip lights
just the prescribed tick, at either velocity.

**The exception at $k=p-4$.** Take $p-2$ fixed speeds $1/(j+1)$,
starting at zero except at site one on the last pass. Only $0,-1$
remain if nothing locks. For $v=0$, $u_j=(j+1)(m-a_j)$, so $Du\ne0$:
the linear term vanishes under $D$ but the last offset survives.
Thus use $Dy/Du$ when defined, otherwise $-1$.

If the **first** strip locks, the other strips give all but $q_0$;
$Dq=0$ restores it. Put each bit of a full strip back at
$q_0+(s-v)(t-u)$. The clock bound matters: on five sites with $v=1$,
a dot at two with no delay and a dot at one with launch residues
$0,1,1$ give the same three strips. This needs a quadratic clock;
the linear continuation $0,1,2$ moves the third flash.

**When the clock cannot help**, try speeds $0,1,\ldots,p-2$.
A lock or the one untried speed gives $v$. The first strip recovers
the opening pattern unless $v=0$, when any moving scan works.

**Even adaptive scans need $\min(k+2,p-1)$ passes.** In at most
$\min(k+1,p-2)$ passes the launch residues after the first are arbitrary
by interpolation. If the first speed is nonzero, match it and start
a dot at either of two sites dark to that first pickup. Shift the
later launch times to put the dots at identical positions thereafter.
If the first speed is zero, answer every scan with a flash at tick zero.
At least two untried nonzero speeds remain; for either, start the dot
at the first pickup and time each later launch to meet its pickup.
The replies fix the choices, so one polynomial per history realizes
the entire transcript even against feedback.

**On every composite ring even one dot defeats two adaptive passes**
without drift.
Subtract the first pickup's start and velocity. Suppose its strip at
site zero is dark. Whatever second line $a+st$ is chosen on $n$ sites:

* If $s$ is not invertible, a stationary dot can avoid zero and the
  entire second scan, which visits at most $n/2$ sites. A dot moving
  at $s$ can likewise avoid zero by starting outside the multiples of
  $s$, and miss the pickup by not starting at $a$. For $s=0$ use two
  different unvisited sites.
* If $s$ is invertible, choose the tick when the pickup reaches site
  one. Send a dot through that event at speed zero or $rs$, with $r$
  the least prime factor of $n$. Neither dot visits zero. Both flash
  just once: the relative speeds are $s$ and $(1-r)s$, both invertible
  since every prime dividing $r-1$ is smaller than $r$.

The [replay](../../../examples/local_probe/footprint.rs) rotates the bits
one tick at a time, including the hidden waits. It checks all patterns,
velocities and clocks through degree two on five sites and three on
seven, checks the synchronized case on eleven, counts the largest
collision for each synchronized pair at $p=3,5,7$ and tries every
response to a dark first strip at sizes 4, 6, 8 and 9.
Run `cargo test --locked --offline --example local_probe rolling_shutter`.

## What binary addresses and local arithmetic can actually share

**Keep the prefix. Subdivision lists possible next readings; it supplies none of them.** Pack the first $n$ binary choices into $r=\sum_{j<n}b_j2^j$, earliest first. At known depth this takes exactly $n$ bits. Its completions form the 2-adic ball $r+2^n\mathbb Z_2$ of radius $2^{-n}$. Its children $r$ and $r+2^n$ agree in every saved bit. Reading bit $n$ chooses one. For prime $p$, ordinary base-$p$ prefixes give exactly the same $p$ children as residues do: $r+dp^n\bmod p^{n+1}$ for $0\le d<p$.

No address says which physical regions are empty, how mass splits or what dimension a camera measures. [Two sources](fractional-shadows.md#reproduce-the-camera) agree on the mass within $1/3$ and $1/9$ of zero. Magnifying those readings cannot distinguish continued subdivision from a uniform spread. A new reading at $1/27$ can.

Equal leaf counting induces uniform Haar probability. Golden and plastic choices give two biased Bernoulli measures with different typical digit frequencies, both singular to Haar. When the probability of the smaller child is $w$, typical cylinder mass scales with 2-adic radius with exponent $[-w\ln w-(1-w)\ln(1-w)]/\ln 2$, by the law of large numbers. The physical ball's exterior latitude uses *unequal golden interval widths*, so its denominator is a different mean log length. This difference is what the two distance conventions measure. [Hare and Vávra, *Self-similar sets and self-similar measures in the p-adics*](https://arxiv.org/abs/2307.07375)

There is a separate finite experiment on the actual algebraic units. In their number fields, every finite-place absolute value of $\phi$ and $\rho$ equals one. The absolute value discards the residue class. Reduce each minimal polynomial at the primes 2 and 3. In both cases the reduced quadratics and cubics have no root in the prime field, so they remain irreducible. Multiplying by their roots in the two residue fields gives the exact return times below.

| Prime | Order of golden residue | Order of plastic residue | First simultaneous return to one |
| --- | ---: | ---: | ---: |
| 2 | 3 in $\mathbb F_4^\times$ | 7 in $\mathbb F_8^\times$ | 21 |
| 3 | 8 in $\mathbb F_9^\times$ | 13 in $\mathbb F_{27}^\times$ | 104 |

For example at prime 2 both multiplicative groups have prime order and each root differs from one. At prime 3 the golden root has norm $-1$ and fourth power $-1$, and the plastic root has norm one and thirteenth power one. These finite-field periods have exact meaning in the two separate residue fields. The integer 7 appearing as the order of a plastic residue follows from $2^3-1$, independently of selecting a seven-dimensional ambient space. Across all normalized places the archimedean norm balances the finite-place factors. For these units the archimedean equalities already read $\phi\,|{-1/\phi}|=1$ and $\rho|\beta|^2=1$. Constructing an adelic transform for the *camera* would require a global field, local observables and compatible measures at all places. The binary coding and these unit computations supply explicit local comparisons. [Tate's thesis](https://sites.math.rutgers.edu/~alexk/2023S572/Tate1950.pdf) · [Gamma and explicit local zeta factors](../recursive/gamma-and-places.md)

Taken together at the prime 2, the two residue fields generate the field of 64, and there the 21 is more than a return time: it is a [plane of 21 points](../../math/plastic/two-and-three.md#do-golden-and-plastic-read-together-modulo-two-reach-24) that plastic's clock cuts into three sevens. That statement is also about residues only.
