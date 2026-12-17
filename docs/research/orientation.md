# Which side survives rounding?

**Keep the fast floating test and ask for an exact sign when it cannot
decide.** Rounding the sites onto a grid first changes the question.
Even a correct sign on the original sites cannot supply the denominator
needed to locate a corner.

Accumulate positive and negative contributions separately as $P,N$.
Their [margin](identities/numbers.md#compose-odds-or-swap-the-two-shares) is $(P-N)/(P+N)$ for nonzero
total. One empty side gives an endpoint; two give zero difference but
no split. Compare before rounding away the difference: on a settled test
`ln(P) - ln(N)` returned zero while [`split::from_weights`](../../src/split.rs)
resolved log odds of $3.553\times10^{-15}$. No transformation recovers
the order of two already identical stored weights.

## Four sites: which side of a circle?

Subtract one site from the other three to get $u,v,w$. Expanding the
determinant of rows $(x,y,x^2+y^2)$ along the last column gives

$$D=|u|^2(v\times w)+|v|^2(w\times u)+|w|^2(u\times v).$$

Each cross product contributes two signed products. Their six weighted
magnitudes sum to $P+N$ and the signed sum is $P-N$. The
[hull](../../src/experimental/fill/hull.rs) keeps the signed normal and
an absolute bound; on flat inputs without tails its dot products compute
these same expressions in a different rounding order. With tails, the
sum of absolute parts can exceed the absolute rise.

For binary64 round-to-nearest let $r=2^{-53}$. Without overflow or
underflow, a sum of $n$ nonnegative terms has relative error at most
$(1+r)^{n-1}-1$: each contribution passes through at most $n-1$ roundings.
In the [two-sum replay](../../src/experimental/fill/hull/split.rs) each
squared length costs four such factors (two rounded differences in
each square, product, addition), each coordinate product three, their
product one more and accumulation at most five. Thus each side’s error
is bounded by $(1+r)^{13}-1$. The test allows $16r$ times the computed
total, including slack for the last addition and subtraction, plus
`FAINT` for tiny products. Inside the band, ask again; do not report zero.

On 100,000 golden disk sites both fast tests settled all 599,988 cases.
Add a twin one float step away along the first axis at every tenth site:
of 659,988 cases, the separate sums settled 641,266, the face 641,261,
and both 641,115. Every settled sign matched the exact referee. Twice
the width settled all 18,722 remaining pair tests.

**Exact on which sites?** For integer coordinate differences at most
$2^b$ in magnitude, squared length and the sum of the two absolute cross
terms are each at most $2^{2b+1}$. Three products total less than
$2^{4b+4}$, so each side fits 128 bits for $b=31$ or 256 for $b=63$.
Equal sums mean zero determinant, not a unique circle for collinear
or coincident sites. Across the disk diameter, $2^{31}$ steps changed
92,910 signs with twins; even $2^{63}$ changed 100. Integer comparisons
agreed on the placed sites. This test does not cover unbounded charts.

## Three sites: which way do they turn?

For $p,q,s$, expand $(q-p)\times(s-p)$ as
$q\times s+s\times p+p\times q$. The [turn replay](../../src/experimental/fill/tests/referee/turn.rs)
checks the six products against an [independent integer referee](../../src/experimental/fill/tests/referee.rs)
that subtracts first.

- **Grid:** at $2^{62}$ steps per unit and coordinate magnitudes ≤1.5,
  six products total at most $6(1.5)^2 2^{124}<2^{128}$. Yet placement
  changes 60 of 659,562 turns with twins and 8,450,340 of 37,241,010
  crowded turns. Only 202,254 of 1,196,892 scattered turns fit.
- **Original floats:** each exact product is a binary integer of at most
  106 bits times a power of two. Compare in 120-bit windows from the top.
  Each omitted remainder is smaller than one low unit of the window.
  If the opposite remainders cannot cancel the lead, return its sign;
  otherwise carry the small difference into the next window. Exhaustion
  with no difference means zero. All signs matched, including 330,330
  zeros found past the first window.
- **Rounded first try:** six products take one rounding each and at most
  five additions per side. The replay allows eight roundings of the
  total plus eight least steps. Subtracting first avoids dependence on
  distance from the origin. With twins the bare sums handed on 60,000
  cases versus 20,000 for the corner reader. Its scaled denominator
  threshold $16\cdot2^{-40}$ refused 6,979,005 crowded turns; a sign-only
  bound refused 4,057,517. No settled sign was wrong in these trials.

**Price only uncertain hull turns.** After layout scaling, take at most
256 from each of the crowded and scattered sources per window group
where the flat face bound could not decide. Compare the former scaled
filter, expansion and integer cascade with bounding the sign of exact
differences then using integer windows if needed. Group by windows
needed without the filter. Both paths matched the referee.

| Windows | Turns | Former → current instructions per turn |
|---|---:|---:|
| One | 512 | 5,433 → 411 |
| Two | 512 | 7,372 → 833 |
| Three or more | 280 | 8,000 → 1,078 |

Apple arm64 release, 128 passes less an empty pass. This prices neither
a whole hull nor a division and does not estimate fallback frequency.
The flat corner, two-part addresses and circle test keep their own checks.

```sh
cargo test --locked --offline --release --features experimental --lib -- --ignored --nocapture side_tests_read_as_splits turns_read_as_two_piles price_uncertain_orientations
```
