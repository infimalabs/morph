# When does a negative pump flag clear?

A first positive reading and a lasting return are different questions. At $q=0$, every positive start stays positive. At $q=2$, even the positive state $1/2$ lands at the negative rest $-1$ in one tick.

## Predict a boundary by going backwards

For [drive](../../../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b\le0$, the update is increasing on the negative half-line: $N'_q(x)=6x(x^3+bx-1)/(3x^2-q)^2>0$. The numerator of $N_q$ changes sign at $-2^{-1/3}$. Thus the interval between that value and zero clears in one tick. To find where two ticks become three, solve $N_q(x)=-2^{-1/3}$ on the negative branch. Repeat for later boundaries. At unity, zero is the pole: an exact hit on a boundary reaches zero and the next unity tick is undefined. At negative charges zero is **not** a pole; the boundary predicts a sign change instead, and $N_q(0)=-1/q>0$.

For example, $N_0(-1/2)=N_0(1)=1$ exactly. Both go on to 3 under $q=+2$. Start at that final 3 and undo +2 first: there are three intermediate values, $(7-\sqrt{105})/4$, 1, and $(7+\sqrt{105})/4$. Undo unity from each: they have one, two and three predecessors respectively. All **six** starting states replay to 3. The endpoint and charge history determine that set, but not the original sign. Choosing one predecessor as “the inverse” would silently throw away five possible histories.

## Forecast the end of a clearing sequence

For a known schedule, pull the negative half-line back through the tick maps in reverse command order. The start lies in that set exactly when forward replay ends negative, provided every tick is defined. The predicate does not recover a unique history. If a later command is unknown, compute a separate answer for each possible schedule: agreement decides the flag; disagreement requires new information.
