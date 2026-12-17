# Reversing, separating and sampling cubic clocks

## What changes when both super ratios face forward?

At charges $q=-2,-1,0,1,2$, the forward positive roots are inverse supersilver, inverse supergolden, one, plastic and golden. Taking reciprocals **at the same charge** gives supersilver, supergolden, one, inverse plastic and inverse golden. That is nine positive scale factors. As equations on histories, the two orientations are $F_q(E)=E^3-qE-1$ and $R_q(E)=E^3+qE^2-1$, where $E$ shifts one tick. Reversing the sample order exchanges these laws; taking reciprocals of the sample *values* does not.

The [five-charge Rust witness](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/charge_bank.rs) runs under [`--demix`](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/histories.md#can-five-samples-separate-two-added-histories). Suppose the record is the sum of five signed integer streams, one per charge, **all in one known orientation**. For a forward target $q$, apply the other four $F_p$ to the sum. Each removes its own stream; on the target it equals $(q-p)E$. Divide by the product of the four charge differences (in order: 24, −6, 4, −6, 24). After reading ticks 0 through 12 the result is the target at tick 4. Reverse the same window for the reciprocal bank and the recovered value is at original tick 8. A nonintegral quotient rules out that integer model; integral quotients alone do not validate it. These bounded fixtures test all 15 individual seed coordinates and a mixture against separate generators. They recover a delayed reading per charge, not five unrestricted sources from a physical sensor.

Pooling the two banks is a different problem. The unity cubic is the same three-tick law in both; at charge 2 even the two different cubics both admit the alternating sequence $1,-1,1,-1,\ldots$. No amount of observing their sum attributes that sequence to one orientation. This last ambiguity is about the **full cubics**, not an equality of the positive golden and inverse golden modes. A soft balance needs a specified wanted signal, nuisance and noise model; assigning equal weight to reciprocal labels does not supply them.

**Which pairs split without division?** Run one law as a filter on the other's three-word integer state. Any two laws on the [trace plane](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/intervals.md#where-does-an-interval-sit-among-all-nine-laws) share their outer coefficients, so their cubics differ by $x(\Delta b+\Delta a\,x)$ (first minus second) and the determinant has absolute value $|\Delta b^3-a\,\Delta a\,\Delta b^2+b\,\Delta a^2\,\Delta b+\Delta a^3|$: the first law's cubic, made homogeneous, at $(\Delta b,-\Delta a)$. On the axes this is $|q-p|^3$ within one orientation and $|q^2r^2-q^3-r^3|$ for forward $F_q$ against reciprocal $R_r$. A value of one guarantees integer recovery from every six-word integer window. A larger value is the index of the filter's image in the integer lattice: the rational split is unique, but only compatible observations have integer components. The determinant is a sufficient denominator, not necessarily the smallest: for a forward charge difference of two, the filter is twice a shift, so division by two suffices even though its determinant has magnitude eight. Zero means a shared mode, not a division to attempt.

Within one orientation only neighboring charges, golden and plastic among them, have determinant magnitude one. Across orientations these pairs are plastic with its own reverse, plastic with supergolden, inverse supergolden with inverse plastic, and unity against a charge of ±1. In each, both laws act on each other's histories as signed shifts: plastic on inverse plastic is $-E^{-1}$; inverse plastic on plastic is $E^4$. Against supersilver, supergolden, unity, inverse plastic and inverse golden, the full golden cubic gives determinant magnitudes 16, 3, 8, 5 and 0; only the last pair shares the alternating mode. The [orientation witness](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/orientations.rs) checks every pair under `--demix`. Integer invertibility is not a noise bound.

**How many exact partners does a law have?** One for each integer point where its homogeneous cubic equals ±1. Negating both coordinates reverses the sign, so each solution of $F(X,Y)=+1$ gives two distinct partners. For an irreducible cubic this is a Thue equation, with finitely many solutions; for negative discriminant, Delone and Nagell bound the number of $+1$ solutions by five ([Akhtari, *Cubic Thue Equations*, §1](https://arxiv.org/html/0907.3288v1#S1)). Plastic, at discriminant −23, attains five, so its ten partners are complete: $(a,b)=(3,-5)$, $(-1,-2)$, $(-1,-1)$, $(-1,0)$, $(0,-2)$, $(0,0)$, $(1,-2)$, $(1,-1)$, $(1,0)$ and $(-3,3)$. The last is $(x-1)^3$, the law of quadratic polynomials, so plastic separates exactly from a quadratic baseline, in line with the [drift criterion](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/histories.md#can-five-samples-separate-two-added-histories). Inverse plastic also attains five. In the box $|X|,|Y|\le200$, the **$+1$ counts** are 4 for supergolden and its inverse, 3 for supersilver and its inverse, 4 for the reducible golden cubic and its reverse, and 2 for unity; these box counts do not prove completeness. A cubic with a repeated factor can have infinitely many partners: those of $(-3,3)$ are every law with $|a+b|=1$. The same witness asserts the form against the exact determinant for every pair with coordinates from −3 to 3.

**When is an exact partner just a signed time shift?** At the original law's root $\alpha$, a partner cubic evaluates to $-\alpha(\Delta b+\Delta a\,\alpha)$. Determinant ±1 makes this a unit. Each of the six irreducible dial laws has one real embedding, hence unit rank one. Rank alone does **not** make $\alpha$ a generator. For example, elsewhere on the trace plane $\alpha=\rho^2$ has law $(-2,1)$. The partner $(-1,0)$ evaluates there to $\alpha^2-\alpha=\rho$, not a signed power of $\alpha$.

For the six dial laws the generator can be checked. Take the root or its inverse $r>1$: plastic, supergolden or supersilver. If $r=\eta^m$ for a smaller positive fundamental unit and $m\ge2$, then $1<\eta\le\sqrt r<3/2$ since all three roots are below $9/4$. This nonrational unit generates the same cubic *field*. Its two nonreal conjugates have magnitude $1/\sqrt\eta$ and its norm is one. Its trace $-a$ is therefore an integer from 0 through 3. Its polynomial $P(x)=x^3+ax^2+bx-1$ has just one real root; $P(1)<0<P(3/2)$ gives $b<-a$ and $19+18a+12b>0$. The only possible $(a,b)$ are $(0,-1)$ and $(-1,0)$: plastic and supergolden. Both lie between $5/4$ and $3/2$, so neither can be a proper power of either candidate. Supersilver cannot be such a power either: their field discriminants are respectively $-23,-31,-59$ (the polynomial discriminants are squarefree). Thus for these six laws the named root generates the units up to sign, and **every** exact partner acts on integer histories as $\pm E^k$, not only the ones in the search box.

Plastic's five $+1$ solutions give $1$, $\rho$, $\rho^3=\rho+1$, $\rho^{-4}=\rho-1$ and $\rho^{-13}=4-3\rho$. In particular the quadratic drift law $(-3,3)$ acts on plastic as $E^{-12}$: each of its three differences is a four-tick delay.

The full golden cubic has two factors. Its homogeneous form is $(X+Y)(X^2-XY-Y^2)$. For form value $+1$ put $s=X+Y=\pm1$; the other factor is $X^2+sX-1=s$, giving just four solutions before sign reversal. Of the eight partners, six have explicit signed shifts. For the other two, $g(\phi)=s'\phi^5$ for a sign $s'$, forcing that exponent and sign since $\phi>1$. But $g(-1)=s'$, whereas $s'(-1)^5=-s'$. No exponent works on *both* factors. The same obstruction holds after time reversal, since $g^*(x)=-x^3g(1/x)$. The witness checks both evaluations for every unmatched filter; reaching its exponent cutoff is not a proof of nonmembership.

## When does an integer split act as a shift?

A unit determinant gives an integer inverse, not necessarily a time shift. For example, $g=x^3+3x^2-1$ has $g(\phi)=\phi^5$ but $g(-1)=1$, so the fifth step fits only the growing factor of the full golden law. Even two filters that separate each other on integers can act as a shift in just one direction.

Write $L_{a,b}=x^3+ax^2+bx-1$. Use the [forward and reciprocal charge laws](https://github.com/infimalabs/morph/blob/HEAD/docs/math/recurrences/steps.md#one-step-its-reverse-and-its-stride) $F_q=L_{0,-q}$ and $R_q=L_{q,0}$ for the columns below.

**Where two modes coincide on integers.** A repeated root of $L_{a,b}$ is rational by the rational linear gcd with its derivative (for a triple root use $-a/3$), hence an integer $u$; with third root $v$, $u^2v=1$ forces $u=\pm1$, $v=1$. Thus $a^2b^2+4a^3-4b^3-18ab-27=0$ has only two integer stations, $(-3,3)$ and $(1,-1)$; the dial's own fold $4q^3=27$ is irrational. A law's absolute resultant against them is $|P(1)|^3$ and $|P(-1)^2P(1)|$:

| Law | $F_{-2}$ | $F_{-1}$ | $F_0$ | $F_1$ | $F_2$ | $R_{-2}$ | $R_{-1}$ | $R_1$ | $R_2$ |
|---|---|---|---|---|---|---|---|---|---|
| Against $(-3,3)$ | 8 | 1 | 0 | 1 | 8 | 8 | 1 | 1 | 8 |
| Against $(1,-1)$ | 32 | 9 | 0 | 1 | 0 | 32 | 9 | 1 | 0 |

Only plastic, in either orientation, splits from both stations at every integer input. Unity shares the constant mode with both; $F_2$ and $R_2$ share the alternating mode with $(1,-1)$. A unit resultant still does not make the split a shift.

At $(1,-1)$, $L_{1,-1}=L_{0,-1}+x^2$, so the station's stencil reads a plastic history as $E^2$ and the plastic stencil reads a station history $c+(\alpha+\beta t)(-1)^t$ as $-E^2$. Add Perrin $3,0,2,3,2,5,5,7,\ldots$ to $1+(2+t)(-1)^t=3,-2,5,-4,7,-6,9,-8,\ldots$: the sum $s=6,-2,7,-1,9,-1,14,-1,\ldots$ gives $s_{t+3}+s_{t+2}-s_{t+1}-s_t=2,3,2,5,5,\ldots$, the Perrin values two ticks on, and $s_{t+3}-s_{t+1}-s_t=-5,4,-7,6,-9,\ldots$, the negated station values two ticks on.

At $(-3,3)$ the shift runs one way only: $\Delta^3$ reads plastic twelve ticks back, but on quadratics $L_{0,-1}(E)=-1+2\Delta+3\Delta^2$ with $\Delta=E-1$. Its integer inverse is $-(1+2\Delta+7\Delta^2)$: $t^2$ reads as $-t^2+4t+8$, and the inverse returns $t^2$. The **repeated multipliers** at the integer stations have modulus one, not the histories: the alternating amplitude can grow linearly at $(1,-1)$ and the history quadratically at $(-3,3)$. At the dial fold even the generalized mode $t(-2^{-1/3})^t$ eventually decays.

## What changes if the clock skips ticks?

Three readings at ticks **0, 2, 4** determine the dense integer seeds at **0, 1, 2** for *each specified law* in the nine-law bank. For the forward cubic, $s_4=s_1+q s_2$ gives the missing $s_1$ directly. For the reciprocal, $s_4=s_1-q(s_0-q s_2)$. This is conditional reconstruction, not identification of the law from three numbers.

The [interval reader](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/intervals.md) also handles coarse clocks. The [`--interval` stride replay](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/interval/stride.rs) tests four equally spaced readings against the step for **that spacing**. Write $x^3+a x^2+b x-1$ for the one-tick polynomial. At stride two the trace pair $(-a,b)$ becomes $(a^2-2b,b^2+2a)$; at stride three it becomes $(-a^3+3ab+3,b^3+3ab+3)$. These are the sums of the powered roots and their inverses; reversing the clock swaps the traces. For forward plastic, `[3,1,-1,0]` at stride two misses the one-tick prediction by 4 counts but fits the stride-two rule exactly. Its residual has weights `[-1,1,-2,1]`: perturbing each read by at most one count can move the residual by **five** counts, not one. This is a sharp bound for one check, not a noise-removal claim.

At stride three, fitting the coarse rule is no longer enough. The determinant mapping dense seeds to $(s_0,s_3,s_6)$ is $q^3$ in either orientation. For $q=\pm1$ every integer triple has a unique lift; for $q=\pm2$ only one eighth of the lattice does. For example `[0,1,2]` cannot lift at $q=2$: $s_3-s_0$ must be even. At $q=0$ the step simply cycles three values. Every third read sees the same phase: `(3,0,0)` and `(3,1,-1)` both report only threes, however long the instrument watches on that clock.

## Is the fourth reading wrong, or was a tick skipped?

Assume three clean consecutive integer readings, then either one count of amplitude error on the fourth acquisition, or one omitted source tick there. Later reads are exact and at unit spacing. The [timing comparison](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/interval/timing.rs) in `--interval` also keeps the ordinary no-fault case. With known forward plastic, `[0,0,1,1,1,1]` fits both faults. The next read is **1** after the spike and **2** after the skip: even knowing the law can cost three more reads. Three suffice: agreement on three later reads would require *four* equal consecutive dense values, which can only belong to a constant history under these invertible cubics. A skip on such a history cannot mimic a nonzero spike under the same law.

With the law unknown, `[-2,-1,-1,0,0,-1,0]` fits a +1 spike under reciprocal plastic or a skipped tick under forward charge −1. The fourth later read is respectively **0** or **1**. Four suffice for all 81 ordered law pairs in this experiment, not just these seeds. To check, form five difference rows by driving each pair from the three unit seeds: row $j$ reads $k_{3+j}-h_{4+j}$ for the spike and skip histories. In every pair, row zero is in the rational span of rows one through four (exact integer minors). If all four later differences vanish, the initial difference must also vanish, contrary to the nonzero spike. The bound assumes the fault location is known; it is not a noise floor or a bound for an arbitrary number of dropped ticks.

An independent source counter gives the missing timing bit **on the suspect read**: did the counter advance by one tick or two? This does not certify the amplitude, or distinguish an acquisition pause from a missing packet. On constant zero, values alone never separate a skipped tick from no fault. An empty fit means none of the stated models accounts for the observations.

## How many readings calibrate a map between two clocks?

**Undoing motion can hide a wrong gain forever.** For one fixed rational-linear map $T$ and basis, send $u=\phi^a\rho^b$ and read $N=\operatorname{Tr}(vT(u))$ with $v=\phi^c\rho^d$ ([total trace](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/unity.md#measurement-contract)). Matching $v=1/u$ gives 6 forever for both identity and multiplication by $2\phi$. At $u=1,v=\phi$ they give 3 and 18.

Run the [calibration plan](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/connector.rs) with no settings or supply fresh trials as `a,b,c,d=N` (exponents −6 through 6, signed `i64` answers; exact reduction can overflow). `?` asks what every compatible map must answer; `|` lists possible extra reads cheapest first:

```sh
cargo run --locked --offline --features experimental --example frame_rulers -- --connector 0,0,0,0=6 '0,0,1,0=?|0,0,0,1|0,0,2,0' 0,0,2,0=9 '0,0,1,0=?'
```

Reduce questions and offers by the independent equations on $T$. Zero residual means answered; a dependent observation checks consistency. Otherwise a kernel change alters the answer. One more observation suffices iff its residual is a nonzero multiple of the question's. Buy the first such offer.

Here the plastic read adds rank but misses the distinction. Golden at offset two gives the rule $N-6$ by $\phi^2=1+\phi$; recording 9 finally settles 3. Neither home nor double alone suffices. On either side and at any origin the same sum of offsets zero and one gives offset three for plastic.

All 36 independent answers give the matrix in [register order](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/README.md#framereg--what-a-known-move-can-reveal). Fractions exclude integer maps, but any answers fit some rational map: no noise, linearity or stability check. With full outputs just send six basis vectors.

| Known about the rational-linear map | Free coefficients | Independent matched readings | Extra scalar readings needed |
|---|---:|---:|---:|
| No constraint | 36 | 21 | 15 |
| Commutes with golden | 18 | 7 | 11 |
| Commutes with plastic | 12 | 3 | 9 |
| Commutes with both | 6 | 1 | 5 |

These are equation ranks, not bits or rank of $T$. Transporting basis, inputs and readers together preserves answers; changing the reader alone need not.

**Proof.** Complexification preserves rational rank. In conjugate coordinates trace sums and matched power $k$ weights entry $ij$ by $(r_j/r_i)^k$ for degree-$d$ roots $r_i$. Off-diagonal ratios are distinct: two for golden; for plastic two above and two below unit magnitude, plus a reciprocal unit pair distinct because the complex roots have nonzero real and imaginary parts.

Thus $k=0,\ldots,d(d-1)$ isolates off-diagonals and the diagonal sum by Vandermonde inversion. At input 1, reader powers 1 through $d-1$ finish the diagonal by Vandermonde on the roots. All root pairs occur, so crossing plans gives $3\cdot7=21$ matched and $4\cdot9=36$ total. Even adaptive scalar reads add at most one equation each.

Commutation kills entries between unequal roots of that factor: retain only matched power zero and its reader-only powers. This gives the smaller rows, **assuming** symmetry, not inferring it from matched answers.
