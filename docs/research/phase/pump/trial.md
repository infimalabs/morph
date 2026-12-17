# What can a private trial tell you?

A trial predicts a landing, not which command is live. From $x=2/3$ the [Newton tick](reset.md) gives $43/9$ at charge 1 and $-43/18$ at charge 2. Trying both on copies cannot tell a receiver which range to prepare before the tick.

## Which checks survive publication?

For a positive start, $3x^2>q$ guarantees a positive first landing. At $x=-1$, $q=2$ the inequality holds but the numerator is negative and the state stays at $-1$. Check every required intermediate sign, not just the endpoint. A refusal does not count as a tick.

The live start and commands must still match the trial. At charge 3, arbitrarily close positive starts on opposite sides of 1 land with opposite signs. A successful preview near this pole gives no robustness guarantee.

Discarding a copy leaves the live state alone. For bitwise rollback keep the old scalar, not just a [set of predecessors](inverse-forms.md). Neither operation refunds time or retracts a published sample.

## Can a probe count held ticks?

Suppose the start is known and the only question is whether one tick at charge 0 occurred. Probe with charge 3. From 2 the two possible replies are

$$
N_3(2)=17/9,\qquad N_3(N_0(2))=N_3(17/12)=5777/2610.
$$

Their gap is $847/2610$. A reading with absolute error at most $e$ always distinguishes the histories exactly when $e<847/5220$. At equality both can return the midpoint. A successful probe advances the state, so comparing both alternatives requires separate copies.

From 1, every charge-0 tick leaves the state at 1. The probe always meets a zero denominator. Even an exact receiver needs a separate clock to recover the dwell.

## When does a second reading help?

From $x=2\cos(3\theta)$, computing $x^3-3x=2\cos(9\theta)$ breaks no tie. Measuring $\sin(3\theta)$ instead resolves the sign of the phase except at its zeros. Together the readings determine $3\theta$ modulo one turn, still merging $0°,120°,240°$.

A new reference must observe the same state. Read the third harmonic at $0°$, then measure $\cos(\theta-10°)$. A source that stayed at $0°$ and one that moved to $20°$ give identical replies. Restoring the register cannot restore the source.
