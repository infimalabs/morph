# Keep the mixed moment for questions asked after collection

Can a two-channel collector disappear before its operator chooses a direction to inspect? **Yes, if it retains the mixed quadratic moment. The cheapest summary, total energy alone, made five wrong decisions; keeping both marginal energies reduced that to four. Keeping the mixed moment removed all five. Complex notation did not beat the real Gram matrix or three fixed projections.**

This is a post-expiry quadratic query, not temporal phase recovery. Samples are synchronized, calibrated residual pairs $(x,y)$. A missing or delayed component is unknown; it is never inserted as zero.

## The three equivalent coordinates

For a sealed window define

$$A=\sum x^2,\qquad B=\sum xy,\qquad C=\sum y^2.$$

The projected energy in direction $(u,v)$ is

$$E_{u,v}=\frac{u^2A+2uvB+v^2C}{u^2+v^2}.$$

Writing $z=x+iy$ packages the same three real values as

$$T=\sum |z|^2=A+C,\qquad S=\sum z^2=(A-C)+2iB,$$

so for a unit direction at angle $\theta$,

$$E_\theta=\frac{T+\operatorname{Re}(e^{-2i\theta}S)}2.$$

The fixed projections at $0^\circ$, $45^\circ$ and $90^\circ$ are equivalent too: they store $A$, $A+2B+C$ and $C$. These are changes of coordinates, not compression. The right-angle [squared-length split](../../phase/README.md) explains the Euclidean geometry, but no plastic or golden constant is required here. A non-Euclidean quadratic form must first be represented by its own metric; the identity does not split every form automatically.

## Run the sealed-window trial

```sh
cargo run --offline --locked --release --example mixed_moment
```

The seed is `0x6a09e667f3bcc909`. Every source window is sealed before six projection directions and rational thresholds are applied. The fixed decision is whether projected energy is **strictly greater** than the threshold. The retained budget is 48 bytes per window and three scalar reads per query. Exact accumulators use checked `i128`; frozen PCA uses three binary64 values.

The planted windows cover common mode, differential mode, a null, a 1:3 gain mismatch, a $90^\circ$ basis rotation, seeded noise and a wide dynamic range. Delay, dropout and accumulator overflow are separate refusal fixtures. The raw pairs are retained only for the oracle.

| Arm | Retained bytes over seven windows | Query scalar reads | Wrong decisions / 42 | Largest energy error |
| --- | ---: | ---: | ---: | ---: |
| Raw oracle | 480 | 360 | 0 | 0 |
| Total only | 112 | 42 | 5 | 9,007,199,254,740,992 |
| Marginals $A,C$ | 224 | 84 | 4 | 78 |
| Complex $T,S$ | 336 | 126 | 0 | 0 |
| Real Gram $A,B,C$ | 336 | 126 | 0 | 0 |
| Frozen PCA/eigen | 168 | 126 | 1 | 2 |
| Fixed $0/45/90$ projections | 336 | 126 | 0 | 0 |

All summary arms read the same 60 source scalars. At query time each receives only its retained fields. An independent scorer queries the raw pairs once and checks the exact numerators of complex, Gram and fixed projections. The command prints logical data access and each formula; these are not machine timings. The wide fixture exposes binary64 cancellation in the frozen eigen summary. Delay, dropout and accumulation overflow produce no decision. A single `(0, i64::MAX)` pair fits at capture, but its numerator in direction `(1,2)` exceeds `i128`: the exact query returns unknown rather than wrapping. The report distinguishes unknown from wrong and does not credit an incomplete arm with a win.

## Decision and limit

**Retain a cross term for these post-expiry queries.** The gate chooses the cheapest admissible no-cross arm by bytes then reads *before scoring*: total energy (16 bytes, one read). Gram made zero wrong decisions against its five. Marginals (32 bytes, two reads) made four. On the isotropic window alone the total is sufficient; the zero-error tie rejects the extra fields. **Do not prefer complex packaging:** complex, Gram and fixed projections use the same three exact scalar widths, reads and decisions here. This is evidence for the information in $B$, not for a public complex type.

The three-field summaries do not preserve sample order, event timing, higher moments or arbitrary nonlinear queries. Gain calibration and synchronization remain caller obligations. Raw pairs are required if those questions may be asked later. The real arm uses the supported [paired projection](../../../rust.md#paired-projection); the other encodings remain checkout comparisons.
