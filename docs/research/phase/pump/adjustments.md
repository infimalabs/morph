# Adjust what a dip supervisor forgives

Two settings change different parts of a [dip supervisor](supervisor.md). Mapping an observed level $L$ to $q=o+s(L-2)$ changes the commanded charge. Taking $k$ Newton ticks at that charge changes the state from which the return command acts.

For a return to charge $q_H$ from a positive low state $x$, the numerator $2x^3+1$ is positive. The first return therefore flags negative exactly when $q_H>3x^2$; equality is a pole. To predict that flag, iterate the known low charge and compare once. This does not predict when it clears or whether an independent plant suffered damage.
