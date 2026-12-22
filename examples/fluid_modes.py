"""Check the first exposed Fourier coefficients of a transported Euler scalar."""

from collections import defaultdict
from fractions import Fraction

P, Q, R = (1, 0), (0, 2), (0, 1)


def det(k, l):
    return k[0] * l[1] - k[1] * l[0]


def norm2(k):
    return k[0] ** 2 + k[1] ** 2


def taylor_rows(order):
    seed = {}
    for (x, y), amplitude in ((P, 4), (Q, 2), (R, 1)):
        seed[x, y] = seed[-x, -y] = Fraction(amplitude)
    rows = [seed]
    for d in range(order):
        row = defaultdict(Fraction)
        for i in range(d + 1):
            for k, a in rows[i].items():
                for l, b in rows[d - i].items():
                    cross = det(k, l)
                    if cross:
                        m = (k[0] + l[0], k[1] + l[1])
                        row[m] += Fraction(cross, norm2(k)) * a * b
        rows.append({k: v / (d + 1) for k, v in row.items() if v})
    return rows


def interaction(k, l):
    return det(k, l) * (Fraction(1, norm2(k)) - Fraction(1, norm2(l)))


def check(order=6):
    rows = taylor_rows(order)
    c, b = [Fraction(1)], [Fraction(0)]
    for n in range(1, order + 1):
        c.append(interaction(P, (n - 1, 2)) * c[-1] / n)
        if n < order:
            pairs = sum(
                interaction((i, 2), (n - i, 2)) * c[i] * c[n - i]
                for i in range((n + 1) // 2)
            )
            b.append((interaction(P, (n - 1, 4)) * b[-1] + pairs) / (n + 1))

    assert c[1] == Fraction(3, 2) and b[1] == Fraction(-3, 40)
    for series, y, extra, amplitude in ((c, 2, 0, 2), (b, 4, 1, 4)):
        for n, coefficient in enumerate(series):
            first = n + extra
            k = (n, y)
            opposite = (-n, -y)
            for row in rows[:first]:
                assert k not in row and opposite not in row, k
            expected = coefficient * 4**n * amplitude
            assert rows[first].get(k, 0) == expected, k
            assert rows[first].get(opposite, 0) == expected, opposite
    assert all(x > 0 for x in c)
    assert all(x < 0 for x in b[1:])
    print(f"Exact exposed Fourier rows through t^{order}: c1={c[1]}, b1={b[1]}")


if __name__ == "__main__":
    check()
