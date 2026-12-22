"""Check fixed-share corrections against forced rows and all small ordered trees."""

from itertools import product
from math import gcd, isqrt


def admissible(r, s, a, b):
    if r == s:
        return a + b <= (6 if r == 1 else 4)
    if r > s:
        return a == 1 or (r, s, a, b) == (2, 1, 2, 3)
    return s == r + 1 and (a, b) == (1, 2)


def reaches(prices, n, copies, k):
    """Does rounding copies*(p*n-1)/g half up reach k before clamping?"""
    r, s, a, b = prices
    u = 2 * copies + (r + s - 1) * (2 * k - 1)
    v = 2 * copies * n
    return r * u < v and (v - r * u)**a * v**(b - a) >= s**a * u**b


def rounded(prices, n, copies, cap):
    lo, hi = 0, cap
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if reaches(prices, n, copies, mid):
            lo = mid
        else:
            hi = mid - 1
    return lo


def cheap_expansions(prices, y):
    r, s, a, b = prices
    d = r + s
    g = d - 1
    if prices == (2, 1, 2, 3):
        return sum((3 * j - isqrt(5 * j * j) - 1) // 2 for j in (y + 1, y + 2))
    if r == s and r > 1:
        j, step = divmod(y, r)
        n = d + g * r * j
        base = rounded(prices, n, 1, j)
        if step and reaches(prices, n + g * r, 1, base + 1):
            return r * base + step
        return r * base
    return rounded(prices, d + g * y, r, y)


def first_miss(prices):
    r, s, a, b = prices
    d = r + s
    g = d - 1
    full = [1] * b  # negative thresholds
    miss = None
    for t in range(50):
        left = full[-a]
        n = r * left + s * full[-b]
        full.append(n)
        y = (n - d) // g
        forced = r * ((left - 1) // g)
        # Only the thresholds on either side of the forced integer matter.
        too_low = forced > 0 and not reaches(prices, n, r, forced)
        too_high = forced < y and reaches(prices, n, r, forced + 1)
        if miss is None and (too_low or too_high):
            miss = t
        if r == s > 1 and a == 1 and b in (2, 3):
            assert y % r == 0 and cheap_expansions(prices, y) == forced
        if prices == (2, 1, 2, 3):
            assert cheap_expansions(prices, y) == forced
        if prices == (3, 2, 2, 3):
            assert 4 * left - n == (-1)**t * (2 * t - 1)
    return miss


def check_grid():
    passed = excluded = 0
    repairs = {}
    for prices in product(range(1, 9), range(1, 9), range(1, 10), range(2, 16)):
        r, s, a, b = prices
        if a >= b or gcd(a, b) != 1:
            continue
        miss = first_miss(prices)
        if not admissible(*prices):
            assert miss is not None, prices
            excluded += 1
        elif miss is None:
            passed += 1
        else:
            repairs[prices] = miss
    assert (passed, excluded) == (412, 3485)
    assert repairs == {(2, 1, 2, 3): 4, **{(m, m, 1, 3): 2 for m in range(3, 9)}}
    print(f"{passed} basic, {len(repairs)} repaired, {excluded} excluded")


def allocations(total, slots):
    if slots == 1:
        yield (total,)
    else:
        for head in range(total + 1):
            for tail in allocations(total - head, slots - 1):
                yield (head, *tail)


def balanced(total, slots):
    q, rem = divmod(total, slots)
    return (q + 1,) * rem + (q,) * (slots - rem)


def check_bills(prices):
    r, s, a, b = prices
    costs = (a,) * r + (b,) * s
    g = len(costs) - 1
    best = [(0, 0)]  # indexed by expansion count, starting with one leaf

    def bill(parts):
        peak = max(c + best[k][0] for c, k in zip(costs, parts))
        total = sum(c * (1 + g * k) + best[k][1] for c, k in zip(costs, parts))
        return peak, total

    for y in range(10):
        u = cheap_expansions(prices, y)
        parts = balanced(u, r) + balanced(y - u, s)
        if y:
            assert all(x >= old for x, old in zip(parts, previous))
        previous = parts
        low_peak = low_total = None
        for cuts in allocations(y, len(costs)):
            peak, total = bill(cuts)
            if low_peak is None or peak < low_peak:
                low_peak = peak
            if low_total is None or total < low_total:
                low_total = total
        assert bill(parts) == (low_peak, low_total), (prices, y, parts)
        best.append((low_peak, low_total))
    return best


if __name__ == "__main__":
    check_grid()
    for family in [(1, 1, 1, 5), (3, 2, 1, 4), (2, 3, 1, 2),
                   (2, 2, 1, 2), (3, 3, 1, 3), (2, 1, 2, 3)]:
        check_bills(family)
    # For three leaves the third label cannot be skipped in a full tree.
    strict = check_bills((2, 1, 1, 100))[1]
    optional = (1, 2, 2)  # two binary forks using just the cheap labels
    assert strict == (100, 102) and (max(optional), sum(optional)) == (2, 5)
    print("all ordered cuts through ten expansions agree; optional children change the bill")
