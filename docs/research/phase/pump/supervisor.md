# One pump state as a dip supervisor, in three views

Suppose a level $L$ commands charge $q=L-2$. Tick the carried scalar once and flag a negative result. By the [margin identity](margin.md), a return at $q=2$ from $x=1/2$ flags, whereas the same return from $x=1$ does not. This is a flag about the modeled state. Two hidden reservoirs with different levels can produce the same command tape, so identifying physical harm requires another premise.

### Reusing the three views

Compare policies on **whole held-out episodes**, not each correlated tick as a new trial. Keep calibration episodes separate and fix the tie rule before choosing settings.

1. **Best pick:** minimize calibration total on the target system. Print that setting and its held-out error total on the same system.
2. **Carried:** minimize the sum of calibration totals across all systems. Print the same setting's held-out total on each target. For each pair of devices, count **units**, not ticks, on which the first had fewer, equal or more errors than the second.
3. **After a change:** choose on the source's calibration units; use that setting unchanged on the target's held-out units. Each matrix entry is a total. For each target the mean and worst summarize totals from the *other* sources, even if two sources picked the same setting. The reverse direction has its own entry. It is not an inverse of the device dynamics.

These three views answer different transfer questions. None establishes a ranking without held-out observations; false alarms, missed harm and time until clearing need separate prices. [What the two knobs change](adjustments.md).
