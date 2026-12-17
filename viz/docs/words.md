# Words without a law

[Stream replays](stream.md) · [Tones without a short law](tones.md) · [Rauzy tiles](../../docs/research/phase/rauzy-tiles.md)

**A fitted delay can fail on the next letter.** On 10,000 golden letters,
the shortest delay is 4,181. Ordered return words instead predict all
6,180 letters of their first extension. Restarting the same learner
partway through a clean recording can leave it silent.

Replay the [tests](../src/scene/stream/words.rs) with
`cargo test --locked --offline -p morph-viz --lib stream::words`.
Letter $k$ is 0 if dot $k+2$ lies in $[0,G)$ and 1 otherwise, with $G$
the position of dot 1 under `turn::golden` or the first coordinate of
`turn::plastic`. The learner receives only the letters.

## Why no law can hold

**Ideal rotation.** A deterministic rule on the last $k$ letters,
including a monic linear recurrence of order $k$, must eventually
repeat: a repeated window fixes the entire future. But for irrational
step $g$ the frequency of 1 is $1-g$, irrational. Indeed 0 records
a wrap, so the number of zeros in $n$ steps is $\lfloor(n+1)g\rfloor$.
This is the Sturmian coding (Lothaire, *Algebraic Combinatorics on
Words*, ch. 2).

**Machine turn.** The odd increment permutes the $2^{64}$ positions,
so that delay always works. On golden, delay 4,181 holds through
letter 10,944 and fails on the next. The first 10,000 letters contain
every full rotation of the repeated block. Sort those rotations: the
longest common prefix of neighbors is 4,179. Thus no rotations coincide
(a shorter delay would repeat one), no 4,180-letter window branches,
and one 4,179-letter window has both successors. Its suffixes rule out
every shorter context.

**Stream.** The 1,113 disagreements with the letter eight places back
are not a count of broken forecasts. In `adjacent_shift_mismatches_need_not_break_two_forecasts`
the first of two adjacent disagreements breaks a standing delay-eight
forecast. Stream restarts, leaving no prediction to break at the second.

## Forecasting from return words

Cut at every occurrence of a prefix. Name each distinct piece between
successive starts in first-appearance order; omit the unfinished tail.
Try the original letters first, then these sequences of names $y$ for
successively longer prefixes, skipping unchanged cuts. Call the decoding
map $\theta$. Cut $y$ the same way. Accept the first growing return map
$\sigma$ whose names agree with the start of $y$ throughout (at least
64 complete returns). Forecast only if $\theta(\sigma(y))$ extends
the observed letters. This finite match is not a theorem about the tail.

**Cited.** Durand, [*A characterization of substitutive sequences using return words*](https://arxiv.org/abs/0807.3322), Discrete Mathematics 179 (1998): a uniformly recurrent sequence is primitive substitutive exactly when it has finitely many derived sequences.

**Golden.** Cutting at `0` gives `01` and `0`, named 0 and 1. Their
names spell the start again, in order. Substituting into 10,000 letters
adds one letter per zero, hence 6,180; all agree with the generated turn.

## Plastic's one-turn feed

**Plastic.** On 10,000 letters the reader finds no match. Among the
original and 18 eligible derived sequences, the longest shared prefix
of any two has just 11 names.

**Cited.** The Sturmian words fixed by a nontrivial substitution are characterized by Crisp, Moran, Pollington and Shiue, [*Substitution invariant cutting sequences*](https://doi.org/10.5802/jtnb.83), Journal de Théorie des Nombres de Bordeaux 5 (1993), and by Yasutomi, *On Sturmian sequences which are invariant under some substitutions* (1999). Their slopes are quadratic. $1/\rho$ is cubic.

Thus no nontrivial substitution fixes the ideal two-letter plastic
word: its slope $1-1/\rho$ is also cubic. The finite search alone cannot
show this.

## Would a three-letter plastic feed suffice?

**Yes for three symbolic starts.** [The plastic pair turn](../../docs/research/phase/salem/exchange.md#a-cut-the-plastic-pair-turn-does-copy) has first-return words $s:1\mapsto2,\ 2\mapsto3,\ 3\mapsto12$ off tile ties. No one-sided word is fixed by $s$: its first letter cycles. But $s^3$ sends the letters to `12`, `23`, `312`. Each image starts with its own letter and grows, giving one nested sequence of prefixes per start.

Give the learner 10,000 letters from each nested word, not the start
or map. Outer prefix lengths 3, 2, 2 respectively, then one inner
name, recover **all 10,000 held letters** for each start.

**Why six names suffice.** In first-appearance order all three cuts give the same return map $R$, with images `01234`, `0134245`, `01234245`, `01345`, `014`, `012345`. The coding $\theta_i$ back to letters depends on start $i$.

**A shorter step, proved from the return map alone.** There is exactly one nonerasing substitution $H$ on these names with $H^2=R$. Its images are `01`, `234`, `0134`, `24`, `5`, `014`. Concatenating twice checks existence. A cut at a common nonempty prefix cannot give $H$ directly: all its return words would start with the same name.

1. The first-name map of $H$ squares to constant 0, so it fixes 0. Thus $H(0)$ starts with 0 and is a prefix of `01234`. Its length $m$ is not one and $m+(m-1)\le5$. If it is three, $H(1)=3$ and $H(2)=4$, forcing $H(3)=R(1)$ of length seven, too long for $R(3)$.
2. Thus $H(0)=$ `01` and $H(1)=$ `234`. Now $H(4)$ is a suffix of $R(1)=$ `0134245` and has length at most three since $H^2(4)=$ `014`. The suffix `45` would expand starting with `45`, and `245` would expand to at least five names. So $H(4)=5$ and $H(5)=$ `014`.
3. This leaves $H(2)H(3)=$ `013424`. Only $H(4)$ ends in 5, so $R(2)$ ending in 5 forces $H(2)$ to end in 4. The sole proper prefix ending in 4 is `0134`.

**Checked on each name.** A source step changes the coding: $s\theta_2=\theta_3$, $s\theta_3=\theta_1$, $s\theta_1=\theta_2H$. Hence $\theta_iH=s^3\theta_i$ and $\theta_iR=s^6\theta_i$. Growing from name 0 and decoding gives the correct infinite word: $H(0)$ prolongs 0, and $\theta_i(0)$ begins with $i$. Even one application of $H$ to the names learned from each prefix reconstructs the seen letters and predicts all 10,000 held letters.

This tests the reader, **not** a second sensor. No position was classified against the [Rauzy pieces](../../docs/research/phase/rauzy-tiles.md), and the three symbolic choices do not assign a unique itinerary to a shared boundary point.

## Was it the later flips or the restart?

Try 64 letters, then double until a fit. Keep growing that model
without further input. On golden with flips at zero-based positions
2,500, 5,000 and 7,500, forecasts start at 128 and miss **only those
three**. Forget the model after the first miss and the reader never
issues again.

The start alone suffices. With 7,499 letters from zero, the clean
recording gives 7,371 correct forecasts. Starting at 2,501, even the
clean suffix gives none. Trying that whole suffix at once rather than
doubling, the 21 growing inner cuts agree for at most 13 names. A fit
can also mislead: at clean offset 89 forecasts start at 128 but fail at
local position 142.

**What if the reader knows the turn but not the start?** At offset 2,501 the first 128 clean letters force **42 more**. Offsets 205 and 2,501 agree for 170 letters, then give 1 and 0. The learner's silence and the first genuine ambiguity are different limits.

Let $Q=2^{64}$ and let $G$ be `turn::golden(1)`. Start `Credit` at $a$, the bitwise complement of `golden(j+1)` for offset $j$. Adding $Q-G$ carries exactly when the next dot lands at or above $G$. This step is one tick above the [rounded-down irrational share](../../docs/research/recursive/grant-words.md). The cumulative count $\lfloor(a+k(Q-G))/Q\rfloor$ jumps at `golden(k)`. The first 128 counts put $a$ in `[golden(82), golden(27))`. The next interior cut is at $k=171$.

**A fixed-size message from someone who knows the start.** Given the prefix and turn, how many bits do you need without further readings?

- **Same turn for 7,371 more letters: 6 bits.** Through letter 7,499 there are 60 interior cuts, distinct because $G$ is odd. Each changes a cumulative count, so the 61 intervals give 61 distinct continuations. Send the interval number.
- **Any next one-unit share chosen after the message: 58 bits.** Advancing 128 steps preserves differences among all 149,983,443,348,838,269 possible opening words modulo $Q$. A [single changed share](../../docs/proofs/credit/grant.md#proof) can separate any two. Send the word's offset in the interval.

**No message, but random access to the clean recording.** For the same turn, six adaptive letter readings suffice; fixing the positions in advance takes **60**.

The interval is shorter than both $G$ and $Q-G$, so consecutive ticks cannot both have interior cuts. The last tick has none. Crossing cut $k$ raises only count $k$ by one, swapping letters $k,k+1$ from `01` to `10`. These pairs are disjoint. Miss a pair and the two adjacent continuations look identical. Read each first letter and you know which cuts were crossed. Or query the median remaining cut each time: six binary answers distinguish 61 intervals, five cannot. This recovers a recording; it neither forecasts live nor checks for corruption.
