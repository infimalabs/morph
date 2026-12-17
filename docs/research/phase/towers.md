# Which station power towers settle, and why?

A **power tower** uses a cycle of bases $a_1,\dots,a_n$ as repeated exponents, top first: $y_0=1$ and $y_{k+1}=a_{k \bmod n}^{\,y_k}$. One base gives $b^{b^{b^{\cdots}}}$, the infinite tetration ${}^\infty b$. Alternating bases gives towers such as $\rho^{\phi^{\rho^{\cdots}}}$. Run `cargo run --release --example towers` for the figures. The linger table, density searches, exponents and fits are binary64 estimates. The station and cycle interval calculations pad basic arithmetic outward by one ulp; certificates using platform `exp` or `ln` assume those results are within four ulps. Rust does not promise that accuracy on every target. The density dial’s finite-word crossing below uses bounded series instead and needs no such assumption.

## One product decides a whole cycle

Suppose a tower settles into a cycle $y_1,\dots,y_n$. One lap maps $y$ to $a_n^{\cdots a_1^{y}}$. Its derivative is $\prod_i \ln a_i\,y_{i+1}$, where the index $i+1$ wraps around the cycle. Since $\ln y_{i+1}=y_i\ln a_i$, the factors $y_i$ cancel around the cycle, leaving

$$\text{multiplier}=\prod_{i=1}^{n}\ln y_i .$$

The cycle attracts while $\left|\prod\ln y_i\right|<1$. It is born or lost where the product reaches $1$.

For one base the multiplier is just $\ln y$. The condition $-1<\ln y<1$ means $1/e<y<e$, and $b=y^{1/y}$ maps that range onto $e^{-e}<b<e^{1/e}$. These are both ends of Euler's convergence interval. At the upper end, $y=e$ is the fold: the attracting and repelling fixed points merge. At the lower end, $y=1/e$, the multiplier is $-1$ and the fixed point loses stability to a 2-cycle.

## Single station towers

The fold sits at $e^{1/e}\approx1.444667861010$.

| Base | Tower | Multiplier $\ln y$ |
|---|---|---|
| plastic $\rho$ | settles at $1.5434426710438$ | $0.4340154220894$ |
| $1/\rho$ | settles at $0.7988146487317$ | $-0.2246263391863$ |
| supergolden $\psi$ | escapes past 100 at height 21 | — |
| $1/\psi$ | settles at $0.7505820538709$ | $-0.2869063016119$ |
| golden $\phi$ | escapes past 100 at height 7 | — |
| $1/\phi$ | settles at $0.7104392871565$ | $-0.3418717859666$ |

Every settled enclosure is narrower than $10^{-14}$. Plastic is the only station above one that lies below the fold. Its tower limit solves $y=\rho^y$, so $y^{1/y}=\rho$. In closed form it is $y=-W_0(-\ln\rho)/\ln\rho$, where $W$ is the Lambert function. The other real branch gives the **repelling** fixed point, $-W_{-1}(-\ln\rho)/\ln\rho\approx6.8354253549397$: a tower that starts above it escapes. The inverse stations all lie between $e^{-e}$ and 1. Their multipliers are negative, so each of their towers settles by alternating above and below its limit.

### The limits are transcendental

Let $b$ be one of these stations and $y=b^y$. Suppose $y$ were algebraic.

- **$y$ irrational.** Gelfond–Schneider makes $b^y$ transcendental, since $b$ is algebraic and $b\ne0,1$. But $b^y=y$ is algebraic, a contradiction.
- **$y=p/q$ rational.** Then $y>0$, so $p\ge1$. Raising $b^{p/q}=p/q$ to the $q$-th power makes $b^p=(p/q)^q$ rational. A rational number equals each of its conjugates, so $|b|^p=|b'|^p$ for every conjugate $b'$ of $b$. These stations are Pisot numbers or their inverses, so some conjugate has a different modulus, which forces $p=0$. That contradicts $p\ge1$.

The same two steps show that a settled 2-cycle cannot have both phases algebraic. A rational phase sends its successor to an algebraic irrational, and that sends the phase after it to a transcendental number.

## Alternating station towers

| Bases, top first | Settled phases | Multiplier $\prod\ln y_i$ |
|---|---|---|
| $\rho,\psi$ | $1.7209609564\to1.9305962026$ | $0.3571239980217$ |
| $\phi,1/\phi$ | $1.2944817923\to0.5363759601$ | $-0.1607821504178$ |
| $\psi,1/\psi$ | $1.2657030600\to0.6164310678$ | $-0.1139987713072$ |
| $1/\rho,\phi$ | $0.6773553344\to1.3853480347$ | $-0.1269773906314$ |
| $\rho,\rho,\phi$ | $1.8928473386\to1.7027896315\to2.2691436333$ | $0.2782942168859$ |
| $\rho,\phi$ and $\phi,\rho$ | escape past 100 at height 45 | — |

On its own, supergolden escapes. Alternated with plastic, it settles. Golden escapes against one plastic per lap but settles against two. Pairing any station with an inverse settles, with a negative multiplier: within each lap the tower moves alternately up and down.

**Plastic's partner threshold** is the base $b^\*$ at which $\rho,b^\*$ folds. At the fold, $\ln y\,\ln z=1$ with $y=\rho^z$ and $z={b^\*}^{y}$. Substituting $\ln y=z\ln\rho$ gives the single equation $z\ln\rho\,\ln z=1$. The example encloses

$$b^\*=1.6051381391556,\qquad y=2.4064484470126,\qquad z=3.1228780813536.$$

Supergolden lies $0.139567$ below $b^\*$, and golden only $0.012896$ above it. That is why the plastic–golden tower lingers for 45 levels before escaping.

## Every short cycle, and plastic's budget

The table above samples seven cycles. The example classifies every primitive cycle of the six stations of length 2 to 5, each counted once up to rotation. Each cycle runs from $y_0=1$ with its least rotation on top, in the order $\rho,1/\rho,\psi,1/\psi,\phi,1/\phi$. Each one is either a certified settle, a lap that maps an enclosure into itself with $|\prod\ln y_i|<1$, or a certified escape height. None is left unclassified. "Certified" here is conditional: it assumes the platform `exp` and `ln` stay within the four-ulp padding, a bound Rust does not guarantee.

The [replay](../../../examples/towers.rs) can stop iterating or shrinking an enclosure when a full lap returns **both endpoint bit patterns** unchanged: the next identical input must give the same output. This saves repeated arithmetic, not a proof step. Even a fixed floating-point interval must pass the enclosure and derivative checks above before it counts as a settle. Replay `cargo test --locked --offline --features experimental --example towers every_short_station_cycle_is_classified`.

| Length | Cycles | Settle | Escape | Unclassified |
|---|---|---|---|---|
| 2 | 15 | 13 | 2 | 0 |
| 3 | 70 | 65 | 5 | 0 |
| 4 | 315 | 304 | 11 | 0 |
| 5 | 1554 | 1525 | 29 | 0 |

No cycle that contains a reciprocal station escapes. A base below one sends any positive value below 1, so every lap restarts the tower from below 1 and the following growing bases can only lift it a bounded amount. Every escape is a word in $\rho,\psi,\phi$ alone. The settled multipliers stay small: their largest size is $0.3571$, $0.3295$, $0.3306$ and $0.3595$ at lengths 2 to 5, so no short settling cycle lies close to a fold.

**Plastic's budget.** One plastic per lap carries several growing bases:

| Cycle | Fate |
|---|---|
| $\rho\,\psi$ | settles, multiplier $0.3571239980217$ |
| $\rho\,\psi^4$ | settles, multiplier $0.3595499404051$ |
| $\rho\,\psi^5$ | settles, multiplier $0.4329243544512$ |
| $\rho\,\psi^6$ | settles, multiplier $0.6421570877060$ |
| $\rho\,\psi^7$ | escapes past 100 at height 73 |

For the **ordered block** $\rho^m\phi^k$, start at 1 and apply all $m$ plastics before the $k$ goldens on each lap. The minimum below has a contraction certificate; every smaller nonnegative $m$ has a certified first crossing of 100. The example prints all those crossing heights.

| Goldens $k$ | Least plastics $m$ | Multiplier at $m$ | Escape height at $m-1$ |
|---|---|---|---|
| 1 | 2 | $0.2782942168859$ | 45 |
| 2 | 3 | $0.2718452592656$ | 31 |
| 3 | 5 | $0.1898521439960$ | 71 |
| 4 | 10 | $0.3023956817172$ | 65 |

Order matters: with the same eight plastics and four goldens, $\rho^8\phi^4$ crosses 100, but $(\rho^2\phi)^4$ settles. The latter repeats the first table row four times per lap. Ten plastics is the minimum for **four grouped goldens** in the stated block, not for every arrangement of four goldens.

**Escape heights fingerprint the mix.** The certified height, starting from the least rotation listed, differs from word to word. At length 5, for example, $\rho\phi\phi\phi\phi$ passes 100 at 9, $\rho\phi\phi\phi\psi$ at 10, $\rho\phi\phi\psi\psi$ at 14, $\rho\rho\phi\psi\phi$ at 28 and $\rho\phi\rho\phi\psi$ at 33. Words that differ only in order can share a height: $\rho\phi\psi$ and $\rho\psi\phi$ both escape at 29. A height therefore narrows down the mix without always naming it. The example prints every escaping word with its height.

## How long a tower lingers measures how far it is past the fold

Put $b=e^{1/e}+\varepsilon$ and $x=y-e$. At the fold, $f(y)=b^y$ has $f(e)=e$, $f'(e)=1$ and $f''(e)=1/e$. The fold also moves the map up by $\partial_b f=e^{2-1/e}$ per unit of $\varepsilon$. Near $x=0$, one level therefore advances $x$ by approximately $\delta+x^2/(2e)$, where $\delta=e^{2-1/e}\varepsilon$. As a flow, passing the bottleneck takes $\pi/\sqrt{\delta/(2e)}$ levels, which simplifies to

$$h\approx\frac{C}{\sqrt\varepsilon},\qquad C=\pi\sqrt2\,e^{1/(2e)-1/2}\approx3.238931 .$$

| $\varepsilon$ | Height past 100 | $h\sqrt\varepsilon$ |
|---|---|---|
| $10^{-2}$ | 31 | 3.100000 |
| $10^{-3}$ | 101 | 3.193900 |
| $10^{-4}$ | 322 | 3.220000 |
| $10^{-5}$ | 1023 | 3.235010 |
| $10^{-6}$ | 3237 | 3.237000 |
| $10^{-7}$ | 10241 | 3.238489 |
| $10^{-8}$ | 32388 | 3.238800 |

Supergolden sits $\varepsilon=0.020903$ past the fold; the law predicts $22.40$ levels and the tower takes 21. Counting levels to escape therefore gives $\varepsilon\approx(C/h)^2$, a reading of the distance past the fold from a count alone. The correction terms are not bounded here, so the count is only an estimate.

## Salem towers climb to plastic's, and trees stop settling past plastic

From rank 10 on, the [$E_n$ ladder](../../math/ladder/star.md#balance-the-dual-pair-rotation-unity-salem), the star $T(1,2,n-4)$, stretches by a Salem number $\lambda_n$ that rises toward $\rho$. $E_{10}$ is Lehmer's polynomial. The example encloses each $\lambda_n$ by a certified sign change of the star blend $x^{c+2}P(x)-x^{a+b}P(1/x)=(x-1)C(x)$. Every $\lambda_n$ lies below $\rho$, and so below the fold, and the example certifies that each rung's tower settles:

| Rung | Stretch $\lambda_n$ | Tower | Gap to ${}^\infty\rho$ | Gap ratio |
|---|---|---|---|---|
| $E_{10}$ | $1.176280818260$ | $1.2188223204260$ | $0.3246204$ | — |
| $E_{11}$ | $1.230391434407$ | $1.3128426759332$ | $0.2306000$ | $0.710368$ |
| $E_{12}$ | $1.261230961137$ | $1.3763490348781$ | $0.1670936$ | $0.724604$ |
| $E_{14}$ | $1.293485953125$ | $1.4536637271592$ | $0.08977894$ | $0.735016$ |
| $E_{16}$ | $1.308409006213$ | $1.4943693149144$ | $0.04907336$ | $0.740593$ |
| $E_{20}$ | $1.319869661883$ | $1.5282937980712$ | $0.01514887$ | $0.747769$ |
| $E_{25}$ | $1.323576201647$ | $1.5398294308541$ | $0.003613240$ | $0.752248$ |
| $E_{30}$ | $1.324441583513$ | $1.5425654075758$ | $0.0008772635$ | $0.753996$ |

The towers increase strictly with rank and stay below ${}^\infty\rho=1.5434426710438$. The gap ratio is the gap at one rung divided by the gap at the rung before. It climbs toward $1/\rho=0.754878$. The ratio follows from two facts. Below the fold, the tower limit $y(b)$ is smooth and increasing, with $y'=y^2/(b(1-\ln y))$. The [stretch gaps](../../math/ladder/growth.md) shrink by a factor that tends to $1/\rho$ per rung. So the plastic tower constant is the limit of the Salem towers, as plastic is the limit of their stretches.

The next ladder up does not stay below the fold. By [Hoffman's theorem](../../math/ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics), the limits of tree stretches below golden are $1$, plastic, Narayana's $\psi$, $1.53416,\dots$. The example certifies

$$\theta_3=1.4432687912704<e^{1/e}=1.4446678610098<\psi=1.4655712318768,$$

where $\theta_3$, the root of $x^5-x^4-x^3+x^2-1$, is the third-smallest Pisot number. The fold therefore lies in the gap between plastic and Narayana, where no limit of tree stretches falls, just $0.0014$ above $\theta_3$. $\theta_3$'s own tower settles at $2.5322845315096$ with multiplier $0.9291218721823$, but no tree stretches by $\theta_3$. Plastic is the last of Hoffman's limits whose tower settles: from Narayana up, every one escapes. Narayana's ladder $T(1,3,r)$ crosses the fold between two rungs:

| Star | Stretch | Tower |
|---|---|---|
| $T(1,3,8)$ | $1.4393986128093$ | settles at $2.3756672563541$, multiplier $0.8652783480714$ |
| $T(1,3,9)$ | $1.4484230402442$ | escapes past 100 at height 51 |

$T(1,3,9)$ sits $\varepsilon=0.003755$ past the fold, so the linger law predicts $52.9$ levels against the certified 51.

## A golden-density dial and its edge

Let the share of golden vary continuously instead of fixing a cycle. Level $k$ uses golden when $k\alpha+\theta$ crosses an integer on its way to $(k+1)\alpha+\theta$, and plastic otherwise. This is the rotation word of slope $\alpha$ and phase $\theta$; $\alpha=1/\phi^2$ gives the Fibonacci word. The example takes $\alpha$ and $\theta$ as exact multiples of $2^{-48}$, so every letter is computed exactly. For irrational $\alpha$ the tower does not settle into a cycle. Its stability reading is the Lyapunov exponent $\lambda(\alpha)$, the mean of $\ln\left|\ln b_k\,y_{k+1}\right|$ along the orbit: the per-level multiplier averaged in logarithm. For a cycle it reduces to $\frac1n\ln\left|\prod\ln y_i\right|$.

| $\alpha$ | $\lambda(\alpha)$ over 200,000 levels |
|---|---|
| 0 | $-0.834675211$ |
| 0.1 | $-0.721064712$ |
| 0.2 | $-0.604915177$ |
| 0.3 | $-0.474053023$ |
| $1/\phi^2$ | $-0.340902096$ |
| 0.4 | $-0.306649625$ |
| 0.45 | $-0.180545972$ |
| 0.47 | $-0.098244607$ |

These are binary64 runs, and settling along an irrational word is not certified. At $\alpha=0$ the value equals $\ln$ of plastic's certified multiplier, $\ln 0.4340154\ldots=-0.834675211$.

**The dial has a sharp edge.** Bisection between a word that stays below 100 for $N$ levels and one that passes 100 within them brackets an edge. A word that escapes within $N$ levels also escapes within $10N$, so the bracket can only fall as the cap grows, and it does. The table gives the escaped end at each cap:

| Phase $\theta$ | $N=10^5$ | $N=10^6$ | $N=10^7$ | Limit $\alpha_\infty$ |
|---|---|---|---|---|
| 0 | $0.4786967675$ | $0.4786967444$ | $0.4786967421$ | $0.478696741855$ |
| 0.37 | $0.4786967513$ | $0.4786967428$ | $0.4786967420$ | $0.478696741859$ |
| 0.81 | $0.4786967626$ | $0.4786967439$ | $0.4786967421$ | $0.478696741855$ |

The spread across phases is $1.6\times10^{-8}$, $1.6\times10^{-9}$ and $1.6\times10^{-10}$ at the three caps. Fitting the observed escape delay $K/\varepsilon$ gives the extrapolation $(10\,\alpha(10^7)-\alpha(10^6))/9$. The three extrapolations agree within $4\times10^{-12}$, giving the numerical estimate $\alpha_\infty\approx0.4786967419$. The bracket widths measure bisection precision at finite caps, not the error of this extrapolation.

**What is certified:** the example prints the exact numerator of the phase-zero word obtained by rounding the estimated edge plus $10^{-6}$ to a multiple of $2^{-48}$. Its first 5951 levels are below 100 and level 5952 is above. The check encloses each base by signs of its cubic, computes $\ln b$ by the positive series for $2\operatorname{atanh}((b-1)/(b+1))$, and halves the argument of $\exp$ until it is at most one. Both series include an explicit remainder bound; basic arithmetic and the squarings that undo the halving round outward. This certifies the crossing for the printed word, not its distance from an exact infinite-time edge. The longest alternating run in 400,000 levels is 25 on both sides at offsets $\pm10^{-4}$; that statistic alone does not distinguish escape.

**From below, the measured Lyapunov exponent flattens.** Over $10^7$ levels at $\alpha_\infty-\varepsilon$, phase 0:

| $\varepsilon$ | $10^{-2}$ | $10^{-3}$ | $10^{-4}$ | $10^{-5}$ | $10^{-6}$ | $10^{-7}$ | $10^{-8}$ | $10^{-9}$ | $10^{-10}$ |
|---|---|---|---|---|---|---|---|---|---|
| $\lambda$ | $-0.1053649$ | $-0.0331644$ | $-0.0104289$ | $-0.0032933$ | $-0.0010336$ | $-0.0004229$ | $-0.0003434$ | $-0.0003354$ | $-0.0003347$ |
| $\lambda/\sqrt\varepsilon$ | $-1.0536$ | $-1.0488$ | $-1.0429$ | $-1.0414$ | $-1.0336$ | $-1.3374$ | $-3.4343$ | $-10.6063$ | $-33.4727$ |

Down to $\varepsilon=10^{-6}$, $\lambda\approx-1.04\sqrt\varepsilon$, the square root a fold would give. Closer in, the sampled exponents level off near $-3.347\times10^{-4}$, matching the [certified cycle at 191/399](#a-certified-cycle-at-191399) to within $10^{-7}$ per level at the closest sample. The distance estimate $\varepsilon\approx(\lambda/1.04)^2$ holds only for the sampled square-root window.

**Escape follows a square root, then a wait.** Past the edge, the escape height $h$ at $\alpha_\infty+\varepsilon$, phase 0, is:

| $\varepsilon$ | $10^{-2}$ | $3\cdot10^{-3}$ | $10^{-3}$ | $3\cdot10^{-4}$ | $10^{-4}$ | $3\cdot10^{-5}$ | $10^{-5}$ | $3\cdot10^{-6}$ | $10^{-6}$ |
|---|---|---|---|---|---|---|---|---|---|
| $h$ | 46 | 111 | 182 | 351 | 631 | 1225 | 1856 | 3592 | 5952 |
| $h\sqrt\varepsilon$ | 4.600 | 6.080 | 5.755 | 6.079 | 6.310 | 6.710 | 5.869 | 6.222 | 5.952 |

Over this range the least-squares slope of $\ln h$ against $\ln\varepsilon$ is $-0.5181$, the saddle-node exponent $-1/2$. The prefactor scatters between about 4.6 and 6.7, because escape must wait for a stretch of the quasi-periodic word that pushes the tower through. Closer to the edge the square root gives way:

| $\varepsilon$ | $10^{-7}$ | $3\cdot10^{-8}$ | $10^{-8}$ | $3\cdot10^{-9}$ | $10^{-9}$ |
|---|---|---|---|---|---|
| $h$, phase 0 | 27085 | 85738 | 252520 | 837055 | 2504476 |
| $h\varepsilon$, phase 0 | $2.708\times10^{-3}$ | $2.572\times10^{-3}$ | $2.525\times10^{-3}$ | $2.511\times10^{-3}$ | $2.504\times10^{-3}$ |
| $h$, phase 0.37 | 11454 | 32923 | 94768 | 311026 | 927880 |
| $h\varepsilon$, phase 0.37 | $1.145\times10^{-3}$ | $9.877\times10^{-4}$ | $9.477\times10^{-4}$ | $9.331\times10^{-4}$ | $9.279\times10^{-4}$ |

Here escape waits about $K/\varepsilon$ levels, with $K$ near $2.5\times10^{-3}$ at phase 0 and $9.3\times10^{-4}$ at phase 0.37. Both values follow from the [rational word at 191/399](#a-certified-cycle-at-191399): $K(\theta)=(1-\{399\theta\})/399$, which gives $1/399$ at phase 0 and $0.37/399=9.27\times10^{-4}$ at phase 0.37. At phase 0 the two fitted laws meet where $6/\sqrt\varepsilon=K/\varepsilon$, near $\varepsilon\approx2\times10^{-7}$.

So the escape count works like a standard candle in two ranges. From about $10^{-6}$ to $10^{-2}$ past the edge, it reads $\varepsilon\approx(6/h)^2$ to within the scatter, and the single tower's closed-form $C$ calibrates the method exactly. Nearer the edge it reads $\varepsilon\approx K(\theta)/h$, with $K(\theta)$ from the word's phase, not fitted.

### A certified cycle at 191/399

The extrapolated boundary differs from $191/399=[0;2,11,4,4]$ by about $1.6\times10^{-12}$. The spread of the three phase extrapolations is about $4\times10^{-12}$; that spread is not an error bound on the infinite-time boundary. The following checks establish what happens at the rational candidate and on neighboring inputs, not that the boundary is exactly rational.

- **The tower settles at 191/399.** Exact integer floor differences give the repeating 399-letter word. The interval lap certifies that its tower settles into a 399-cycle with multiplier $0.8749635574\pm2.7\times10^{-9}$. Its logarithm per level is $-3.3476952\times10^{-4}$, compared with $-3.3472666\times10^{-4}$ measured at $\alpha_\infty-10^{-10}$.
- **Its Farey neighbours split.** $191/399$ lies between $146/305$ and $45/94$, with $191\cdot305-146\cdot399=1$ and $45\cdot399-191\cdot94=1$. The 305-cycle settles, certified, with exponent $-3.011\times10^{-3}$ per level. The 94-periodic tower escapes at certified height 1225.
- **Escape follows a change in the word.** Unlike the exact rational cycle, these runs round $191/399+\varepsilon$ and the phase $\theta$ to the nearest multiples of $2^{-48}$. Both heights count levels from one: the first letter differing from its predecessor 399 levels earlier, and the first iterate above 100.

**When the word first changes.** At density $191/399$ the points $\theta+k\cdot191/399$ mod 1 lie on the lattice $\theta+j/399$. The lattice point closest below an integer is $K(\theta)=(1-\{399\theta\})/399$ short of it, or $1/399$ when $399\theta$ is a whole number. The extra density raises the point at level $m$ by $m\varepsilon$, and 399 levels later the letter changes exactly when that point lies within $399\varepsilon$ of the integer. The closest lattice point recurs every 399 levels and is the first to come that close. So the first changed height lies in $[K(\theta)/\varepsilon,\,K(\theta)/\varepsilon+399)$. The example computes $K(\theta)/\varepsilon$ exactly from the rounded integers and checks this window at every row:

| Phase | $\varepsilon$ | $K(\theta)/\varepsilon$ | First break of period 399 | Escape | Delay |
|---|---|---|---|---|---|
| 0 | $10^{-7}$ | 25062.7 | 25231 | 27085 | 1854 |
| 0 | $10^{-8}$ | 250626.5 | 250666 | 252520 | 1854 |
| 0 | $10^{-9}$ | 2506263.2 | 2506612 | 2508466 | 1854 |
| 0.37 | $10^{-7}$ | 9273.2 | 9523 | 11454 | 1931 |
| 0.37 | $10^{-8}$ | 92731.8 | 92914 | 94768 | 1854 |
| 0.37 | $10^{-9}$ | 927317.4 | 927622 | 929476 | 1854 |
| 0.5 | $10^{-7}$ | 12531.3 | 12815 | 14693 | 1878 |
| 0.5 | $10^{-8}$ | 125313.3 | 125333 | 127187 | 1854 |
| 0.5 | $10^{-9}$ | 1253131.6 | 1253306 | 1255160 | 1854 |
| 0.81 | $10^{-7}$ | 20300.8 | 20481 | 22337 | 1856 |
| 0.81 | $10^{-8}$ | 203007.5 | 203223 | 205077 | 1854 |
| 0.81 | $10^{-9}$ | 2030073.2 | 2030244 | 2032098 | 1854 |

The window is exact. The delays are measured: at $10^{-8}$ and $10^{-9}$ every sampled phase escapes 1854 levels after its break, and at $10^{-7}$ the delay varies from 1854 to 1931. This supports the wait-time interpretation on these words. It does not establish that every smaller positive perturbation escapes, or that the delay stays fixed.

**No pinching in the sampled windows.** A forced system can have attracting and repelling curves that approach on a sparse set, a route to strange non-chaotic attractors ([Grebogi, Ott, Pelikan and Yorke](https://doi.org/10.1016/0167-2789%2884%2990282-3); [Ditto et al., experiment](https://doi.org/10.1103/PhysRevLett.65.533)). To check for that signature, the example iterates forward from 1 and backward by $y_k=\ln y_{k+1}/\ln b_k$ from 100 along the same word. Over $2\times10^6$ levels at $\alpha_\infty-\varepsilon$, phase 0, their gap is:

| $\varepsilon$ | $10^{-2}$ | $10^{-3}$ | $10^{-4}$ | $10^{-5}$ | $10^{-6}$ | $10^{-7}$ | $10^{-8}$ | $10^{-9}$ |
|---|---|---|---|---|---|---|---|---|
| least gap | $0.3710$ | $0.1041$ | $0.02774$ | $8.273\times10^{-3}$ | $2.375\times10^{-3}$ | $9.104\times10^{-4}$ | $8.933\times10^{-4}$ | $8.933\times10^{-4}$ |
| mean gap (two significant figures) | $0.59$ | $0.19$ | $0.059$ | $0.019$ | $0.0058$ | $0.0024$ | $0.0019$ | $0.0019$ |
| mean gap$/\sqrt\varepsilon$ | 5.863 | 5.879 | 5.867 | 5.866 | 5.824 | 7.534 | 19.36 | 59.66 |

The mean gap scales approximately as $5.86\sqrt\varepsilon$ down to $10^{-6}$, then decreases more slowly. At $\varepsilon=10^{-9}$ the least gap is $8.9332\times10^{-4}$ over the $10^5$, $10^6$ and $10^7$ level windows at phases 0, 0.37 and 0.81. None of the longer sampled windows reveals a closer approach at the reported precision. These finite orbits provide no uniform lower bound over phases, times or densities.

## What transfers to Morph

Nothing in the library changes. The example starts from `morph::cubic` station factors and certifies each station by a sign change of its own cubic. It certifies each settled tower by a lap that maps a widened enclosure strictly into itself with derivative below one in size. Whether a fold-distance reading by escape height is useful to a sensor has not been tested.

### Reproduce

```sh
cargo run --locked --release --example towers
cargo test --locked --example towers
```
