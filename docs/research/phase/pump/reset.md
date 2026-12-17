# The charge wrap can switch Newton basins

## What the historical artifacts establish

The [text](https://riprompt.com/riprompt.txt) and [notebook](https://riprompt.com/riprompt.ipynb) both specify the real update. Write the station as $k=0,1,2,3,4$, its [drive](../../../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) as $q=2-k$, the linear coefficient as $b=-q$, and the carried state as $x$. Then

$$P_q(x)=x^3+bx-1,\qquad N_q(x)=x-\frac{P_q(x)}{P'_q(x)}=\frac{2x^3+1}{3x^2-q}.$$

The text names five states modulo five. The notebook plots the real maps and roots at each station; its complex iteration holds its parameter fixed for each orbit. Neither specifies the dwell, interpolation or starting point of the remembered fast run.

## Same destination charge, different state

At $q=2$ the cubic factors as $(x+1)(x^2-x-1)$. Start at $1/2$: a direct $+2$ tick lands exactly at $-1$, which is fixed. A unity tick first sends $1/2$ to $5/3$; the $+2$ tick now stays positive. On the positive convex branch above the positive root, Newton decreases toward that root. Thus two paths to the same charge select different basins. Test `reversal_throw_persists_at_two_but_can_be_released` in the [Rust pump](../../../../src/experimental/pump.rs).

Below the outer negative root, $x<-1$, $P_2(x)<0$ and $P'_2(x)>0$, so $N_2(x)>x$. Also $N_2(x)+1=(x+1)^2(2x-1)/(3x^2-2)<0$. These two inequalities give monotone convergence to $-1$, not merely a finite negative reading.

## A cycle is not a held station

A fixed point of one held map need not remain fixed on the next command: $N_1(-1)=-1/2$. Returning to the same dial position is not the inverse of the intervening ticks. The [motion calculation](motion.md) separates disturbances to the state from disturbances to the charge.
