# Which jitter does the pump absorb?

## Three places to disturb the lock

Write $N_k(x)=(2x^3+1)/(3x^2-2+k)$. At the golden station $k=0$, $N_0(-1+e)=-1-3e^2+O(e^3)$. In contrast, $N_k(-1)=-1/(1+k)=-1+k+O(k^2)$. A disturbance added to the output after the update does not pass through either operation.

Local error rejection is real, but loss of first-order sensitivity at a simple root is a property of Newton iteration, not exclusive to the golden cubic. An alternating input is a particularly sharp jitter witness; it does not characterize every frequency or amplitude.

**Which pulse unlocks it?** Starting at −1, pulse the dial to $k$ for one update, then restore $k=0$. For $0<k<\sqrt{3/2}-1$, the pulse lands between −1 and the negative pole $-\sqrt{2/3}$. The next update sends it below −1, where it converges back. Exactly at the boundary the restored map is undefined. Just above it the first restored update becomes large and positive.

This is local sensitivity at a simple root. No tracking deadline, jerk bound, or recovery of an unknown intended motion follows from it.
