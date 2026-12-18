# Which representation keeps the center's operation?

Name the state, the marked step and the read before comparing dimensions. For a linear step $T$ and a read $M$, a chart $B$ describes **the same operation** when $BT=T'B$ and $M'B=M$, with $B$ invertible on the stated domain. An **embedding** can keep a form without carrying the tick: test $T'B-BT$ on the old space. A **quotient** forgets a specified equivalence; a tick descends only if it respects that equivalence. An **observation** need not obey a closed tick at all. A **scalar extension** changes the allowed coefficients without buying a physical measurement. A **conjecture** needs a map and a test, not a matching rank.

## Scalar, history and spectral coordinates

| Representation | Marked operation and read | What it keeps or loses |
|---|---|---|
| [Scalar scale and reciprocal](recurrences/steps.md#one-step-its-reverse-and-its-stride), one real positive value | Multiply a size by the marked gain or its reciprocal; read the size in the original units. The [identity sheet](identities/clocks.md) gives the golden and plastic power identities and both cubic orientations. | An invertible scale on positive reals, not an inverse for a discarded history. An inverse clock uses the inverse **state map**; reversing the sign, taking a reciprocal scalar, swapping labels and reversing the order of reflections are different operations. See [FRAME.TURN](../atlas/frame.md#frameturn--two-sided-numbers-and-half-turns). |
| [Companion histories](recurrences/steps.md#one-step-its-reverse-and-its-stride), two consecutive words for quadratic golden, three for plastic and the cubic dial laws | Advance one word by its signed recurrence; a word projection reads just one scalar. The bare golden cubic also has an alternating factor; calling its growing root golden does not select an initial state. | The full reversible integral window is a state; a finite or projected trace can have lower visible order. The [Hankel-volume card](recurrences/rulers.md#the-hankel-volume) distinguishes determinant from norm. The [plastic quintic](ladder/star.md#plastics-quintic-adds-only-a-sixth-turn) adds a sixth-turn sector, not another growing plastic root. |
| [Golden–plastic and other coefficient frames](frames.md#any-two-of-the-nine-gains-five-fields-five-register-sizes) | Multiply independently by marked algebraic units in a mixed basis. Golden plus one cubic uses six rational coefficients, two distinct real cubic fields nine, and all three cubic fields 27. | A **scalar extension**, with invertible basis changes over the field when the bases are full. Integral bases can differ: the [single-product powers](frames.md#one-product-basis-where-the-seven-comes-from) have index seven in the mixed lattice. A trace is an observation; [FRAME.DECIDE](../atlas/frame.md#framedecide--which-questions-the-stationary-readings-answer) gives identical stationary reads with different states. The 27 coefficients have ordinary associative field multiplication, not the Jordan product of a 27-dimensional matrix. |
| [Plastic growth line and conjugate plane](plastic/modes.md#the-step-as-a-screw-about-the-growth-pole), $\mathbb R\oplus\mathbb C$ | Extend the three-word step to real states and then change basis. One tick multiplies the real line by $\rho$ and the plane by the chosen conjugate $\beta$, $|\beta|=\rho^{-1/2}$. Keep both quadratures to read a signed phase. | The *whole* spectral chart is invertible on the real state; keeping one mode or its magnitude is not. The plane rotates **and decays**. There is no fixed nonzero quadratic form on the three real coordinates kept by this tick; the kept volume is not a rotor norm. See the [GA ruler card](recurrences/rulers.md#which-clock-steps-are-versors) and the `frame_rulers --demix` witness. |
| [Salem real pair and conjugate planes](../research/phase/salem/ladders.md#a-shared-quartic-that-spins-and-scales-a-point), four real coordinates for the shared quartic | The full tick has an expanding real eigenline, its reciprocal contracting line, and a plane rotating at unit modulus. In an invariant spectral chart these sectors run in parallel; the real pair is a boost for a Lorentz form. | The chosen planar picture $z\mapsto g e^{i\theta}z$ and the [reciprocal stretch followed by rotation](../research/phase/salem/exchange.md) are different operations, not two spellings of the full companion. A new coupling calls for an actual ordered product and signed receipts. See [HARM.SALEM](../atlas/harm.md#harmsalem--a-number-that-stretches-and-turns-at-once). |

## Root spaces, rotations and higher products

**When does a normal remember the plane?** In three dimensions a volume form identifies $u\wedge v$ with the covector $x\mapsto\mathrm{vol}(u,v,x)$. A metric turns it into a vector. [Zorn’s split product](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) uses this three-dimensional pairing in both directions. On the seven imaginary octonion axes, $u\times v=\operatorname{Im}(uv)$ needs the multiplication table. Three coordinate blades map to each axis up to sign: the linear map on bivectors has rank seven and nullity fourteen.

**Same normal, different planes.** Norm composition gives $|u\times v|=|u\wedge v|$ for each pair, yet in Wilson order $e_0=1,e_{j+1}=i_j$,
$$e_1e_2=e_5e_7=e_4,\qquad e_1(e_2e_1)=e_2,\qquad e_5(e_7e_1)=-e_2.$$
Run `cargo run --locked --features experimental --example pump_entry -- --octonion 1 2`, then try `5 7`. The [observer](../../examples/pump_entry/octonion.rs) compares $(ab)x$ with $a(bx)$ one column at a time. For `1 2` they agree on $1,e_1,e_2,e_4$ and have opposite signs on the other four axes. The difference has rank four since each action is a signed permutation. For `1 1` all columns agree.

**Which input is worth buying?** Compare $e_1(e_2 x)$ with $e_5(e_7 x)$
on the same known input. On $1,e_3,e_4,e_6$ the
outputs agree. On $e_1,e_2,e_5,e_7$ they are opposites. With exact
signed readings and fixed nonnegative fees, buy the cheapest permitted
input in that second set, including setup in the price. One sign bit
identifies the action; cheaper reads all tie. At equal prices
try $e_1$ first if allowed. Price the four at $4,2,1,2$ instead and
$e_5$ wins; forbid it and $e_2,e_7$ tie. These are example prices.

If none of the four is permitted, or the reader reports only the
unsigned output axis, **the actions tie on the whole menu**. Even
negating a basis input just negates both replies. This is a limit on
separate basis reads, not on comparing two components of a superposition:
the outputs on $1+e_1$ are $e_4\pm e_2$, distinct even up to an overall
sign but still identical in coordinate magnitudes.
Replay all 256 input menus with `cargo test --locked --offline --features experimental --example pump_entry cheapest_permitted_basis_read`.

**The action retains all 21 area coordinates.** Write $L_a x=ax$. The identity and products of one, two or three distinct imaginary left actions in increasing order give $1+7+21+35=64$ orthonormal matrices for $\langle A,B\rangle=\operatorname{tr}(A^\mathsf T B)/8$. The generators anticommute and square to $-I$. For distinct words $A^\mathsf T B$ reduces up to sign to a word of length 1 through 6. Conjugate by a generator inside an even word or outside an odd one: the sign reverses, so the trace vanishes. Thus $L_{e_1}L_{e_2}$ is perpendicular to every single left action despite agreeing with $L_{e_4}$ on the unit. A passive orthogonal change conjugates the matrices and carries the probes and unit along, preserving trace pairing and defect rank. Replay `cargo test --locked --features experimental --example pump_entry octonion`.

**Reordering can preserve the endpoint but lose a reading.** For
imaginary $u,v$, direct multiplication gives
$u(vx)+v(ux)=-2\langle u,v\rangle x$. Check the seven imaginary
basis choices for each factor and all eight inputs, then extend by
trilinearity. This is not associativity: $(e_1e_2)x=e_1(e_2x)$ at
$x=e_1$, but at $x=e_3$ the two sides are $-e_6$ and $e_6$.

Starting at $1$, apply $e_2$ then $e_1$ on the left, or $e_1$ then
$-e_2$. Both end at $e_4$. Reading coordinate four gives the same
record $(0,1)$ after the two steps, but coordinate two gives $(1,0)$
versus $(0,0)$. A common endpoint matrix alone cannot supply that
intermediate reading. Check both groupings on all $8^3$ basis triples
and the reordered steps with `cargo test --locked --offline --features experimental --example pump_entry the_unit_column`.

**Can a measured matrix be two left steps?** Write its trace coordinates in the preceding order as a scalar $q$, a vector $w$, a bivector $B$ and a trivector $H$ on the seven imaginary axes. The exact test over the reals is

$$H=0,\qquad B\wedge B=0,\qquad w\wedge B=0.$$

Indeed, for $a=\alpha+u$ and $b=\beta+v$, anticommutation gives $L_aL_b$ the coordinates
$(\alpha\beta-u\cdot v,\ \alpha v+\beta u,\ u\wedge v,\ 0)$. Conversely if $B=0$ take $a=1$, $b=q+w$. Otherwise $B$ describes one plane: contracting $B\wedge B=0$ first by an axis with $z=\iota_e B\ne0$ gives $z\wedge B=0$. Contract again by $z$ to get $z\wedge\iota_z B=|z|^2B$. This gives two spanning directions without taking square roots.

Take $u=w,\ \beta=1$ if $w\ne0$, or $u=z,\ \beta=0$ otherwise. In both cases $u\wedge B=0$, so the same contraction identity gives actual factors

$$a=u,\qquad b=\beta+\frac{\iota_u B-qu}{|u|^2}.$$

These need not be the original factors. The [exact replay](../../examples/pump_entry/octonion.rs) clears denominators and compares all eight columns. Each test matters independently: writing $E_i=L_{e_i}$, the matrices $E_1E_2E_3$, $E_1E_2+E_3E_4$, and $E_1E_2+E_3$ fail just the first, second and third condition respectively.

**Matching the unit costs twice the squared error.** The closest single left action in normalized trace is always $L_{q+w}$ by orthogonal projection. For a true two-step action the squared residual is $|B|^2$. Its unit column $ab$ adds $\operatorname{Im}(uv)$ to $q+w$. By multiplicativity of the octonion norm, this adds another $|u|^2|v|^2-(u\cdot v)^2=|B|^2$ to the squared error. For $E_1E_2$ the best single action is zero, with loss one; matching the unit gives $E_4$, with loss two.

**Which two steps best fit a noisy matrix?** In the ordinary trace frame add a formal axis $e_0$ and pack the vector and bivector into $C=e_0\wedge w+B$. Its squared length is $|w|^2+|B|^2$. The two exterior tests above are exactly $C\wedge C=0$, since the parts with and without $e_0$ vanish separately. Thus keep $q$, discard $H$, and approximate $C$ by a single simple blade or zero.

In an orthonormal basis write the real skew form as four rotation blocks $C=\sum_{j=1}^4 s_j p_j\wedge r_j$ with $s_1\ge\cdots\ge s_4\ge0$. **Keep the first block.** Unpack its coefficients in the original axes and use the factor formula above. The minimum squared trace loss is
$$|H|^2+s_2^2+s_3^2+s_4^2.$$
Indeed, for orthonormal $x,y$ the best coefficient of $x\wedge y$ is $\langle C,x\wedge y\rangle=\langle\iota_x C,y\rangle$. Its absolute value is at most $|\iota_x C|\le s_1$, attained on the first block. This removes exactly $s_1^2$ from the squared loss.

If $s_1>s_2$, equality requires $x$ in the first plane and $y$ parallel to its contraction, so the **action** is unique, not necessarily the factors. If $s_1=s_2>0$, mix $p_1,p_2$ and $r_1,r_2$ by the same angle to get continuously many optimal planes. If $C=0$ the sole optimal action is $qI$. For example $3E_1+4E_1E_2+2E_3E_4+6E_5E_6E_7$ has leading blade $(3e_0-4e_2)\wedge e_1$ of length five and squared loss $4+36=40$. This projection uses the positive trace metric and the ordinary factor criterion, not a nearest-pair claim for split octonions.

**How many different clocks tie?** Suppose exactly $r$ blocks share the largest strength $s>0$. On their real $2r$-dimensional span put $Jx=\iota_x C/s$. Here $J$ is orthogonal with $J^2=-I$, so this is a complex $r$-space. Equality in both bounds above requires a unit $x$ in this span and $y=\pm Jx$. The sign cancels the sign of the fitted coefficient. The winning blade is always $s\,x\wedge Jx$.

Changing the complex phase of $x$ rotates its oriented real basis without changing the blade. Conversely the blade determines that plane, hence the complex line. Thus the distinct best **actions**, before choosing any factors, form $\mathbb{CP}^{r-1}$. One leading block gives a point; **two give the Riemann sphere**, including lines with nonreal relative phase. Zero strength instead gives only $qI$.

There is a direct realization even when the plane mixes the formal axis with imaginary ones. Read $e_0$ as the octonion unit. Then $L_x L_{-\overline{Jx}}$ has scalar $-\langle x,Jx\rangle=0$ and packed blade $x\wedge Jx$ by the coordinate formula above. Scale by $s$ and add $qI$ for the optimal matrix; the factor test applies to this whole sum.

For unit representatives $x,z$, the blade inner product is the two-by-two Gram minor $\langle x,z\rangle^2+\langle Jx,z\rangle^2=|\langle x,z\rangle_{\mathbb C}|^2$. Therefore in the normalized trace metric the distance between winning actions is
$$\sqrt{2}\,s\sqrt{1-|\langle x,z\rangle_{\mathbb C}|^2}.$$
The last square root is chordal distance, normalized to one on orthogonal lines. Any chosen line becomes the unique winner if we add $\epsilon\,x\wedge Jx$ to $C$ for any $\epsilon>0$: complete $x$ to a complex orthonormal basis and only its block grows. Thus no choice of one optimal action is continuous through a positive tie. The [trace replay](../../examples/pump_entry/octonion.rs) compares common and relative phase changes, orthogonal lines and a perturbation at $s=2$.

**How many probes expose a two-step action?** The compulsory unit probe reads $c=ab$ either way. The grouping defect $D=L_{ab}-L_aL_b$ ignores real parts. Dependent imaginary parts give $D=0$ by alternativity. Otherwise $H=\operatorname{span}(1,a,b,ab)$ is a quaternion algebra, so $D$ vanishes there. For a unit $\ell\perp H$, write $H^\perp=H\ell$. The Cayley–Dickson rule $a(h\ell)=(ha)\ell$ gives $D(h\ell)=(h(ab-ba))\ell$. Thus on the complement every length scales by $\|D\|=2|\operatorname{Im}a\times\operatorname{Im}b|$.

- **Fixed in advance: three.** Two never suffice: with the unit they generate an associative algebra, which lies in some quaternion $H$, and any $a,b$ spanning it fool them. Three such as $e_1,e_2,e_3$ always suffice, because the only quaternion algebra holding $e_1,e_2$ is $\operatorname{span}(1,e_1,e_2,e_4)$.
- **Chosen from $c$: two.** A real $c$ forces dependent parts. For nonreal $c$ choose **unit** probes $x\perp1,c$ and $y\perp1,c,x,cx$. For a nonzero defect, $H$ meets $\operatorname{span}(1,c)^\perp$ in one complex line for left multiplication by the unit along $\operatorname{Im}c$. The probes are complex-orthonormal, so their squared projections onto this line sum to at most one. Hence $|Dx|^2+|Dy|^2\ge\|D\|^2$. The larger response is at least $\|D\|/\sqrt2$. If $H$ contains $x+y$, each squared projection is $1/2$ and the bound is sharp.

One extra probe $x$ can always be fooled for nonreal $c$. Choose a quaternion algebra containing both: if $x\in\operatorname{span}(1,c)$, adjoin any imaginary unit perpendicular to $c$. Inside it choose an imaginary unit $a\perp c$ and set $b=-ac$. Then $ab=c$, the imaginary parts are independent, and $Dx=0$. Taking $x+y$ in place of $x$ realizes the sharp example above.

The two adaptive probes can be linear combinations of the observer's axes. The [probe replay](../../examples/pump_entry/octonion/probes.rs) checks the rank-four scaled projector $D^\mathsf T D$, the bound and both fooling constructions on basis and mixed directions. Normalize before adding: with unequal lengths, a line through the raw sum still gives equality for the **sum** of the two squared relative responses, but not for their maximum.

**Only three axes available.** If the observer may only use
$e_1,e_2,e_3$ after reading $c$, two *adaptive* probes still suffice.
The unique quaternion spaces of the pairs $12,13,23$ have imaginary
axes $124,137,235$ respectively. Their common intersection is zero.
With nonreal $c$ choose a pair whose space excludes $\operatorname{Im}c$.
No nonzero defect with this unit column can miss both. A fixed pair
fails at the same cost: for $c=e_1$, the menu $\{e_1,e_2\}$ misses the
rank-four defect from $a=e_2,b=e_4$. Three available axes are not three
paid probes.

**The worst larger response is $\|D\|/\sqrt6$, not $\|D\|/\sqrt2$.**
Let $u$ be the unit along $\operatorname{Im}c$. For pair $ij$ write
$t=u_i^2+u_j^2$ and $d=u_k^2$, where $e_k=\pm e_i e_j$. Choose a pair
satisfying $t+3d/2\le2/3$: the sum of these scores is
$2(u_1^2+u_2^2+u_3^2)+3(u_4^2+u_7^2+u_5^2)/2\le2$.
It also excludes $u$ from the pair's quaternion space.

Remove the $u$ components of both probes. Their complex Gram matrix
for the structure $x\mapsto ux$ has diagonal $1-u_i^2,1-u_j^2$
and off-diagonal squared magnitude $u_i^2u_j^2+d$. The sum of squared
projections onto the remaining complex line of $H$ is bounded by its
larger eigenvalue $(2-t+\sqrt{t^2+4d})/2$. By the chosen score,
$\sqrt{t^2+4d}\le4/3-t$, so the two squared projections *outside* $H$
sum to at least $1/3$. The larger squared response is at least
$\|D\|^2/6$. This is sharp: for $u=(e_1+e_2+e_3)/\sqrt3$ and any chosen pair,
take $H$ containing $u$ and $e_i-e_j$. Each probe projects at least
$1/3+1/2$ of its squared length into $H$, and the fooling construction
realizes that $H$ with the same $c$. A preselected pair has worst
response zero. These guarantees are relative to the defect norm; a
small defect can still be hidden by a fixed noise floor.

Replay the three eligible pairs, the missed columns and the sharp
balanced case with `cargo test --locked --offline --features experimental --example pump_entry octonion_menu`.

### Where do the two hands differ on six axes?

Compare the [forward step and its mirrored inverse](golden/icosian.md#run-the-marked-tick-without-a-matrix) on **ordinary octonions**. The signed difference recovers six real coordinates, paired into three complex directions. Two more real readings recover the entire input and both outputs.

Fix unit commands $a,b$, conjugation $K$, and the parentheses $G(x)=(ax)b$. Feed both laws the same input $\bar x$. Since $G$ preserves lengths, the outputs are
$$Mx=GKx=(a\bar x)b,\qquad M^*x=KG^{-1}x=(b\bar x)a.$$
Write $c=\langle a,b\rangle$, $s=\sqrt{1-c^2}$. If $b=\pm a$ the laws agree everywhere. Otherwise split $x=\alpha a+\beta b+z$ with $z\perp a,b$. Both hands exchange $a,b$. On the remaining six axes they turn in opposite senses:
$$Mx,\ M^*x=\beta a+\alpha b-cz\ \pm\ sJz,\qquad J=\frac{M-M^*}{2s}.$$

Indeed, polarizing $(a\bar x)a=2\langle a,x\rangle a-|a|^2x$ in $a$ gives
$$\tfrac12(M+M^*)x=\langle a,x\rangle b+\langle b,x\rangle a-cx.$$
On the complement this is $-cx$, so $M^*M=I$ gives $J^2=-I$ there. Thus $J$ pairs a unit direction with a perpendicular quarter turn, three times. It does not label the three pairs. The same argument on quaternions leaves just one pair.

From the half-difference $d=sJz$ recover $z=-Jd/s$. Noise in that six-space is amplified by $1/s$. Keep $\langle a,x\rangle,\langle b,x\rangle$ to solve for $\alpha,\beta$ (Gram determinant $s^2$). Fewer than two extra linear readings leave a blind direction in their plane. Even commuting commands $a=1,b=e_1$ give the full six: on the complement the outputs are negatives, so their coordinate powers alone agree. [Check every input axis and mixed probes](../../examples/pump_entry/octonion/probes.rs) with `cargo test --locked --offline --features experimental --example pump_entry mirrored_octonion`.

#### Can a later tick supply the two missing readings?

**Skip one tick.** Suppose the only sensor returns the signed difference $D=G-KG^{-1}K$ on the same live input to both laws. Advance the state by the known $G$ alone. With $A=\operatorname{Re}a$, $B=\operatorname{Re}b$, the two readings $Dx,DG^2x$ recover the actual launch $x$ exactly when
$$\operatorname{Im}a,\operatorname{Im}b\text{ are independent and }A^2\ne B^2.$$
Consecutive readings never suffice. If the test fails, even the entire tape cannot recover every launch. Moving the reader along with the state also fails: $(G^nDG^{-n})G^nx=G^nDx$ adds no information.

For nonparallel commands the first reading misses $h=\alpha\bar a+\beta\bar b$ in the plane $K(P)$, $P=\operatorname{span}(a,b)$. Subtract the known component's contribution from later readings. Since $Gh=\alpha b+\beta a$, writing $u=B\alpha+A\beta$ and $v=A\alpha+B\beta$ gives
$$DGh=2uD1,\qquad DG^2h=2uD(ab)-2vD1.$$
Indeed $Gh=2u-\alpha\bar b-\beta\bar a$. The next reading adds at most one number. Two ticks out, $1,ab$ are independent modulo $K(P)$ when the imaginary parts are independent: $1$ is outside that plane and $ab$ adds their nonzero cross product. Read $u,v$ from the two indicated directions, then invert the two-by-two system. If $A=\pm B$ a nonzero combination with $u=v=0$ stays hidden: $G$ just swaps its coefficients and negates them. Dependent imaginary parts leave the whole complex plane invariant; parallel commands give $D=0$.

For $a=i,\ b=(1+j)/\sqrt2$ with perpendicular imaginary units $i,j$, put $k=ij$. Then $G^2i=-k$ and $G^2\bar b=-b$: the blind plane lands perpendicular to itself. In fact $DG^2$ sends $i,\bar b$ to $-2\bar b,-2k$. The other six directions contribute nothing along those two outputs by the scaled isometry above. So keep just those two signed projections at tick two. This replaces two immediate marks by a delay, not by extra precision.

### Which side of a moving reference reveals the other four axes?

Carry the object **and** a unit mark through two prescribed frame exchanges. For a unit quaternion $q$ let $F_q(x)=\overline{qx}=\bar x\bar q$. Conjugation reverses the three imaginary axes, turning left multiplication into right multiplication by the inverse. Twice with the same command gives $F_q^2(x)=(qx)\bar q$, the usual rotation on imaginary vectors. With $q$ first and $p$ second, put

$$G(x)=F_p(F_q(x))=(qx)\bar p,\qquad y=G(1)=q\bar p.$$

On quaternions, cancel the moving mark on the right to see the first rotation, or on the left to see the second. Both differences vanish:

$$R(x)=G(x)\bar y-F_q^2(x),\qquad L(x)=\bar yG(x)-F_p^2(x).$$

On ordinary octonions **the side matters**. Choose perpendicular imaginary units $q,p$ and put $H=\operatorname{span}(1,q,p,qp)$. Then $R(x)/2$ is exactly the component of $x$ perpendicular to $H$, while $L(x)=0$ for every $x$. Thus one signed comparison recovers the vector the other misses entirely. These are active runs with calibrated commands, not an inference of absolute handedness from a passive change of coordinates.

Indeed for any noncommuting unit pair, both differences still vanish on $H$. On $x=h\ell$ in its complement the doubling rules give $G(x)=(hqp)\ell$, hence

$$R(x)=\big(hq(pq\bar p-q)\big)\ell,\qquad L(x)=\big(h(qp^2\bar q-p^2)\big)\ell.$$

Their length gains are $|pq-qp|$ and $2|\operatorname{Re}p|\,|pq-qp|$ since $p^2=2(\operatorname{Re}p)p-1$. For the perpendicular pair $pq\bar p=-q$ and $q^2=p^2=-1$, giving the stated projection. Commuting commands expose nothing: together with any one probe they fit inside a quaternion algebra.

**Three comparisons, one missing.** Fix $q=D=e_3$ and take $p_j=e_1,e_2,e_4$ in cyclic order. Write $x=a+\sum_j p_j z_j$ with $a,z_j\in\operatorname{span}(1,D)$. The three planes $p_j\operatorname{span}(1,D)$ are orthogonal. Thus $R_j/2$ reads just $(z_{j+1},z_{j+2})$. Any two comparisons cover six real coordinates; even all three miss $a$.

Suppose each station can also tap the two coordinates on $1,D$ from $F_D^2(x)$, which leaves them unchanged. Add this calibrated read **before** sending four real numbers:

$$P_j(x)=(z_{j+1},\,z_{j+2}+a).$$

From stations $j,j+1$, subtract the second station's first entry from the
first station's second to recover $a$. Read $z_{j+1}$ and $z_{j+2}$ from
the two first entries, then subtract $a$ from the second station's last
entry to get $z_j$. In column order $(a,z_0,z_1,z_2)$ the three observers
have block rows
$$
\begin{aligned}
P_0&=[0,0,I,0;\ I,0,0,I],\\
P_1&=[0,0,0,I;\ I,I,0,0],\\
P_2&=[0,I,0,0;\ I,0,I,0],
\end{aligned}
$$
where $I$ is the $2\times2$ identity. Each has a $4\times4$ identity
minor; each surviving pair has the displayed integer inverse. The Rust
replay checks the actual signed basis columns, not just the counts.

**Price the same recovery.** Two packets must jointly carry eight
coordinates, so four reals per packet is optimal at equal widths among
linear encoders. With unrestricted access, sending two halves and their
sum costs the same; that construction assumes a sender can add the two
halves. $P_j$ works even when station $j$ cannot read $z_j$. In both
designs, channel identities and a known deadline can supply the erasure
location. If supplied as a separate fixed-width field for exactly one
lost packet, it takes two bits for three possible locations. This price
does not buy correction of an unidentified error: with only $z_2=(1,0)$
nonzero the packets differ from the all-zero state at stations 0 and 1;
changing just packet 0 or just packet 1 can produce the same received triple.

If the only task is to read a bit already shared for free by all sites,
they can answer from that bit with no payload at all. The optimal width
for an arbitrary eight-coordinate input does not price that case.

Decode each input and the output separately: the missing station can differ for all three. A single packet cannot even predict its own output given the full other input. The station omitting $e_1$ sends zero for both $0$ and $e_1$, but right multiplication by $e_2$ gives $0$ and $e_4$, which it distinguishes. Check all 64 marked products with `cargo test --locked --offline --features experimental --example pump_entry carried_unit`.

**What did the pair frequencies forget?** Draw a word
uniformly from either `000 011 101 110` or `001 010 100 111`. In
each list, each bit is fair and each pair takes every value once.
Flipping the unread bit exchanges the lists without changing the
pair. Even choosing the second bit after seeing the first cannot
tell the lists apart. But two distinct pairs **from the same
word**, with their correspondence intact, give all three bits.

To tell the lists apart remotely, suppose a sender may acquire the
three bits together in one tick, then send one bit per tick. Count
time until the receiver has enough data, excluding its own decoding.
Sending the word costs three acquisitions and three payload bits, arriving
at tick four. If permitted, computing XOR locally instead takes the
same three acquisitions, two binary XORs and one payload bit. With
one tick for both XORs, the answer arrives at tick three. With one
tick **per** XOR, it only ties. These are chosen costs, not network
measurements or tensor ranks. The [three-share replay](ladder/reader-shares.md#does-recovering-from-lost-shares-also-keep-a-secret)
checks all eight words and shows what changes when a bit is fixed.

### Can a whole orbit hide the action?

**Yes, even if every coordinate is seen at every tick.** Fix $M=L_aL_b$ on the ordinary octonions. From any nonzero start $x$, the unique single left action that matches the first step is

$$d_x=\frac{(Mx)\bar x}{|x|^2},\qquad L_{d_x}x=Mx.$$

It matches **forever**. Put $q=\operatorname{Re}(ab)$ and $m=|a|^2|b|^2$. The one- and two-axis words in $M-qI$ are skew by anticommutation. Thus $M^\mathsf T+M=2qI$ and norm composition gives $M^\mathsf T M=mI$. Every orbit satisfies

$$x_{j+2}=2q x_{j+1}-m x_j.$$

Now $\operatorname{Re}d_x=\langle Mx,x\rangle/|x|^2=q$ and $|d_x|^2=m$, so the same argument gives the same recurrence for the fit. It agrees at ticks zero and one. When $q^2=m$ the skew part has squared length factor $m-q^2=0$, so this is just scalar multiplication, including the zero map. A zero **start** tells nothing. One fit works on all starts exactly when $B=0$ in the trace test above. Otherwise even an infinite record from one start cannot replace a new direction.

**What varies with the start?** Write $M=L_{q+w}+sL_iL_j$ for an oriented orthonormal basis $i,j$ of the imaginary plane, where $s=|B|>0$. Put $k=ij$ and choose a unit $\ell$ perpendicular to their quaternion algebra. For $x=p+r\ell$ in this doubling, $L_iL_j x=kp-(rk)\ell$. Multiplying by $\bar x$ gives

$$d_x=q+w+\frac{s}{|p|^2+|r|^2}\big((|p|^2-|r|^2)k-2(rkp)\ell\big).$$

This is the [quaternionic Hopf reading](golden/reflections.md) of $(\bar p,-rk)$ with the mixed component conjugated. The fits fill a four-sphere of radius $s$ about the best single trace fit $q+w$. Each fit covers a three-sphere of unit starts: simultaneous right multiplication of the two quaternion coordinates by a unit leaves their reading unchanged and exhausts the fibre. For $i=e_1,j=e_2,\ell=e_3$, the starts $1$ and $e_3$ therefore demand opposite fits $e_4$ and $-e_4$ for $M=L_iL_j$. Both orbits repeat after four ticks.

### What do all shared octonion turns reveal?

**The oriented plane of two independent centers, not their positions in it.** In the ordinary octonions keep the two lengths and read the signed product $W(u)=(pu)\overline{(qu)}$ for a chosen unit $u$, starting from the same $p,q$ each trial. This is half the [Hopf cross term](../research/cameras/algebra-atlas.md). Unlike the [quaternion tap](golden/icosian.md#can-a-relative-history-tell-which-side-turns), it can change immediately under a shared turn.

The right Moufang identity $((yx)a)x=y((xa)x)$ ([Schafer, Ch. III](https://www.gutenberg.org/ebooks/25156)) turns each output into one column measurement:

$$W(u)u=((pu)(\bar u\bar q))u=p(\bar q u)=Mu,\qquad M=L_p L_{\bar q}.$$

Conversely $W(u)=(Mu)\bar u$. So $|W(1)-W(u)|$ is exactly the grouping defect length above for $p,\bar q$; the same probe counts detect noncommutation. **Predicting every output** asks for the whole matrix. Its scalar and packed blade above are $\langle p,q\rangle$ and $-p\wedge q$. Thus the full response and lengths fix the Gram matrix and oriented area. For independent centers precisely a common rotation *within their plane* remains free. For a real baseline $w=W(1)$ the centers are dependent, $M=wI$ and no direction is determined, including at a zero center.

For nonreal $w$, set $d=\operatorname{Re}w$, $s=|\operatorname{Im}w|$. The orbit identities give $M=dI+sJ$ with $J^\mathsf T=-J$ and $J^2=-I$. Each read gives $Ju$ and therefore $J(Ju)=-u$. The baseline fixes one such plane, $\operatorname{span}(1,w)$, leaving **three complex dimensions on six real axes**. These are not three independently marked planes.

| When can the host choose the probes? | Extra reads beyond $u=1$, worst case | How to choose |
|---|---:|---|
| After each output | 2 | Each time take a unit perpendicular to the planes already known. |
| Together after the baseline | 3 | Take three independent units in the remaining six-space. |
| Before the baseline | 4 | Take four independent imaginary units. |

Indeed the span of the probes and their $J$ images has even dimension. Each row forces at least six; on the last two axes only the sense of a quarter turn remains, fixed by the orientation of a frame $(x_1,Jx_1,\ldots,x_4,Jx_4)$ relative to that for $L_{e_1}$. With one fewer probe the data can lie in an invariant four-space: for adaptive reads include the first extra probe and its image; for a batch after baseline pair the two projected probes in one plane; for a batch before baseline fit all four inputs including $1$ in a four-space. Reversing both remaining quarter turns preserves orientation and all measured outputs.

**Why that orientation, and why are both completions possible?** The normalized blade varies over a connected family of oriented planes, so the orientation of $J$ cannot change. Every orthogonal complex structure of that orientation occurs: it is a proper orthogonal conjugate of $L_{e_1}$ by matching paired frames. For a unit $a$, $B_a(x)=(ax)a$ is the product of hyperplane reflections with normals $1$ then $a$, since reflection normal to $a$ is $x\mapsto-a\bar x a$. These products generate every proper orthogonal map by pairing reflections. Moufang gives $L_{ap}R_a=B_a L_p$, where $R_a x=xa$. Hence
$$L_{ap}L_{aq}^{\mathsf T}=B_a M B_a^{\mathsf T}.$$
Starting with $q$ real positive and $p=(d+s e_1)/q$ realizes all these conjugates at the same two lengths. This proves the lower bounds for actual pairs, not just for abstract matrices.

Replay `cargo test --locked --offline --features experimental --example pump_entry shared_octonion` for [signed completions and a hidden four-space](../../examples/pump_entry/octonion/probes.rs).

### Can one plastic clock supply all the probes?

**Yes, if it sends the edge together with its moving face.** Use the [edge and normal](recurrences/steps.md#a-moving-face-and-bulk-from-one-history) $x_{n+1}=Tx_n$, $T(a,b,c)=(b,c,a+b)$, $f_n=x_n\times x_{n+1}$. Put $z_n=(x_n,f_n)$ in six fixed orthonormal imaginary axes. The host chooses these axes and units, then uses $z_n/|z_n|$ on the same pair of ordinary octonions each time. No second seed or feedback is needed. For any nonzero rational seed, **the baseline and any four consecutive probes predict every shared-turn output**.

To see what the second triple adds, let $X=[x_0,x_1,x_2]$ and $D=\det X$. The irreducible cubic $t^3-t-1$ makes $D\ne0$: no nonzero rational polynomial of lower degree can kill $x_0$. The raw columns satisfy
$$z_{n+3}-z_{n+1}-z_n=(0,x_n\times x_{n+2})=(0,-f_{n-1}).$$
So the fourth column leaves the span of the first three. Apply the subtraction to columns six, five and four in that order. The lower right block becomes $-[f_{-1},f_0,f_1]$, the negative cofactor matrix of $X$ with columns cycled. Hence
$$\det[z_0,\ldots,z_5]=-D^3.$$
This signed volume holds in the stated axis order at every starting tick since $\det T=1$. Normalizing whole columns keeps rank and sign, not volume. A delayed copy $(x_n,x_{n+1})$ instead stays in a three-space forever. With the baseline it can still leave two complex planes undetermined. Free choice of four independent imaginary axes would work just as well as the linked schedule.

**A projected turn can reverse without the frame reversing.** Each coordinate $b_n$ of $f_n$ measures signed area on one coordinate plane. It takes both signs infinitely often: clear denominators and use $b_n=b_{n+2}+b_{n+3}$. An eventually nonnegative tail decreases weakly on each parity until both settle, forcing zero on both and then everywhere, impossible since the faces span. Apply the same argument to $-b$. For $x_0=(1,0,0)$ the first normal coordinate goes from $-1$ to $+1$ at ticks one and two while the six-volume stays $+1$. The `shared_octonion` replay above checks both signs and the delayed-copy control.

### Can a limit of two split steps require more than two?

Yes, even for an invertible limit. In [Zorn coordinates](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) write $U_i,V_i$ for corresponding upper and lower axes, $D=\operatorname{diag}(1,-1)$. Take $D,U_i-V_i,U_i+V_i$ as seven imaginary generators. They are orthogonal for the split form $g$ with $g(u,u)=N(u)$ and have squares $\pm1$. Their left actions are signed permutation matrices. Alternativity gives $L_uL_v+L_vL_u=-2g(u,v)I$. Thus the same trace argument as above applies: transposes are inverses and conjugation flips the sign of any reduced nonempty word of length at most six. The 64 ordered words still give an orthonormal **matrix** frame for the external trace metric.

Keep the three exterior tests above; they are necessary. If $B=0$, one left action still suffices. Otherwise write $B=u\wedge v$ on its plane $P$ and solve $w=\iota_\ell B=\ell(u)v-\ell(v)u$ for the unique covector $\ell$ **on that plane**. No inverse metric is needed. For any basis giving this same $B$, the scalar parts of the factors must be $\ell(u),-\ell(v)$ respectively. The remaining test is
$$q=-K(u,v),\qquad K=g|_P+\ell\otimes\ell.$$
If $K\ne0$, choose $u$ with $K(u,u)\ne0$ and complete it to the prescribed wedge. Replacing $v$ by $v+t u$ sets any $q$. If $K=0$, **only $q=0$ works**. In the definite algebra this exception cannot occur. In the split algebra it occurs even with $w\ne0$: take $B=D\wedge U_1$, $\ell(D)=1,\ell(U_1)=0$. Then $w=U_1$ and $L_{1+D}L_{U_1}$ realizes the allowed zero scalar.

For $U=U_1,V=U_2$ take $B=U\wedge V,w=0$. The plane is totally null. So $L_U L_V$ works, but $I+L_U L_V$ does not, despite having inverse $I-L_U L_V$ since $(L_U L_V)^2=0$. Set $a=nU+V_1$ for positive integers $n$. Then $a^2=n$ and
$$L_{a/n}L_{a+V}= I+L_U L_V+n^{-1}L_{V_1}L_V.$$

**A finite norm budget leaves a nonzero error.** Use the Euclidean norm
in the basis $1,D,U_i-V_i,U_i+V_i$ for factors and the normalized trace
norm for matrices. Let $M$ bound the product of the two factor norms.
If a pair is within $\epsilon\le 1/4$ of the target, $q\ge 1-\epsilon$,
$|w|\le\epsilon$ and $|B-B_0|\le\epsilon$, where $B_0=U\wedge V$ has
length $1/2$. For each unit vector $x$ on the new plane, $x\wedge B=0$
implies $|x\wedge B_0|\le\epsilon$, so its component perpendicular to
the original plane has length at most $2\epsilon$. The split form has
Euclidean operator norm one and vanishes on the original plane.
Expanding against the orthogonal projection onto that plane gives
$|g(u,v)|\le4\epsilon|u||v|$. Also
$|\ell|=|w|/|B|\le4\epsilon$. Hence
$3/4\le |q|\le(4\epsilon+16\epsilon^2)M\le8\epsilon M$.
The error is at least $\min(1/4,3/(32M))$ for $M>0$.

The displayed pair costs $\sqrt{(n^2+1)(n^2+2)}/(2n)$ and has error
$1/(2n)$. Taking $n=\lfloor M\rfloor$ for $M\ge2$ spends at most $M$
and gives error at most $1/M$. Thus the minimum two-step error decreases
as $1/M$ in order. Rescaling the factors inversely cannot lower their
norm product.

Without a cap the error tends to zero but no best pair exists. These are
real actions, not a claim about integral factors or product automorphisms.
More generally perturb $\ell$ by a small multiple of any nonzero covector
on $P$: $K$ becomes nonzero while $B$ stays fixed and $w$ approaches its old
value. Thus the exterior tests describe exactly the **closure**.

**A third step removes the obstruction.** Every missing limit has $q\ne0$, $B\ne0$ and $K=0$. Choose a basis $u\wedge v=B$ with $\ell(v)=0$. If $\ell\ne0$, take $v$ along its kernel and rescale $u,v$ inversely to set $s=\ell(u)=3/5$; otherwise $s=0$. Finding the plane from the columns of $B$, solving for $\ell$ and fixing the wedge need only linear equations and division by nonzero entries. No metric normalization is needed.

Put $X=L_u,\ Y=L_v$. Now $X^2=s^2I$ and $Y^2=XY+YX=0$ by $K=0$. The desired matrix is $qI+(sI+X)Y$. In operator composition, writing $1$ for $I$,
$$
(1+X)(1+tY)(1-X+(s-1)tY)=(1-s^2)+t(1+s)(s+X)Y.
$$
Take $t=(1-s)/q$ and $d=4/5$ for $s=3/5$, or $d=1$ for $s=0$. Multiply the first factor by $1/d$ and the last by $q/d$. Since $d^2=1-s^2$, this gives the target exactly. The three multipliers have split norms $1,1,q^2$: even the norm-one case needs no new field. Two steps were impossible, so three are minimal. This is a word acting on an input, not multiplication by one regrouped element.

For $q=1$ the pure upper example uses $1+U,1+V,1-U-V$ from outside in. The mixed basis $D,U_1$ starts at the unusable $s=1$. Replacing it by $3D/5,5U_1/3$ gives the following multipliers for any nonzero $q$:
$$
\frac{5+3D}{4},\qquad \frac{3q+2U_1}{3q},\qquad \frac{15q-9qD-4U_1}{12}.
$$

For the pure upper example the three factors cost $3/\sqrt2$ in the
same Euclidean norm product. At that budget the two-step path can take
$n=3$ (error $1/6$), but not $n=4$. The bound, not the performance of
that path, rules out exactness for *any* pair. Use three if exact equality
is required; for two, check the error tolerance and budget together.
[Replay all eight columns](../../examples/atlas/split_factors.rs) with
`cargo test --locked --offline --features experimental --example atlas split_factors`.

This limit is a composition of two real left actions on a common input.
In [Buczyński and Landsberg, *Ranks of tensors and a generalization of secant varieties*](https://arxiv.org/abs/0909.4262),
§1.1, ordinary tensor rank counts **summands** that are simple complex
tensors; border rank allows projective limits of such sums. Neither is
composition or restriction by sitewise linear maps. The limit definition
does not by itself give a finite error at a specified norm budget.

### Which operation does each representation keep?

| Representation | Marked operation and read | What it keeps or loses |
|---|---|---|
| [Real $E_8$ lattice and golden folds](golden/fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell), eight real axes with integer root coefficients | The marked Coxeter lap preserves the Cartan pairing and permutes 240 roots. The two golden projectors read four-real-dimensional sectors; the retained root labels and signed readings are not just their lengths. | The pair of complementary projectors keeps the real state; either alone forgets the other sector. The $H_4$ shells and the [labelled $G_2/F_4$ folds](golden/fold.md#which-labelled-folds-produce-g_2-and-f_4) use their own marked maps. The scalar Fibonacci shift and the order-30 lap are different operators. |
| [Witting $\mathbb C^4$ and Hessian $\mathbb C^3$](ladder/lattice.md#one-third-turn-gives-four-complex-coordinates), eight and six real axes | Use the forward third turn $J=C^{h/3}$ to define the complex structure. The same lap commutes with $(2J+I)/\sqrt3$; the real Cartan pairing and signed quadrature form the Hermitian pairing. | This is an invertible chart before taking rays. The ray quotient forgets unit phases; a squared overlap forgets the orientation of an [ordered loop](ladder/lattice.md#which-way-around-three-witting-rays). The same recipe fails on all of $E_7$: its third turn fixes a vector. The [Möbius–Kantor plane](mobius-kantor.md) uses marked incidence and a sixth turn, not a Witting ray identification from intensities. |
| [Golden icosians](golden/icosian.md#run-the-marked-tick-without-a-matrix), four quaternion components over $\mathbb Q(\sqrt5)$, eight rational coefficients | Convert signed root coordinates to the conjugated quaternion chart and act by the marked two-sided lap $q\mapsto lqr$. Use both field embeddings for the weighted trace metric. | An invertible **lattice chart** with this basis, normalization and clock. A norm, one embedding, or the unordered mode pair does not recover the full state. Quaternion conjugation is not field conjugation; the wrong chart decodes a different sign pattern, and bounded coordinates can refuse conversion. |
| [Quaternion rotors and relative taps](golden/icosian.md#what-does-a-tap-see-if-two-quaternion-centers-share-one-unit), four real coordinates per quaternion | A unit quaternion acts on the three spatial axes by conjugation; marked centers can instead right-multiply stored quaternions. The tap $p\bar q$ cancels a shared right action. | The cancellation is a quotient only for the shared action. One independent turn breaks it. One quaternion and real scalars generate at most a complex plane; two independent axes are needed to expose noncommuting composition. A common actuator does not supply an extra sensor. See [FRAME.TURN](../atlas/frame.md#frameturn--two-sided-numbers-and-half-turns). |
| [Octonion coordinates and products](ladder/lattice.md#a-hermitian-corner-has-a-product-not-a-supplied-clock), eight real axes | Use the marked Wilson multiplication and conjugation for an actual binary product. A single imaginary unit selects a complex subalgebra; a single-element polynomial cannot test nonassociativity. | Keeping real coordinates and the Euclidean norm does not prescribe multiplication. A claimed product automorphism must pass marked multiplication tests; a grouping claim needs three independent inputs. An octonion relabelling of eight root coefficients supplies no same-tick action by itself. |
| [Three-by-three Hermitian/Jordan carriers](ladder/observation.md#can-the-ninth-direction-be-a-hermitian-trace), $H_3(\mathbb R), H_3(\mathbb C), H_3(\mathbb H), H_3(\mathbb O)$ of real dimensions $6,9,15,27$ | Three real diagonals and three free off-diagonals; use $X\circ Y=(XY+YX)/2$. Choosing a compatible chain of scalar subalgebras gives entrywise product-preserving embeddings. The [marked octonion corner](ladder/lattice.md#a-hermitian-corner-has-a-product-not-a-supplied-clock) has an eight-axis off-diagonal port, two nine-axis slices (a common diagonal or a diagonal difference with that port), and a ten-axis closed corner with its own unit. | Neither the off-diagonal port nor the traceless slice is a subalgebra; a square reveals the discarded diagonal sum. The common-diagonal slice is a closed spin factor, and its product admits every rotation of the eight off-diagonal axes, octonion automorphism or not. A nonzero pure bridge out of the ten-axis corner generates all 27 directions under the Jordan product; zero bridge does not. These are products, not clock updates. The rational nine-coordinate trace chart **displays** an affine shear but does not preserve positive trace square or the Jordan product. A clock identification still needs state and port maps, a same-tick equation, and closure under the claimed product. |
| [Clifford/geometric-algebra grades and frames](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) | On $n$ marked axes, $\bigwedge^k T$ acts on $k$-blades in a space of dimension $\binom nk$. A linear step scales the top blade by $\det T$. [Adding an orthogonal unit axis](../research/recursive/gamma-and-places.md#a-root-system-with-a-continuously-adjustable-dimension) raises the grade of the pseudoscalar by one. | The unit pseudoscalar fixes oriented volume, not the [metric](recurrences/rulers.md#which-clock-steps-are-versors). On one oriented plane, $\operatorname{diag}(1,1)$ and $\operatorname{diag}(4,1/4)$ give the same $I=e_1\wedge e_2$ but different duals: $e_1 I=e_1^2 e_2$ is $e_2$ or $4e_2$. A passive flip reverses the orientation label and carries the calibration with it. An active shear preserves volume but need not preserve the Clifford product or act by a versor. |

## How much multiplication can the two octonion clocks share?

**One complex product, two real forms.** In the [Zorn product](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) on $(a,u,f,b)$ allow complex entries, keeping dot and cross products **bilinear**, without conjugation.

- Real entries give the split form, with norm $ab-u\cdot f$ of signature $(4,4)$.
- Set $b=\bar a$ and $f=-\bar u$. This real eight-space has norm $|a|^2+\sum_j|u_j|^2$. It is closed: multiplying two such elements with top entries $(a,u),(c,v)$ gives top entries $(ac-u\cdot\bar v,\ av+\bar c u-\bar u\times\bar v)$. The bottom entries are the negative conjugate of the new vector and the conjugate of the new scalar, respectively.

Here is the exact orientation of the positive form. For the three coordinate vectors $p_j$ take $H_j=(0,-p_j,p_j,0)$ and $D=(i,0,0,-i)$ with $i^2=-1$. Wilson's axes are

$$ (e_1,e_2,e_4)=(H_1,H_2,H_3),\qquad e_3=D,\qquad (e_7,e_5,-e_6)=(H_1D,H_2D,H_3D). $$

These are a real basis together with the unit. The [FRAME.EXT replay](../../examples/atlas/frame.rs) verifies all 64 products against the oriented Wilson triples. The intersection is exactly $(a,u,-u,a)$ with real $a,u$: the quaternions on $1,H_1,H_2,H_3$. No positive real subspace of the split norm can exceed four dimensions. Thus even changing the placement of the positive form cannot enlarge this overlap.

**Which paired steps keep both?** For real $T$ of determinant one, the step on $(u,f)$ is $(Tu,T^{-\mathsf T}f)$. It always keeps the complex product and the split form. It keeps $f=-\bar u$ for every input exactly when $T^{-\mathsf T}=T$, hence precisely for $T\in SO(3)$. Integral orthogonal columns are signed axes, giving $3!\,2^2=24$ such steps. For plastic the second coordinate vector goes to $(1,0,1)$ but its dual goes to $(1,0,0)$: even $H_2$ leaves the positive form. This classifies only the paired family; integrality in these slots does not certify preservation of a marked Leech lattice.

### When can three vibrations advance a stored product?

The [twelve-edge bridge](readouts.md#can-the-hubs-rule-out-hidden-motion) gives three complex amplitudes without specifying a multiplication. Remove its midpoint: each half is a rank-nine star with arms $1,2,5$. Its adjacency mode at $\mu=2$ falls linearly to zero one site beyond each arm. Rejoin opposite copies with a zero midpoint: this gives a null vector of $2I-A$ **visible** at the hubs. The three **hidden** modes instead have $\mu=-1,0,1$. Their bridge sines also vanish at the midpoint, but $2I-A$ is positive on their span. They recur at every bridge length divisible by six, not just at the rank-nine alignment.

Put their modal coordinates $u_j=\omega_j x_j+i\dot x_j$ into the positive form above, with $\omega_j=\sqrt{(k_0-\kappa\mu_j)/m}$. Supply the complex scalar $a$ separately and hold it fixed. **Exactly one positive sample interval below the Nyquist limit for the whole tree lets a stored product advance like its factors:**

$$T=\frac{2\pi}{\omega_1+\omega_2+\omega_3}.$$

Indeed, after time $s$ each channel gains $g_j=e^{-i\omega_j s}$. The scalar dot term is unchanged. In the first component of the conjugated cross product, multiplying after the step gives $\bar g_2\bar g_3$ where stepping after multiplication gives $g_1$. All three comparisons agree exactly when $g_1g_2g_3=1$. At $T/2$ the cross term reverses despite perfect norm preservation.

Write $W$ for the highest angular frequency in the tree. Since its maximum degree is three and $k_0>3\kappa$,

$$2W\le 2\sqrt{(k_0+3\kappa)/m}<\sum_j\omega_j\le 3W.$$

For the strict inequality divide by $\sqrt{k_0/m}$: the left bound is at most $2\sqrt2$, while $\sqrt{1-r}+1+\sqrt{1+r}$ decreases to $1+\sqrt{2/3}+\sqrt{4/3}$ as $r=\kappa/k_0$ rises to $1/3$. Thus $WT<\pi$ but $2WT>\pi$. Conjugating all channels reverses the total phase without changing $T$. Conjugate just one and the sum loses twice that frequency, putting it strictly between zero and $2W$: no product step then meets the sampling bound.

The host chooses the common hand and the product. Faster sampling still permits reconstruction; it need not commute with multiplication at every sample. [Check all 64 Wilson basis pairs](../../examples/pump_entry/springs.rs) with `cargo test --locked --offline --features experimental --example pump_entry joined_spring_product`.

### What does the plastic root volume split?

**The three modes need a degree-six field. Their associator is rational.** For the roots $r_1,r_2,r_3$ of $X^3-X-1$ put $p(r)=(1,r,r^2)^{\mathsf T}$ and $v=\det[p(r_1),p(r_2),p(r_3)]$. This [oriented volume](pump/unified.md#why-plastics-turn-is-not-rational) has $v^2=-23$. The [splitting field](../research/recursive/six/parts.md#roots-and-complex-numbers) is $\mathbb Q(v,\rho)$ with $\rho$ the real root. Its quadratic subfield $\mathbb Q(v)$ already suffices to split the ordinary rational octonions.

In the Wilson basis above choose $h=3e_3+3e_5+2e_6+e_7$, perpendicular to the quaternions. Then $h^2=-23$: the rational octonions already contain a copy of $\mathbb Q(v)$, generated by $h$. After adjoining $v$ as a **scalar**, $w=h/v$ squares to one. Split the unit into two idempotents:

$$E=(1+w)/2,\qquad F=(1-w)/2,\qquad E+F=1,\qquad EF=FE=0.$$

The three upper axes are $U_j=-EH_j$ and the three lower ones are $L_j=FH_j$. Indeed, in [Cayley–Dickson coordinates](https://math.ucr.edu/home/baez/octonions/node5.html) the product of $a+bw$ and $c+dw$ for quaternions $a,b,c,d$ is $(ac+\bar d b)+(da+b\bar c)w$. Substituting gives the Zorn table: $U_1U_2=L_3$, $L_1L_2=-U_3$ and cyclically, with $U_iL_j=\delta_{ij}E$ and $L_jU_i=\delta_{ij}F$. Neither the axis nor the splitting field of the algebra is unique: any nonzero rational $h$ perpendicular to the quaternions works with a scalar satisfying $v^2=-N(h)$. Over the reals the positive norm forbids this split.

**Why eight and not four?** The Hamilton quaternions still form a division algebra over $\mathbb Q(v)$. A nonzero element $x+vy$ of zero norm, with $x,y$ rational quaternions, would have $y\ne0$. Multiply on the right by $y^{-1}$. The norm of $q+v$ with $q=xy^{-1}$ is $N(q)-23+2v\operatorname{Re}q$, so three rational squares would sum to 23. Take the least common denominator. If even, reduction modulo four forces all three numerators even. If odd, three squares must sum to seven modulo eight, impossible with residues $0,1,4$. This obstruction works for any positive integer congruent to seven modulo eight. Even the magnitudes of the four **integer** coordinates of $h$ are forced: $23-4^2=7$ is impossible, leaving only $9+9+4+1$ up to order.

Write $U(x)=\sum x_j U_j$ and $X_i=U(p(r_i))$. The two ways of multiplying three upper vectors give their [signed volume](recurrences/rulers.md#the-hankel-volume) on opposite diagonals:

$$ (X_1X_2)X_3-X_1(X_2X_3)=vF-vE=-h. $$

An odd permutation negates $v$ and swaps $E,F$. The signs cancel **if the basis follows the order**; with the basis held fixed the associator changes sign. The swap takes $U_j$ to $-L_j$, exchanging the plastic clock and its inverse transpose. Neither needs radicals in Zorn coordinates: $T(x,y,z)=(y,z,x+y)$ has determinant one and $Tp(r)=r p(r)$, so a tick preserves the volume. The [exact replay](../../examples/atlas/plastic_split.rs) checks both orientations, every basis product and all coefficients of the trilinear identity.

### Can the two diagonals trade places on every tick?

Yes, by alternating two moves. Either move repeated alone returns to
the start in eight ticks. Together they carry the growing plastic clock.

Write $J(a,u,f,b)=(b,-f,-u,a)$ for the swap and
$P_A(a,u,f,b)=(a,Au,A^{-\mathsf T}f,b)$ for the paired step,
$\det A=1$. Store $J^k X_k$ instead of the clock state $X_k$.
To advance $X_{k+1}=P_A X_k$, apply $JP_A$ on even ticks and $P_AJ$
on odd ticks (rightmost first). Since $J^2=I$, decoding by $J^{k+1}$
gives the right answer **at every tick**, even when switching from
plastic to [padded golden](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes).
The turn chooses which diagonal marks the reference. It does not
select a preferred center of space or move a physical hub.

**Why not repeat one exchange?** In these coordinates $JP_AJ=P_{A^{-\mathsf T}}$.
For $A=T$, $(P_TJ)^2=P_{TT^{-\mathsf T}}$ acts on the upper triple by
$(x,y,z)\mapsto(z,x,y-x+z)$, with characteristic polynomial
$(t-1)(t^2+1)$. This has order four, so $P_TJ$ and its conjugate
$JP_T$ have order eight.

Even changing the exchange cannot hide a full plastic triple behind a
fixed linear reader. Every real linear product automorphism exchanging
$E,F$ is $P_AJ$: composing with $J$ fixes both, so the
[paired-map criterion](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes)
applies. Its square is $P_B$ with $B=AA^{-\mathsf T}$. Since
$(B-I)A^{\mathsf T}=A-A^{\mathsf T}$ is skew in odd dimension, $B$ fixes
a direction. Its other eigenvalues are reciprocal, so $B$ and
$B^{-\mathsf T}$ together supply at most two distinct eigenvalues
other than one. A linear readout advancing by $T$ for all initial
triples would make $T^2$ a quotient of that squared step on the span
of the trajectories. But the three squared plastic roots are distinct
and none is one (no roots are opposite or equal to $\pm1$).

**Restart needs the turn.** For the same stored $U_1$, the two plastic
moves give $-L_3$ and $L_1-L_3$. Both histories are possible because
the steps are invertible. Keep parity unless the tick number or a
known pair of unequal diagonal labels already gives it. Replay
`cargo test --locked --offline --features experimental --example atlas alternating_diagonal_exchanges`.

### Can one octonion port calibrate all three?

**Yes. Seven line readings on one port, or five spread across the ports.**
The saving requires a known link. Take three unknown proper rotations
of the ordinary real octonions, one per input and one on the output, with
$$ (Ax)(By)=C(xy)\qquad\text{for all }x,y. $$
A query sends a known nonzero vector to a chosen port and returns its
whole image **line** in marked coordinates, not a scalar or a product of
two unknown inputs. Calibrate the three maps up to sign. For staggered
readings of $A_t=P_t A$ undo the known rotation $P_t$ on each return,
likewise at the other ports. Without such a link even five visits at
known ticks need not observe one fixed triple.

**Three roles, six orders.** This is [octonion triality (Baez, §2.4)](https://arxiv.org/abs/math/0105155).
With $Kx=\bar x$, the equation says $(A,B,KCK)$ preserves
$\operatorname{Re}((xy)z)=\langle xy,\bar z\rangle$. The real part ignores
rebracketing and is cyclic. Reversal conjugates all three arguments.
Thus cycle the three maps freely; for an odd permutation also replace
each map $D$ by $KDK$. Convert the last map back by $K$ on both sides.
These are six ways to assign roles, not six independent clocks.

**One port.** Any proper rotation can serve as $C$. Write $M_u x=(ux)u$
for unit $u$. The Moufang identity $(ux)(yu)=M_u(xy)$ supplies the
companions $L_u,R_u$. Reflection normal to $u$ is $-M_u K$, so a pair
of reflections gives $M_u M_{\bar v}$. Compose the companions in the
same order. This covers every proper rotation: reflect each moved basis
image onto its target in turn, fixing earlier targets; determinant one
requires an even count.

Two lifts of the same $C$, composed one with the inverse of the other,
give $(Dx)(Ey)=xy$. Setting either argument to one forces
$Dx=xu,\ Ey=\bar u y$ for $u=D1$. Put $y=uz$: then $(xu)z=x(uz)$
for all $x,z$. A nonreal $u$ fails: choose $x$ not commuting with it and
$z$ a unit perpendicular to their quaternion algebra. By doubling,
$(xu)z-x(uz)=(xu-ux)z\ne0$. Thus a signed $C$ leaves only one common
input sign. On quaternions **every** unit $u$ survives.

Now probe $1+e_j$ for the seven imaginary basis units. Their pairwise
dot products are one, fixing relative signs after matching lengths.
Orientation fixes the last column on the orthogonal complement. Flipping
all seven signs flips that column too. Six queries cannot suffice: along
the identity answers one can still rotate an unseen two-plane.

**Five across the ports.** Use quaternion units $i,j$ and a unit $\ell$
perpendicular to their quaternion algebra. Read the lines of
$$ A1,\quad B1,\quad A(1+i),\quad B(1+j),\quad C(1+\ell). $$
Choose signs for $a=A1,b=B1$; then $C1=ab$. Orient the last three
returns to have dot product one with $a,b,ab$ respectively. Subtract
those references to get $Ai,Bj,C\ell$. The rest needs no factorization:
$$ Cx=(Ax)b=a(Bx),\qquad C(xy)=\big((Cx)\bar b\big)\big(\bar a(Cy)\big). $$
So $Ci,Cj,C\ell$ give the other four basis images by forming
$ij,i\ell,j\ell,(ij)\ell$. Recover $Ax=(Cx)\bar b$ and $By=\bar a(Cy)$.
Even two accessible ports suffice: replace the last query by $A(1+\ell)$.
The exact signed ambiguity is $(sA,tB,stC)$ for $s,t=\pm1$; keep the
signs of the first two returns if signed predictions matter. No number of
line readings distinguishes those four choices.

**Why four fail even adaptively.** Follow the identity answers. For probes
in two different roles, change coordinates by a related triple taking the
two unit directions to $1,1$. To see this is possible, put
$G_u=(L_u,R_u,M_{\bar u})$ in the cyclic convention. Then
$G_a (R_v,M_{\bar v},L_v) G_{\bar v}$ takes the first two units to
$(a,\bar v^3 a)$. Choose $\bar v^3=b\bar a$ in a complex slice and invert
the triple. The remaining two vectors fit in a quaternion algebra $H$.
Fix $H$ and negate $H^\perp$: by [doubling](https://math.ucr.edu/home/baez/octonions/node5.html)
this is an automorphism. Apply it in all three roles and conjugate back.
All four answers agree even with signs, yet some other lines move. For
the first four queries above, $\ell\mapsto-\ell$ preserves them all but
changes the fifth line from $1+\ell$ to $1-\ell$.

Replay the six orders and all basis products:
`cargo test --locked --offline --features experimental --example pump_entry triality_calibration`.

### Which hand carries the volume?

**A transported product need not be an automorphism.** Three maps can satisfy $(AX)(BY)=C(XY)$ without being the same map. In the split algebra let $h=\operatorname{diag}(t,t^{-1})$, $t>1$. Write $E,F$ for the top and bottom diagonal axes and $U,V$ for the upper and lower triples. Left and right multiplication by $h$ commute. Here are their gains, not their logarithms:

| Action | $E$ | $U$ | $V$ | $F$ |
|---|---:|---:|---:|---:|
| $L_h$ | $t$ | $t$ | $1/t$ | $1/t$ |
| $R_h$ | $t$ | $1/t$ | $t$ | $1/t$ |
| $L_hR_h$ | $t^2$ | 1 | 1 | $1/t^2$ |
| $L_hR_h^{-1}$ | 1 | $t^2$ | $1/t^2$ | 1 |

Each map keeps the split norm. The expanding four-planes of the first two are a row and a column, meeting on $E$. They are totally null, not ideals: two upper axes multiply into the lower triple and vice versa. In the ordinary algebra a nonzero multiplier scales **every** length by the same factor. These split gains make no claim of lattice integrality.

The first three rows are a related triple: $(hX)(Yh)=h(XY)h$. Each term of the top diagonal product gains $t^2$, each bottom term gains $t^{-2}$, and all the off-diagonal terms have cancelling gains. None of these three actions fixes the unit. The relative step does, but $U_1U_2=V_3$ would require $t^4=t^{-2}$ for multiplication to survive.

**The entire action, not just one gain.** Write $D(a,T)=\operatorname{diag}(a,T,T^{-\mathsf T},1/a)$ on these four slots. For $a>0$ and $\delta=\det T>0$ the unique related triple within this family with positive end gains and prescribed first map is

$$A=D(a,T),\qquad B=D(b,T/(ab)),\qquad C=D(ab,T/b),\qquad b=\sqrt{\delta/a}.$$

Indeed the diagonal units force the first gain of $C$ to be $ab$. Multiplying an upper vector on either side by the appropriate diagonal unit forces its two companion matrices as displayed. The dot terms then match. Crossing the upper vectors gives $(\delta/(ab))T^{-\mathsf T}(u\times v)$, which must equal $bT^{-\mathsf T}(u\times v)$. The lower cross gives the reciprocal condition. Thus the square root is both necessary and sufficient. For rational data, doubling just one primal axis with $a=1$ costs $\sqrt2$ in the other two norm-preserving maps.

**If the volume is allowed to move, the root disappears.** For *any* invertible real $T$ put $P=D(1,T)$. The actual [even exterior action](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) of $\operatorname{diag}(1,T)$ is $M=\operatorname{diag}(1,T,\delta T^{-\mathsf T},\delta)$, not generally $P$. Put the volume gain on the other end instead to get $M'=\operatorname{diag}(\delta,T,\delta T^{-\mathsf T},1)$. Then

$$M(X)P(Y)=M(XY),\qquad P(X)M'(Y)=M'(XY).$$

For positive determinant, the first identity follows by taking $A=C=M/\sqrt\delta$, $B=P$ above; the second takes $A=P$, $B=C=M'/\sqrt\delta$. After clearing denominators these are polynomial identities, so they also hold at negative determinant. Both exterior variants multiply the norm by $\delta$. At determinant one all three maps coincide, recovering the plastic and padded golden automorphisms. [Exact basis replay](../../examples/atlas/frame.rs): `cargo test --locked --features experimental --example atlas transport`.

### What survives when the cell goes flat?

The exterior map $M$ still exists when $T$ has rank $r<3$. Put $W=\operatorname{im}T$ and $K=\operatorname{cof}T$, so $K(p\times q)=Tp\times Tq$ even at a collapse. The surviving slots are

$$\mathbb R E\ \oplus\ U(W)\ \oplus\ V(\operatorname{span}\{u\times v:u,v\in W\}).$$

Their dimensions sum to $1+r+\binom r2=2^r$. The lower part is zero unless $r=2$, when it is the line normal to $W$. The whole image is totally null and closed under multiplication. In addition to $E^2=E$, $EU=U$ and $VE=V$, the only possible nonzero products are $U(u)U(v)=V(u\times v)$ at rank two. Thus rank two keeps a plane and its oriented area line, rank one keeps only a line beside $E$, and rank zero keeps $E$ alone.

**Which right inputs still work?** For $Y=(c,v,f,d)$ we want some $Z$ with $M(X)Z=M(XY)$ for *every* $X$. If $Tk=0$, choose $X=U(k)$. The left side vanishes but the top scalar on the right is $k\cdot f$. Hence $f$ must annihilate the kernel, equivalently $f=T^{\mathsf T}g$.

That is sufficient: set $Z=(c,Tv,g,d)$ using **any** such lift. In the upper cross term use
$(Kp)\times g=T(p\times T^{\mathsf T}g)$
(the invertible identity extended polynomially). In the lower slots use $Kf=KT^{\mathsf T}g=0$ and $(Kp)\cdot Tv=0$. The dot term $Tu\cdot g=u\cdot f$ gives the required top scalar. Thus exactly $5+r$ input dimensions survive; two lifts need not agree until multiplied. Conjugation $(a,u,p,b)\mapsto(b,-u,-p,a)$ reverses products and exchanges $M,M'$, giving the same criterion on the other hand.

Small nonzero gain is different from zero: for $T=\operatorname{diag}(1,1,\epsilon)$ a third lower axis needs gain $1/\epsilon$ before collapse and has **no** lift at zero. Enlarging the scalar field cannot undo that loss. [Replay](../../examples/atlas/frame.rs): `cargo test --locked --features experimental --example atlas collapsed_transport`.

### A four-coordinate display can require eight coordinates of memory

Save a real linear record of $X$ **before** learning the next $h$ right factors. It must answer every requested $M(((XY_1)Y_2)\cdots Y_j)$ for $0\le j\le h$. How many independent numbers must survive?

| Rank of $T$ | Now | One step | Two steps | Three or more |
|---|---:|---:|---:|---:|
| 2 | 4 | 8 | 8 | 8 |
| 1 | 2 | 6 | 8 | 8 |
| 0 | 1 | 4 | 7 | 8 |

**Proof.** Let $N_0=\ker M$ and $N_{j+1}=\{X:XY\in N_j\text{ for all }Y\}$. These spaces shrink because the unit is allowed. A record's kernel must lie in $N_h$: otherwise it identifies zero with a state that gives a different answer. Coordinates modulo $N_h$ suffice by linearity. This is a minimum for linear records, not a count of bits or of observations along a single trajectory.

At zero steps save the independent entries of $M(X)$. At one step, writing $X=(a,u,p,b)$, the top scalar $ac+u\cdot f$ forces $a,u$. With both zero the remaining tests are $T(p\times f)=0$ and $K(cp+bf)=0$ for all $c,f$.

- At rank two a nonzero $p$ would sweep a plane into a one-dimensional kernel. Thus $p=0$ and then $b=0$ since $K\ne0$. Save everything.
- At rank one $K=0$. Only $p$ parallel to the row of $T$ is invisible, together with arbitrary $b$. Save $a,u$ and two transverse coordinates of $p$. To stay invisible for another step, the upper component $-p\times f$ must vanish for every $f$, and $bf$ must stay on the row line. This forces $p=b=0$.
- At rank zero save just $a,u$ for one step. For two, the same upper component forces $p=0$ in the invisible space, so also save $p$. For three, $bf$ forces $b=0$ there. Save everything.

**One witness for all three deadlines.** Project onto the first $r$ axes. Start with $F$ instead of zero and multiply successively on the right by $V_3,V_2,V_1$. The states are $F\to V_3\to U_1\to E$. They first show on the display at steps one, two and three respectively. Replacing the first two steps by $F(V_3V_2)$ gives zero instead.

**When compression works.** Require each incoming lower covector to annihilate $\ker T$. Then the preceding lift rule updates the display itself indefinitely, with no extra state. The same dot has a different memory cost depending on the future operations promised. [Replay](../../examples/atlas/frame.rs): `cargo test --locked --features experimental --example atlas exterior_memory`.

### Can one scalar read the whole split state without a reset?

**Yes, if the reader controls the turns.** Keep the hidden state $X=(a,u,f,b)$ intact except for known right multiplications. Read only its first slot. This is a projection of the display, not a replacement of the state by that projection.

Write $V_i=V(e_i)$. A step labelled $i$ multiplies the current state on the right by $1+V_i$, of norm one. In Zorn coordinates it sends
$$ (a,u,f,b)\longmapsto(a+u_i,\ u-f\times e_i,\ f+b e_i,\ b). $$
The inverse uses $1-V_i$. Repeating just label 1 forever cannot distinguish $U(e_2)$ from $U(e_3)$: both stay fixed at a zero reading. Label 3 separates them in one tick.

Read once at the start and then after each letter of **1213121**. For successive differences $d_i=s_i-s_{i-1}$ of these eight readings, back substitution in the step above gives the **initial** coordinates, without division:

$$\begin{aligned}
a&=s_0,& u_1&=d_1,& f_3&=d_3-d_1,\\
u_2&=d_2+f_3,& f_2&=d_1+2f_3-d_7,& b&=d_7-d_5-f_3,\\
f_1&=d_6-u_2+3f_3-b,& u_3&=d_4+f_1-2f_2.
\end{aligned}$$

For example, $(1,2,3,4,5,6,7,8)$ gives $1,3,-1,8,19,14,9,19$. Now choose label 3. The current third upper component is $u_3+4f_2-2f_1=2d_4-u_3$, so the next reading must be **37**. Or use the eighth step to restore the initial state instead.

**Why this word?** Write products of actions in chronological order. Right multiplication by $V_i$ gives a square-zero operator $D_i$; the three anticommute by polarizing right alternativity on the totally null lower space. In the exterior algebra on $d$ such letters, take $W_0$ empty and $W_d=W_{d-1}\,d\,W_{d-1}$. The $2^d$ prefix products of $1+D_i$, including the empty product, form an integer basis. Indeed the first half gives the old basis by induction. The second half consists of $P(1+D_d)Q$ with $P$ the old full product and $Q$ ranging over old prefixes. Modulo the old span these are $P D_d Q$, a basis of the new part since $P$ is a unit with integral inverse.

That basis alone does not guarantee a useful port. Here applying the top read to the ordered monomials of degrees zero through three gives $a$, the three $u_i$, the three $f_i$ up to signs and order, then $-b$. Thus the port sees every direction. Fewer than eight linear scalar readings leave a nonzero common kernel on the eight real slots, even adaptively: follow the all-zero answers and take a nonzero state in that path's kernel. This is exact identification under chosen actions, not recovery from a passive orbit or correction of a bad sample.

With three anticommuting letters of square $-1$, the prefixes of `1213121` instead give the eight monomials up to sign, in reflected Gray order. In the [ordinary scan](#what-does-the-same-word-read-on-ordinary-octonions) the absolute determinant of the real-part readings measures the fourth power of the associator length, divided by 16. In the [closed Leech walk](leech/shell.md#can-a-closed-walk-reveal-the-entire-starting-state) the original three probes give index $3969$.

**One more step closes the run.** Reversing an exterior monomial of degree two or three changes its sign. The word is a palindrome, so its product is unchanged by reversal and these grades vanish over the integers. Only the constant and the three letter counts remain: the seven steps together act as right multiplication by $1+4V_1+2V_2+V_3$. Multiply once by $1-4V_1-2V_2-V_3$ to return. This is shortest with one fixed scalar reading per tick: a closed run of $n$ steps gives at most $n$ distinct linear tests since the final read repeats the first.

Replacing seven steps by their composite preserves the endpoint but destroys evidence. The two reads are $s_0=a$ and $s_7=a+4u_1+2u_2+u_3$; closing gives $s_8=s_0$. The bottom diagonal unit $F$ gives $0,0,0,0,0,-1,0,0$ through tick seven; zero gives eight zeros. The compressed run cannot tell them apart.

From source, run [SENSE.ALIAS](../atlas/sense.md#sensealias--what-sampling-cannot-see) to compute this contrast, recover all eight basis axes and compare the two eighth-step choices: `cargo run --locked --offline --features experimental --example atlas -- --card SENSE.ALIAS`. The [focused test](../../examples/atlas/frame.rs) runs without the card and pins both tapes: `cargo test --locked --offline --features experimental --example atlas one_scalar_reads`.

### What does the same word read on ordinary octonions?

**One signed coordinate at a time.** Take perpendicular imaginary units $a,b$ and a unit $c$ perpendicular to their quaternion algebra $H$. Number the doubling basis
$$ (1,a,b,ab,c,ac,bc,(ab)c) $$
from zero. By [Cayley–Dickson doubling](https://math.ucr.edu/home/baez/octonions/node5.html), basis multiplication XORs these binary labels up to sign. In [Wilson's table, §2](https://webspace.maths.qmul.ac.uk/r.a.wilson/pubs_files/octoLeech1rev.pdf) use $a=e_1,b=e_2,c=e_3$, **not** $c=e_4=ab$. The third letter has binary label 4.

Read the real part initially and after each right multiplication in `1213121`, with letters $a,b,c$. Each step flips its bit. Only coordinate $t\mathbin{\mathrm{xor}}\lfloor t/2\rfloor$ reaches the real slot at time $t$: the [reflected Gray order](https://arxiv.org/html/2202.01280v4#S3.SS1) $0,1,3,2,6,7,5,4$. Write $x=p+r c$ with $p,r\in H$. The first four reads are $(p_0,-p_1,-p_3,-p_2)$: the real part associates and the right Moufang identity $[(yx)a]x=y(xax)$ ([Schafer, Ch. III, identity (8)](https://www.gutenberg.org/ebooks/25156)) gives $((xa)b)a=x(aba)=xb$. Indeed, polarizing right alternativity gives $R_aR_b+R_bR_a=-2\langle a,b\rangle I$ and $R_a^2=-I$. After the fourth step
$$ (xb)c=r b+(p b)c. $$
Apply the same four reads to $rb$ to obtain the whole tape:
$$ (x_0,-x_1,-x_3,-x_2,-x_6,x_7,-x_5,-x_4). $$

Both `121` blocks act as $b$, so the seven steps act as $bcb=c$ by the same identity. The endpoints alone read only $x_0,-x_4$. Appending **the same** letter $c$ returns the coordinate labels but sends $x$ to $-x$; a second cycle restores $x$. If the inverse letter $-c$ is allowed, close in eight steps instead. In the [split scan](#can-one-scalar-read-the-whole-split-state-without-a-reset) the same schedule needs differences to decode, and its seven-step composite is not one letter. The closing step cancels all three letter counts.

**Recovery needs less than a Gray frame.** For independent imaginary units $a,b$, put $u=aba=b-2\langle a,b\rangle a$. The first four reads pair $x$ with the basis $1,-a,\overline{ab},-u$ of $H$; the next four recover the $H$ component of $(xu)c$. Subtract the known contribution of $x_H$. On $H^\perp$, multiplication by $u$ stays in $H^\perp$, then $c^\perp$ maps it onto $H$ by doubling and norm composition unless $c\in H$, when the entire complement is hidden. The seven steps act as $ucu=c-2\langle u,c\rangle u$, so appending $c$ gives $-I$ exactly when $c\perp u$.

**The eight reads measure the associator.** The real part associates, so the read after $t$ steps is $\operatorname{Re}(xW_t)=\langle x,\overline{W_t}\rangle$ with the right-nested word $W_t=l_1(l_2(\cdots l_t))$. Thus $W_0,\dots,W_3=1,a,ab,a(ba)$ lie in $H$, and $W_{4+k}=a(b(a(cW_k)))$. Left multiplication by the unit $a$ or $b$ is an isometry preserving $H$ and $H^\perp$; by doubling, $c_HW_k\in H$ and $c^\perp W_k\in H^\perp$. The read matrix is therefore block triangular. With $t=\langle a,b\rangle$, the $H$ block has Gram determinant $(1-t^2)^2$, and $W\mapsto c^\perp W$ is $\lVert c^\perp\rVert$ times an isometry from $H$ onto $H^\perp$. The associator alternates and vanishes on $H$ (Artin), so $[a,b,c]=[a,b-ta,c^\perp]$. That is twice the product of three orthogonal letters, the third orthogonal to the product of the first two ([basic triple](https://arxiv.org/abs/math/0105155)). Hence
$$ \lvert\det\rvert=(1-t^2)^2\lVert c^\perp\rVert^4=\tfrac1{16}\lVert(ab)c-a(bc)\rVert^4 $$
for every imaginary unit triple, dependent letters included. It is $1$ exactly for a Gray frame ($t=0$, $c\perp H$) and $0$ exactly when $b=\pm a$ or $c\in H$. It is the volume the reads give a unit cube of starts. Full rank and eighth-step negation are independent. With $a\perp b$, choosing $c=a$ gives rank four but appending $c$ still negates every start. Choosing $c=(b+e)/\sqrt2$ with a unit $e\perp H$ reads everything but appending $c$ does not negate every start.

The norm identity is classical: [Salamon and Walpuski, (4.5) and (5.18)](https://walpu.ski/Research/Octonions.pdf#page=14) give $\det\operatorname{Gram}(a,b,c)=\langle ab,c\rangle^2+\|(ab)c-a(bc)\|^2/4$; their bracket is half the full associator used here.

The [ordinary replay](../../examples/pump_entry/octonion.rs) checks negation by the eighth letter $c$ and return by $-c$ on all eight axes of the doubling frame, with in-plane and tilted controls. It also compares the integral form $16\lvert\det\rvert=N(a)^6N(b)^2\lVert[a,b,c]\rVert^4$ with the actual product, and $\lVert[a,b,c]\rVert^2(N(a)N(b)-\langle a,b\rangle^2)$ with four times the Gram determinant of $1,a,b,ab,c$. It takes $a\in\{e_1,e_1+e_2\}$ and, up to sign, every imaginary $b,c$ with one or two nonzero entries, each $\pm1$. [Run it from the sheet](identities/frames.md#read-ordinary-octonions-in-gray-order).

### How much noise does the volume predict?

**The volume fixes average squared error but not the worst amplification.** Read against a fixed unit vector $m$ before and after each right step of $a,b,a,c,a,b,a$ for imaginary units $a,b,c$. The rows of $T$ are the transposes of $m_i=P_i^t m$, where $P_i$ applies the first $i$ steps and $P_0=I$. Set $t=\langle a,b\rangle$, $u=aba=b-2ta$ and
$$
h=\langle u,c\rangle,\qquad \Delta=\det\operatorname{Gram}(a,b,c),\qquad
\mu=\langle m_0,m_5\rangle,\qquad g=\Delta-\mu^2.
$$
The squared singular values follow from
$$
\det(\lambda I-TT^t)=\big[(\lambda^2-2\lambda+g)^2-4t^2h^2\lambda^2\big]^2,
\qquad |\det T|=g^2.
$$
Each quadratic $\lambda^2-2(1\pm th)\lambda+g$ supplies two squared singular values, each counted twice. For $g>0$, summing their reciprocals gives $\|T^{-1}\|_F^2=8/g$: zero-mean read errors with covariance $\sigma^2 I$ give expected **total** squared reconstruction error $8\sigma^2/g$. The largest and smallest roots come from the same quadratic and multiply to $g$. Thus the condition number and worst absolute reconstruction error per unit of read error satisfy
$$
\kappa_2(T)=\frac{1+|th|+\sqrt{(1+|th|)^2-g}}{\sqrt g},\qquad
\|T^{-1}\|_2=\sqrt{\kappa_2(T)/\sqrt g}.
$$

**Proof.** Write $A,B,C,U$ for right multiplication by $a,b,c,u$ respectively; matrices act on columns. Let $D$ have rows given by $m,-Am,ABm,-Um$. The last four row vectors are the same four transformed by $V=UC$, the transpose of the first four steps $CU$. Write $S$ for the swap of the two halves of four coordinates and $w=\langle a,c\rangle+th$. The [Clifford relations](https://math.ucr.edu/home/baez/octonions/node6.html) $AB+BA=-2tI$ and their analogues give
$$
G=DD^t=I-tS,\qquad DVD^t=-hG+K,\qquad
K=\begin{pmatrix}0&\mu&w&0\\-\mu&0&0&w\\-w&0&0&-\mu\\0&-w&\mu&0\end{pmatrix}.
$$
Indeed $V+V^t=-2hI$; for entry $(0,2)$ use $AB=-UA$ and $UCU=C-2hU$, so $\langle m,VABm\rangle=\langle a,c\rangle+2th$. Entries $(0,3),(1,2)$ vanish by skew symmetry of $UCU$ and $BACAB$; $BAU=A$ gives the opposite signs at $(0,1),(2,3)$.

Taking normalized sums and differences of the two four-row groups gives Gram diagonal blocks $(1\mp h)G$ and off-diagonals $\pm K$. Since $SK=-KS$ and $K^2=-(\mu^2+w^2)I$, $K$ joins opposite sign spaces of $S$ by a scaled isometry (or is zero). Each paired two-dimensional block has trace $2(1\pm th)$ and determinant $(1-t^2)(1-h^2)-w^2-\mu^2=g$ by expanding $\Delta$. Each sign occurs twice, even for singular scans.

**What volume leaves free.** Subtracting gives
$$
(1-|th|)^2-g=(|t|-|h|)^2+w^2+\mu^2.
$$
For $0<g\le1$ the entire interval $0\le |th|\le1-\sqrt g$ occurs even for $m=1$. Fix $t=\sqrt{1-\sqrt g}$, take a unit $e\perp H$ and set $c=t v+\sqrt{1-t^2}\,e$. Rotate $v$ from $(ab+t)/\sqrt{1-t^2}$ to $u$ in their plane. The perpendicular component stays fixed while $h$ runs from zero to $t$.

**Change the letters, keep the volume.** In Wilson order ($e_1e_2=e_4$), fix $m=1$, $a=e_1$, $b=(3e_1+4e_2)/5$ and vary $c=(3v+4e_3)/5$. Every row below has $g=256/625$ and expected squared error $625/32$ at identity covariance. Only the first gives eighth-step negation. The first and last attain the sharp bounds; the last two columns are rounded.

| $v$ | $th$ | Worst gain $\lVert T^{-1}\rVert_2$ | Condition number $\kappa_2$ |
|---|---:|---:|---:|
| $e_4$ | $0$ | 2.08 | 2.763 |
| $e_2$ | $36/125$ | 2.42 | 3.759 |
| $u$ | $9/25$ | 2.50 | 4.000 |

**Which loss can moving the probe repair?** If $\Delta=0$, no probe works. Otherwise orthonormalize $a,b,c$ in order to $\alpha,\beta,\gamma$. The symmetric involution $\Theta=R_\alpha R_\beta R_\gamma$ has two four-dimensional sign spaces: a perpendicular imaginary unit interchanges them by right multiplication. Put $m_\pm=(I\pm\Theta)m/2$ and $e_\pm=\|m_\pm\|^2$. In $m_5=-UCA m$ the single-letter terms are skew and the alternating triple has coefficient $-\sqrt\Delta$ since $(u,c,a)$ has the orientation and volume of $(a,b,c)$. Thus
$$
\mu=-\sqrt\Delta(e_+-e_-),\qquad g=4\Delta e_+e_-.
$$
At fixed letters, equal energy maximizes volume and minimizes both errors. By Cauchy–Schwarz on each side the nearest balanced probe is $(m_+/\|m_+\|+m_-/\|m_-\|)/\sqrt2$ when both parts are present.

**Can more steps repair a blind probe?** Not with the same letters. Take orthonormal letters, $A=R_\alpha$, $B=R_\beta$ and $\Gamma_v=ABR_v$ for unit imaginary $v\perp\alpha,\beta$. These symmetric involutions anticommute for perpendicular labels. A unit probe $m$ has [quaternionic Hopf](golden/reflections.md) label $z$ with $z\cdot v=\langle m,\Gamma_vm\rangle$. Then $\Theta=\Gamma_\gamma$ and $\nu=e_+-e_-=z\cdot\gamma$. Slot five reads $m_5=-\Theta m$, whose label is $z'=2\nu\gamma-z$, and
$$
T^{\mathsf T}T=P_z+P_{z'}=I+\nu\Theta,\qquad |\det T|=(1-\nu^2)^2=(\lVert z'-z\rVert/2)^4,
$$
with $P_y=(I+\Gamma_y)/2$. Each letter commutes with $\Theta$, so every word, inverses included, preserves $e_\pm$. At a pole ($|\nu|=1$) all rows lie in one four-space. Starts differing only in the other give identical tapes. Since $\Gamma_z=\pm\Theta$ fixes every row and the probe but negates the missing space, a rule commuting with it can return only zero there.

All unit directions in the missing space tie. Along $\cos(s)m+\sin(s)\Gamma_qm$ as $s\downarrow0$, the nearest balanced probe tends to $(m+\Gamma_qm)/\sqrt2$, a different limit for each transverse unit label $q$. Retain one signed label $d\perp z$: $u=\Gamma_dm$ is a missing unit direction, already read as $-m_5$ in a scan with the same $a,b,m$ and third letter $d$. Keep rows 0–3 and read rows 4–7 with $u$. The rows are now orthonormal; rank four required at least four replacements. `ordinary_gray_scan_blind_half_needs_a_remembered_direction` checks the operator identity, both energies along a word, $u=-m_5$ and the switch for every transverse $d$ on the blind real probe with $e_1,e_2,e_4$.

**Can calibrated poses choose the missing half?** Move the observer, not the state. On Wilson's $L$ with letters $e_1,e_2$, the [marked tick](ladder/lattice.md#glue-three-blocks-do-not-just-stack-them) satisfies $C\Gamma_j C^{-1}=\Gamma_{\pi(j)}$ for $\pi=(3,5,7,4,6)$. At pose $x_i=C^{-i}x$ let $P_i$ project onto $x_i,Ax_i,Bx_i,ABx_i$. Then $2P_i-I=\Gamma_{z_i}$ with $(z_i)_j=z_{\pi^i(j)}$. Summing over five poses replaces every coordinate by their sum $\tau_0$:
$$
2\textstyle\sum_{i=0}^4P_i-5I=\tau_0\mathcal S,\qquad \mathcal S=\sum_{j=3}^7\Gamma_j,\quad \mathcal S^2=5I.
$$
At a pole $z=\sigma e_\ell$, so $\tau_0=\sigma$, and $F=\sum P_i-2I=(I+\sigma\mathcal S)/2$ satisfies $F^2=F+I$. It equals the bridge's $\Phi$ when $\sigma=1$ and $I-\Phi$ when $\sigma=-1$, and no coefficient is fitted. The golden law comes from keeping both cross terms. $F_k=P_0+\sum_{i=1}^k(P_i-I/2)$ makes $2F_k-I$ a sum of $k+1$ anticommuting involutions, so $F_k^2-F_k=(k/4)I$, and only $k=4$ gives the unit. The one-way $E_k=P_0+(I-P_0)F_kP_0$ has the same $E_kx=F_kx$ but $E_k^2=E_k$. For every root $x$, $u=(F-I)x$ is a root over $-z$ perpendicular to $x$, the missing direction for the four-row switch above. Reading $Fx$ throughout is also orthogonal. Only the first application is balanced. Frozen, $F^rx=f_{r+1}x+f_ru$ for Fibonacci $f_r$, so $\nu_r=\sigma(f_{r+1}^2-f_r^2)/(f_{r+1}^2+f_r^2)$, and the normalized volume $(1-\nu_r^2)^2$ runs $0,1,(4/5)^4,\ldots$ and tends to $16/25$.

**What do the five poses measure?** Fix $e_1,e_2,e_4$ and put $N=\|x\|^2$. The correlations $-\langle m_0,m_5\rangle/N$ read $z_4,z_6,z_3,z_5,z_7$ in turn, not the quaternion phase: $x$ and $Ax$ agree. Every root has four orthogonal poses and one blind pose. On one input the forty rows give $\sum_iT_i^{\mathsf T}T_i=N(5I+\tau_0\Gamma_4)$ with eigenvalues $N(5\pm\tau_0)$, four times each. Unit uncorrelated noise costs $40/(N(25-\tau_0^2))$ in total. For unit probes that is $5/3$ in a root direction, against $2$ for the four orthogonal passes alone. It is $8/5$ at $\tau_0=0$, where the projector sum is scalar and the golden split is gone. Replay: `cargo test --locked --offline --features experimental --example pump_entry half_product::planes`.

**Change the probe, keep the letters.** Fix $e_1,e_2,e_4$. The real read misses half the state. Since $\Theta$ fixes $1$ and negates $e_3$, the probes $1,(2+e_3)/\sqrt5,(1+e_3)/\sqrt2$ give $g=0,16/25,1$ respectively. The last reads orthogonally without changing a step. These are real probes, not necessarily lattice vectors. The [same replay](identities/frames.md#read-ordinary-octonions-in-gray-order) checks the blocks and the first eight Gram power sums from actual products; Newton's identities determine the characteristic polynomial.

**Buy eight sparse readings before changing the clock.** With the same letters, offer the two signed-coordinate probes $1$ and $e_3$ once per tick at equal cost. The $2^8$ fixed schedules contain 16 orthonormal ones: each repeated axis pair within a probe requires using the other probe on one of its ticks. Keeping $1$ throughout gives rank four and smallest singular value zero; choosing $1$ at 0–3 then $e_3$ at 4–7 gives rank eight and smallest singular value one. Greedy rank gain (ties buy $1$) ties that fixed schedule. An adaptive reader can swap the probes at ticks 1 and 4 after a positive first read and still tie in both branches. No eight unit rows can have smallest singular value greater than one since the squared singular values sum to eight. The adaptive comparison is branchwise, not a guarantee under unknown noise.

Drop tick zero of the fixed split and zero becomes indistinguishable from $e_0=1$. Rounding all eight readings to multiples of two with ties to even also merges that pair; $2e_0$ still differs. Use the fixed split: on this menu it buys the same best conditioning without using the answer to schedule the next read. Replay: `cargo test --locked --offline --features experimental --example pump_entry sparse_unit_reads`.

**Skip the two-moment screen here.** For the actual eight rows $H$
of a schedule put $G=H^\top H$. Cauchy–Schwarz on the nonzero eigenvalues
gives $(\operatorname{tr}G)^2/\operatorname{tr}(G^2)\le\operatorname{rank}H$
when $G\ne0$. For each probe the steps above repeat signed axes up to
sign at tick pairs $(0,5),(1,4),(2,7),(3,6)$. The two probes use
disjoint sets of axes. Choosing the same probe on $d$ pairs therefore
leaves $d$ missing axes and $d$ doubled ones. The diagonal counts give
$$
\det(\lambda I-G)=\lambda^d(\lambda-2)^d(\lambda-1)^{8-2d},
\qquad \operatorname{rank}H=8-d,\qquad
\frac{(\operatorname{tr}G)^2}{\operatorname{tr}(G^2)}=\frac{64}{8+2d}.
$$
Rounding the bound **up** happens to recover every rank here, for
$d=0,\ldots,4$. But counting equal pairs already gives the rank, and
for the best schedules we can stop at the first repeat. Across the
256 schedules that takes $256+128+64+32=480$ pair comparisons instead
of 1,024 to obtain every ratio. Only $d=0$ has smallest singular value
one; all other schedules have zero.

Outside this menu the bound cannot price noise. For
$G=\operatorname{diag}(1,1,1,\epsilon)$ with $0<\epsilon<1$ it is
$(3+\epsilon)^2/(3+\epsilon^2)>3$. This certifies rank four even as
the bound tends to three and the weakest singular value of $H$,
$\sqrt\epsilon$, tends to zero.

## Where do the classifications place these carriers?

| Representation | Marked operation and read | What it keeps or loses |
|---|---|---|
| [Formally real Jordan algebras](https://doi.org/10.2307/1968117) (Jordan, von Neumann and Wigner) | Every finite-dimensional one is a direct sum of spin factors $\mathbb R\oplus\mathbb R^n$, $H_n(\mathbb R)$, $H_n(\mathbb C)$, $H_n(\mathbb H)$ and the exceptional $H_3(\mathbb O)$. In the marked corner, the common-diagonal nine-axis slice is the spin factor $\mathbb R\oplus\mathbb R^8$, the ten-axis corner is $H_2(\mathbb O)\cong\mathbb R\oplus\mathbb R^9$, and the 27 axes are $H_3(\mathbb O)$. The traceless slice is not on the list because it is not closed. | Exact derivation counts: the octonion product has 14 ($G_2$), the nine-axis slice 28 ($\mathfrak{so}(8)$), the ten-axis corner 36 ($\mathfrak{so}(9)$). A spin factor keeps only the inner product of its vector part, so it admits rotations that are not octonion automorphisms. Test `hermitian_corner_octonion_product_has_fewer_symmetries_than_its_spin_factors`. |
| [Freudenthal–Tits magic square](https://webhomes.maths.ed.ac.uk/~v1ranick/papers/freude2.pdf) (see also [Baez, *The Octonions*, §4](https://arxiv.org/abs/math/0105155)) | A pair of composition algebras over $\mathbb R,\mathbb C,\mathbb H,\mathbb O$ builds a Lie algebra. The octonion row gives $F_4,E_6,E_7,E_8$, of dimensions 52, 78, 133 and 248; $F_4$ is the derivation algebra of $H_3(\mathbb O)$. | The repository's $E_8$ is a root lattice with a Coxeter lap, not the 248-dimensional Lie algebra, and the [labelled $G_2/F_4$ folds](golden/fold.md#which-labelled-folds-produce-g_2-and-f_4) are Weyl-group folds, not derivation algebras. No witness. Missing test: the 52-dimensional derivation kernel of the 27-axis Jordan product. |
| [Clifford algebras and Bott periodicity](https://www.sciencedirect.com/science/article/pii/0040938364900035) (Atiyah, Bott and Shapiro) | With $k$ generators of square $-1$, $\mathrm{Cl}_k$ is a matrix algebra over $\mathbb R$, $\mathbb C$ or $\mathbb H$, or a sum of two, and $\mathrm{Cl}_{k+8}\cong\mathrm{Cl}_k\otimes M_{16}(\mathbb R)$. Left multiplication by the seven imaginary octonion units gives seven anticommuting operators of square $-1$ on eight real axes; their ordered product is $-I$, which places the eight axes in one simple summand of $\mathrm{Cl}_7\cong M_8(\mathbb R)\oplus M_8(\mathbb R)$. Test `octonion_left_multiplications_are_seven_anticommuting_clifford_generators`. | The Clifford relations hold; the octonion product does not follow from them, since composing two left multiplications is not a left multiplication. Missing test: an explicit $M_{16}(\mathbb R)$ factor between $\mathrm{Cl}_k$ and $\mathrm{Cl}_{k+8}$. |
| Split octonions ([Zorn, *Alternativkörper und quadratische Systeme*](https://doi.org/10.1007/BF02940661)) | Double the quaternions with the opposite sign: an eight-axis composition algebra whose norm has signature $(4,4)$. Zorn's vector matrices realize it on $1+3+3+1$ coordinates. | Every nonzero null element is a zero divisor. On the eight even slots of an oriented four-space, the [plastic and padded golden clocks](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) keep Zorn's product, and its norm is minus half their kept $(4,4)$ form. Pairing a determinant $-1$ step with its inverse transpose and fixing the end slots keeps that norm but not the product. These clocks keep no positive form, so they are not automorphisms of Wilson's definite product. A split norm is not a division algebra. Test: `FRAME.EXT`. |
| [Sedenions](https://arxiv.org/abs/q-alg/9710013) (Moreno) | Double the octonions once more: sixteen axes. | It loses alternativity, a multiplicative norm and division; zero divisors appear. No witness. Missing test: double the marked octonion product, then exhibit a pair failing $x(xy)=(xx)y$ and a nonzero pair whose product is zero. |

## Larger centers and seams

- **Native ladder inclusion:** The [marked zero-tip embedding](ladder/lattice.md#what-stays-the-same-when-the-long-arm-gets-one-more-node) preserves the Cartan pairing. A new simple reflection reads its neighbor and can immediately leave the old range. The [two-coordinate clock proof](ladder/growth.md#what-do-the-first-shear-and-boost-move) gives complex multiplication for the marked $E_8$ third turn, dual multiplication for the $E_9$ null shear, and split-complex multiplication for the $E_{10}$ reciprocal stretch **after choosing the real trace embedding**, not on a rational invariant plane. These preserve the corresponding multiplicative norms, not a common positive energy. The rank-ten lattice is the even unimodular [$II_{9,1}=E_8\oplus U$](ladder/lattice.md), but its lap does not split with it. See the [GA ruler for the three regimes](ladder/star.md#balance-the-dual-pair-rotation-unity-salem).
- **Shared coordinates versus coupling:** The [rank-twelve complement](ladder/lattice.md#what-can-two-rank-eight-inputs-share-at-rank-twelve) is $U\oplus A_2$, not a positive quaternion norm. For two ends sharing this middle, keeping both common and difference reads recovers the inputs; a common read alone loses opposite inputs. The [joined reflection-chain experiment](ladder/lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends) supplies a different object with a specified lap. Flipping the ends preserves or reverses that lap according to the color marking. Projected squared gain discards sign and is not a positive-energy budget.
- **Null quotient and lattice glue:** [Adding a hyperbolic plane and taking a marked null quotient](ladder/lattice.md#add-a-hyperbolic-plane-then-choose-a-null-line) changes the lattice; distinct null lines of $II_{25,1}$ can give $E_8^3$ or Leech in rank 24. [Icosian glue](ladder/lattice.md#glue-three-blocks-do-not-just-stack-them) and [Wilson octonion triples](leech/shell.md) impose actual congruences, unlike stacking three independent centers. [Hiding a block](leech/shell.md) is an observation, not setting that block to zero. Neither glue construction supplies an update or identifies the rank-24 ladder with the Leech lattice.
- **Contact that moves a region:** In the [occupied-core exchange](../research/handbook/transport.md#connected-balls), two labeled ports really transfer letters. The same reversible route with an identity response restores the cores; swapping the payload moves each point to the other labeled percentile interval while keeping its own local coordinates and joint volume. This is a specified contact, not an implication of a Salem eigenvalue. To link the proposed *pre-rotation* Salem growth to such access, fix one launch, define the allowed outside inputs, mark the before- and after-turn ports on the same physical tick, and exhibit a target reachable with contact but not under the same grant without it. A passive stretch or larger projected amplitude is not that witness.

### Constructing a new clock is not recharting the old one

The checked [`polynomial` operations](../../src/polynomial.rs) build monic characteristic laws for a direct sum, a tensor product, a stride, an inverse integer tick and integer scaling. The two resultant operations use exact traces rather than numerical roots. In particular, $x^k$ acts in the old companion quotient for a stride, and $\operatorname{tr}((A\otimes B)^j)=\operatorname{tr}(A^j)\operatorname{tr}(B^j)$ for a tensor. Arithmetic can refuse when an intermediate or result word is exhausted. Reversal requires constant coefficient $\pm1$ for an inverse integer clock.

**A fitting result can still be refused.** With $m=\texttt{i128::MIN}$,
$(m+m\phi)(\phi-1)=m\phi$, but the checked product needs the
unrepresentable term $-m$. Dividing $mx$ by $x-1$ should give quotient
and remainder both $m$; checked division likewise refuses on $-m$.
Replace $m$ by $m+1$ and both succeed. Adding one to the largest signed
word and then subtracting one fails at the first operation, though the
reverse order reaches the same exact answer.
The [arithmetic replay](../../tests/research_witnesses.rs) scales one
input by $2^{125}$ to exhaust signed three-bit golden products and
linear polynomial divisions using the native checks. Match both the
answer and refusal before pricing a replacement on a measured caller.

For `x.checked_add(y)?.checked_sub(y)`, subtracting recovers `x` whenever
both coefficient sums fit. With `y = Golden([1, 0])`, the exact replacement
is `Some(x)` only when the constant coefficient is below `i128::MAX`;
otherwise it is `None`. [Zhang et al., §2.2 and Fig. 2](https://doi.org/10.1145/3591239)
keep alternative rewrites before choosing one. Here the guard is the
whole decision: a shorter term that drops it changes the contract.

Whether a stride keeps every mode is a separate question, answered by `alias(g, k)`. It requires $x^k$ to still generate $\mathbb Q[x]/(g)$. Then readings of one cyclic state every $k$ ticks span the whole block, and $C$ is a polynomial in $C^k$. For $k>1$, distinct roots must keep distinct $k$-th powers, and a zero root must be simple. A repeated nonzero root does not merge: $(x+1)^2$ strides to $(x-1)^2$ yet keeps every clock, because $C^k-r^k$ is $C-r$ times a factor invertible at $r$. The merged image is named by its factor. For example, $x^5-x^4-1=(x^2-x+1)(x^3-x-1)$: the two $\Phi_6$ roots have a quotient of order three, so they meet at $-1$ on three ticks, merging $x+1$, and at $+1$ on six, merging $x-1$. One collision order can thus give different images on different multiples. Likewise $x^2+1$ merges $x+1$ at two. Splitting first can lengthen a sound clock, because only roots inside one block must stay apart. As one law, $(x-1)(x+1)(x^2-x-1)$ merges $x-1$ at two ticks, while each factor keeps that clock.

For a long clock the noncolliding images can dwarf the answer. At a million ticks the golden and plastic laws both keep their modes; at 600 ticks the rank-five law above still merges only at $+1$. The [alias calculation](../../src/polynomial/alias.rs) bounds the possible orders of root-of-unity ratios of two distinct roots: $\varphi(m)\le\max(d,\lfloor d^2/4\rfloor)$. Two conjugate roots of degree $e\le d$ give $\varphi(m)\le e$ ([Dubickas, Lemma 1.3](https://doi.org/10.3336/gm.52.2.03)). Roots of distinct irreducible factors of degrees $a+b\le d$ generate a field of degree at most $ab$.

The degree-eight law $\Phi_5\Phi_8$ attains the second bound. Take one root from each factor: their orders 5 and 8 are coprime, so their ratio has order 40 and $\varphi(40)=16=8^2/4$. The [clock test](../../src/polynomial/cadence_tests.rs) checks both readings: the first scalar return is $+1$ at tick 40, and the merged image then has just one factor, $x-1$.

After removing zero roots, two roots have a ratio of exact order $m>1$ precisely when $\operatorname{rad} g(x)$ and $\operatorname{rad} g(\zeta_m x)$ share a root. Screening considers divisors $m\mid k$ within the bound and skips those already dividing the confirmed clock. A reduction modulo one prime $p\equiv1\pmod m$ without a common factor rules $m$ out. To certify a collision, the product of agreeing primes must exceed a bound on the norm of a nonzero resultant. Screening can cost work even when no orders collide.

Reconstruction first targets the least common multiple $s$ of the confirmed orders. Discriminants of the distinct roots and their distinct $s$-tick images bound the product of primes that would change those root counts. Coefficient-height bounds certify the signed lift of the merged factor. If $k\ne s$, either refusal to reconstruct at $s$ or refusal to power its result can send reconstruction directly to the requested $k$-tick coefficients, still certifying root counts at $s$. The output needs signed words: the two roots of $x^2-3$ merge at $3^{100}$ on a 200-tick clock, which cannot be named by a monic linear law with `i128` coefficients.

The [composition replay](../../examples/pump_entry/composite_laws.rs), `cargo run --locked --offline --features experimental --example pump_entry -- --composite-laws`, keeps factor multiplicities and the cadence of the **actual operator** separate. The fifth, tenth and fifteenth strides of $E_8$ collide roots but leave a diagonalizable rotation, whereas the thirtieth stride of $E_9$ has a genuine shear. The characteristic law does not recover that distinction by multiplicities alone. Two golden ticks tensor to a reciprocal boost with a period-two sector; the product of their two sign reversals keeps the tensor of the Cassini forms. Reversing $E_{10}$ keeps its reciprocal law and exchanges expanding and contracting roles. Neither spectrum nor form establishes which port accepts a drive.

#### Time a long-clock decision

```sh
cargo run --locked --offline --release --features experimental --example pump_entry -- --alias-cost
```

The two quadratic fixtures $x^2-1$ and $(x+1)^2$ have the same two-tick characteristic polynomial $(x-1)^2$. The matched baseline checks whether $x^2-1$ vanishes in the original quotient: a zero result means the squared tick is scalar; a nonzero nilpotent part keeps the chain. On $x^5-x^4-1$ at **21,621,600** ticks, `alias` returns $x-1$ while checked `stride` refuses with `ArithmeticLimit`. There is no full-law speed ratio in that case. This example enables `experimental`, but the timed operations are in `morph::polynomial` with `std`. Timings are local, not portable bounds.

#### Can these samples recover the initial state?

For a fixed rational $d$-dimensional step $T$, a scalar row $M$, and stride $k\ge1$, set $S=T^k$. Stack $M,MS,\ldots,MS^{d-1}$. The samples distinguish all initial states exactly when the stack has rank $d$: a nonzero vector in its kernel gives indistinguishable starts. Cayley–Hamilton writes $S^d$ as a linear combination of the earlier powers; multiplication by $S$ inductively keeps every later observation in that same row span. Waiting longer cannot break the tie.

In the two quotients above, use the basis $(1,x)$, let $T$ multiply by $x$, and read the coefficient of $x$. At the original rate the first two rows have rank two in both quotients. At stride two the first two readings of $a+bx$ are $(b,b)$ for $x^2-1$, since $T^2=I$, but $(b,-2a+3b)$ for $(x+1)^2$, since $x^3\equiv2+3x$. The ranks are **one** and **two**, respectively. The first clock loses $a$ forever; the second recovers it from those two samples. Test the actual row and step before changing cadence, not just the sampled characteristic polynomial. This is exact recovery, not a bound on roundoff, checked arithmetic, or noise.

**Can reversing save a read?** Start both clocks at $1$ and keep the
same coefficient-of-$x$ read. Their signed tapes at ticks $-1,0,1,2$
are $(1,0,1,0)$ and $(-1,0,1,-2)$. Forward alone first differs after
two ticks; one backward tick suffices. If only whole two-tick moves are
available, either direction takes one move: the first clock still
reads zero, while the second reads $-2$ forward or $2$ backward. No
invertible change of state can conjugate the squared ticks: one is
the identity and the other is not.

Inside the repeated-root clock, the value $u=a-b$ at $-1$ loses the
slope $v=b$. The starts $0$ and $1+x$ have equal value forever, but
different slopes at tick zero. Keeping both is an invertible change
of coordinates: $a=u+v,\ b=v$. Multiplication by $x$ sends
$(u,v)$ to $(-u,u-v)$ and the original read is still $v$. Two
value-only histories agreeing is therefore not evidence of equivalence
for the slope reader.

#### What changes when the clock wraps?

For $(x+1)^2$ modulo $m\ge2$, a coefficient-of-$x$ tap at native tick $j$
reads $(-1)^j[b-j(a-b)]$ at opening $a+bx$. Indeed, $u=x+1$ has
$u^2=0$, so $x^j=(-1)^j(1-ju)$. With $b$ trusted, two openings separated
by $\delta$ agree on a bank of taps exactly when $j\delta=0\bmod m$ at
every tap. Thus $g=\gcd(m,j_1,\ldots,j_n)$ leaves $m/g$ classes of $a$,
or $m^2/g$ classes when the record includes the tick-zero $b$. A full
stride-$k$ tape gives no more than $j=k$ and $j=0$: the other indices are
multiples of $k$.

Modulo eight, strides 2, 4 and 8 leave 32, 16 and 8 classes; one more odd
native tap restores all 64. The $x^2-1$ control has only eight at every
even stride, while a full snapshot of the repeated-root clock retains
all 64. Odd alone is not enough at every word size: modulo six, tick 3
with trusted $b$ leaves two classes of $a$, whereas ticks 2 and 3 together
distinguish all six.

**Count domains, not replies.** For held taps, group reports that can be
replaced by the same fault. At fixed trusted $b$, the minimum number of
domains in which different openings disagree is

$$
D=\min_{p\mid m,\ p\ \mathrm{prime}}
       \#\{\text{domains with a tap }j\not\equiv0\bmod p\}.
$$

A nonzero difference $\delta$ has additive order $d>1$; its reports
disagree at precisely the indices not divisible by $d$. For each prime
$p\mid d$, all taps not divisible by $p$ therefore disagree. Conversely
the difference $m/p$ has order $p$ and hits just the domains counted for
that prime. One arbitrary bad domain is correctable exactly when $D\ge3$:
at distance three two openings cannot both agree with a reply except in
one domain each; at distance at most two, mix their reports by domain to
make such a reply.

Modulo six, ticks $(2,4,8)$ and $(3,9,15)$ in six separate domains attain
$D=3$ even though no tap alone recovers $a$. Drop tick 8, or put ticks 2
and 4 in the same domain, and $D$ drops to two. With $b=1$, the openings
$a=0$ and $a=2$ agree on all the odd ticks; taking the first even domain
from one opening and the other even domain from the second leaves both
compatible with one bad domain. Three independently delivered unit taps
at 1, 5 and 7 also attain three and need fewer reports here if those ticks
are available. Neither reply count nor distance prices acquisition or
says when a reply arrives. The [wrapping clock replay](../../src/polynomial/cadence_tests.rs)
advances the native states by polynomial remainders, compares every
opening pair in these banks, and checks every single-report replacement
on the independent positive controls.

**When is it worth fetching both held taps?** Modulo six, take the
six openings at known \(b\) as equally likely. Guess the full opening;
a mistake costs 12. Fetching the sealed tick-2 report costs 5 and
leaves two candidates; tick 3 costs 3 and leaves three. Stopping costs
10, either tap alone costs 11, and fetching both with timely delivery
costs 8. Paying twice for the same tick-3 report costs 14; a direct
opening at price 8 ties the clean joint read with no second retrieval.

Now let the tick-3 retrieval succeed by the follow-up cutoff with
probability \(p\), independently of the opening, or be absent by the
common final deadline. An attempted read is charged either way. Buy
both in advance and the tick-2 reply still arrives if tick 3 fails:
the bill is \(8+6(1-p)\). Try tick 3 first and buy tick 2 only on
success: the bill is \(3+5p+10(1-p)\). At \(p=5/8\) those are
\(41/4\) and \(79/8\), on opposite sides of 10. The contingent policy
ties stopping at \(p=3/5\); buying both in advance ties at \(p=2/3\).
If tick 3 instead arrives after the cutoff but by the final
answer, it can affect the guess but cannot trigger a timely second
purchase. At the same visible rate \(5/8\), that first-read-only bill
is \(47/4\). Equal final delivery rates need not give equal buying
rights.

Replay with `cargo test --locked --offline -p morph --lib paid_clock_taps`.
The [replay](../../src/polynomial/paid_tap_tests.rs) prices exact joint
losses against every literal terminal action. These are ordered
retrievals of already sealed, same-epoch reports, not fresh clock
ticks or a measurement of real latency.

#### How many native phases repair a blind stride?

**One phase reads $\lceil d/r\rceil$ independent combinations; exactly
$\min(d,r)$ phases suffice for the whole opening.** Here the word is
$f\in\mathbb F_p[u]/(u^d)$, a native tick multiplies by $T=1+u$, the
tap is $[u^{d-1}]$, and a stride $k>0$ has $r=p^{v_p(k)}$.
Count phases as separate streams $t,t+k,t+2k,\ldots$, not repeats
of the same observation at one time.

The bilinear pairing $[u^{d-1}]\,(fg)$ is nondegenerate: the monomials
pair with their reversed order. Thus the rank of a bank is the dimension
of its multiplier span. Write $k=rh$, with $p\nmid h$. In characteristic
$p$, $T^k=(1+u^r)^h$; the difference $V=T^k-1$ has leading term
$hu^r$. Its powers with $rj<d$ form a triangular basis of the
multiples-of-$r$ band in the multiplier space, and higher powers vanish.
Binomial differencing exchanges stride powers for powers of $V$.
A phase $t$ multiplies the span by the unit $T^t$ without changing its
dimension. At phase zero the read therefore determines precisely the
opening band $d-1\bmod r$.

For consecutive phases $0\le t<\min(d,r)$, binomial differencing across
phases gives $u^t V^j$. The leading degrees $t+rj<d$ cover every degree
once, so triangular solution recovers the entire opening. Conversely
restrict openings to the top $\min(d,r)$ coefficients. The stride
acts as identity there, so each phase gives at most one direction,
even with arbitrarily many repeats. Over $\mathbb F_2$ with $d=7$ and
$k=4$, one phase gives rank two, every three-phase bank fails, and
four consecutive phases give rank seven.

Over $\mathbb Z/p^w$, a separate formula holds for $d\le p$. The
truncated $z=\log(1+u)$ has unit linear term and uses only denominators
prime to $p$; $(1+u)^k=\exp(kz)$ in the truncated ring. For $0\le j<d$,
the powers of $\exp(kz)-1$ and the powers of $kz$ are related by a unit
triangular change of generators. The pairing remains invertible, so
the stride bank has diagonal factors $k^j$ in suitable bases, with
clipped valuations $\min(w,jv_p(k))$. Its number of continuations is
$p^{\sum_{j=0}^{d-1}(w-\min(w,jv_p(k)))}$.

Modulo 25 at stride 5 this gives 125 classes for $d=4$ and $d=5$.
At $d=6$ the $u^5$ coefficient of $(1+u)^5$ is a unit, so the first
stride read recovers a full second residue alongside tick zero: 625
classes, not 125. The stride difference squares to zero in this fixture
(the lower coefficients are multiples of five, and products involving
$u^5$ truncate). That makes the first two reads sufficient even over
unlimited repeats. The [replay](../../src/polynomial/phase_count_tests.rs)
advances basis openings one native tick at a time, row-reduces the
prime-field banks, and checks the modular image by the integer minors
of the two-read matrix augmented with $25 I$. Run
`cargo test --locked --offline -p morph --lib native_phase_count`.

#### What does one new legal clock command cost the restart record?

**In the modulo-four shear, allowing one more edge raises the restart
record from three to four bits at phase P, and from two to four bits
at phase Q.** The full snapshot costs six bits at either known phase.

For a finite graph of known phases, let each legal edge \(e:p\to q\)
apply a total linear map \(M_e\) over \(\mathbb Z/m\) and then read rows
\(C_e\). Legality must depend only on phase. Start with zero row modules
at every phase and repeatedly add the spans of \(C_e M_e\) and \(L_q M_e\)
to \(L_p\). Each round includes the observation rows of one more command
in a legal continuation, so the finite closure is exactly the span of
all those rows. Two openings at phase \(p\) have equal future replies
exactly when their difference is in the annihilator of \(L_p\). Otherwise
some actual observation row distinguishes them: agreement on all actual
rows would imply agreement on their span. The pullback condition maps
the annihilator into the successor annihilator, so a read and a successor
label are both well-defined without recovering a full state.

For a matrix of integer lifts of generators of \(L_p\), nonzero Smith
factors \(d_i\) give \(\prod_i m/\gcd(m,d_i)\) distinct image words, hence
that many continuation classes. The ceiling of the binary logarithm
is the least fixed-width payload: an exact record cannot merge a
distinguished pair, and one label per image word suffices. Field rank
alone does not count residues of a nonunit coefficient.

Here A adds \(2y\) to \(x\), B adds \(z\) to \(y\), and both read the
updated \(x\). A loops at P; B enters or stays at Q. Before Q admits A,
the row generators at P are \(x,2y\) and at Q just \(x\). After Q
admits A to P, both banks generate \(x,2y,2z\): A exposes \(2y\),
and B followed by A exposes \(2(y+z)\). Those rows are closed under both
pullbacks. Store \(x\) and the corresponding parity bits, dropping
unneeded bits on a phase change. The class counts are 8 and 4 before
admission, 16 at each phase after.

At P, openings \((0,0,0)\) and \((0,0,1)\) shared a label but now give
`[0,0]` and `[0,2]` on B then A. At Q, \((0,0,0)\) and \((0,1,0)\)
likewise split on A. No function of the old labels alone can recover
the new ones. These are permission changes, not arithmetic refusals:
every permitted update is total. The graph phase is known separately.
Pairwise distinguishing continuations need not be one legal diagnostic
policy: if two first choices leave a branching phase permanently and
read different coordinates, each pair may be separable even though one
run can read only one coordinate. The payload bound prices neither
that acquisition nor the cost of executing a command.

The [replay](../../src/polynomial/legal_record_tests.rs) refines literal
transition tables on all 64 openings per phase and compares the resulting
partitions and labelled transitions with row closure and packed updates.
Run `cargo test --locked --offline -p morph --lib legal_record`.

#### Can live diagnosis put the clock back?

**Six fixed ticks recover and restore the current continuation record;
eight recover it and restore the raw state.** Start at Q with only the
old \(x\) label, permission to use the expanded A/B menu, and no retained
parity report. `AAB AAB` and `AAB AABBB` (spaces are not commands) both
finish at Q. The first A of each pair reports \(x+2y\) and \(x+2(y+z)\)
respectively, modulo four. Their differences from the opening \(x\)
give both missing parities. Each AA pair restores \(x\).

For a fixed word, let \(b\) count the preceding Bs at an A. The increment
read at that A is \(2(y+bz)\); B itself repeats the current \(x\).
Both even and odd \(b\) must occur to distinguish the parities. Write
\(a_e,a_o\) for the counts of those As. Universal restoration of \(x\)
requires \(a_o\) and \(a_e+a_o\) even, so each kind must occur at least
twice. With \(k\) total Bs, the final \(y\) is \(y+kz\). Restoring its
parity needs \(k\) positive and even; restoring raw \(y\) needs a
positive multiple of four. At least four As and two or four Bs are
therefore necessary, respectively. The words meet those bounds and
finish with B. This does not bound an adaptive diagnostic policy.

With odd \(z\), the six-tick run leaves \(y\) shifted by two: the next A
or B gives the same read and successor label, but a later admitted
direct read of \(y\) distinguishes it. The eight-tick run leaves even
that read unchanged. Both runs still execute and settle every command
and receipt; matching an endpoint does not undo external effects. In
the comparison, a separately authorized same-opening seal ready by the
deadline costs two fixture units, versus one per live tick. It is
cheaper when available and does not move the clock. If the full chosen
tape cannot run legally by the deadline, hold rather than execute a
non-restoring prefix. The seal is old evidence, not a fresh probe.

The [replay](../../src/polynomial/diagnostic_return_tests.rs) compares
every fixed word through length eight against literal ticks on all 64
openings and checks the next commands, direct read and receipt charges.
Run `cargo test --locked --offline -p morph --lib clock_diagnostic_return`.

### Does the mounting of one driven component change its neighbor?

A golden sender $G(x,y)=(y,x+y)$ drives a unity-shear receiver through one
marked connection. In one tick $(c,d)$ becomes $(d,-c+2d)+g(x,x)$; $g=1$
connects the sender and $g=0$ cuts it. A public impulse adds $(0,v)$ to each
component *after* the tick. From $(1,0,1,2)$ use the same eight inputs
$(1,0,-1,0,0,0,0,0)$. Observe $(x,c,d-c)$ at ticks 0 through 7; predict
tick 8 without seeing it.

Reflect the sender with $F=\operatorname{diag}(-1,1)$ or stretch it with
$H=\left(\begin{smallmatrix}2&1\\1&1\end{smallmatrix}\right)$. Both are
invertible integer maps. $F$ reverses oriented area; $H$ keeps area but
sends the unit vector $(1,0)$ to $(2,1)$, of squared length 5. Neither
loses rank. In a new chart $P=S\oplus I$ transport the whole update as
$PAP^{-1}$, the drive and preparation by $P$, and the read by $P^{-1}$:
all nine readings agree for all five mountings. In a **physical remount**
change only the sender tick to $SGS^{-1}$; keep the preparation, neighbor,
connection and ports fixed. Products below act rightmost first.

| Sender mounting | First changed joint / receiver-position tick ($g=1$) | Forecast $(x,c,d-c)$ at tick 8 |
| --- | --- | --- |
| Unchanged | none / none | $(21,45,1)$ |
| $F$ | 2 / 3 | $(5,19,1)$ |
| $H$ | 1 / 2 | $(11,31,1)$ |
| $FH$ | 1 / 2 | $(-69,-99,1)$ |
| $HF$ | 2 / 3 | $(5,19,1)$ |

**Order matters, but not every mounting is identifiable.** $H=(FGF^{-1})^{-2}$
commutes with the reflected sender tick. Thus $F$ and $HF$ give exactly the
same physical operator for *every* drive. The cut removes all receiver
differences, not the sender differences. Even when connected, the receiver
velocity $d-c$ is blind: the seam adds the same signed amount to both entries.
It still responds to the public impulses. Every whole tick has rank four,
determinant $-1$ and characteristic law $(X^2-X-1)(X-1)^2$, by block
triangularity. Equal spectra do not make the marked outputs equal.

The [exact replay](../../examples/pump_entry/salem/component_mount.rs) freezes
five candidate operators. After eight three-scalar observations, one or two
survive and agree on the held-out target. Counting a branch issue once per
live candidate and tick (including the holdout), that takes 18–25 issues.
The velocity-only port buys eight scalar observations and needs 45 issues
without eliminating a candidate. This is a specified linear coupling, not
a new field product or a new clock.

## Two same-tick checks

**One center, two charts.** Start with the same signed root vector $v=(3,-1,0,2,-5,4,1,-2)$ in both arms. One arm applies the Coxeter lap and reads all eight signed coefficients. The other encodes $q=Bv$ in `Chart::Tick`, applies $q\mapsto lqr$ once, and decodes in that same chart. Both read $Cv$: the [basis-column proof](golden/icosian.md#run-the-marked-tick-without-a-matrix) checks $B(Cv)=lB(v)r$ on all eight basis columns; the signed replay follows the input through all 30 ticks. Selecting `Chart::Root` for the decode changes the claimed read, not the lap.

**Same old readings, different next tip.** Let $M$ contain every rank-nine simple-root pairing. With zero new tip, embed $\alpha_0$ and $\alpha_0+\delta$ into rank ten, where $\delta$ is the primitive rank-nine null root. All old reads agree, $M\delta=0$, including every complex combination. One rank-ten lap gives distinct new-tip values, 0 and 1. Thus the target does not factor through $M$ in any chart. One marked old coordinate can distinguish the starts. The [same pre-lift proof](ladder/observation.md#can-the-ninth-direction-be-a-hermitian-trace) shows the nearby positive case: calibrated rank-eight quadrature gives $-3$ times the target, exactly the same scalar as the corresponding real read. Packing it into complex notation adds no information.

Replay the two paths:

```sh
cargo test --locked --offline --features experimental --example pump_entry icosian_metric
cargo test --locked --offline --features experimental --example pump_entry pre_lift
```

For a fresh candidate, report the first mismatch: **state map**, **tick**, **read**, **metric/product**, or **allowed ports**. See the [sensing guide](sensing.md) before turning a partial read into a claim of predictive closure.
