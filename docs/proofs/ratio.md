# LogScale: a movement, not a magnitude

## CORE.SCALE

**Input and readout.** A dimensionless real log $l$ (possibly supplied by CORE.CUBIC) and a signed quantity $v$ in the caller's unit give a quantity in the same unit. The output log can instead parameterize CORE.SPLIT or CORE.CUT. The caller chooses the movement; no controller is encoded.

**Geometric proof.** Work in the real Clifford plane with orthogonal axes $e_+^2=1$, $e_-^2=-1$. Set $B=e_+e_-$, so $B^2=1$, and encode $v$ as the grade-one vector $v n$ with $n=e_+-e_-$. Then $Bn=n$ and $nB=-n$. For the even rotor $R(l)=\cosh(l/2)+B\sinh(l/2)$ the reverse is $R(-l)$. Left multiplication by $R(l)$ and right multiplication by $R(-l)$ each scale $n$ by $\exp(l/2)$. The coefficient of $n$ after the sandwich is therefore $v\exp(l)$. On the opposite null direction $e_++e_-$ it is $v\exp(-l)$. For all real logs $a,b$, $R(b)R(a)=R(a+b)$ because their generators commute. Reversion undoes the action; scaling the generator by $t$ gives the fraction $R(tl)$. No root solving or machine rounding occurs in this proof.

**Executable limit.** `rounded_composition_can_lose_the_first_log` composes logs 1 and $2^{54}$, then removes the latter. The exact answer is 1; the stored answer is 0. This differs from negating a single stored log, which is exact. `cargo run --example kernel_table` checks the [station factors and scaled quantities](../../examples/kernel_table.rs) against independent values with absolute error below $5\times10^{-14}$ on ten rows.

## Statement

[`LogScale`](../../src/lib.rs) stores one finite binary64 number $x$, interpreted as the natural logarithm of a positive factor $g=e^x$. The **real** model is a group: `IDENTITY` is $0$, `compose(x,y)` is $x+y$, `inverse(x)` is $-x$. `fraction(t)` is $tx$ for $0\le t\le1$. Negative $x$ means contraction, not a negative factor. A host supplies the quantity, odds or cut on which the movement acts.

## Proof

Exponentiation maps addition bijectively to multiplication on positive reals: $e^{x+y}=e^xe^y$, $e^0=1$, $e^{-x}=1/e^x$. Subdivision follows from $(a+b)x=ax+bx$. The same movement has three different actions:

| Acting on | Map | Why composition works |
| --- | --- | --- |
| A signed quantity $v$ | $v\mapsto gv$ | $h(gv)=(hg)v$. Zero is fixed, sign is preserved. |
| The first share $p$ of a pair, $0<p<1$ | odds $o=p/(1-p)\mapsto go$, then $p'=go/(1+go)$ | The odds coordinate is a bijection; adding $x$ to log odds and then $y$ adds $x+y$. |
| A position $p\in[0,1]$ | $T_g(p)=1-(1-p)^g$ | $1-T_h(T_g(p))=((1-p)^g)^h=(1-p)^{gh}$. Both endpoints are fixed. |

Thus each real action is undone by $1/g$, **not** by swapping its input and output units. In particular tilting an existing split first requires its current odds. Feeding $x$ alone to `split::shares` reads $g$ as the final odds (equivalently, tilts a 1:1 split). See the [handbook's movement/division distinction](../research/handbook/scales.md#move-divide-or-observe).

**What the representation actually guarantees.** `from_ln` rejects NaN and infinities; `ln` returns the stored coordinate. `from_factor` accepts positive finite factors and computes a logarithm. All such mathematical logs are finite: the binary64 factor range is from $2^{-1074}$ to $M=(2-2^{-52})2^{1023}$. `factor` returns a positive finite exponential, including a subnormal, or `None`. `inverse` is an exact sign change, whereas `compose` adds once in binary64 and rejects a nonfinite sum. `fraction` rejects times outside `[0,1]` (including NaN); a finite log times such a time cannot overflow. If a nonzero elapsed portion of a nonzero movement rounds entirely to zero, the method returns `None`; a true zero portion is an identity.

`apply` rejects nonfinite inputs and returns a finite signed zero unchanged, including its sign bit. With a normal computed factor it multiplies directly. If that factor overflows, becomes subnormal or rounds to zero, the code instead multiplies by $e^{x/4}$ four times. Why four is enough **in real range arithmetic**: if a nonzero input and its exact nonzero output both have magnitudes between $2^{-1074}$ and $M<2^{1024}$, their ratio lies strictly between $2^{-2098}$ and $2^{2098}$. Its fourth root lies between $2^{-524.5}$ and $2^{524.5}$, comfortably within the **normal** binary64 range. The exact partial products move monotonically in magnitude between the endpoints. This avoids needing the full factor to be representable. The implementation returns `None` for a computed nonzero-input result of zero or nonfinite magnitude.

## What it does not say

Binary64 logs do **not** form a group under rounded addition. Let $b=2^{54}$. Under nearest-even addition, $(b+(-b))+1=1$, but $b+((-b)+1)=0$: the inner $1$ is lost. Likewise, tiny real motion can materialize as the factor `1.0`; an enormous finite log need not materialize as any finite positive factor. The range argument for `apply` is not a correctly-rounded or universal relative-error proof for the library exponentials or for four rounded multiplications near a boundary. Rounding a cut to 1 destroys its original interior position; an inverse factor cannot undo that loss. No probability or physical unit is inferred from a ratio.

## Pinned by

[Executable cases](../../src/tests.rs): `scalar_range_and_units` exercises invalid inputs, subnormals and selected factor round trips; `compose_invert_and_subdivide` checks cancellation, halves on its listed logs, overflow and a nonzero elapsed portion lost to zero. `apply_across_the_binary64_range` includes compensating factors $2^{\pm2070}$, signed zero and refused results. `ordered_split_and_recovery` and `a_ratio_acts_on_a_cut_position` check the share and cut actions on stated grids, including saturation at an endpoint. These are numerical witnesses, not all-input transcendental error bounds.
