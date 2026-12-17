# Choose when to commit, without moving the deadline

A pool must change from 16 to 80 slots in twelve ticks. At tick six, would you rather have 35, 48, or 64 slots active? A single dial chooses among these schedules. They all finish at 80. This is **pacing a known change**, not the [feedback governor](governor.md) that tries to infer how many slots to request.

```sh
cargo run --offline --release --example pace
cargo run --offline --release --example pace -- 80 16 12 4
```

The [Rust example](../../../examples/pace.rs) accepts `START END TICKS NOTCH`: sizes are `u64`, `TICKS` ranges from 1 through 256 for a readable trace, and signed notches range from −24 through 24. A positive notch spends more of the change early, even when the system is shrinking. Inputs are intended sizes; every delivered command is assumed to take effect by that tick. Nothing here observes a remote actuator or discovers the right target.

## Endpoints, composition and inverse

Let $a$ be the last confirmed size, $z$ the target, $d>0$ the number of ticks available. The continuous fraction of the change committed at tick $j$ is

$$F_g(j/d)=1-(1-j/d)^g,\qquad g=2^{k/4}.$$

This is the [kernel's cut transport](../../proofs/cut.md), not geometric growth of the **size**. It works for $a=0$ or $z=0$ without taking their logarithms. Before rounding, $F_g(0)=0$, $F_g(1)=1$, and $F_g$ is increasing. In the remaining share, it is simply exponentiation, so $F_h(F_g(x))=F_{gh}(x)$ and $F_{1/g}(F_g(x))=x$. A one-notch move adds one quarter-octave. Two notch moves compose by integer addition when their intermediate and final addresses are admitted. Keeping the address and undoing a move restores **exactly the same schedule**. The example checks 48 adjacent round trips on 65 cut positions across a full `u64` budget.

To issue whole units, form weights `[p, 1-p]` at the transported progress $p$. Take the first of `Weights::ends(|z-a|)` and add it to $a$ for growth or subtract it for contraction. The [integer quantizer](../../proofs/weights.md) rounds the product of the **represented normalized cut** and the full-width integer distance to nearest, ties to even. It does not first cast the distance to floating point. The accepted cut is in $[0,1]$, so the issued distance is in $[0,|z-a|]$; at the deadline its cut is exactly one and the result is exactly $z$. Within the epoch the issuer does not reverse an already committed move. Taking the larger of the last and newly requested sizes on a growing ramp (smaller on a shrinking ramp) enforces monotonicity independently of interior math-library precision. Neither rule can change the final endpoint.

The inverse is **not** a promise about a rounded output. At notch +24 and half-time the mathematical remaining fraction is $2^{-64}$, while the evaluated progress rounds to one. Reading the committed size back cannot recover half-time. One dial also cannot reproduce a smooth slow–fast–slow transition: $F_g''(x)=-g(g-1)(1-x)^{g-2}$ has constant sign in the interior. Quantization plateaus do not create a new family of continuous curves.

## What to do about missed work

A new target or deadline starts a new epoch at the **actual** size, not the old plan's intended size. On resuming after a skipped interval, use the size held up to the preceding tick and the remaining wall-clock opportunities, including the present one. The endpoint proof then applies again. A reversal can reverse the direction **between** epochs; promising one direction for the entire trace would contradict the new target.

The real curve has an additional useful property. At elapsed fraction $u$, let $v$ be the fraction of the *remaining* time elapsed. Since $1-[u+(1-u)v]=(1-u)(1-v)$,

$$F_g(u+(1-u)v)=F_g(u)+(1-F_g(u))F_g(v).$$

With no disturbance, restarting from the exact real intermediate size changes nothing. Restarting from a **whole** size need not preserve the path. On the line `0 → 1` in three ticks the sizes are `0,0,1,1`. Restart at the first tick's zero and half the remaining interval rounds to even zero: the new path is `0,0,0,1`. The target survives, the fractional history does not.

## Matched controls

All arms see the same clock, delivered ticks, targets and explicit revisions. The straight arm issues its original linear increments on delivered updates; the fixed-percentage arm advances by the same factor $(z/a)^{1/d}$ per delivered update using the unrounded epoch baseline. Both replan at an explicit revision, but neither spends skipped updates afterward. A finite positive size multiplier cannot move between zero and nonzero. The catch-up line instead replans one linear installment from actual size and remaining time on every delivered update. That is a strong control: it also lands exactly.

| Scenario | Policy | Largest single jump | Overshoot | Landing error |
| --- | --- | ---: | ---: | ---: |
| 16→80 in 12; skip ticks 4–6 | Notch −4 / 0 / +4 | 22 / 8 / 11 | 0 | 0 |
| Same | Straight / fixed percentage / catch-up line | 6 / 6 / 9 | 0 | 16 / 27 / 0 |
| At tick 4 retarget to 12 by tick 10; skip 5–6 | Notch −4 / 0 / +4 | 8 / 7 / 17 | 0 | 0 |
| Same | Straight / fixed percentage / catch-up line | 6 / 3 / 6 | 0 | 8 / 4 / 0 |

Overshoot measures distance *past the current target* in the requested direction, not distance from a superseded target. The price of committing early is visible: the +4 schedule had already reached 52 when the target reversed, then made a 17-slot jump to catch up. If a real actuator can move at most $J$ slots per tick and $dJ<|z-a|$, **no** schedule can meet the deadline. Nor can this issuer land on a final tick when it is unable to act and the actual size is wrong. A host must make that feasibility decision rather than silently override a limit. No new kernel operation is needed.
