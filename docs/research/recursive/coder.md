# A prediction picks the size; an integer rank picks the byte

**Every byte the source might emit needs a nonempty cell.** Positive weight is not enough. A sufficient condition is that the current range width times the gap between each pair of *represented cumulative cuts* is strictly greater than one. Under that condition, encoder and decoder can agree on every byte without transmitting a floating-point number.

```sh replay
(
  dir=$(mktemp -d) || exit
  trap 'rm -rf "$dir"' EXIT
  cargo run --offline --locked --release --example coder > "$dir/report" &&
  awk '/^weights |^one of each byte:/; $3 == "raw" {print $1, $2, "raw bytes"} $1 == "model" {print "model frame-bytes code-bits"} $NF == "exact" {print $1, $2, $3}' "$dir/report"
)
```

```sh
# A self-contained packet, written and read by different processes:
(
  dir=$(mktemp -d) || exit
  trap 'rm -rf "$dir"' EXIT
  cargo run --quiet --offline --locked --release --example coder -- pack mix:70 examples/support/snapshot/field-records.txt > "$dir/frame" &&
  cargo run --quiet --offline --locked --release --example coder -- unpack "$dir/frame" > "$dir/decoded" &&
  cat examples/support/snapshot/field-records.txt/*.txt > "$dir/input" &&
  cmp "$dir/input" "$dir/decoded"
)
```

The first command requires `gzip` on PATH for the reference size; pack and unpack need no external programs. Pass a filename to compare the four models on your own data. This is classical [integer arithmetic coding (Witten, Neal and Cleary, 1987)](https://doi.org/10.1145/214762.214771), not a new compression algorithm. The [example](../../../examples/coder.rs) uses Morph to issue the intervals; no new kernel operation is needed.

## A packet two processes can read

Five header bytes: model ID then uncompressed length as little-endian `u32`. The arithmetic payload runs most-significant bit first; the unused low bits of its last byte are zero. The symbol count, initialization and model are part of the format. There is no histogram or float on the wire. This is not an integrity check: a wrong bit can decode to another valid message. Output is for a single frame, not concatenated frames. An empty source still has termination bits. For `A` under `even`, the five header bytes are `00 01 00 00 00`. Its equal-width cell emits `01000001`; termination `01` and six pad zeros give payload hex `41 40`.

| Model | ID | Prediction before reading the next byte |
|---|---:|---|
| `even` | 0 | All 256 weights one. |
| `global` | 1 | One count per byte, initialized to one. |
| `previous` | 2 | One such histogram per preceding byte. The first uses predecessor zero. |
| `mix:p` | $3+p$ | Integer percentage $p=0,\ldots,100$ of the conditional distribution; the rest is global. Default comparison uses 70%. |
| `adaptive` | 104 | Select even, global or previous before the next byte, from past predictive costs. |

After each byte increment its count in each participating histogram. Whenever a total reaches 4,096 replace every count $n$ by $\lceil n/2\rceil$. If the global and conditional counts are $g_i,c_i$ with totals $G,C$, give the mixed model weight $(100-p)g_i C + p c_i G$. Normalizing once gives the desired convex combination; averaging raw counts would be a different model. The mass sum is at most $100\cdot4096^2<2^{31}$. These integers and all prefix sums are exact binary64 inputs.

The live interval is half-open $[l,h)$, initially $[0,2^{32})$. **The whole being partitioned is its current width $R=h-l$**, not a frequency table subsequently rounded into a second range. `Weights::ends(R)` and `Partition::range` select the byte cell $[a,b)$, and the new interval is $[l+a,l+b)$. The decoder uses `Partition::locate` on the tag relative to $l$. For speed the encoder coalesces the 256 weights into before/byte/after. The decoder locates one of 16 groups, then a byte within that group using the original absolute prefixes and the **same** $R$. This agrees with the full table because every grouping here sums integers exactly. It would not be valid for arbitrary reassociated floating-point sums or for a second rounding inside the group.

## What if the useful context changes?

Run `cargo run --locked --offline --release --example coder -- --adaptive-study`
to compare complete frames on a prose file, a repeated binary pattern,
uniform pseudorandom bytes, and a repeat–noise–repeat switch. An optional
path replaces the prose input. Pack with `pack adaptive FILE` and decode
with the same `unpack FRAME` command. The existing five-byte header
selects the rule; no choices or scores are transmitted.

Before each byte use the least accumulated predictive cost of even,
global and previous, in that tie order. After the byte is decoded and
**before** changing the counts, compute its cost under each candidate.
For count \(N\) and total \(T\), set \(r=\lfloor256T/N\rfloor\) and
\(k=\lfloor\log_2 r\rfloor-8\). Its integer cost is
\(c=256k+\lfloor r/2^k\rfloor-256\). Update each score by
\(s\gets s-\lceil s/32\rceil+c\). The ratio, bit-length, shifts and
rounding are integer operations; the score approximates discounted
surprisal, not exact code length. Cold scores are zero, so cold starts
use even weights. The decoder scores its own decoded byte, never the
source or an unseen suffix. All three candidates preserve the same
strict cell margin.

Print full frame size, predictor storage and selected counts for the
three choices. The adaptive model makes two additional integer ratio
divisions, three score updates and a lowest-score choice per byte; it
keeps the same bounded global and conditional counts as the fixed mix.
No advantage is assumed for these extra decisions. The golden control
is a Fibonacci stream reduced modulo 256 by the operator
`(a,b) → (a+b,a)`; its characteristic law is \(x^2-x-1\).
The byte model sees only the first coordinate, not the lag pair. Neither
the selector's discount nor its mix is defined by a golden or plastic root.

| Input | Adaptive frame bytes | Smallest fixed frame |
|---|---:|---:|
| Online exchange prose | 9,529 | 9,632 (`mix:70`) |
| Repeating bytes | 1,404 | 1,404 (`previous`) |
| Pseudorandom bytes | 8,223 | 8,198 (`even`) |
| Repeat–noise–repeat | 10,100 | 10,206 (`previous`) |
| Golden modulo 256 | 5,162 | 5,164 (`previous`) |

On the switch the selector used even, global and previous on 7,026,
814 and 16,736 bytes respectively, with 272 rule changes. On these
fixtures keep the fixed rule when its frame is as small or smaller; on
the pseudorandom case, even is also much smaller in predictor memory.
The two-byte gain on the golden control does not identify its recurrence.

### What does a cold decoder need at the switch?

Give the reader the packet boundaries, not the encoder's state. Split
the generated switch above at 8,192 and 16,384 bytes. With one frame,
`unpack` must replay that many earlier symbols to reach the requested
byte. With three, start with the requested packet and replay none.
Each cold conditional model has to learn the repeated pattern again.
For `adaptive`, the three frames cost $1{,}404+8{,}223+1{,}404=11{,}031$
bytes against 10,100 together. For `even` the extra 12 bytes are just
two headers and two padded terminations. Packet lengths or a seek
index would cost extra if the host did not already separate the files.

This [reverse-order check](../../../examples/coder/study.rs) verifies
every decoded byte starting with the first, prints predictor storage,
and checks the `A` packet above. A different model at the receiver
is grounds to [refuse the exchange](#a-one-ulp-model-disagreement-can-change-the-message):
the frame itself cannot detect that disagreement. The second command
checks the two boundary owners without reading a corpus.

```sh
cargo test --locked --offline --example coder complete_packets_restart -- --nocapture
cargo run --locked --offline --release --example coder -- /dev/null
```

For a process comparison, use the same generated bytes and give
`gzip` its own complete members, including checksums. The replay below
reports packet bytes and elapsed milliseconds from launch through
each requested byte and through successful exit. This includes I/O
buffering, not just the time to decode a symbol. On macOS it also
reports the decoder's peak resident bytes, not just predictor memory.

```sh
python3 - <<'PY'
from json import loads
from pathlib import Path
from subprocess import Popen, PIPE, check_output
from sys import platform
from tempfile import TemporaryDirectory
from time import perf_counter

build = check_output([
    'cargo', 'build', '--locked', '--offline', '--release', '--example', 'coder',
    '--message-format=json-render-diagnostics',
], text=True)
coder, = (
    event['executable'] for event in map(loads, build.splitlines())
    if event['reason'] == 'compiler-artifact'
    and event['target']['name'] == 'coder'
    and 'example' in event['target']['kind']
    and event.get('executable')
)

def noise():
    state, mask = 0xdcb40cc1c30fa911, 2**64 - 1
    for _ in range(8192):
        state = (state + 0x9e3779b97f4a7c15) & mask
        z = ((state ^ (state >> 30)) * 0xbf58476d1ce4e5b9) & mask
        z = ((z ^ (z >> 27)) * 0x94d049bb133111eb) & mask
        yield (z ^ (z >> 31)) >> 56

repeat = bytes(range(16)) * 512
blocks = [repeat, bytes(noise()), repeat]
timer = ['/usr/bin/time', '-l'] if platform == 'darwin' else []
with TemporaryDirectory() as work:
    raw, frame = Path(work)/'raw', Path(work)/'frame.gz'
    for model in ('even', 'global', 'previous', 'mix:70', 'adaptive', 'gzip'):
        for data in [b''.join(blocks), *blocks]:
            raw.write_bytes(data)
            if model == 'gzip':
                frame.write_bytes(check_output(['gzip', '-n', '-6', '-c'], input=data))
                read = ['gzip', '-dc', frame]
            else:
                frame.write_bytes(check_output([coder, 'pack', model, raw]))
                read = [coder, 'unpack', frame]
            start = perf_counter()
            with Popen(timer + read, stdout=PIPE, stderr=PIPE) as p:
                times, out = [], bytearray()
                for i in range(0, len(data), 8192):
                    out.extend(p.stdout.read(i+1-len(out)))
                    times.append(round(1000*(perf_counter()-start), 3))
                    assert out[i] == data[i]
                out.extend(p.stdout.read())
                stats = p.stderr.read().decode().splitlines()
                assert p.wait() == 0 and out == data
            elapsed = round(1000*(perf_counter()-start), 3)
            rss = next((s.split()[0] for s in stats if 'maximum resident' in s), '-')
            print(model, len(data), frame.stat().st_size, times, elapsed, rss)
PY
```

Splitting reverses the choice between `adaptive` and `previous`.
Adaptive saves 106 bytes together but costs two more apart, with the
same predictor storage. `global` actually gets smaller on restart
(17,868 to 16,925): forgetting counts can pay for the extra headers.
Here `gzip -n -6` beat both layouts on size (8,368 together, 8,347
apart in the macOS replay). Use separate members for direct access
when boundaries are known. Don't promise faster recovery from a
smaller packet: process startup and buffering can outweigh replay.

## Where a cell disappears

[Whole ends](../../proofs/weights.md) round each represented cut times $R$ to nearest integer, ties to even. Each end moves by at most half a unit, so a represented gap strictly wider than one unit cannot close. At width exactly one it can close: weights `[3,2,3]` at $R=4$ put the middle byte between 1.5 and 2.5, which both round to 2. Increase the range by one and the same byte has a nonempty cell. Strict inequality is sufficient, not necessary:

```text run=1 from="weights ["
weights [3,2,3]: R=5 byte 0x01 gets [2,3); R=4 gets [2,2): byte 0x01 has zero issued width
```

In our models even the least likely byte has ideal probability at least $1/4096$, also after mixing. Division into binary64 shifts either exact cumulative fraction in $[0,1]$ by at most $2^{-53}$; the represented gap is at least $1/4096-2^{-52}$. Before every symbol $R>2^{30}$, as proved below. The strict margin therefore holds without adding a frequency floor in the kernel. There is **no** universal finite budget for unbounded weight ratios: even requesting more units cannot separate cuts that rounded to the identical binary64 number during normalization.

## What the extra bits pay for

Let $U=2^{32}$, $Q=U/4$. After choosing a nonempty cell, double the interval about offset $0$ if it is in the lower half, $U/2$ if in the upper half, or $Q$ if in the middle half. In the first two cases emit the known leading bit and the opposites of that bit owed by preceding middle-half steps; in the last case defer one bit. A middle-half step changes normalized tag $z$ to $2z-1/2$: if the next leading bit is 0 or 1, undoing that step inserts its opposite immediately after it. Hence the decoder can double its integer tag about the same offset and shift in the next bit. Stop when no half contains the interval. It then straddles the midpoint and extends past at least one middle-half boundary, so $Q<R\le U$.

For symbol $i$, let $R_{i-1}$ be the width before selection, $w_i$ the issued integer width and $s_i$ the number of doublings. The program checks the exact integers $R_i=2^{s_i}w_i$, $Q<R_i\le U$, and emitted plus deferred bits equal to cumulative doublings. Consequently, with $K=\sum_i s_i$ and $R_0=U$,

$$\prod_i\frac{w_i}{R_{i-1}}=\frac{R_n}{U}\,2^{-K},\qquad I=-\sum_i\log_2(w_i/R_{i-1})=K+\log_2(U/R_n).$$

Terminate with `01` if $l<Q$ or `10` otherwise, resolving deferred opposites after the first bit. With trailing zeros these name $Q$ or $2Q$, respectively, inside the final normalized interval. The decoder needs at most 30 implicit zero bits after the payload. The meaningful payload length is **exactly** $B=K+2$, also checked against the output bit counter. Thus $0<B-I=2+\log_2(R_n/U)\le2$. The five-byte header and at most seven pad bits give **at most 49 bits** of whole-packet overhead *above the issued-share sum*. This is an all-input proof for these models, not a claim about closeness to an unknown source entropy. The printed real-weight sum is $-\sum_i\log_2(w_i^{\rm model}/\sum_j w_j^{\rm model})$ before issuing cells. These two log sums and their signed difference are floating-point diagnostics, not the proof; rounding can favour the realized sequence.

## Compression on generated records and rasters

Frame bytes include the header and padding; code bits include termination but not padding. Each model reconstructs the same input. The recipe selects the integer sizes from exact round trips. The unfiltered report also gives the two floating log sums and, for files, a `gzip -n -6 -c` reference with its own format and checksum.

```text run=1 from="examples/support/snapshot/field-records.txt:"
examples/support/snapshot/field-records.txt: 143780 raw bytes
model frame-bytes code-bits
even 143786 1150242
global 88468 707697
previous 68645 549117
mix:70 71490 571879
```

The [three synthetic rasters](boundary-refinement.md) use every byte equally often. Interleaving columns makes the weave much harder than the ramp to approximate with square cells, yet the previous-byte model packs both to the same length.

```text run=1 from="diagonal: 4096 raw bytes"
diagonal: 4096 raw bytes
model frame-bytes code-bits
even 4102 32770
global 4167 33294
previous 2739 21867
mix:70 2944 23506
ramp: 4096 raw bytes
model frame-bytes code-bits
even 4102 32770
global 4167 33293
previous 2709 21627
mix:70 2918 23302
weave: 4096 raw bytes
model frame-bytes code-bits
even 4102 32770
global 4167 33294
previous 2709 21627
mix:70 2918 23301
```

Compare `previous` and `mix:70` on the synthetic field records: conditioning on the preceding byte alone gives a shorter packet here. Learning from the past can also cost bits. With every byte occurring exactly once, the global model bets on bytes that will not recur:

```text run=1 from="one of each byte:"
one of each byte: global 2191 code bits, even 2050 (including termination, excluding header and pad)
```

## A one-ulp model disagreement can change the message

A shared packet requires reproducible weights, not just mathematically equivalent formulas. Specify finite binary64 values or correctly rounded inputs, operation and summation order, round-to-nearest-even, and ordinary IEEE addition, subtraction, multiplication and division without reassociation, excess precision or unrequested contraction. This model uses bounded integer arithmetic before conversion, then the kernel's prescribed sums/division. `log2` is used **only for reporting**. Do not use an unpinned [platform transcendental](https://doc.rust-lang.org/std/primitive.f64.html#method.exp_m1) in the predictor; alternatively specify the function implementation and bitwise test vectors, or transmit the integer ends.

Take adjacent binary64 inputs with bit patterns `3fc5a5ac59b963ca` and `3fc5a5ac59b963cb`. The second is the correctly rounded value of $\exp(5/32)-1$: sum $(5/32)^k/k!$ for $k=1,\ldots,20$ as rationals, then enclose the omitted tail between zero and $t_{21}/(1-(5/32)/22)$. Both endpoints round to that value. As `[p,1-p]` at width 1,114,244,163 the two inputs issue first ends 188,439,241 and 188,439,242 by nearest-even rounding. The integer rank on the first boundary therefore decodes to different bytes. The example checks both fixed inputs regardless of the value the host’s `exp_m1` returns.

## Does arithmetic coding pay for a gap and restart?

[Witten, Neal and Cleary, Fig. 3 and its adaptive model
listing](https://doi.org/10.1145/214762.214771) update counts from the
same symbol *after* the interval step on each side, with periodic
rescaling that retains positive counts. Middle-half shifts owe opposite
bits; `done_encoding` resolves them and selects a tag in the live
interval. The paper codes an end-of-file symbol. Our packet supplies
the length in its header instead and still pays for the final tag.

Compare with the [session's signed deltas](../../examples/session.md#what-does-a-gap-reset)
on the same generated slot sequence. For this small alphabet only, map
one slot to one ASCII byte: `0`, `1`, or `?` for a missing count. A gap
resets the session's persistence, so the first `1` after it is relative
to zero. The arithmetic model learns the gap as a symbol; optionally
make a second frame after the gap to start that model cold too.

```sh
(
  set -e
  dir=$(mktemp -d)
  trap 'rm -rf "$dir"' EXIT
  run() {
    name=$1
    shift
    cargo run --quiet --locked --offline --features experimental --example "$name" -- "$@"
  }
  frame() {
    tr -d '\n' < "$1" > "$dir/symbols" &&
      run coder pack global "$dir/symbols" > "$dir/packet" &&
      run coder unpack "$dir/packet" > "$dir/decoded" &&
      fold -w 1 "$dir/decoded" > "$dir/restored" &&
      awk '1' "$dir/restored" > "$dir/lines" &&
      cmp "$dir/lines" "$1" &&
      wc -c < "$dir/packet"
  }
  for n in 32 512; do
    awk -v n="$n" 'BEGIN {
      for (i=0;i<n;i++) print (i==n/2 ? "?" : (i==n/2+1 ? "1" : "0"))
    }' > "$dir/tape"
    outdir="$dir" awk -v n="$n" '
      BEGIN { dir = ENVIRON["outdir"] }
      NR<=n/2+1 {print > (dir "/before"); next}
      {print > (dir "/after")}
    ' "$dir/tape"
    run session --score count slot "$dir/tape"
    whole=$(frame "$dir/tape")
    before=$(frame "$dir/before")
    after=$(frame "$dir/after")
    printf '%s slots: delta %s, arithmetic %s, two cold arithmetic frames %s bytes\n' \
      "$n" "$((25+n/4+1))" "$((25+whole))" "$((50+before+after))"
  done
)
```

The common session metadata costs 25 bytes per frame. The delta grammar
uses $2n+3$ bits before padding: $n$ presence bits, one residual bit per
measured slot, and two extra bits for each of the two nonzero residuals.
The arithmetic bill adds the actual five-byte coder header, final tag,
and padding through the file length. Short tapes lose to deltas; on the
long zero-heavy tape arithmetic coding pays. A fresh frame buys
independent decoding but repeats metadata and gives up learned counts.
Neither size measures forecast loss, or implies a gain on unrestricted
signed counts. This trial writes real bytes but defines no session
file format or integrity protection.

## Do nested cuts save bytes on restarted messages?

Range coding and nested cuts can assign different integer intervals to the same predicted distribution. Compare complete messages including restart headers and termination. An exact decoder establishes correctness, not a byte saving.
