# How can a receiver check its relay tape?

The [eight-reading relay](lattice.md#a-relay-using-the-shared-four-coordinates)
assigns every integer tape a sender. The tape alone cannot distinguish a
recording error from a different message. The checks below keep the same
left-then-right rounds and start the middle and right at zero.

## What does a ninth reading buy?

Take right coordinate 0 after rounds 1–8, giving $y=(y_1,\ldots,y_8)$. Each
row below predicts the indicated reading as its dot product with $y$. Tape
positions start at one; receiver coordinates start at zero.

| Round | Coordinate | Weights on the eight readings | Single errors in the first eight that escape |
|---:|---:|---|---|
| 9 | 0 | $(-3,3,0,1,-1,1,0,2)$ | 3 and 7 |
| 10 | 0 | $(0,3,3,2,-1,1,1,4)$ | 1; catches both misses from round 9 |
| 9 | 2 | $(-5,11,2,7,-7,9,-1,9)$ | None |

At round 9, sample coordinate **2** and subtract its prediction. A wrong earlier reading changes this residual by a nonzero weight times the error; a wrong ninth reading changes it by the error itself. This detects any one nonzero integer substitution under a quiet start. It also repairs a known erasure: fill in zero and solve for the one missing value. It cannot locate an unknown error: adding one to reading 7 or 9 gives the same residual. Nor does passing certify initialization: of four unit impulses in the initial middle, the second passes and the other three fail.

## When do three checks correct one substitution?

Append right coordinates 2 and 0 after round 9, then 0 after round 10,
without changing the registers. Let $P$ contain the rows above in that
order. Subtract $Py$ from the three recorded checks. If only position $i$
changed, by $e$, the result is $e$ times column $i$ of $H=[-P\mid I_3]$.
This includes errors in the checks themselves.

In [Hamming’s seven-bit example, §3, Table II](https://doi.org/10.1002/j.1538-7305.1950.tb00463.x), a flip at position 6 fails checks 2 and 4. Their sum locates it, and flipping it back repairs it. Here the size and sign are unknown. For **any integer check matrix** the residual identifies every single substitution and distinguishes it from no error exactly when all columns are nonzero and no two lie on the same rational line. A zero column hides an error. For proportional columns, clearing denominators gives nonzero integers $a,b$ with $aH_i=bH_j$, hence two explanations. Otherwise the direction selects one position. Divide by a nonzero component there, require an integer quotient, and verify the entire vector before subtracting the change and decoding the first eight readings.

**Wrapping changes the answer.** These checks recover a single error modulo $m>1$ exactly when $\gcd(m,30)=1$. They do not recover its integer lift. In particular, increasing the width of a binary word never suffices.

For each of the 55 pairs of columns take the greatest common divisor of the three two-row minors. The values are $1,2,3,5,10,16$, all nonzero. If $m$ is coprime to 30, any equation $aH_i=bH_j$ modulo $m$ forces both coefficients to vanish: eliminating either one shows every minor kills the other, and their gcd is invertible. Conversely, modulo 2 columns 5 and 6 coincide. Column 1 is $(5,3,0)$, proportional to check 9 modulo 3 and to check 10 modulo 5. For any such prime $p$ dividing $m$, multiply the collision by $m/p$ to get distinct errors with the same residual modulo $m$.

Stop after one extra reading for detection alone. Even all three cannot certify the promise: changes of 5 and 3 at positions 9 and 10 imitate a unit change at position 1. On an all-zero run, writing 1 to right coordinate 6 after round 9 produces $-2$ at the last reading, indistinguishable from changing that recording. Keep the register state separate from the recording. Run `cargo test --locked --offline --features experimental --lib shared_middle::tests` for the exact directions, signed repairs and failures.

Stacking these measurement rows is [finite-horizon observability](https://see.stanford.edu/materials/lsoeldsee263/19-observ.pdf) restricted to the known sender subspace; integral inverses impose the additional unit-determinant condition. See also [Sontag on observability over rings](https://sontaglab.org/FTPDIR/sontag_minimal_split_realizations_systems_over_rings_information_control1978.pdf). The lattice itself occurs, up to sign convention, as the Picard lattice of a K3 surface in [Artebani and Dolgachev, proof of Theorem 7.10, p. 264](https://ems.press/content/serial-article-files/44190). These precedents concern the method and lattice, not this choice of rounds and taps.

## Can two more readings correct one recorded integer?

**Yes, but not with two of the three checks above.** Keep the eight readings
of right coordinate 0 and the same zero middle and right start. Of all
$\binom{16}{2}=120$ pairs of right coordinates after rounds 9 and 10, exactly
two have ten distinct, nonzero residual directions. Take coordinate **2 or
3 at round 9**, then coordinate **2 at round 10**. Their prediction rows are:

| Round | Right coordinate | Weights on the first eight readings |
|---:|---:|---|
| 9 | 2 | $(-5,11,2,7,-7,9,-1,9)$ |
| 9 | 3 | $(-4,9,2,6,-5,7,-1,8)$ |
| 10 | 2 | $(1,22,11,11,-2,2,9,17)$ |

Both save one recording but not a round. Coefficients range from $-7$ to $22$.
If the first eight readings have magnitude at most $B$, the round-9 check can
reach $51B$ at coordinate 2 and $42B$ at coordinate 3; both reach $75B$ at
round 10. No round-9 pair suffices. In the original three checks, the two
round-9 rows confuse position 3 with a check, and either row paired with
coordinate 0 at round 10 confuses position 1 with a check. Of the 118 rejected
pairs, 26 miss an error entirely and 92 have proportional nonzero columns.
The replay prints a collision using legal integer tapes for every rejection.

**With clean access, do not wait for another round.** An independent reader
can append $\sum_i y_i$ and $\sum_i i y_i$, indexing the prefix from 1. The
directions $(-1,-i)$ and the two check axes are distinct. These are two running
sums, with one index-weighted addition per reading in addition to the plain
sum, and magnitudes bounded by $8B$ and $36B$. Both checks can be ready at
round 8, if the reader sees the prefix before damage and can deliver the checks
by the deadline. Recomputing both from a damaged prefix always gives zero
residual and cannot repair it. Use the physical checks when clean access is
unavailable and round 10 is allowed. Both choices need sufficiently wide
integer arithmetic and the single-substitution promise; neither authenticates
the record.

Replay: `cargo test --locked --offline --features experimental --lib shared_middle::tests::two_extra_checks -- --nocapture`.

