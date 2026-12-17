# Can a growing exchange pause long enough to read what is inside?

Yes, for this constructed linear exchange. A pulse enters through one surface port, reaches the interior, and changes the next surface reply. Feeding back the current surface reading can make the same mechanism periodic: four readings disclose the complete entering history, and eight ticks return it intact. No second pump, saved snapshot or inverse-time clock is needed. The pause delays the forecast; it does not advance it secretly.

Run `cargo run --locked --offline --features experimental --example salem_exchange -- --reply`. The [Rust primitives](../../../src/experimental/joining/port.rs) use signed `i64` signals and kicks, widen the sums, and refuse an out-of-range result. The gain analysis below is over the reals; an integer kick implements a fractional gain exactly only when the product is representable. The ports do not denote positive masses or two native Newton ticks.

## What crosses the boundary?

Write $v=(s,b)$ for the current surface and bulk deviations and $p$ for the previous pair. One tick replaces $(p,v)$ by $(v,A_gv-p)$, where

$$A_g=\begin{pmatrix}2-g&1\\1&-1\end{pmatrix}.$$

The off-diagonal ones are the declared, bidirectional contact. Only the surface gets the feedback kick $-g s$; an external impulse can instead be added there. Given the next two pairs and the applied kick, subtraction recovers the preceding pair. The law is a choice of wiring, not a deduction from the shapes of a sphere or its cells.

Start at rest, deliver one unit at the surface, then set $g=0$. The first three surface readings are **1, 2, 4**. Cut both directions of the contact but keep the impulse, surface rule and initial state: they are **1, 2, 3**. The first difference is two steps after the impulse, exactly when the bulk's unit response can return. An unknown initial bulk or another kick can mimic a difference; this comparison holds both fixed.

## One contact, three behaviors

For a mode $v_n=x^n v_0$, the quantity $t=x+x^{-1}$ is an eigenvalue of $A_g$. Thus the four-state characteristic polynomial is $x^2\det((x+x^{-1})I-A_g)$. At $g=0$ it is $x^4-x^3-x^2-x+1$, the [quartic shared by the golden and plastic constructions](../../research/phase/salem/ladders.md#a-shared-quartic-that-spins-and-scales-a-point). One reciprocal pair stretches and contracts; the other rotates. That polynomial describes the whole update, not a special seed. In port coordinates an impulse travels; in eigenmode coordinates the held modes evolve independently.

**Held gain.** Each real eigendirection of the symmetric $A_g$ follows $w_{n+1}=tw_n-w_{n-1}$. All histories remain bounded iff both traces are strictly between $-2$ and $2$. Equivalently $2I-A_g$ and $2I+A_g$ are positive definite; their lower diagonal entries are 3 and 1, and their determinants are $3g-1$ and $3-g$. The interval is therefore **$1/3<g<3$**. At the lower boundary the trace $+2$ along $(3,1)$ permits linear drift; at the upper boundary the trace $-2$ along $(1,-1)$ permits alternating linear drift. Outside, a trace has magnitude greater than two and a growing direction exists. Bounded is not damped.

**Pause and read.** At $g=1$, $A_1^2=2I$. The four-state characteristic polynomial becomes $x^4+1$: every history is negated on tick four and restored on tick eight. For four consecutive surface readings $(a,b,c,d)$ starting **before** the first feedback tick, the entering history, oldest pair first, is

$$(-d,\ a-c+d,\ a,\ b-a-d).$$

This is obtained by substituting three times into the surface and bulk updates. For example, heat the unit impulse for three zero-feedback ticks. The pause then reads $(7,5,2,-4)$, decoding $(4,1,7,2)$. After eight pause ticks the next growth tick is exactly $(7,2,12,4)$, just as if taken at pause entry. Three reads are not enough: quiet and $(-1,1,0,-1)$ both begin $(0,0,0)$; the fourth readings are 0 and 1. Reading here does not overwrite the live state. A missing tick, unknown gain or intervening impulse invalidates the decoder.

**Switch and accumulate.** At $g=2$ the polynomial is $x^4+x^3+x^2+x+1$, so five ticks are the identity. Call the full tick $T_g$. Four ticks at gain 2 then one at gain 1 implement $T_1T_2^{-1}$. On $(p_s,p_b,s,b)$ this is exactly $(p_s,p_b,s+p_s,b)$: each five-tick block adds the stored surface value once. Two individually periodic settings therefore make an unbounded ramp when switched if $p_s\ne0$. An eight-tick pause at one held setting is safe in exact arithmetic; arbitrary switching between bounded settings is not.

## What do the switches generate before reducing to parity?

They contain a copy of $\mathrm{SL}_2(\mathbb Z)$ on an explicit plane. Use rightmost-first multiplication. Since $T_1^8=T_2^5=I$, every inverse below is available using only forward ticks. Set $U=T_1T_2^{-1}$ and $V=T_1UT_1^{-1}$. In slot order $(p_s,p_b,s,b)$ choose $d=(0,0,1,0)$ and $e=T_1d=(1,0,1,1)$. They pair to $-1$ in the signed area form. The symplectic complement has basis $c=(0,1,1,0)$ and $f=(0,0,0,1)$. This is a basis of the **whole integer lattice**, not just a real decomposition: the coefficients along $(d,e,c,f)$ are $(s-p_s-p_b,p_s,p_b,b-p_s)$.

In that basis both switches fix $c,f$ pointwise. On the first two coordinates they act by
$$U=\begin{pmatrix}1&1\\0&1\end{pmatrix},\qquad V=\begin{pmatrix}1&0\\-1&1\end{pmatrix}.$$
Their integer powers perform the elementary row additions of the Euclidean algorithm. For a determinant-one matrix the first column is primitive, so those operations reduce it to $(1,0)$ (exchange and signs are available since $UVU$ is a quarter turn). The remaining upper shear is a power of $U$. This proves equality with $\mathrm{SL}_2(\mathbb Z)$ **for these words on this plane**, not for the entire four-slot switching group.

Three behaviors occur on that same plane. The parabolic $U^n$ sends $e$ to $e+nd$. The elliptic word $UV$ has trace one, cube $-I$, and period six. The hyperbolic word $UV^{-1}$ has rows $(2,1),(1,1)$ and trace three, hence expands by $(3+\sqrt5)/2=\phi^2$ per word. These periods count applications of a **word**, not elementary port ticks. The [integer replay](../../../examples/salem_exchange/reply.rs) applies the actual gain settings on all four basis columns. The generators come from the chosen feedback wiring, not from the plastic number.

## Which group do the two gains generate modulo two?

Keep only parity, writing the bits $(p_s,p_b,s,b)$ left to right. Both ticks preserve $Q=p_s s+p_b b+p_s+s$ modulo two. Besides zero, exactly five states have $Q=0$. Label them $A=0001$, $B=0100$, $C=0111$, $D=1101$, $E=1111$. Substitution in the port update gives
$$T_1=(A\,C\,D\,B),\qquad T_2=(A\,C\,E\,D\,B).$$
Thus $T_1T_2^{-1}$ swaps $D,E$ alone. Those labels are neighbors in the five-cycle; conjugating the swap by its powers gives swaps along a connected pentagon, which generate every permutation. The action on these labels loses no binary linear transformation: $A,B,C,D$ already span the four-bit space. Hence the two gains generate exactly **120 distinct binary actions**, a copy of $S_5$.

They do **not** generate the entire binary symplectic group. The shear $b\mapsto b+p_b$ (other slots unchanged) preserves the polarized area form, but sends $B=0100$ to $0101$, changing $Q$ from zero to one. The [exact test](../../../examples/salem_exchange/reply.rs) enumerates transformations on all sixteen inputs, checks that restricting to the five labels identifies all 120, and checks the excluded shear on all state pairs. This quotient is not the integral group: for instance, the unbounded integral ramp above reduces to a transposition. Nor does this count give the exact integral subgroup index or identify a Weyl group of a delayed polynomial.

## What survives the switching?

For two histories $(p,v)$ and $(r,w)$ run through the same gain, the signed area sum $p\cdot w-v\cdot r$ is unchanged: the only uncancelled cross terms would be $v\cdot A_g w-(A_g v)\cdot w$, zero by symmetry. Thus it survives any common sequence of gains, even the unbounded ramp. It is an oriented-area measurement on two histories, **not** a norm bound or an energy supply. The [HARM.SALEM card](../../atlas/harm.md#harmsalem--a-number-that-stretches-and-turns-at-once) checks the two projected areas using the exterior product. Uncontrolled disturbances are not undone, and nothing in this construction shows a scheduling advantage or a physical coupling between an actual surface and bulk.

### What does a change of gain cost?

Price a single history in the **same metric** at both ends of a block:
$$H_g(p,v)=p\cdot p+v\cdot v-p\cdot A_gv.$$
Write $z=A_gv-p$. Substitution gives $H_g(v,z)=v\cdot v+z\cdot(z-A_gv)=H_g(p,v)$ by symmetry. In an eigenmode of trace $t$, the form is $p^2+v^2-tpv$: positive definite for $|t|<2$, a single square $(v\mp p)^2$ at $t=\pm2$. A constant difference can coexist with linear drift; the boundary energy does not bound the state. Outside the bounded interval the form is indefinite.

Switch $g\to h$ *without advancing* and $H_h-H_g=(h-g)p_s s$. This is signed work in the chosen quadratic, not physical heat. Held steps contribute zero, so summing the switch terms accounts for the entire change. [`port::energy_line`](../../../src/experimental/joining/port.rs) returns the intercept and slope rather than rounding a fractional gain.

Pass the state from `port::next` directly to `port::energy_line`. For example, one zero-kick step from `[0, 0, 1, 0]` yields the line $H_g=1+2g$, not a single energy. The slope always fits `i128`; the reader returns `None` if the final intercept does not.

For the five-tick shear above, start a block at gain 2 in $w_j=(1,0,j,0)$. After four held ticks the history is $(-j,1,1,0)$, so switching to 1 costs $j$. After the last tick it is $w_{j+1}$; resetting the gain to 2 costs $j+1$. The bill is $2j+1$, exactly the change from $H_2(w_j)=1+j^2$ to $1+(j+1)^2$. The block removes one unit at $j=-1$, adds one at $j=0$, and the accumulated energy is quadratic although the state grows only linearly. If $p_s=0$, the shear returns the history unchanged and both switch terms vanish. The oriented area above is conserved in all of these cases.

## Can the surface tell where a kick landed?

Nominate a tick $j$ during the eight-tick pause. Take **nine consecutive surface readings**, from four ticks before $j$ through four after. Read the surface before applying each kick. The starting history is unknown. The model allows a meter error $e$, a net extra surface kick $u$ and an extra bulk kick $w$ at the nominated tick; all other ticks use the clean parking rule. The kicks enter the **next** state. If a faulty reading is also used for feedback, its contribution to $u$ is $-e$.

Form five residuals $r_i=y_i+y_{i+4}$, starting at $i=j-4$. They would all be zero on a clean pause since $T_1^4=-I$. Under the nominated-tick model they are **$(e,u,u+w,u,e)$**. The first and last must agree, as must the second and fourth. If they do, subtracting the second residual from the middle one gives the bulk kick. The [integer reader](../../../src/experimental/joining/port.rs) `port::impulse` returns all three signed deviations, widening before addition and subtraction. A mismatch refuses the model rather than assigning a cause.

| One disturbance, signed size $h\ne0$ | Five residuals in time order |
|---|---|
| Surface kick | $0,h,h,h,0$ |
| Bulk kick | $0,0,h,0,0$ |
| Meter spike, recorded only | $h,0,0,0,h$ |
| Meter spike also used by feedback | $h,-h,-h,-h,h$ |

**Why.** Let $E$ advance a sequence by one tick and $L=E+E^{-1}$. The two updates say $(L-1)s=b+u$ and $(L+1)b=s+w$. Eliminating $b$ gives $(E^2+E^{-2})s=(L+1)u+w$. With measured $y=s+e$, the general residual at $i$ is $u_{i+1}+u_{i+2}+u_{i+3}+w_{i+2}+e_i+e_{i+4}$. Concentrating the disturbances at $j$ gives the table. Four distinct single-event signatures do **not** imply four independent causes: a recorded spike accompanied by an opposite surface kick reproduces the reused-meter row exactly.

**Repair without a saved starting state.** For an isolated surface kick of size $h$, the complete nine-read record is available before the kick at $j+4$. Apply the **same** $h$ on that tick, in addition to the ordinary parking feedback. The first kick's contribution has advanced four steps to its negative when the second enters: their full-state contributions cancel. The next growth forecast is restored, not just the latest reading. This corrects an unwanted perturbation only if it really was unwanted and isolated; a command log, not these readings, distinguishes a command from an error on the same port.

**What can pass undetected?** Relax the one-tick assumption. Put $+h$ into the surface at $j$ and $-h$ into the bulk at $j-1,j,j+1$. The bulk deviates by $-h$ at $j$ and returns to its ordinary value the next tick. Every surface reading, including all later ones, is unchanged. Zero residual means *compatible with no disturbance*, not *nothing happened*. The `--reply` replay exercises this excursion with the same integer update as the isolated pulses. This is a known-time, exact-sample test, not a noise threshold or general fault locator.

**Does the fifth degree reveal more?** Not if it only multiplies an existing identity. The parked residual is $r=(E^4+1)y$. A healthy port also satisfies $(E+1)(E^4+1)y=0$, but the converse fails. Add an alternating offset $h(-1)^i$ to the meter only. The fourth-order check sees $2h(-1)^i$; the fifth-order check adds neighboring residuals and reads zero forever. If the fifth-order law is instead used to generate states from **five independent initial samples**, the alternating component is a real extra mode of that model. It was not a hidden mode of the four-slot port.

The [long plastic rule](../../research/recursive/renewal.md) makes the distinction concrete: [$E^5-E^4-1=(E^2-E+1)(E^3-E-1)$](../ladder/star.md#plastics-quintic-adds-only-a-sixth-turn). The plastic number is cubic. The independent quadratic factor admits a six-tick component; for example, $(1,1,0,-1,-1,0)$ repeated obeys the long rule but its first short-rule residual is $-3$. A higher-degree generator can carry an independent clock; a higher-degree **check on the same readings** can discard the very signal of interest.

### What if the tick is unknown?

Keep the same four isolated disturbances, but drop the timestamp. On a tape of $m$ samples the available sums are $r_i=y_i+y_{i+4}$ for $0\le i<m-4$. An impulse at $j$ scales one row of the table above and places it at residual indices $j-4,\ldots,j$; all other sums must be zero. If the first and last nonzero sums occur at $f,l$, **only $l\le j\le f+4$ can work**. For each of at most five ticks and four sources, the coefficient at $f$ is either zero (reject) or $\pm1$ (it fixes the signed amplitude). Compare the rest of that template on the observed interval. This exhausts the possibilities; no starting-history guess is needed. The first four true samples can always be fitted after subtracting a proposed response, by the four-read decoder above.

With enough padding to see every candidate's entire template (for example $f\ge4$ and $f+4<m-4$), the nonzero shapes are distinct even up to shift and signed scale: one isolated peak, three adjacent equal peaks, two equal peaks four apart, or five peaks with reversed interior sign. Thus an isolated event has one date, source and amplitude. Less padding may still suffice. At the last sample a recorded spike and a spike fed back into the port give identical tapes: the feedback has not yet acted on an observed sample. With only **one** nonzero residual on a five-sample tape there are eleven explanations. These are the eleven nonzero coefficients in the four templates, counting shifted ticks. A residual-free record cannot date anything.

[`port::candidates`](../../../src/experimental/joining/port.rs) enumerates all matches with visible support and abstains on a quiet, too-short or incompatible tape. It assumes exact readings, unit feedback and one event. It cannot exclude multiple disturbances or a kick entirely outside the recording. The `--reply` replay compares an unclipped pulse with the same record cropped to one residual.

## Can a second probe still miss which arm moved?

Yes, if it listens to the same place on every arm. Replace the two-port tick with three oriented cycles of lengths $8,8,4$. Shift the coordinate vectors by $M d_i=d_{i+1}$ cyclically, restrict to each zero-sum space and translate by $d_0-d_q$. Compare the two lists of offsets
$$
   (1,5,2)\qquad\text{and}\qquad(2,6,1).
$$
Even allowing reversal on each arm and exchange of the two long arms, the short arm has opposite ends in one layout and adjacent ends in the other.

Use one inversion for all three arms. Here the null form is $|p|^2-2uv$, so the finite chart has last coordinate $|x|^2/2$ and inversion sends $x$ to $2x/|x|^2$. Write $b$ for the three translations together. Starting at $e=(0,0,1)$, iterate
$$
 T_b(p,u,v)=(Mp+vb,\ v,\ u+b\cdot Mp+3v).
$$
This preserves the form since $|b|^2=6$. Both traces are zero: each cycle loses one fixed direction on restriction to zero sum, and the last diagonal entry adds three.

Why does the cusp reading $u_n$ agree? An arm of length $m$ contributes $2[j\equiv0]-[j\equiv q]-[j\equiv -q]$ modulo $m$ to $b\cdot M^j b$. Residues 1 and 5 modulo eight together give 1 modulo four, and 2 and 6 give 2. Exchanging these classes with the short arm leaves both the positive and negative totals unchanged, counting overlaps twice. Since $p_n=\sum_{r=1}^n u_r M^{n-r}b$, the tick gives identical $u,v$ by induction.

The same argument works for the **directed** sum of the three coordinates at any common index $i$: in $M^j b$ count the ends at $i-j$. Subtracting the next index gives every shared shifted adjacent-root reading. But at tick one the first arm alone paired with $d_0-d_1$ gives $2$ versus $1$, while the three arms together give $4$ in both.

There is even a rational orthogonal change of coordinates relating the two ticks. Write the long arms as $x,y$ and the short one as $z$. Rotate $x-y$ by one place. Split $x+y$ into its periodic and antiperiodic parts under the half turn; leave the latter alone and exchange the former with $z$, repeating the short vector twice on the long side. This preserves squared length because the sum and difference each carry weight $1/2$. It commutes with $M$, fixes each shared probe and sends the first $b$ to the second. Fixing $u,v$ therefore conjugates the ticks and preserves all distances between corresponding finite points $p_n/u_n$ within the two orbits.

It is not a relabeling: the root $d_0-d_1$ in the first arm alone puts half that root in the short arm. The distinction here is between **marked layouts**, not a claim about all integral conjugacies.

Exact replay: `cargo test --locked --offline --example salem_exchange offsets`.
