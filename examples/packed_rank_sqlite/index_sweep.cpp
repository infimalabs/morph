// c++ -O3 -std=c++17 examples/packed_rank_sqlite/index_sweep.cpp -o /tmp/morph-sweep
// /tmp/morph-sweep
#include <algorithm>
#include <array>
#include <cmath>
#include <iostream>
#include <numeric>
#include <stdexcept>
#include <vector>

namespace {
constexpr int alphabet = 256, last_byte = alphabet - 1, target = 180;
constexpr int max_denominator = 2 * last_byte;

void require(bool ok, const char *why) {
    if (!ok) throw std::runtime_error(why);
}

// Even pieces are exact weights, odd pieces are the open stretches between
// them. A toggle names the first piece with the new answer for this row.
struct Weight { int n, d; };
struct Dial {
    int point[max_denominator + 1][max_denominator + 1]{};
    std::vector<Weight> weight;

    Dial() {
        std::vector<Weight> ties;
        for (int d = 2; d <= max_denominator; d += 2)
            for (int n = 1; n < d; n += 2)
                if (std::gcd(n, d) == 1) ties.push_back({n, d});
        std::sort(ties.begin(), ties.end(), [](Weight x, Weight y) {
            return x.n * y.d < y.n * x.d;
        });
        ties.push_back({1, 1});
        weight.push_back({0, 1});
        for (auto [n, d] : ties) {
            auto [p, q] = weight.back();
            weight.push_back({p + n, q + d}); // mediant, strictly inside
            for (int k = 1; k * d <= max_denominator; ++k) point[k*n][k*d] = int(weight.size());
            weight.push_back({n, d});
        }
    }
    int last() const { return int(weight.size()) - 1; }
};
const Dial dial;
using Edges = std::vector<int>;

int parent(int a, int b, int c, int piece) {
    const auto [p, q] = dial.weight[piece];
    const int h = (2 * (p*a + (q-p)*b) + q) / (2*q);
    return (2 * ((q-p)*h + p*c) + q) / (2*q);
}

// Control: walk each child plateau once for ALL targets. On its interior
// the parent crosses consecutive half-integers. At the cut read both phases.
void walk(int a, int b, int c, std::array<Edges, alphabet> &edges) {
    int y = b;
    auto change = [&](int next, int piece) {
        if (next == y) return;
        edges[y].push_back(piece);
        edges[next].push_back(piece);
        y = next;
    };
    const int d = std::abs(a-b);
    for (int k = 0; k <= d; ++k) {
        const int h = b + (a < b ? -k : k);
        const int cut = k < d ? dial.point[2*k+1][2*d] : dial.last() + 1;
        const int end = parent(a, b, c, cut-1);
        while (y != end) {
            const int next = y + (y < end ? 1 : -1);
            const int point = dial.point[std::abs(2*h-y-next)][2*std::abs(h-c)];
            change(next, point + (h > c));
        }
        if (k < d) {
            change(parent(a, b, c, cut), cut);
            change(parent(a, b, c, cut+1), cut+1);
        }
    }
}

struct Interval {
    int lo, hi;
    bool empty() const { return hi < lo; }
    template<class Emit> void except(Interval other, Emit emit) const {
        for (int k = lo; k <= hi; ++k) {
            if (other.lo <= k && k <= other.hi) k = other.hi;
            else emit(k);
        }
    }
};

// Cuts k in [0,d) with (2d-2k-1)(B+k) >= level. Complete the square;
// only the integer part of the root enters either endpoint.
Interval above(int d, int B, int level) {
    const int sum = 2*d-1 + 2*B, diff = 2*d-1 - 2*B;
    const int disc = sum*sum - 8*level;
    if (disc < 0) return {0, -1};
    const int r = int(std::sqrt(disc));
    require(r*r <= disc && disc < (r+1)*(r+1), "inexact integer root");
    return {(std::max(0, diff-r) + 3)/4, diff+r < 0 ? -1 : std::min(d-1, (diff+r)/4)};
}

// One target: solve at the two edges of its rounding band. In signed
// coordinates every child jump goes up. The plateau slope at a crossing
// has sign opposite to q, so only one direction can cross inside it.
void crossings(int a, int b, int c, int target, Edges &out) {
    const int d = std::abs(a-b), s = a < b ? -1 : 1;
    const int B = s*(b-c), r = s*(target-c);
    for (int q : {2*r-1, 2*r+1}) {
        // The tie belongs to the higher child. The other side uses its
        // one-sided limit. Add one to make an integer comparison strict.
        const auto before = above(d, B, q*d + (s < 0 || q < 0));
        const auto after = above(d, B+1, q*d + (s < 0 && q > 0));
        after.except(before, [&](int k) {
            out.push_back(dial.point[2*k+1][2*d] + (s < 0));
        });

        // Line up the two ends of each plateau, including w=0 and w=1.
        Interval start{after.lo+1, after.hi+1}, end = before;
        if (2*B > q) start = {0, start.empty() ? 0 : start.hi};
        if (q < 0) end = {end.empty() ? d : end.lo, d};
        auto linear = [&](int k) {
            const int den = 2*(B+k);
            out.push_back(dial.point[std::abs(den-q)][std::abs(den)] + (s*q > 0));
        };
        if (q > 0) start.except(end, linear);
        else end.except(start, linear);
    }
    std::sort(out.begin(), out.end());
}

// Of all intervals ending on piece j only the latest start matters.
// The intervals forcing successive choices are disjoint lower witnesses.
std::vector<int> schedule(const std::vector<int> &latest) {
    std::vector<int> chosen;
    int last = -1;
    for (int j = 0; j <= dial.last(); ++j) {
        if (latest[j] <= last) continue;
        require(latest[j] <= j, "empty demand");
        chosen.push_back(j);
        last = j;
    }
    // Check coverage in reverse, including an open stretch as one piece.
    auto next = chosen.rbegin();
    for (int j = dial.last(); j >= 0; --j) {
        if (next != chosen.rend() && *next > j) ++next;
        require(latest[j] < 0 || (next != chosen.rend() && *next >= latest[j]), "missed visit");
    }
    return chosen;
}

struct Survey {
    struct Batch { int enter = 0, leave = 0; };
    std::vector<Batch> batches;
    std::vector<int> hits, both;
    int visits = 0, singletons = 0;

    Survey() : batches(dial.weight.size()), hits(batches.size(), -1), both(hits) {
        both.front() = 0;
        both.back() = dial.last();
    }
    void add(bool live, const Edges &edges) {
        int first = 0;
        auto record = [&](int last) {
            both[last] = std::max(both[last], first);
            if (live) {
                hits[last] = std::max(hits[last], first);
                ++visits;
                singletons += first == last && first % 2 == 0;
            }
        };
        for (int j : edges) {
            record(j-1);
            if (live) ++batches[j].leave;
            else ++batches[j].enter;
            first = j;
            live = !live;
        }
        record(dial.last());
    }
    void report(const char *name, bool full) const {
        constexpr int last_forced = 358, max_complement = 151;
        std::array<bool, max_denominator + 1> forced{};
        int points = 0, changes = 0, nonempty = 0, silent = 0;
        for (int j = 1; j < dial.last(); ++j) {
            const auto [in, out] = batches[j];
            changes += in + out;
            nonempty += in + out != 0;
            silent += in && in == out;
            if (j % 2) continue;
            const auto [p, d] = dial.weight[j];
            if (full) require((hits[j] == j) == (d <= last_forced && p >= d-max_complement), "forced tie set");
            if (hits[j] == j) {
                ++points;
                forced[d] = true;
            }
        }
        for (int d = 1; d <= max_denominator; ++d)
            require(forced[d] == (d % 2 == 0 && d <= last_forced), "forced denominator");
        std::cout << name << ": " << visits << " visits, " << singletons << " singletons at "
                  << points << " weights (denominators 2,4,...,358); " << schedule(hits).size()
                  << " readings, " << schedule(both).size() << " with gaps and endpoints; "
                  << changes << " changes, " << silent << '/' << nonempty << " batches net zero\n";
    }
};
} // namespace

int main() {
    const int mid = dial.point[1][2];
    require(parent(0,1,2,mid-1) == 1 && parent(0,1,2,mid) == 2 && parent(0,1,2,mid+1) == 1,
            "lost isolated two");
    Survey full, sparse;
    int peak = 0, peak180 = 0;
    std::array<Edges, alphabet> direct;
    Edges cuts;
    // Subtract the smallest byte from all bytes AND the target. Nothing
    // outside the byte span can hit. At most one translation gives 180.
    for (int a = 0; a < alphabet; ++a) for (int b = 0; b < alphabet; ++b)
    for (int c = 0; c < alphabet; ++c) {
        if (std::min({a,b,c}) != 0) continue;
        const int top = std::max({a,b,c});
        walk(a, b, c, direct);
        for (int t = 0; t <= top; ++t) {
            cuts.clear();
            crossings(a, b, c, t, cuts);
            require(cuts == direct[t], "walk and quadratic cuts disagree");
            direct[t].clear();
            const int visits = (int(cuts.size()) + (b == t) + (c == t))/2;
            peak = std::max(peak, visits);
            const int shift = target-t;
            if (shift < 0 || shift+top > last_byte) continue;
            peak180 = std::max(peak180, visits);
            bool live = b == t;
            for (int j : cuts) {
                require((parent(a,b,c,j-1) == t) == live && (parent(a,b,c,j) == t) != live,
                        "wrong side of tie");
                live = !live;
            }
            require(live == (c == t), "wrong final membership");
            full.add(b == t, cuts);
            const unsigned raw = ((a+shift)<<16) | ((b+shift)<<8) | (c+shift);
            if ((raw * 2654435761u & 0xffffffu) < (1u << 20)) sparse.add(b == t, cuts);
        }
    }
    cuts.clear();
    constexpr int most_visits = 32, most_at_target = 30;
    constexpr int a = 255, b = 111, c = 0, query = 112;
    crossings(a,b,c,query,cuts);
    const int last = dial.point[65][288];
    require(peak == most_visits && cuts.size() == 2 * most_visits &&
            cuts[2 * most_visits - 2] == last && cuts.back() == last+1,
            "last of 32 visits");
    cuts.clear();
    constexpr int first = 10, second = 208, third = 255;
    crossings(first,second,third,target,cuts);
    require(peak180 == most_at_target && cuts.size() == 2 * most_at_target, "30 visits to 180");
    std::cout << "Most visits: " << peak << ", at 180: " << peak180 << '\n';
    full.report("all", true);
    sparse.report("sparse", false);
}
