# Split coordinates: odds, two shares and a margin

## CORE.SPLIT

**Interface.** Input: a dimensionless CORE.SCALE log (possibly chosen by CORE.CUBIC). Output: two normalized shares, or their signed difference. Pass the ordered shares to CORE.WEIGHTS for quantization or a single share to CORE.CUT; neither consumer reconstructs the original weights.

**Geometric proof.** In the real $(1,1)$ plane of [CORE.SCALE](ratio.md), $n_g=e_+-e_-$ and $n_s=e_++e_-$ are the growing and shrinking null directions. Encode equal weights by $e_+=(n_g+n_s)/2$. Sandwich by **$R(x/2)$**, not $R(x)$: the two grade-one coefficients become $e^{x/2}/2$ and $e^{-x/2}/2$. Normalize by their sum to get first-to-second odds $e^x$, not $e^{2x}$. Their normalized difference is $\sinh(x/2)/\cosh(x/2)$, exactly the bivector coefficient of the full rotor $R(x)$ divided by its scalar coefficient. This proves both real readouts for every finite real $x$. Weight inversion forgets one positive common multiplier; the margin inverse exists only in the open interval $(-1,1)$. Rounding is not a rotor action: `ordered_split_and_recovery` checks that at $x=\pm800$ the represented smaller share is zero and the inverse refuses.

**What the geometric mean keeps.** For positive weights $a,b$ in the same unit, write $m=\sqrt{ab}$ and $x=\ln(a/b)$. Then $(a,b)=m(e^{x/2},e^{-x/2})$. Dividing by $m$ makes the two factors reciprocal; dividing by their sum instead gives shares of one. These give the same odds but answer different questions. For $(18,2)$ and $(72,8)$ the reciprocal factors are $(3,1/3)$ and the shares are $(9/10,1/10)$ in both cases; the means, 6 and 24, distinguish the inputs. Saving $(m,x)$ gives an inverse over the positive reals. `geometric_mean_separates_common_weight_from_odds` exercises the shipped split on both. This factorization does not ask the implementation to form `a*b` (which can overflow or underflow for finite inputs); the existing `from_weights` reads odds without that product.

`cargo run --example kernel_table` compares [both shares and the signed margin](../../examples/kernel_table.rs) to independent references on ten station rows with absolute error below $5\times10^{-14}$.

## Statement

For a finite log odds $x$, [`split::shares`](../../src/split.rs) describes the positive real split with first-to-second ratio $e^x$ and total one. `margin(x)` describes its first share minus its second. `from_margin` and `from_weights` recover log odds **on their own valid domains**. Normalizing two weights deliberately discards their common magnitude; no split is an estimate of demand by itself.

The returned `[first, second]` array can go straight into `Weights::of(&shares)` for whole-unit allocation. `credit::Share::from_fraction(shares[0])` is a separate, explicit quantization for carried credit.

## Proof

Let $p+q=1$ and $p/q=e^x$. Eliminating $q$ gives $p=e^x/(1+e^x)$ and $q=1/(1+e^x)$. Replacing $x$ by $-x$ swaps the shares. For a finite calculation, form $z=\exp(-|x|)$ and the smaller share $s=z/(1+z)$, then return $s,1-s$ in the requested order. This never needs the potentially enormous $e^{|x|}$ or subtraction of two nearly equal large quantities to obtain a tiny tail.

Subtracting the real shares gives $m=(e^x-1)/(e^x+1)=\tanh(x/2)$. Thus $m\in(-1,1)$ and $x=2\operatorname{atanh}(m)$. `margin` uses this centered coordinate directly instead of subtracting two rounded shares; `from_margin` rejects a nonfinite log, including either saturated endpoint. For two positive finite weights $a,b$, $x=\ln(a/b)$. If $h=\max(a,b)\le2l$ with $l=\min(a,b)$, the binary64 subtraction $h-l$ is exact (Sterbenz's lemma) and the code uses `log1p((h-l)/l)` to avoid losing a near-unity ratio. Otherwise it uses `ln(h/l)` if the quotient is finite, or `ln(h)−ln(l)` if not. Restoring the sign gives the requested order. Scaling both **real** weights by a common positive factor leaves their log odds unchanged.

## What it does not say

The represented shares can include zero or one: a positive tail can underflow; a large share can round to one while its independently computed tail stays positive. Recover from the supplied **pair**, not from `1−larger`. Exactly equal rounded shares can still conceal a nonzero log odds. The smallest subnormal log can round to zero on halving; a large margin can saturate to ±1. A real bijection does not promise a round trip through these values. `from_weights` refuses zero, negative or nonfinite input. [`Weights::of`, `cuts`, `ends`](../../src/split.rs) address the different question of many ordered weights and quantization; no exact inverse for that projection is implied. The [handbook](../research/handbook/scales.md#move-divide-or-observe) separates splitting a whole from scaling it.

## Pinned by

[`ordered_split_and_recovery` and `margin_is_the_centred_coordinate_of_a_split`](../../src/tests.rs): halves of integer log steps from −300 through 300 for the pair; nine named ratios for margin recovery to $10^{-15}$ in log odds; a $10^{-20}$ log whose rounded shares tie but whose margin is $5\times10^{-21}$; extreme weight ratios and invalid endpoints. Those tolerances are fixture-specific. The proof concerns the real coordinate changes; the tests check how the representation departs from them.