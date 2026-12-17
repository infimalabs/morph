# Building blocks for a changing sensor

Choose a block by **what the caller needs back**. Reading a margin does not move the state. Sending a command spends a tick; reversing the dial does not undo it.

### 1. Read the margin before taking a step

For positive $x$, compare proposed charges with $3x^2$ without advancing the state: positive margin keeps the first landing positive; zero refuses the tick; negative margin throws. [Guard and gain](pump/margin.md).

### 2. Stage a climb through unity

Starting at $1/2$, a direct command of 2 lands at −1. Inserting a unity tick first gives $5/3$ and then $277/171$. The command order changes the basin, not the requested final charge. [Drive](pump/drive.md).

### 3. Forgive a short dip

A return flag depends on the state reached during the low dwell. Changing the dial offset and changing the number of internal ticks are different interventions. Neither measures hidden damage. [Dip supervisor](pump/supervisor.md).

### 4. Keep a flag, then release it

A negative rest can stay put while the pump keeps ticking. At charge 2, −1 is fixed; changing to 1 sends it to −½. This releases the rest but does not clear its sign. [Clearing](pump/clearing.md).

### 5. Read a resting station from its state

At a nonzero rest, $q=x^2-1/x$. Applied to an arbitrary in-flight state this formula names a charge that *would* keep it fixed, not necessarily the charge that produced it.

### 6. Attach an identity layer; retarget it later

Multiplying by a new unity slot leaves the product unchanged. Later retargeting that slot changes the product without rewriting the others. To recover which slot changed, retain its label. [Stack](pump/stack.md).

### 7. Switch which two historical values you join

On a plastic history $s_n=s_{n-2}+s_{n-3}$, expand $s_{n-1}=s_{n-3}+s_{n-4}$ and $s_{n-2}=s_{n-4}+s_{n-5}$. Thus $s_n=s_{n-1}+s_{n-5}$ as well: the reader can choose a different pair of ports. Agreement on an arbitrary five-word history is not automatic. [Joining laws](../recursive/renewal.md).

### 8. Extend the dial without changing the update

At $x=1$ charge +3 is a pole. From a positive $x\ne1$, one unity tick first leaves the state strictly above 1, giving a positive margin for +3. This certifies a first step, not a settling time. [Dial ends](pump/ends.md).

### Open composition questions

- The integer joining reader has an exact inverse on a compatible record; the pump often has several possible predecessors. What record is sufficient for a *combined* sensor that quantizes a pump landing before passing it into an integer join? Neither individual round trip proves that composition lossless.
