# Can whole spin readings resolve a half at an edge?

**Average several interior prefixes of the same word.** In the open
chain below, a single cut stays noisy even far from the ends. Averaging
nearby cuts concentrates around half a spin unit. A fair lottery that
puts one whole unit at either end has the same mean but does not
concentrate. A stronger classical rival matches **every** integer word:
only a different measurement separates it from this prepared state.

## Which chain was prepared?

Start with [two ports at each site](after-discard.md#can-we-recover-the-split-order-without-seeing-the-tree).
This is a change of preparation, not the effect of cutting that ring:
place a normalized spin-½ singlet $(|\uparrow\downarrow\rangle-|\downarrow\uparrow\rangle)/\sqrt2$
on each interior link from right to left, and prepare the two remaining
end ports in $|\uparrow\rangle$. Project each site's two spins onto the
triplet and keep the run only when all projections succeed. This is an
open [Affleck–Kennedy–Lieb–Tasaki (AKLT) valence-bond construction](https://doi.org/10.1007/BF01218021)
with a specified boundary state. The aligned virtual halves and the
singlets are supplied; neither a cut nor the integer readings prepares
or implies those inputs.

Read all sites along the same calibrated $z$ axis in units of $\hbar$.
The triplet basis is $+1=\uparrow\uparrow$, $-1=\downarrow\downarrow$,
and $0=(\uparrow\downarrow+\downarrow\uparrow)/\sqrt2$. Let $s_i$ be
the sign of the left-port spin at site $i+1$ for $1\le i<N$, opposite
to the spin at the right port of site $i$. Set $s_0=+1$ and $s_N=-1$
from the two up ends. Site $i$ reads $z_i=(s_{i-1}-s_i)/2$.
Starting at $s_0$, the complete word fixes the virtual spin choices
uniquely whenever it is allowed. Nonzero symbols alternate, beginning
and ending with $+1$, and the total telescopes to $+1$ in every run.

With $f$ flips of the sign, the $N-1$ singlets supply a squared factor
$2^{-(N-1)}$; the $N-f$ zero symbols supply $2^{-(N-f)}$ from the triplet
overlaps. These are the unnormalized word probabilities. There is one
path for each choice of flip locations, and $f$ is odd. Summing gives
$$
p_{\rm acc}=(3/4)^N(1-r^N),\qquad r=-1/3.
$$
After normalization, this is exactly a classical sign chain with
independent flip probability $2/3$, started at $+$ and conditioned to
end at $-$: the path probabilities before conditioning are $2^f/3^N$.
The classical model matches the full word, not just its moments.

An independent attempt costs $N-1$ prepared singlets, two polarized
end spins and at most $N$ on-site projections. If all projections are
attempted, getting one heralded chain costs $1/p_{\rm acc}$ attempts
and $N/p_{\rm acc}$ projections in expectation. Failed preparations
count in this budget. The conditional word law is not the yield.

## Is one cut enough?

Write $C_j=\sum_{i\le j}z_i=(1-s_j)/2$. Compare $C_K$ with
$A_K=K^{-1}\sum_{j=K}^{2K-1}C_j$ on the **same** word of length $N=3K$,
for $K\ge1$. The latter needs readings through site $2K-1$, rather than
through $K$ or $K$ independent preparations. The individual sums are
still integers; the average is a new statistic, not a new eigenvalue.

Before conditioning, the product of $d$ consecutive sign changes has
mean $r^d$. Conditioning uses the indicator $(1-s_N)/2$. Thus, for
$0\le i\le j\le N$,
$$
\mathbb E s_j=\frac{r^j-r^{N-j}}{1-r^N},\qquad
\mathbb E(s_i s_j)=\frac{r^{j-i}-r^{N-(j-i)}}{1-r^N}.
$$
The mean of $C_K$ tends to $1/2$ and its variance to $1/4$.
The average has mean $1/2-(r^K-r^{2K})/[2K(1-r^{3K})]$. In its
window the covariance of two signs distance $d$ apart is $r^d$ up
to $O(3^{-2K})$, uniformly. Including all pairs gives
$$
\operatorname{Var}(A_K)=\frac{K+2\sum_{d=1}^{K-1}(K-d)r^d}{4K^2}
+O(3^{-2K})=\frac{1}{8K}+O(K^{-2}).
$$
The negative correlations matter: treating those prefixes as
independent would give a leading $1/(4K)$ instead. The mean tends to
$1/2$, the variance to zero, and the standard deviation scales as
$1/\sqrt{8K}$. The right edge has the complementary reading $1-C_j$
at each cut. This is operational evidence for a half from each end
under the aligned boundary preparation, not a half-integer outcome
of any single hard cut. In the fair whole-unit lottery all interior
prefixes on a word are the same fair bit, so the two estimators both
have mean $1/2$ and variance $1/4$ for every $K$.

## Which extra measurement rules out a diagonal explanation?

**Ask whether a fixed adjacent pair has total spin 2**, on fresh
heralded chains with a trusted joint meter. Its projector lies in
the completely symmetric subspace of the four virtual spin-½s.
That subspace is orthogonal to the interior singlet. The two site
projections act as the identity on the spin-2 subspace and commute
with its projector, so the spin-2 probability is zero in the coherent
chain even after all sites accept.

A mixture diagonal in the integer word basis has probability at least
$1/6$, even if it need not match the observed words. In the two-site
basis $(+1,0,-1)$ the spin-2 projector has diagonal rows
$(1,1/2,1/6)$, $(1/2,2/3,1/2)$ and $(1/6,1/2,1)$. These are squared
coefficients of the normalized symmetric vectors: for total $z=0$,
for example, the weights before squaring are $(1,2,1)/\sqrt6$ on
$(+1,-1),(0,0),(-1,+1)$. Erasing the coherent state's off-diagonal
entries gives one such mixture and leaves **all** integer-word
probabilities unchanged. No statistic of those words can reject it.

The new setting needs access to two neighbors on the same fresh
chain, not a calculation on two saved $z$ reports. With an ideal
meter and independent heralded preparations, zero spin-2 events in
$M$ trials occurs with probability at most $(5/6)^M$ under any such
diagonal source. At bounded bias, use an upper confidence bound
including the bias, and reject only when it is below $1/6$; count any
missing joint result as a possible spin-2 event in that upper bound.
Heralding precedes and is independent of the measurement choice;
$M$ accepted trials cost $M/p_{\rm acc}$ attempts in expectation.
This rejects a class relative to a trusted basis and joint meter.
It is not a [Bell test](switching-notch.md#does-a-threshold-improve-the-source-or-just-select-different-trials).

## What has been measured?

[Del Castillo and Fernández-Rossier](https://arxiv.org/abs/2311.15720)
propose mapping the edge's stray field with ESR-STM and inverting the
Biot–Savart map to estimate its moment and localization length. That is
a magnetometry proposal, not a record of these integer prefixes.
[Vaxevani et al.](https://www.nature.com/articles/s41586-026-11117-y)
measure tunnelling spectra of coupled spin-1 triangulene chains on a
proximitized surface; the interpretation uses odd-chain $S=1$ and
even-chain $S=0$ ground states and their different coupling to the
superconductor. Those are not the two fixed up ports, local triplet
heralds or joint spin-2 measurement specified here.

Run `cargo test --locked --offline --test research_witnesses spin_edge`.
The [replay](../../../tests/research_witnesses/spin_edge.rs) contracts
literal singlets and triplet overlaps, compares the complete integer
word law with weighted sign paths, and tests both a diagonal tie and
the extra spin setting. It checks a finite model, not a device.
