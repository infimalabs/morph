# When is a second office sensor worth buying?

**With light first, keep the fixed threshold.** On 9,752 forward minutes
it made 67 mistakes. Buying CO₂ on 1,248 rows still left 250 mistakes.
With CO₂ mandatory first, buying light selectively saved 754 reads at the
same 56 mistakes as always buying on the earlier recording, but bought
light every time going forward.

## Buy a reading for this minute

Fit once on `datatraining.txt` (8,143 rows, February 4–10, 2015).
Score `datatest.txt` (February 2–4, 2,665 rows) as a backcast, not pooled
with `datatest2.txt` (February 11–18). Pay one per read and $L$ per mistake.
These are modeled prices, not measured latencies.

| First sensor | Adaptive bill, $L=10 / 100$ | Cheapest plain bill at the same prices |
|---|---:|---:|
| Earlier, light | 3,660 / 8,700 | 3,235 / 8,365 (threshold or light bins) |
| Earlier, CO₂ | 5,136 / 10,176 | 5,890 / 10,930 (always buy) |
| Forward, light | 13,500 / 36,000 | 10,422 / 16,452 (threshold) |
| Forward, CO₂ | 22,004 / 44,504 | 20,174 / 26,204 (threshold pays for both) |

The threshold calls ≥365.75 lux occupied, minimizing training mistakes
with ties to the higher cut. Also compare never, always and periodic
purchases at the training fraction from zero credit. The adaptive rule
bins each sensor at nearest-rank training octiles (ties go down). Guess
the first bin’s majority or, after purchase, the joint majority. Missing
support backs off from joint to first to global; ties are vacant.
Only the scorer sees test labels. Enumerating all $2^8$ binary reply
tables matched every [purchase and guess](../atlas/sense.md#sensevalue--what-a-reading-is-worth).

The bill hides delay. Of 48 forward label changes, the threshold missed
15 whole runs and either adaptive order missed 14. In detected runs,
maximum delay from the change was 1 versus 44 samples. Missed runs
are not zero delay. One run already moves this score by over two
percentage points; adjacent minutes in one room are not independent.

## Which wrong label reverses a purchase?

In a first bin of $n$ training rows write $d_j=o_j-v_j$ for occupied
minus vacant counts by reply. Stopping makes $\min(\sum o_j,\sum v_j)$
mistakes; buying makes $\sum\min(o_j,v_j)$. Cancel matched pairs within
each reply. The saving in mistakes is
$m=\min(\sum\max(d_j,0),\sum\max(-d_j,0))$. Buy iff $Lm>n$.

At $L=3$, two vacant rows in one reply and two occupied in another
save 6 against a fee of 4. Relabel one occupied row vacant: its reply
ties, the saving vanishes and the buyer stops. Each flip changes one
$d_j$ by two, hence $m$ by at most two. With at most $k\le n$ flips
and exposures fixed, $L(m-2k)>n$ certifies buying and $L(m+2k)\le n$
certifies stopping. Otherwise **unresolved**, not reversed. At $L=100$
and 1% rounded up, this bound cannot certify any stop, including the
8,504 forward light-first stops. It certifies every light-first purchase
even at 5%; that did not make the policy win.

To reprice a frozen first bin, merge supported $(v_j,o_j)$ with the
same occupied fraction, adding **original counts**.
Every terminal loss scales with counts, so the minimizing guesses
and the purchase survive. No two distinct
occupied fractions can always merge: charge total occupied across the
pair for false occupied and total vacant for false vacant. The resulting
threshold lies strictly between them; forcing one guess costs more.
Of 64 cells, 28 had support, giving 14 light-first groups and 18 in
reverse. Both partitions with shared cuts used 816 bytes versus 1,144
for one transposable dense table on the 64-bit replay, excluding allocator
and construction costs. New calibration can split groups.

## Buy a label for later minutes

At $L=10$, commit a light-based guess and purchase before seeing the
label. One paid label per 16 rows (including the short last block)
costs one and updates only **future** guesses. Start each bin at rounded
$4(o-v)/(o+v)$, using global counts if empty. Add two for occupied,
subtract two for vacant, clip to $[-4,4]$; positive predicts occupied.
Periodic buys at block end. Target low confidence (magnitude ≤2) or
the last paid guess in that bin being wrong, buying at first eligibility or
block end; both probe at the start of every fourth block.

Both targeted rules paid 11,972 (610 labels, 161 errors), **14.87%**
above the threshold despite missing only 12 whole runs. Neither met
the 5% target (paired half-width 7.08 points). Reset and keep
the light sequence but invert threshold labels from halfway: paid-error
audits cost 11,992 versus periodic 12,652 and threshold 58,512. The
5.22% saving over periodic is smaller than the descriptive two-standard-error
half-width (5.65 points, paired 360-row blocks). With only four inverted
rows per 64 after halfway, paid-error audits lost to threshold by 11.69%.
These inversions are imposed, not observed.

## Replay

The generated test checks up to two flips against the 256 tables,
including ties, unsupported replies and empty bins. The recorded
comparisons require an existing verified cache at `$root`: Luis Candanedo,
[Occupancy Detection](https://doi.org/10.24432/C5X01N), UCI Machine
Learning Repository, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The [reader](../../examples/occupancy.rs) checks digests, row counts and
time order. These commands do not fetch.

```sh
cargo test --locked --offline --example occupancy flip_certificate_never_contradicts_literal_tables
input=$(cargo run --locked --offline --example corpus -- path "$root" occupancy)
cargo run --locked --offline --example occupancy -- "$input"
cargo run --locked --offline --example occupancy -- "$input" --audit
```
