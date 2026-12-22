"""Certify two generated tube signs with outward-rounded integer intervals."""

from fractions import Fraction
from math import comb, factorial, isqrt

S = 10**42
ONE = (S, S)
ZERO = (0, 0)


def ceil_div(a, b):
    return -(-a // b)


def add(x, y):
    return x[0] + y[0], x[1] + y[1]


def sub(x, y):
    return x[0] - y[1], x[1] - y[0]


def scale(x, n):
    return x[0] * n, x[1] * n


def mul(x, y):
    products = [a * b for a in x for b in y]
    return min(products) // S, ceil_div(max(products), S)


def inv(x):
    assert x[0] > 0
    return S * S // x[1], ceil_div(S * S, x[0])


def exp(x):
    if x[1] <= 0:
        return inv(exp((-x[1], -x[0]))) if x != ZERO else ONE
    assert x[0] >= 0
    shifts = 0
    while x[1] > S:
        x = x[0] // 2, ceil_div(x[1], 2)
        shifts += 1
    term = total = ONE
    for k in range(1, 61):
        lo, hi = mul(term, x)
        term = lo // k, ceil_div(hi, k)
        total = add(total, term)
    total = total[0], total[1] + ceil_div(3 * S, factorial(61))
    for _ in range(shifts):
        total = mul(total, total)
    return total


def neg(x):
    return -x[1], -x[0]


def power(x, n):
    result = ONE
    for _ in range(n):
        result = mul(result, x)
    return result


def brackets_h(c):
    lo, hi = 0, 2 * S
    while hi - lo > 10_000:
        mid = (lo + hi) // 2
        value = add(exp(neg(mul((mid, mid), c))), exp((-mid, -mid)))
        if value[0] > S:
            lo = mid
        elif value[1] < S:
            hi = mid
        else:
            raise ArithmeticError("grid insufficient to decide the midpoint")
    return lo, hi


def certify():
    b = (2 * S, 2 * S)
    u = isqrt(2 * S * S)
    root2 = (u, u + 1)
    c = u // 2, ceil_div(u + 1, 2)
    r = add(exp(neg(root2)), exp(neg(b)))
    gap = sub(ONE, r)
    assert gap[0] > 0
    length = inv(gap)
    h = brackets_h(c)
    slow = sub(b, h)
    p = exp(neg(mul(h, c)))
    mu = add(mul(p, c), exp(neg(h)))
    limit = mul(b, inv(mul(mul(h, slow), mu)))
    depth = 18
    tail = mul(power(r, depth), length)

    for numerator, denominator, answer in (
        (12, 1, (86453, 86454)), (97, 8, (-271852, -271851))
    ):
        t = numerator * S // denominator
        assert depth * c[0] > t
        z = exp((-2 * t, -2 * t))
        positive, excess = tail, ZERO
        for n in range(depth):
            for k in range(n + 1):
                log_length = add(scale(root2, k), scale(b, n - k))
                ell = exp(neg(log_length))
                weight = comb(n, k)
                positive = add(positive, scale(tuple(map(min, z, ell)), weight))
                excess = add(excess, scale(tuple(map(max, ZERO, sub(ell, z))), weight))
        normalizer = exp(mul(slow, (t, t)))
        readings = [
            scale(sub(mul(normalizer, v), limit), 10**8)
            for v in (positive, sub(length, excess))
        ]
        for lo, hi in readings:
            assert answer[0] * S < lo <= hi < answer[1] * S
        assert max(lo for lo, _ in readings) <= min(hi for _, hi in readings)
        print(f"t={numerator}/{denominator}: 10^8 E0 in {answer} (both routes)")


def lattice_control():
    # Compare clipped lengths with the closed form on integer log scales.
    # The two gaps sum to 1/3 and differ by one whole cost step.
    gaps = (Fraction(1, 12), Fraction(1, 4))
    for k in range(9):
        z = Fraction(1, 4 * 3**k)
        depth = k + 1
        direct = sum(2**n * min(z, g / 3**n) for g in gaps for n in range(depth))
        direct += sum(gaps) * Fraction(2, 3)**depth * 3
        expected = sum(
            g * (4 - Fraction(1, 2**j)) * Fraction(2, 3)**j
            for g, j in zip(gaps, (k - 1, k))
            if j >= 0
        )
        expected += sum(3 * g for g in gaps if g < z)
        assert direct == expected

    # The two lattice subsequence limits lie on opposite sides of 39/10.
    # Their squares are 16 and 8 + 4 sqrt(3), with sqrt(3) < 7/4.
    assert 3 * 16 < 49 and 1500 < 39**2 < 1600
    print("r=(1/3,1/3): subsequence limits sqrt(2)+sqrt(6) < 3.9 < 4")


def rank_control():
    # Costs sqrt(2), 1, and 1 + sqrt(2) have rank two, not three.
    # The last letter and the two orders of the first two coincide in cost.
    weights = {}
    for n in range(3):
        for a in range(n + 1):
            for b in range(n - a + 1):
                c = n - a - b
                key = (a + c, b + c)
                weights[key] = weights.get(key, 0) + comb(n, a) * comb(n - a, b)
    assert weights[(1, 1)] == 3
    print("rank two: one two-coordinate cost receives three prefixes")


if __name__ == "__main__":
    certify()
    lattice_control()
    rank_control()
