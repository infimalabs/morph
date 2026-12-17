# A ball's shadow is not an angular match

```sh
cargo run --offline --release --example dimension_dial -- 60
```

The argument is a cone half-angle in degrees (5–90). The [Rust example](../../../examples/dimension_dial.rs) puts plastic, golden, $e$, $\pi$, and $2\pi$ dimensions on two different dials. One is the chance that an object's **shadow** fits inside half the disk radius. The other is the chance that a random **direction** is within the chosen angle of your query. In 32 dimensions almost every shadow fits, yet at 60° only about 1 in 656 directions matches. Neither reading identifies the point.

## One plane, two missing coordinates

Project a ball of radius $R$ in integer dimension $d\ge2$ onto two axes. At $u=x_1^2+x_2^2$ the annulus has area $\pi\,du$ and carries a $(d-2)$-ball of radius $\sqrt{R^2-u}$. Outside an aperture of squared radius $a<R^2$ the volume is

$$\pi V_{d-2}\int_a^{R^2}(R^2-u)^{(d-2)/2}\,du=V_d(R^2-a)^{d/2},$$

where $V_d$ is the unit-ball volume (set $a=0$). Differentiate in $R$ **holding the aperture fixed** to get the skin area outside. At $R=1$, divide by $V_d$ and $dV_d$ respectively and take complements:

$$P_{\rm bulk}(u\le a)=1-(1-a)^{d/2},\qquad P_{\rm skin}(u\le a)=1-(1-a)^{(d-2)/2}.$$

At $d=2$ the skin lies on the rim: its share is zero for $0\le a<1$, then one. Scaling the aperture with the ball would keep the bulk fraction fixed and miss the [skin bias](angular-budget.md#a-whole-point-and-an-angular-readout).

**What if the circle is missing from the picture?** For a uniform round ball in integer dimension $d>2$, keep the exact fractions of skin $S$ and bulk $B$ **outside** the same interior cut. The powers above give back the annulus's share of the disk $s=B/S=1-a/R^2$ and hence $d=2\ln B/\ln s$. The [three-ball rule](../../proofs/frame/README.md#frameball--three-normalized-measures-one-cut) $B=S^3$ picks out $d=3$; even $B<S^2$ suffices since $B/S^2=s^{2-d/2}$.

Bulk alone leaves a tie: $B=1/8$ for both $(d,s)=(3,1/4)$ and $(6,1/2)$. The skin reads $1/2$ and $1/4$, respectively. Recovering $R$ still needs a length, such as the aperture radius. At either endpoint all dimensions agree, so no fixed positive tolerance on $B-S^3$ certifies three dimensions for every cut.

The example computes `transport(a, d/2)` with the power represented as a `LogScale`. For an independent check at $a=1/4$, normalize a vector of $d+2$ independent standard normals and drop its last two coordinates. By the [Gamma split](gamma-and-places.md#a-ball-you-can-compose) the retained squared radius has law $\mathrm{Beta}(d/2,1)$, independent of the uniform direction. This gives uniform bulk.

The **bulk** CDF continues to every $d>0$. Plastic and golden (both below 2) do not supply a physical plane. For [ball volumes](gamma-and-places.md#a-ball-you-can-compose) $V_d(R)=\pi^{d/2}R^d/\Gamma(1+d/2)$, the Gamma recurrence gives

$$\frac{V_d(R)}{V_{d-2}(R)}=\frac{2\pi R^2}{d},\qquad R>0,\quad d\ge2.$$

At unit radius the ratio is 1.047198 at 6, exactly 1 at $2\pi$, and 0.897598 at 7. Equal volumes require **arriving** at $d=2\pi R^2$, not starting there.

The [Fan and Cap bends](../../../src/experimental/bend.rs) preserve the area of $[-1,1]^2$ through a disk and onto a sphere. Thus $4\pi R^2=4$: the sphere's **projected** disk has area one, not the original disk's four. At this radius $R=1/\sqrt\pi$ the equal step goes from a point to a disk, both of measure one. At smaller radii every such step shrinks the numerical volume.

Compare the continued bulk law with [face-on projections of Cantor-radius sets](../cameras/fractional-shadows.md) at the same five dimension settings.

## Can a collapsed boundary tell how many directions remain?

**Not even the whole boundary can tell.** On the same parameter square $[-1,1]^2$, compare

$$F_a(u,v)=(1-u^2)(1-v^2)(u,av),\qquad a=0\ \text{or}\ 1.$$

On each edge one factor vanishes, so the entire boundary goes to $(0,0)$ for either patch. At the centre the prefactor is $1$ and the linear term is $(u,av)$, giving Jacobian $\operatorname{diag}(1,a)$. The first patch lies on a line and has rank one at the centre. The second has rank two there and a locally open image. The parameter square did not change dimension.

**Read across the missing direction.** At the labelled interior positions $(0,\pm h)$, subtract the second readings to get $d=2ah(1-h^2)$. At $h=1/2$ the answers are $0$ and $3/4$. Two readings along the other axis cost the same and give identical vectors for the two patches. If the reported difference has absolute error at most $3/8$, a report of $3/8$ fits both: say “cannot tell.” Below that error the two possibilities separate. Interior access and axis calibration are extra information; the probe does not change the patch. If the caller already knows $a$, saving one bit for this two-patch family avoids both readings.

**A finite reading can lose a direction the exact map retains.** Compare $a=0$ and $a=5$ at the same $h$. Their differences are $0$ and $15/4$. Because $4$ is invertible in both residue rings, these agree modulo $5$ and separate modulo $25$ ($0$ versus $10$). The nonzero determinant $5$ still gives rank two over both $\mathbb Q$ and $\mathbb Q_5$. It is the reading that lost the distinction, not the map that changed dimension.

**Rank and stretches do not identify a collision.** Compare $(u,v^2)$ with $(u,v|v|)$. Both Jacobians have singular values $\{1,2|v|\}$, including rank one at $v=0$. Yet the first sends $(u,h)$ and $(u,-h)$ to the same point. In the second, the signed difference of their second coordinates is $2h^2$. Matching local stretches therefore cannot replace a reading of both labels. If neither label was kept, a shared point alone does not identify the return path.

Replay the [exact dyadic samples](../../../examples/dimension_dial.rs) with `cargo test --locked --offline --example dimension_dial collapsed_boundary`. The edge argument covers the continuous boundary; the test checks the named samples, residues and the equality case at the error limit.

## Do the five and seven peaks survive normalization?

The [continuous-dimension peaks](repeated-bands.md#why-five-and-seven-show-up-for-the-unit-ball) and the two-step crossing are distinct. For ordinary integer dimension $n$, let $V_n(R)$ be the volume and $S_n(R)$ the boundary measure of the ball of radius $R$, using $V_0=1$ and $S_1=2$. The gamma recurrence and $S_n(R)=nV_n(R)/R$ give

$$\frac{V_{n+2}(R)}{V_n(R)}=\frac{2\pi R^2}{n+2},\qquad
\frac{S_{n+2}(R)}{S_n(R)}=\frac{2\pi R^2}{n},\qquad
S_n(R)=2\pi R\,V_{n-2}(R)\quad(n\ge2).$$

At $R=1$, each parity sequence first grows and then shrinks. The odd volume peak is $V_5$, the even one $V_6$; $V_5/V_6=16/(5\pi)>1$. The area peak is therefore $S_7$ (also larger than $S_1$). At $R=\sqrt{2/\pi}$ the numerator is 4 instead of $2\pi$. The even volume sequence peaks at $V_2=V_4$; the odd one peaks at $V_3$, which wins since $V_3/V_2=4R/3>1$. The area peak moves to $S_5$. The ratios stay below one beyond each parity's peak, so the comparisons hold over all integer dimensions, not just those in the replay.

Volume is in length units to power $n$, and area in length units to power $n-1$. Comparing those numbers across dimensions requires choosing a common length unit. With the total chosen as one instead, the ball volume at relative radius $s$ is exactly $s^n$. The median relative radius $2^{-1/n}$ and the mass $1-(3/4)^n$ in the outer quarter of the radius both increase to one, for either $R$. For example, the shell mass rises from $781/1024$ at $n=5$ to $14197/16384$ at $n=7$; it does not turn at either size peak.

These are radial reads, not the [depth of a conditional address](conditioning.md#can-one-address-tell-skin-from-bulk) or the [onset of stretching in the timed star ladder](../../math/ladder/star.md#the-unity-rung-steps-the-first-salem-rung-trades-with-a-boost-plane). Neither a preferred ambient dimension nor a rank correspondence follows. Replay with `cargo test --locked --offline --example dimension_dial integer_ball_size_peaks`.

## A quadratic three-ball shadow of the six-sphere

The area peak at seven counts the ambient coordinates of $S^6$. Choose one scalar $t$ and **two** three-vectors $u,v$, with $t^2+|u|^2+|v|^2=1$. Read the oriented area

$$Q=2u\times v,\qquad r=|Q|.$$

This is a quadratic **map** with three outputs, not a scalar metric. The dot and cross products give

$$r^2+(|u|^2-|v|^2)^2+4(u\cdot v)^2=(1-t^2)^2.$$

On the equator $t=0$ this is the quaternion norm identity for two pure imaginary inputs: $u\bar v=u\cdot v-u\times v$. All five outputs together lie on $S^4$. Keeping only $Q$ fills the **solid three-ball** without leaving the equator.

Fix both lengths at $1/\sqrt2$. Open the angle $\theta$ between the vectors from zero to a right angle: $r=\sin\theta$ runs from center to rim. For $r>0$ orient the pair’s normal in any direction. Every dependent pair reads zero. At $r=1$ the identity forces $t=0$, equal lengths and perpendicular vectors. For a given rim point only rotation of the ordered pair in its plane remains free.

**What if only the three axis powers are known?** Still at $t=0$, fix $p_j=u_j^2+v_j^2$ instead of the two lengths. Write $u_j+i v_j=\sqrt{p_j}\,e^{i\theta_j}$ and $m=\max_j p_j$. The identity above gives

$$1-r^2=\left|\sum_j p_j e^{2i\theta_j}\right|^2,\qquad 0\le r\le\sqrt{1-\max(0,2m-1)^2}.$$

Both bounds are sharp. Aligned arrows sum to length one. They close a triangle if $m\le1/2$; otherwise opposing the longest with the other two leaves exactly $2m-1$. Turning continuously gives every intermediate radius. Even the [plastic ring shares](../../math/recurrences/steps.md#can-two-turning-triples-give-a-stationary-area) $(\rho^{-3},\rho^{-4},\rho^{-5})$ allow center to rim since $\rho^3=1+\rho>2$. The stationary clock fixes relative phases that the powers alone cannot reveal.

**Which radius does Gamma predict?** For uniform surface area on the full $S^6$, $r$ itself has the same law as $1-|u|^2$, not as $|u|$. In fact

$$f_r(s)=\tfrac{15}{4}s\sqrt{1-s},\quad 0<s<1,\qquad
r\sim\mathrm{Beta}(2,3/2),\quad |u|^2\sim\mathrm{Beta}(3/2,2).$$

The equality is in distribution only. For instance $u=0$ gives $r=0$ but $1-|u|^2=1$.

To derive it, normalize seven independent standard normals as above. The [Gamma split](gamma-and-places.md) gives $t^2\sim\mathrm{Beta}(1/2,3)$ and the stated law for $|u|^2$. Conditional on $t$, put $w=1-t^2$. The share $|u|^2/w$ is $\mathrm{Beta}(3/2,3/2)$, so $a=(|u|^2-|v|^2)/w$ has density $2\sqrt{1-a^2}/\pi$. The two directions are independently uniform on $S^2$, so the cosine between them is uniform on $[-1,1]$ by the constant area per unit height. Thus $b=2u\cdot v/w$ is uniform on the chord $[-\sqrt{1-a^2},\sqrt{1-a^2}]$. Together $(a,b)$ are uniform on the disk. Hence $r^2/w^2=1-a^2-b^2$ is uniform on $[0,1]$. Multiply the conditional density $2s/w^2$ by the density $15w^2/16$ of $t$ and integrate over $|t|\le\sqrt{1-s}$ to get $f_r$.

**Which clock moves the shadow?** The inputs run two copies of the same plastic clock. The area runs the dual. Apply the [plastic step](../../math/recurrences/rulers.md#the-hankel-volume) $T(a,b,c)=(b,c,a+b)$ to both $u$ and $v$. Before normalization the new area is $T^{-\mathsf T}Q$: pair it with any $Tz$ and use $\det T=1$ in the scalar triple product. Thus it reads the reciprocal roots, not their squares. Squaring the plastic unit $\rho$ instead gives another cubic unit, since $\rho^2(\rho^2-1)^2=1$ and $\rho=1/(\rho^2-1)$.

The step does not preserve the round sphere. Keep $t$ fixed during the step and normalize all seven coordinates afterward: the new area must also be divided by $t^2+|Tu|^2+|Tv|^2$. That denominator cannot be read from $Q$ alone. On the equator divide each pair $(e_1,2e_2)$ and $(2e_1,e_2)$ by $\sqrt5$. Both read $4e_3/5$, but next read $4e_2/9$ and $4e_2/6$. Replay the exact numerators and denominators with `cargo test --locked --offline --example dimension_dial quadratic_shadow`.

**Which power should a detector keep?** Keep the sum as well as the difference. Take three coherent wave amplitudes $z=u+iv$ and a separate channel of amplitude $t$. For cyclic $(i,j,k)$ combine two channels into $(z_i\mp i z_j)/\sqrt2$. Subtract the second output power from the first:

$$\Delta_k=2\operatorname{Im}(\bar z_i z_j),\qquad Q=\Delta/P,\qquad P=t^2+\sum_j|z_j|^2.$$

The two powers **add** to the input pair power. Include the untouched channel and $t$ to obtain $P$. Use repeatable launches for the different pair settings.

Pass $(t,z)$ through $(t,Tz)/\varphi$ each tick, without restoring lost power. This is the largest common amplitude factor passive for every input: up to output order the first two wave channels map $(a,b)$ to $(b,a+b)/\varphi$. In their orthonormal eigenbasis the gains are $1,-\varphi^{-2}$ (attenuation and a sign flip); the other channels get $1/\varphi$. Common attenuation cancels in $Q$, but the raw differences obey $\Delta'=\varphi^{-2}T^{-\mathsf T}\Delta$.

Launch $(t,z)=(1,1,\pm1+i,0)/2$. Even the individual channel powers and both outputs of every quadrature pair agree initially. The raw differences therefore tie **forever**. After one tick both give $\Delta'=e_2/(2\varphi^2)$, but $P'$ is $2/\varphi^2$ or $1/\varphi^2$, so $Q'$ is $e_2/4$ or $e_2/2$. An in-phase sum of the first two waves distinguishes them immediately. This is an ideal [port replay](../../../examples/dimension_dial/area.rs), not a measurement: calibrate relative phases and gains independently and decline the comparison if the power contrast is unresolved.

**What does one outside phase reference buy?** At the rim, two comparisons recover the entire complex triple. Use one repeatable preparation, normalized to $P=1$. Its internal $Q$ ignores a common phase. Against a fixed unit reference, the power difference at $(z_j\pm1)/\sqrt2$ gives $2u_j$. Keep only these in-phase readings and $Q$; a quarter turn of the reference would read $v$ directly.

For $Q\ne0$, omit the channel with largest $|Q_j|$ and solve $Q\cdot u=0$ for its missing entry. At $r=1$ the equal lengths and right angle force $t=0$ and **$v=Q\times u$**. One scalar comparison cannot suffice uniformly: opposite frames $(u,v)$ and $(-u,-v)$ tie when the chosen component vanishes.

Below the rim, suppose the entire nonzero vector $u$ is known. Write $v=v_\perp+h\,u/|u|$ with $v_\perp\perp u$. The entire ambiguity is a circle, possibly a point:

$$v_\perp=\frac{Q\times u}{2|u|^2},\qquad
t^2+h^2=1-|u|^2-\frac{r^2}{4|u|^2}\le 1-r.$$

The first identity is the vector triple product; the bound is arithmetic–geometric mean. For $0<r<1$ take $a=\sqrt{r/2}$, $b=\sqrt{1-r}$ and $t=0$. The two choices $u=a e_1$, $v=\pm b e_1+a e_2$ attain the bound with identical channel powers and $Q=r e_3$. Yet their next plastic divisors differ by $4ab$. If $u=0$, then $Q=0$ and the entire unit sphere of $(t,v)$ remains possible.

In five or seven complex channels, keep all ten or twenty-one signed differences $D_{ij}=2\operatorname{Im}(\bar z_i z_j)$ for $i<j$ and extend by antisymmetry. The same proof uses $r^2=\sum_{i<j}D_{ij}^2$ and $(D^\top u)_j$ in place of $(Q\times u)_j$. At saturation the columns of $D$ span the occupied plane, so two independent coordinate readings on that plane still suffice.

**Would all six areas suffice?** At maximum area, yes. Group the sphere coordinates as $X=(t,u)$ and $Y=(0,v)$ in four dimensions. In the [moving frame](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) their six signed areas are
$$B=2X\wedge Y=(w,Q)=(2tv,2u\times v).$$
The Plücker relation $w\cdot Q=0$ makes $(0,w,Q,0)$ [null in the eight Zorn slots](../../math/sensing.md#can-twelve-volumes-predict-a-switch). Before round normalization, $\operatorname{diag}(1,T)$ sends the two triples to $Tw,T^{-\mathsf T}Q$. The factor two sets the **Euclidean** bound $|B|\le 2|X||Y|\le |X|^2+|Y|^2=1$.

If the vectors serve as amplitude rows of a pure pair, $|B|$ gives the [optimal spin score](../phase/switching-notch.md#can-the-same-correlation-volume-give-opposite-chsh-answers). At fixed $Q$, moving power into the hidden coordinate lets $|B|$ run from $|Q|$ to one.

Every simple area of size $b\le1$ occurs. In its oriented plane take perpendicular columns with squared lengths $(1\pm\sqrt{1-b^2})/2$. Rotate the column pair together on the right to make the second column's first coordinate zero; this preserves both the wedge and the sum of squares. Zero needs only $Y=0$.

At $b=1$ equality forces $XX^\top+YY^\top=P/2$ for the plane projector $P$. Hence any cumulative step $D=\operatorname{diag}(1,T^j)$ has known divisor $|DX|^2+|DY|^2=\operatorname{tr}(DPD^\top)/2$. For $0<b<1$ this divisor is fixed only if $D$ stretches every direction in the plane equally. Otherwise interchange the long and short axes along the directions of greatest and least stretch, preserving orientation. The column rotation above preserves the divisor too.

For example $(1,e_1,e_2)/\sqrt3$ and $(1,e_1,2e_2)/\sqrt6$ both give $B=(2e_2,2e_3)/3$, yet the next divisors are $4/3$ and $5/3$. The [same replay](../../../examples/dimension_dial/area.rs) checks both the boundary forecast and this collision.

### What must survive until the viewing plane is chosen?

**Keep the displacement as well as the areas.** For an ordered chain of
displacements in $d\ge2$ axes, close the path by the chord back to its
start. Measure twice the signed area, positive counterclockwise; a
bow tie with equal lobes reads zero, not the area it covers. Unlike the
normalized pair above, the triangle with successive steps $x,y$ reads
$x\wedge y$, not $2x\wedge y$. Never divide by two on an even modulus.

Call the displacement $p$ and the list of doubled coordinate areas $A$.
Joining two records in order gives

$$(p,A)(q,B)=(p+q,A+B+p\wedge q).$$

The extra triangle joins their closing chords. Two straight segments
each have zero area but can enclose a triangle together. Bilinearity
makes every chunking agree. In a chart $H$ send $p$ to $Hp$ and the
skew matrix $A$ to $HAH^{\mathsf T}$. In particular two rows $x,y$
read $xAy^{\mathsf T}$, whether chosen before or after recording.

One pair of vectors need not represent the sum. In four dimensions
walk a closed unit right triangle in axes 0,1 and another in 2,3.
Now $w=Q=(1,0,0)$, violating $w\cdot Q=0$. Drop axis 0: the first
triangle disappears, exactly as if it never ran. Restoring the axis
and appending the same step cannot recover its area.

**What does a later choice cost?** Modulo $m\ge2$, arbitrary steps
need exactly $m^{d+h}$ states for $h=\binom d2$. Closed triangles
set each area independently; one last step sets the endpoint. Stop
to distinguish unequal areas. If only endpoints differ, append a
unit step in another axis to expose the differing coordinate. A fixed
coordinate plane needs just $m^3$ states: two displacements and one area.

**If the recorder sees only signed unit axis steps**, rectangle loops adjust
any area by two, enough at odd $m$. At even $m$ each area saves a bit.
More generally allow extra simultaneous steps $s$. Set
$F(p)=(p_i p_j)_{i<j}$. Modulo two the join rule says

$$A-F(p)=\sum_{\text{steps }s}F(s).$$

If the extra patterns $F(s)$ span $r$ binary directions, exactly
$m^d(m/2)^h2^r$ states suffice and are necessary. Store the endpoint,
the $r$ parity coordinates and the higher part of each area. Each
extra step closed by axis steps realizes its pattern independently;
rectangles then set the remaining digits. So allowing the single step
$(1,1,1,1)$ adds just **one** bit, not six. This restriction
is on the steps as recorded, not on the chart chosen later.

[Replay](../../../examples/dimension_dial/area.rs) the joins, projections
and finite state counts with `cargo test --example dimension_dial planimeter`.

### Which face comes back after a closed roll?

**Two more bits, even if every edge has a counter.** Roll a cube with six
distinct labels by quarter turns along a rectangular grid. Start in a known
orientation. Given the vertex and net signed traversal count of every edge,
predict the top after any continuation. A tree or one square needs no extra
state. Two adjacent squares already need both bits.

Start at the bottom of their shared edge. Walk the right square $A=$ `ENWS`
and the left $B=$ `NWSE`. Write $(x,y,z)$ for the east, north and top labels;
a minus means the opposite face. The laps send this triple to $(y,-z,-x)$
and $(z,-x,-y)$ respectively. So $AB$ flips east and north, while $BA$
flips east and top. **Read the top now, then roll east and read again:**

| Laps | Now | After east |
| --- | --- | --- |
| $ABAB$ | $z$ | $-x$ |
| $AABB$ | $-z$ | $x$ |
| $BBAA$ | $z$ | $x$ |
| $ABBA$ | $-z$ | $-x$ |

Even counts **in each direction** agree. Hence so do elapsed steps and every
projected area: each edge contributes its own fixed term to the area sum.
Any larger rectangle admits the same test, walking to the seam first if needed.

**Restart rule.** Number the initial top, east and north pairs $0,1,2$
cyclically. Colour the start $+1$ and alternate signs across edges. At a
vertex of colour $c$, if the top pair is $k$, east and north are $k+c,k-c$
modulo three: each roll swaps top with the corresponding side and negates
$c$. Thus each horizontal step adds its departure colour to $k$, each
vertical step subtracts it. Reversal negates the contribution, so recover
$k$ by weighting the signed counts, not by replaying the rolls.

Keep just the top and east signs. All three signs multiply to $c$ since
a quarter turn swaps two pairs and flips one sign. To roll, swap top with
the relevant side and negate the incoming top for east or north, the
outgoing top for west or south. On a tree, backtracks cancel; on a single
square, close by a fixed return path and one edge count gives the lap
exponent. Undo the return to recover even the signs for free.

With **area instead of traffic** the price rises to twelve states at the
same vertex. Append zero, one or two copies of $AB^{-1}$ to each row.
Each copy adds zero area but cycles the three pairs, so the same two
readings distinguish all twelve. There can be no more: three choices of
$k$ times four sign choices at fixed colour, half the
[cube rotations](https://en.wikipedia.org/wiki/Octahedral_symmetry).
[Replay](../../../examples/dimension_dial/area.rs) every pause against six
moving labels with `cargo test --example dimension_dial planimeter`.

### What does saturation recover across launches?

**Every mean output power of a linear mixer, but not the mean field.** Allow the launch to vary. For $n=3,5,7$ complex channels keep **all** pair differences in the same calibrated frame, averaging powers over the same ensemble before dividing by mean total power:

$$C_{ij}=\frac{\mathbb E[\bar z_i z_j]}{\mathbb E[P]},\qquad D=2\operatorname{Im}C,\qquad P=t^2+\sum_i|z_i|^2,\qquad 0<\mathbb E[P]<\infty.$$

For three channels $(D_{23},D_{31},D_{12})$ is the power-weighted mean of $Q$. In any odd dimension, put the real skew matrix $D$ in orthonormal plane blocks with upper entries $\lambda_j\ge0$, leaving one axis. For each pair $(x,y)$ in this basis let $p_{j,\pm}$ be the mean powers of $(x\mp i y)/\sqrt2$ divided by $\mathbb E[P]$. Then $p_{j,+}-p_{j,-}=\lambda_j$. With $p_0$ the combined share of the leftover axis and $t$,

$$L=1-\sum_j\lambda_j=p_0+2\sum_j p_{j,-},\qquad
\lambda_j\le p_{j,+}\le\lambda_j+L/2.$$

Both limits are sharp at fixed $D$. Spend $\lambda_j$ on each positive port in separate launches. Put the spare power $L$ on the lone axis, or divide it equally between the two ports of the chosen plane.

At saturation $L=0$, every pair obeys $y=i x$ almost surely. Between planes both parts of $\mathbb E[\bar x_j x_k]$ vanish: the off-block differences compare $x_j$ with both $x_k$ and $i x_k$. Thus

$$C=(\sqrt{-D^2}+iD)/2.$$

The positive square root has $\lambda_j$ on each axis of plane $j$. A mixer with output $\sum_i a_i z_i$ therefore receives mean power $\mathbb E[P]\,a^\dagger C a$. The rank is the number of occupied planes: at most one, two or three respectively. A single fixed launch uses only one. Even there, alternating $z$ and $-z$ leaves every such power unchanged while cancelling the mean field. A [fixed outside reference](../phase/switching-notch.md#can-two-modes-look-identical-outside-but-different-inside) can distinguish those signs; a copy that flips too cannot.

### How long until the area predicts itself?

**Plastic needs six consecutive readings. Five can fail.** Let the first vector guide the schedule and four suffice. The rival pairs below prove four is minimal in the same window. Count tick zero and read the whole vector, not just its length.

Write $q=Q_0$, $M=uu^{\mathsf T}+vv^{\mathsf T}$ and let $L_j$ be the product of the first $j$ steps. Intermediate normalizations cancel by homogeneity:

$$Q_j=L_j^{-\mathsf T}q/g_j,\qquad
g_j-1=\operatorname{tr}((L_j^{\mathsf T} L_j-I)M).$$

Zero stays zero. Otherwise divide any nonzero numerator component by the matching reading to get $g_j$. Each later reading thus gives one linear equation. The unknown $M$ kills $q$ and is positive definite on its perpendicular plane, with plane determinant $|q|^2/4$ by the cross product. Conversely any such $M$ with trace at most one works: factor on the plane, orient the columns to give $q$, and set $t^2=1-\operatorname{tr}M$. Neither the sign of $t$ nor a common rotation mixing the two columns is needed.

For plastic alone, square and sum the rows of $T^j$ as linear forms and subtract the initial square. The coefficients on $(M_{11},M_{22},M_{33},M_{12},M_{13},M_{23})$ are

```text
tick 1     0 1 0  2 0  0
     2     0 1 1  2 0  2
     3     1 2 1  4 2  4
     4     1 5 2  6 4  8
     5     2 8 5 10 8 14
```

After ticks 1 through 4, elimination leaves differences $aA+bB$, where

$$A=(-2,-1,0,1/2,1,0),\qquad B=(-2,-1,-2,1/2,0,1).$$

Such a difference must kill $q$, so its determinant $(a-3b)(a+b)(2a+b)/2$ vanishes. The directions $3A+B$ and $-A+2B$ are negative semidefinite of rank two (check the principal minors). Neither can separate two feasible solutions: adding a nonzero positive semidefinite matrix to a positive definite plane matrix strictly increases its determinant, as seen by conjugating the latter to the identity. Only $B-A$ is indefinite, with kernel along $(1,1,0)$. For example divide each of

$$ (2,(-1,1,0),(0,0,1)),\qquad (0,(-1,1,-2),(0,0,1)) $$

by $\sqrt7$. Their common initial area is $(2,2,0)/7$. Their first five denominators times seven are $7,6,7,7,9$, but at tick 5 the areas are $(2,2,-2)/12$ and $(2,2,-2)/20$. The final row leaves only $3A+B$, killing $(1,1,2)$. Thus **the five-reading collision and the six-reading linear ambiguity are on different lines**. On the latter line solve the determinant equation along the remaining direction, keeping the unique positive solution.

**Choosing the ticks.** Take a basis matrix $E$ for the known plane and write $M=EXE^{\mathsf T}$. For each tick form the three coefficients of $X_{11},X_{12},X_{22}$ from the change in the Gram matrix of $L_jE$, doubling the off-diagonal entry. Keep a tick only when its row adds rank. This needs at most three more samples and reproduces all five equations. Generically ticks 1, 2, 3 already give a nonzero determinant: test the three restricted rows. For example take columns $(-1,1,-1),(-1,0,10)$, normal $(10,11,1)$. They give

```text
(-1,-2,0)  (-2,-2,100)  (-2,0,81)  (-2,0,161)  (-1,-38,422).
```

**What if the readings are noisy?** Shape errors can grow like $1/|q|$. Yet [six consecutive vectors control the next one](area-error.md#six-noisy-vectors-including-the-initial-one) in absolute error, uniformly even with a noisy initial vector, including zero and the exceptional line.

**Why not just two later samples?** For those same rows start with $X=(2,1,1)$ in the three-entry convention. For any two rows let $D=(a,b,c)$ be their cross product. All ten choices have $ac-b^2<0$ and $s=a-2b+2c\ne0$. The rival

$$X'=X-\frac{s}{ac-b^2}D$$

ties both readings and has the same determinant, since $\det(X+hD)=1+hs+h^2(ac-b^2)$. It stays positive: the determinant is positive along the segment by concavity. Scale all eleven matrices down by one common factor to meet the trace bound on $M$. They share the same oriented initial area since $|q|^2=4\det(E^{\mathsf T} E)\det X$ after scaling. Whatever pair a policy chooses on the original, its rival gives the same answers, hence the same choices. Some other tick distinguishes them by the three-row rank test. They must also disagree again after the window: six equal consecutive readings there would recover the same normalized $M$ there, and the invertible step followed by normalization can be undone by normalizing the inverse step.

**Which delay gives plastic?** Pad golden by an independent sign on the spare register. The [split product forces the minus sign](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes): $G(a,b,c)=(b,a+b,-c)$. Store one fresh output $y$ for a tick, leaving the other alone. To deliver $c$ unchanged now, a rotation of the two slots must take $(y,-c)$ to $(c,y)$: a quarter turn. The turn is forced, the slot is not.

- Delay $a+b$: $(b,c,a+b)$, plastic, $x^3-x-1$.
- Delay $b$: $(c,a+b,b)$, [supergolden in another register order](../../math/recurrences/steps.md#three-cubic-ticks-from-one-golden-pair-gate), $x^3-x^2-1$.

**The last tick can be exchanged.** Both choices preserve the golden output lengths. For plastic $T=RG$ with $R(x,y,z)=(x,-z,y)$, so the divisor is unchanged and $Q_T=R Q_G$ without recovering either triple. This is the [same turn on Leech operator coefficients](../../math/leech/shell.md#can-opposite-turns-reach-the-same-leech-vectors), not a Leech isometry implementing either clock. [Executing the turn on the triples](../../math/recurrences/steps.md#what-can-forward-switches-undo) takes 24 forward ticks.

**Waiting is different from counting.** The same rank selection works over an entire known sequence of determinant-one switches, but there is no uniform deadline. Start with $(0,e_2\pm e_3,e_3)/\sqrt3$. After any $N$ padded golden steps the two histories still agree: the last axis stays orthogonal to the first two. Exchange the next golden tick for plastic and the readings still tie. A second plastic tick separates them: the $(y+z)^2$ term in $|T^2(x,y,z)|^2$ gives a denominator difference of $4(-1)^N(G^N)_{22}/3\ne0$. Thus golden then plastic can give a tie where plastic twice does not. No rule on the final reading alone can exchange that earlier tick. Replay the turn, collisions and all ten rival pairs with `cargo test --locked --offline --example dimension_dial area::`.

### What can a shadow logger discard?

**Try it.** In [Twin shadows](../../../viz/docs/views.md#twin-shadows), reset and step to tick three. Watch the cyan mark and the tips of its spokes: the mark stays put while the tips turn. Go back to tick one, swap T for G and step forward twice. You have tried `TTT` and `GTT` on the same start. With exact vector readings these two short runs settle every future mark, not the positions of the tips.

To predict **one** normalized $Q$ after any word of T and G, keep $q$ and the ellipse matrix $M$ above. If $q=0$, keep just “zero”: dependent spokes stay dependent. These are exactly the distinctions the readings can make, not a claim about bytes. At the rim $M=(I-qq^{\mathsf T})/2$ is already fixed. In the interior, equal area need not mean equal stretch.

**Restart either way.** For either step $A$ or its inverse set

$$N=AMA^{\mathsf T},\quad g=1+\operatorname{tr}(N-M),\qquad
(q',M')=(A^{-\mathsf T}q,N)/g.$$

Here $g$ is the new total power relative to the old, including the unchanged scalar. This is exactly what stepping both spokes then normalizing gives, so it works at every intermediate read and undoes with $A^{-1}$. To draw a representative, choose $s=M_{ii}>0$ and use

$$u_* = M e_i/\sqrt{s},\qquad v_*=(q\times e_i)/(2\sqrt{s}),\qquad
t_*=\sqrt{1-\operatorname{tr}M}.$$

This rotates the two columns so row $i$ becomes $(\sqrt{s},0)$. It does not recover their phase or the sign of $t$. For the zero class even the pole $(1,0,0)$ suffices.

**How many launches?** With a three-tick deadline per copy, **two suffice and one can fail**, even with adaptive choices. For $q\ne0$ divide a nonzero component of $L_w^{-\mathsf T}q$ by the matching component of $Q_w$ to get the cumulative divisor $g_w$, starting at $g_{\varnothing}=1$. No separate power meter is required. Small contrasts can make this division unreliable in practice.

Write $h_w=g_{wT}-g_w$. Since $T=RG$ with $R$ a quarter turn, either last letter gives the same gain. Skip the duplicate first divisor on the second run. Each step replaces $x$ by $x+y$ up to signs and order, so sum $y^2+2xy$ on the two unnormalized columns after $w$. For entries $(a,b,c,d,e,f)=(M_{11},M_{22},M_{33},M_{12},M_{13},M_{23})$ the five gains are

$$
\begin{aligned}
h_{\varnothing}&=b+2d,& h_T&=c+2f,& h_G&=a+3b+4d,\\
h_{TT}&=a+b+2d+2e+2f,& h_{GT}&=c-2e-2f.
\end{aligned}
$$

**Use the normal instead of a third run.** Set $b=0$ and solve for a particular matrix $M_0$: $c=h_{TT}-h_G+h_{\varnothing}+h_{GT}$, then back-substitute. All solutions are

$$ M=M_0+\tfrac b2 D,\qquad
D=\begin{pmatrix}-2&-1&2\\-1&2&-1\\2&-1&2\end{pmatrix}.$$

Since $\det D=-12$, some component of $Dq$ is nonzero. Divide that component of $-2M_0q$ by it to get $b$: every ellipse kills its own normal.

**Why not steer one copy?** Start with $(t,u,v)=(2,e_1,e_3)/\sqrt6$. Whichever first letter is chosen, there is a rival with the same initial $q=-e_2/3$. Divide these by $\sqrt6$ too:

- T first: $(0,e_1,e_3-2e_1)$ ties $h_{\varnothing},h_T,h_{TT}$ and $h_{TG}=b+4f+3c$, but changes $h_G$.
- G first: $(0,e_1+2e_3,e_3)$ ties $h_{\varnothing},h_G,h_{GT}$ and $h_{GG}=3h_G-h_{\varnothing}$, but changes $h_T$.

So the entire chosen trace ties through tick three, yet a different command would matter. With more time [five plastic steps plus the initial read](#how-long-until-the-area-predicts-itself) suffice on one copy.

**Two ticks are too short even with unlimited copies.** Take $t=0$ and divide each pair by $\sqrt6$:

$$ (2e_1,e_1+e_2),\qquad(e_1-e_2,2e_2). $$

Both have $q=2e_3/3$ and the same first three gains in the table. Every word of length at most two ties. On `TTT` the divisors are $17/6$ and $13/6$; the common numerator is nonzero.

**When does the whole forecast come back?** For [continuous plastic powers](../../math/recurrences/steps.md#can-two-turning-triples-give-a-stationary-area) fix the winding $k$ and let $s=\pi/|\arg\beta+2\pi k|$. On the turning plane perpendicular to $\ell=(1,\rho^2,\rho)$, $T^s$ is exactly $-\rho^{-s/2}I$. If $q$ is nonzero and parallel to $\ell$ and $\operatorname{tr}M=1$, this half turn restores $(q,M)$, even for a nonstationary ellipse. Both normalized spokes reverse; a full turn restores them. Raw power does not return.

These conditions are necessary for that half turn when $q\ne0$. A returning $M$ requires $T^s[u\ v]=\sqrt g\,[u\ v]O$ for an orthogonal $O$ (equal outer products). The two eigenvalues on the column plane must have equal modulus, excluding the growing line with factor $\rho^s$. Then $g=\rho^{-s}$, so the unchanged reference must be zero. This return does not undo arbitrary launches or mixed words.

**Save both ellipses before discarding phase.** The [Lab twin](../../../viz/docs/views.md#twin-shadows) reflects $u$ across $v^\perp$ at launch. Replacing the first pair above by $(v,-u)$ does not affect a single one of its own future readings. But reflect *after* choosing the representative and the two reflected T divisors are $13/6$ and $5/6$. Keep the ordered launch to change that reflection, or store each shadow separately to continue both. To restore centres too, retain the lift sign and don't discard $M$ at zero. [Exact replay](../../../examples/dimension_dial/area.rs): `cargo test --locked --offline --example dimension_dial area::`.

### Can two visible channels reach the third?

**Read or replace a hidden channel.** Start with $(a,b,c)$ and access only to the first two slots. Bring $c$ into the second slot. Read it, or write $d$ there. Turn back: the first two inputs are restored and only the requested change survives.

$$ (a,b,c)\ \longrightarrow\ (a,c,-b)\ \longrightarrow\
(a,d,-b)\ \longrightarrow\ (a,b,d). $$

**If you can rotate the frame**, open with the inverse of the quarter turn in $T=RG$. Turn the last two slots continuously into $(b\cos\theta+c\sin\theta,c\cos\theta-b\sin\theta)$, taking $\theta$ from zero to $\pi/2$ at constant speed. Close by reversing the motion. With no write ($d=c$), nothing is lost.

This minimizes **angular effort per leg** among rigid rotations that expose $c$ with its sign for every input. The second reading axis must travel from $e_2$ to $e_3$ on the unit sphere. Its speed is at most the frame's angular speed $|\omega|$. For fixed duration $\tau$, Cauchy–Schwarz gives $\int_0^\tau|\omega|^2\,dt\ge\pi^2/(4\tau)$, attained by this turn. That prices the rotation, not the write or an arbitrary physical actuator.

**If you can only step forward**, G alone never exposes $c$. One T gives $(b,c,a+b)$. After the read or write, finish the [return circuit](../../math/recurrences/steps.md#what-can-forward-switches-undo): play four blocks of `TTGTGG`, counting the probe as the first T. The remaining 23 letters implement $T^{-1}$ with the same final result. Neither route recovers $c$ after it has already been erased.

**Erase a channel deliberately.** With access to all three raw outputs, keep the first three triples $x,Gx,G^2x$ of padded golden. The first two channels obey the golden recurrence; the third changes sign each tick. Subtract:

$$E=G^2-G-I,\qquad E(x_1,x_2,x_3)=(0,0,x_3).$$

Thus $P=I-E$ drops the last channel. Keep $Ex$ too and addition reverses the cut. Drop it and even the **sign** of the next mark can be lost. Take $t=0$, $u=e_1\pm e_3$, $v=e_2$. Project now and both pairs become $(e_1,e_2)$. Step with T first and then project: $(\pm e_2,e_1)$ gives opposite rim marks.

**Route any channel.** With $T(x,y,z)=(y,z,x+y)$ put

$$ (L_1,L_2,L_3)=(T^2-I,T,I),\qquad
(R_1,R_2,R_3)=(I+T-T^2,T^2-I,I). $$

Then $ER_jx=x_j e_3$ and $L_i e_3=e_i$. So $\sum A_{ij}L_iER_j$ gives **any** real three-by-three matrix $A$, including every rank. This uses signed sums and copies of the same input: each of nine routes uses at most two T steps, two G steps and two more T steps with intermediate taps. No single word can even drop rank; every word has determinant one. If the entries are already available, multiply directly.

**Interpolation needs fewer terms.** Since $T^3=I+T$, all integer shifts, including $T^{-1}=T^2-I$, use just $I,T,T^2$. So does a chosen continuous plastic power: interpolate a quadratic at the three distinct roots of $z^3-z-1$ with values $\rho^s$, $\rho^{-s/2}e^{is(\arg\beta+2\pi k)}$ and its conjugate. Evaluating it at T acts correctly on each eigenline. Integer ticks do not select the winding $k$. These three terms alone cannot give $E$: they commute with T, whereas $ETe_1=e_3$ and $TEe_1=0$.

**Combine first, then measure.** For one shadow the same restart rule works even at a singular $A$: replace $A^{-\mathsf T}$ by its determinant-one equivalent, the cofactor matrix (cross successive rows cyclically). This follows by expanding $(Au)\times(Av)$. Never add normalized marks to simulate adding maps. Keep $M$ even at zero if loss of all power is possible: $g=0$ means **no reading**, not a zero mark. For $t=0$, $P$ sends $(e_1,e_3)$ to a line with zero mark but $(e_3,e_3)$ to silence. [Exact routes and cuts](../../../examples/dimension_dial/area.rs): `cargo test --locked --offline --example dimension_dial area::`.

### Can a moving reader restart from its last reading?

**A stationary reading can hide two different motions.** Start with the
ordinary basis and a probe $s e_1$, $1\le s\le2$. Step both with plastic
T, or both with padded golden G. Either way the probe still fills the
same stretch of the reader's first axis. Now give the reader T and the
probe G. In the two moving bases the new readings are respectively

$$s(1,-1,0)\qquad\text{and}\qquad s(2,-1,-1).$$

Does the sum of the first two channels exceed zero? Never versus always.
Keep the two ends of the launch interval together: every step is linear,
so the same fraction between them gives every intermediate launch.
Independent bounds on the first result would give $[1,2]+[-2,-1]=[-1,1]$
and lose the decision. These are **closed uncertainty intervals**, not
ownership cells. The first channels touch at 2, possible in both histories
($s=2$ versus $s=1$). Keep both until another reading separates them:
the third channel is 0 versus $-1$. No history shorter than one tick
can hide a difference from the same launch.

**When one reading suffices.** Write $B$ for the reader's basis columns,
$x$ for the probe and $y=B^{-1}x$ for the full reading, not a normalized
shadow. The host chooses steps $U,V$ on reader and probe respectively:

$$B'=UB,\qquad x'=Vx,\qquad y'=B^{-1}U^{-1}VB\,y.$$

From the ordinary basis, if both sides use only integer powers of T,
the basis cancels. Steps of sizes $a,b$ just advance the reading by
$T^{b-a}$. In particular a probe running twice as fast as its reader
repeats the original plastic recurrence, in either time direction.
Keep the locked endpoints alone. This uses commutation, not a choice
of path between ticks. Compare the [continuous relative law](../../math/plastic/modes.md#can-a-moving-frame-tell-time).

**If either side may switch, keep the basis too.** For determinant-one
bases, any two different bases with the same nonzero reading can be
distinguished within **two ticks**. Allow independent T or G each tick.
The sixteen maps $W=U^{-1}V$ for two-letter words on each side span all
three-by-three matrices. The [exact replay](../../../examples/dimension_dial/area.rs)
applies each map to the three axes and checks column rank nine modulo
1,000,003, hence also over the reals.

Why does that settle restart? The answers $B^{-1}Wx$ depend linearly on
$W$. So agreement on the sixteen choices implies agreement on every
matrix unit $e_i e_j^{\mathsf T}$. Collect the three answers for fixed $j$
as columns: they give $x_j B^{-1}$. Pick a nonzero block. The real cube
root of its determinant gives $x_j$, hence the entire inverse basis.
This compares possible futures, not sixteen measurements on one live run.
Use either nonzero labelled endpoint; only a probe identically zero stays
silent in every basis.

One tick can fail: take bases $I$ and $H=T^{-1}G$. Every single-tick
relative map is $I,H$ or $H^{-1}$, so conjugating by $H$ changes nothing.
Step both sides by T: the bases become T and G, exactly the opening tie.
Replay with `cargo test --locked --offline --example dimension_dial moving_reader`.

**When are extra coordinates worth carrying?** Suppose every update
and output must be linear in the saved numbers, with a fixed map for each
pair of switches. One output channel needs **nine** numbers, all three
need **27**. These are not new independent measurements.

For row $r$ of $B^{-1}$ keep the nine products $P=xr$. A step replaces
$P$ by $VPU^{-1}$; its trace gives the reading $rx$. This uses the same
rule at every scale: for two successive moves, apply $V_2V_1$ on the
left and $(U_2U_1)^{-1}$ on the right. A single nonzero block has only
five degrees of freedom over the reals (two triples modulo reciprocal
scaling). All three together have eleven: three for the probe, eight
for the determinant-one basis, recoverable as above for $x\ne0$.

Why can't a smaller **linear** register do it? Even starting from
$B=I,x=e_1$, the five-tick inverse bases span nine dimensions and the
probes span three, checked by `moving_reader` with the same prime as
above. Independent switches allow every pairing. Their products thus
span $9$ dimensions per requested row. The two-tick continuations read
$\operatorname{tr}(WP)$ for a spanning set of $W$, so no direction in
that span can be dropped. The table of future readings against launch
histories has rank $9$ or $27$ and must factor through the register.
These are alternative histories, not a requirement to launch them all.
With only plastic powers from the ordinary basis, three channels instead
suffice for the entire output.

**Price the trip, not just the last read.** Start with the probe and
$p$ inverse rows in hand. Read after each of $N$ moves. Count a binary
addition or subtraction as one, a product as $c$; ignore signs and
permutations. For either switch a triple or inverse row needs one
addition. These direct implementations cost:

| Keep | Scalars | Setup | Per move including the read |
|---|---:|---:|---:|
| Probe and rows | $3+3p$ | 0 | $1+p+2p+3pc$ |
| Product blocks | $9p$ | $9pc$ | $6p+2p$ |

Each block updates three rows and three columns, then sums its diagonal.
Switching needs no conversion. At equal prices the factors win for both
one and three outputs. At $c=4$, one output costs $16N$ versus $36+8N$:
keep the factors for four moves, the products for five. This compares
arithmetic, not elapsed time or physical energy; it assumes no skipped
reads or shortcuts for a known schedule.

**Can the same clocks fill a plane?** Starting from $e_1$ with the ordinary
basis, raw triples stay integral. Yet the ratios $(x/z,y/z)$ of a reading
$(x,y,z)$ with $z\ne0$ reach **every rational pair**. For a real or complex
target choose an integer $n>0$, round each component times $n$ to the
nearest integer, append $n$, then divide the triple by its gcd. Each ratio misses by at most
$1/(2n)$. The precision comes from allowing a larger denominator, not
from fitting a path. A zero denominator gives no finite reading.

Why can both clocks keep ticking? [Forward switches](../../math/recurrences/steps.md#what-can-forward-switches-undo)
reach every primitive integer triple by unit shears. Each shear is a
commutator $ABA^{-1}B^{-1}$ of two other shears. Replace each inverse
letter by its 23-tick undo: the resulting probe word has length
$24(|A|+|B|)$. The reader runs the 24-tick identity $|A|+|B|$ times.
This is reachability, not a short route or a guarantee for one fixed
schedule. For example, take $A(a,b,c)=(a,b,c+a)$ and $B(a,b,c)=(b,c,a)$.
The commutator adds $a$ to $c$ and subtracts the old $c$ from $b$.
Twice takes $e_1$ through $(1,0,1)$ to $(1,-1,2)$, representing
$(1-i)/2$. Replay with `cargo test --locked --offline --example dimension_dial forward_switches`.

### Can a preset timer match four adaptive area readings?

**No.** For the plastic step, to predict the entire future from ticks
$0,\ldots,5$ with tick zero required, a preset timer needs **all six**.
For each later tick $j$ there are two states that differ at $j$ and agree
at every other tick in this window. This rules out all five ways to take
five readings and all ten ways to take four. Choose the earliest omitted
tick for the first possible disagreement. The four-reading rule above
escapes this obstruction by choosing its ticks from the initial area.

**Which differences are possible?** A nonzero difference $D$ of two
shapes with equal nonzero initial area must kill the common normal.
It cannot have rank one: like any nonzero semidefinite change, it would
strictly change the plane determinant. Conversely **every indefinite
rank-two** $D$ works up to scale. If the two nonzero eigenvalues are
$a,-b$ with $a,b>0$, use shapes with entries $(3a,b)$ and $(a,3b)$ on
those two orthonormal axes and zero on the normal. Their difference is
$2D$ and their plane determinants are both $3ab$. Scale both down to
meet the trace bound and choose the same orientation. Thus no search
over initial areas is needed.

In the six-entry order above let $R_jD$ be the change in the trace
equation at tick $j$. Each row below has $R_iD=0$ at every other
$i=1,\ldots,5$. The last two columns show when a **future** prediction
can first fail, not just a gap in the observed window.

| Tick $j$ | $D$ | $R_jD$ | $R_6D$ | $R_7D$ |
|---:|:---|---:|---:|---:|
| 1 | $(-2,0,0,1,1,-1)$ | 2 | 0 | −4 |
| 2 | $(0,0,2,0,-3,1)$ | 4 | −2 | 4 |
| 3 | $(4,0,0,0,-1,0)$ | 2 | 6 | 8 |
| 4, first endpoint | $(6,4,0,-2,-3,0)$ | 2 | 12 | 24 |
| 4, second endpoint | $(0,4,-6,-2,-3,3)$ | 8 | 6 | 12 |
| 5 | $(0,0,2,0,1,-1)$ | 4 | 6 | 12 |

For ticks 1, 2, 3 and 5 the displayed matrix is singular with negative
principal minor on axes 1 and 3. For tick 4 take the segment between the
two endpoints. The determinants are $-36$ and $24$, so some interior
matrix is singular. Its second and third diagonal entries have opposite
signs, and all three displayed responses stay positive.

If **only tick 1** is omitted, tick 6 is actually predictable. The
table proves the five trace rows independent, so the four retained rows
leave exactly the span of the first witness $D_1$ and $K=3A+B$ above.
Since $\det(uD_1+vK)=2u^2v$ and $K$ is semidefinite, only multiples
of $D_1$ can occur. Nonzero multiples tie at tick 6 but not at tick 7.
Every other four- or five-reading schedule misses a tick from 2 through
5, so its prediction can already fail at tick 6.

**Can five fixed readings work if we wait longer? No.** Include tick
zero and choose any four later ticks ending at $n$. Their trace rows
leave at least a two-dimensional kernel in the six symmetric entries.
On a circle in this kernel the middle eigenvalue is continuous and
changes sign at antipodes, so it vanishes somewhere. This gives the
indefinite rank-two difference we need unless the matrix has rank one.
The rivals constructed above must eventually disagree **after** $n$:
six consecutive agreements there would recover a common shape and area,
and normalizing the inverse steps would recover the same initial $(M,q)$.

A rank-one direction $\pm xx^{\mathsf T}$ would mean $|T^jx|=|x|=1$
at every chosen tick, after rescaling. Here is how to exclude it without
putting a deadline on the timer.

* **Through tick 14.** Multiply the four quadrics
  $|T^jx|^2-|x|^2$ by each of the three variables. For 1,000 of the
  $\binom{14}4=1,001$ choices these twelve cubics span all ten cubic
  monomials: elimination modulo 1,000,003 gives ten pivots, so a maximal
  integer minor is nonzero. In particular all three pure cubes would
  vanish. For ticks $1,3,7,8$ instead take the singular difference
  $(0,6,-16,-3,4,2)$ directly. Its diagonal has both signs, and tick 9
  distinguishes the rivals.
* **From tick 15 on.** Put $r=(1,\rho,\rho^2)$, $\ell=(1,\rho^2,\rho)$
  and $P=r\ell^{\mathsf T}/(3+2\rho)$. These are right and left
  eigenvectors for the plastic root $\rho$, so $P$ is a projection.
  Write $E_j=T^j(I-P)$. With both endpoint lengths one,
  $$|T^jx|=|E_jx+\rho^{j-n}P T^nx|
    \le \|E_j\|_F+\rho^{j-n}\|P\|_F.$$
  The bounds on $\|E_j\|_F$ for $j=4$–$7$, $8$–$11$, $12$–$13$ and
  $14$–$17$ are respectively $0.840,0.520,0.320,0.215$. The last bound
  persists since $E_{j+4}=E_4E_j$. With $\|P\|_F<1.033$ and $\rho>1.32$,
  even the smallest gaps $n-j=8,4,2,1$ in these ranges give sums below
  one. The replay encloses $\rho$ between $1.32471795$ and $1.32471796$
  and bounds the nine entries using $\rho^{k+3}=\rho^{k+1}+\rho^k$.
  Thus only ticks $0,1,2,3,n$ could tie. But for $x=(a,b,c)$ the first
  four lengths agree only if $b(b+2a)=c(c+2b)=(a+b)(a+b+2c)=0$,
  forcing $x=0$.

Waiting can move the first disagreement, but it never reduces the
six-reading minimum for a preset plastic timer.

Replay the [exact certificates](../../../examples/dimension_dial/area.rs)
with `cargo test --locked --offline --example dimension_dial area::`.

## How surprising is one alignment? What about 64?

Fix a query direction. By rotation invariance it can be the first axis; a dot product of at least $c=\cos\theta$ means a polar angle in $[0,\theta]$. The surface element after integrating the other angles is proportional to $\sin^{d-2} t\,dt$. For $0\le\theta\le\pi/2$ and $d>1$ the one-sided cap mass is

$$A_d(\theta)=\frac{\int_0^\theta\sin^{d-2}t\,dt}{2\int_0^{\pi/2}\sin^{d-2}t\,dt}=\tfrac12 I_{\sin^2\theta}\left(\tfrac{d-1}{2},\tfrac12\right).$$

On a circle of radius $R$, one cap runs from $-\theta$ to $+\theta$ about the query. It takes $2R\theta$ of the circumference $2\pi R$, so $A_2(\theta)=\theta/\pi$. Hold the arc length $h$ fixed instead and its half-angle $h/(2R)$ tends to zero as $R$ grows. On the ordinary sphere $A_3(\theta)=(1-\cos\theta)/2$. A hemisphere has mass $1/2$ in both cases.

The [regularized beta integral](https://dlmf.nist.gov/8.17#E2) here has second shape ½, unlike the planar shadow's power cut. The replay checks both closed forms against Simpson quadrature, using a power substitution for the polar singularity below dimension two. The sample uses the first coordinate of a normalized Gaussian vector.

| Ambient $d$ | Disk mass, formula | Direction cap at 60°, formula | Observed disk / cap (80,000 draws) | At least one matching direction out of 64 |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 0.25000 | 0.33333 | 20,256 / 26,699 | >0.99999 |
| 3 | 0.35048 | 0.25000 | 28,139 / 19,835 | >0.99999 |
| 16 | 0.89989 | 0.02048 | 71,942 / 1,617 | 0.73410 |
| 32 | 0.98998 | 0.00152 | 79,166 / 124 | 0.09298 |

For $K$ independent uniformly random candidates and a query fixed independently, all miss with probability $(1-A_d)^K$. One more call to `transport` gives the last column directly. **Losing case:** duplicate the same candidate 64 times. The chance stays $A_d$, not $1-(1-A_d)^{64}$. For unoriented axes count either sign, hence $2A_d$ for these half-angles. A learned embedding or a query selected after seeing the candidates needs its own null model.

## How many distinguishable directions fit?

Let $M$ be the largest number of oriented unit vectors in integer dimension $d\ge2$ separated by at least $\theta$. In a maximal packing the caps of radius $\theta$ cover the sphere (otherwise add the uncovered direction). The open caps of radius $\theta/2$ are disjoint by the spherical triangle inequality. Counting normalized area gives

$$1/A_d(\theta)\ \le M\ \le 1/A_d(\theta/2).$$

At 60° in the plane these bounds are 3 and 6; six equally spaced directions attain 6. At $d=32$ they are roughly 656 and $2.64\times10^{10}$. The gap is a reason **not** to read a cap probability as the exact number of classes a router supports. The program prints floating estimates of these real bounds, not certified rounded packing numbers. For fractional $d$, the cap integral continues as a probability law; a packing theorem needs an actual space, not just an exponent. The useful kernel piece is the stable survival-power transport. Geometry and the sampling law are supplied by the consumer.

## Six beacons: one room or a junction?

Place six beacons at proper distance $R$, labelled up/down, left/right and forward/back. In one smooth hyperbolic three-space of curvature $-1/\ell^2$ the three axes through the center are perpendicular. Alternatively, put one beacon in each of six copies of the same space and identify **only their origins**, using shortest-path distance. In the second model the six names label branches, not axes of a shared tangent space. Neither construction requires a Salem clock, a force law or a detector response.

All six center ranges are $R$ in both models. From the upper beacon its own range is zero and the lower beacon is $2R$ away in both. But a pulse sent from up to right along a shortest path need not pass through the center of the single room. The hyperbolic right-triangle law gives $d=\ell\,\operatorname{acosh}(\cosh^2(R/\ell))$, whereas on different sheets the only route has length $2R$. For exact placement and absolute range error at most $\epsilon$, one lateral measurement is guaranteed to distinguish these two predictions only if $2\epsilon<2R-d$. Moving the beacons farther out does not buy unlimited resolution: the gap tends to $\ell\log 2$.

Or step a small distance $s$ toward the upper beacon. The front, back, left and right ranges in the single room now obey $\cosh(d/\ell)=\cosh(R/\ell)\cosh(s/\ell)$: no first-order change at $s=0$. On the other sheets all four immediately grow by $s$. That is a measurable sense in which the middle is singular in the glued model: removing the origin disconnects a small ball into six pieces. Removing the center of a smooth three-dimensional ball leaves it connected. [Joining lattice copies](../../math/ladder/lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends) specifies a different construction; the ladder rank does not specify either of these metrics.

Replay the three observer positions with `cargo run --locked --offline --example dimension_dial -- --six-ranges`. A clock used for ranging would also need a calibrated propagation speed.

### Keep a sky of directions, even when ranges differ

The closed Poincaré ball places a source at plotted radius $\tanh(R/(2\ell))$ and adds a sphere of ideal directions. The sphere is **not** a wall at finite travel time. One room has one such sphere; six spaces joined only at their origins have six distinct spheres at infinity. Identifying all directions at one point would forget which way to look.

In the replay the positive axes recede at $R/\ell=n\log\rho$ (plastic), the negative axes at $n\log\varphi$ (golden). Subtract each beacon's **own** center range $R$ from its distance $d$ after a step $s$ toward up. Hold the step and the ray's angle $\theta$ to it fixed as $R$ grows. The hyperbolic cosine law gives the limiting range change (the Busemann function)

$$\Delta_\infty=\lim_{R\to\infty}(d-R)=\ell\log\!\left(\cosh(s/\ell)-\sinh(s/\ell)\cos\theta\right).$$

**In one room the range change gives the angle to the step, not the azimuth.** At $s=\ell\log 2$ we have $e^{\Delta_\infty/\ell}=(5-3\cos\theta)/4$. The [60° cap](#how-surprising-is-one-alignment-what-about-64) is exactly the test $\Delta_\infty\le\ell\log(7/8)$. Do not apply that threshold to a nearby beacon. At $R=s$ and $\theta=60^\circ$, $\cosh(d/\ell)=41/32>5/4=\cosh(R/\ell)$: the finite range change is **positive**.

The up and down limits are $-s,+s$. Sideways the limit is $\ell\log(5/4)$ in one room, $+s$ across sheets. Using the plastic baseline for a golden beacon adds $n\ell\log(\varphi/\rho)$ even at rest. The escape rate belongs to the calibration, not to the ideal direction.
