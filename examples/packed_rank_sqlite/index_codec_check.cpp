// Independent, exhaustive check of the search key. From the repository root:
// c++ -std=c++17 -O3 examples/packed_rank_sqlite/index_codec_check.cpp -o /tmp/morph-codec-check
// /tmp/morph-codec-check
#include "changed_query.hpp"

#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <stdexcept>

using morph_bench::Codec;
using morph_bench::Weights;
using morph_bench::Plan;
using morph_bench::Scan;
using Word = std::uint32_t;
constexpr Word domain = 1u << 24;
constexpr int alphabet = 256, last_byte = alphabet - 1;
constexpr int target = 180;

void require(bool ok, const char* error) {
    if (!ok) throw std::runtime_error(error);
}

// Independent of the header's exact threshold search. Isolate each share
// between consecutive millionths and certify the same round on both endpoints.
constexpr std::int64_t den = 1000000;
using Shifts = std::array<int, 2 * last_byte + 1>;
Shifts reference_shifts(bool golden) {
    const std::int64_t low = golden ? 381966 : 430159;
    auto sign = [golden](std::int64_t n) {
        const auto r = den - n;
        return golden ? n*n - 3*n*den + den*den : r*r*r - n*n*den;
    };
    require(sign(low) > 0 && sign(low+1) < 0, "share isolation failed");
    Shifts shifts{};
    for (int gap = -last_byte; gap <= last_byte; ++gap) {
        auto nearest = [gap](std::int64_t n) {
            return static_cast<int>((alphabet*den + gap*n + den/2)/den) - alphabet;
        };
        require(nearest(low) == nearest(low+1), "inconclusive rounding interval");
        shifts[gap + last_byte] = nearest(low);
    }
    return shifts;
}

// Count consecutive hits in the complete domain, not numerical adjacency
// of the sparse 32-bit clustered keys. Each old parent has its own raw order.
struct Runs {
    Word hits = 0, starts = 0;
    bool first = false, last = false, empty = true;
    void add(bool hit) {
        if (empty) first = hit;
        empty = false;
        hits += hit;
        starts += hit && !last;
        last = hit;
    }
};

// Score coverage from an independent walk, not from the online reader.
// A band [first,170] witnesses the lower bound: the first request in it
// must retain every other answer in the band that lies in its envelope.
struct Waiting {
    static constexpr unsigned last = 170;
    unsigned first;
    int total = 0, band = 0;
    std::array<int, alphabet> left{}, right{}, hits{}, inside{};

    void visit(Word k, unsigned t, morph_bench::Span span, bool present) {
        if (k == span.first) {
            left[t] = total;
            inside[t] = -band;
        }
        if (present) {
            ++total;
            ++hits[t];
            band += first <= t && t <= last;
        }
        if (k + 1 == span.second) {
            right[t] = total;
            inside[t] += band;
        }
    }

    void report(const char *unit) const {
        int delivered = 0, ascending = 0, lower = total;
        std::array<int, alphabet> worst{};
        for (unsigned i = 0; i < hits.size(); ++i) {
            delivered += hits[i];
            ascending = std::max(ascending, right[i] - delivered);
            if (first <= i && i <= last) lower = std::min(lower, inside[i] - hits[i]);
            // Sort any prefix set by target. Only its last interval can
            // cover more than the previous rightmost interval already did.
            worst[i] = right[i] - left[i] - hits[i];
            for (unsigned j = 0; j < i; ++j)
                worst[i] = std::max(worst[i], worst[j] + right[i] -
                                    std::max(right[j], left[i]) - hits[i]);
        }
        require(ascending == lower, "band does not certify ascending order");
        std::cout << "Peak pending " << unit << ": min " << lower << ", max "
                  << *std::max_element(worst.begin(), worst.end()) << '\n';
    }
};

// Six positions fit all 64 possible snapshots into a single mask. Try
// every nonempty set of counts a saved label could mean. The reader may
// pick a different next position after each answer.
void small_repairs() {
    using Worlds = std::uint64_t;
    constexpr int n = 6;
    std::array<Worlds, n> present{};
    std::array<Worlds, n+1> exact{};
    for (int mask = 0; mask < (1 << n); ++mask) {
        int count = 0;
        for (int i = 0; i < n; ++i) if (mask & (1 << i)) {
            present[i] |= Worlds{1} << mask;
            ++count;
        }
        exact[count] |= Worlds{1} << mask;
    }
    auto probes = [&](auto &self, Worlds possible, Worlds yes) -> int {
        if (!(possible & yes) || !(possible & ~yes)) return 0;
        int best = n+1;
        for (auto bit : present) {
            const auto hit = possible & bit, miss = possible & ~bit;
            if (hit && miss)
                best = std::min(best, 1 + std::max(self(self, hit, yes), self(self, miss, yes)));
        }
        return best;
    };
    for (int counts = 1; counts < (1 << (n+1)); ++counts) {
        Worlds possible = 0, yes = 0;
        int first = n, last = 0, open = 0;
        for (int p = 0; p <= n; ++p) if (counts & (1 << p)) {
            possible |= exact[p];
            first = std::min(first, p);
            last = p;
        }
        for (int k = n; k > 0; --k) {
            yes |= exact[k];
            const int cost = probes(probes, possible, yes);
            open += cost > 0;
            if (first < k && k <= last) {
                int i = k-1, j = k;
                while (!(counts & (1 << i))) --i;
                while (!(counts & (1 << j))) ++j;
                require(cost == n+1-(j-i), "wrong adaptive repair cost");
            } else require(cost == 0, "settled threshold needs no probe");
        }
        require(open == last-first, "wrong number of unresolved thresholds");
    }
}

constexpr int labels16 = 1 << 16;

void late_threshold(int n, int hits, int prefix, int tail_hits) {
    small_repairs();
    // Pair counts one stride apart, first two per residue, then next
    // two, etc. Only the final block can have singletons.
    for (int stride = 1; stride <= labels16; ++stride) {
        const int blocks = (n+1)/(2*stride), rest = (n+1)%(2*stride);
        require(blocks*stride + std::min(rest, stride) <= labels16, "label budget");
    }
    const int tail = n+1-labels16;
    constexpr int sparse_matches = 5771;
    require(hits == sparse_matches && hits/2 == (hits-1)/2, "last hit decides high-bit tie");
    require(hits+labels16 <= n, "low bits should leave another possible count");
    // Read the very same tail for either the residue or the prefix count.
    // Even an empty or full prefix must decode without an extra probe.
    for (int p = 0; p <= n; ++p) {
        for (int seen : {std::max(0, p-labels16+1), std::min(tail, p)}) {
            const int low = p % labels16;
            require(seen + (low + labels16 - seen) % labels16 == p, "wrong residue repair");
        }
    }
    require(hits == prefix+tail_hits && tail_hits <= tail && prefix < labels16 &&
            tail_hits + (hits % labels16 + labels16 - tail_hits) % labels16 == hits, "tail repair");
    std::cout << "180: high bits leave " << hits-1 << " or " << hits
              << ", low bits " << hits << " or " << hits+labels16
              << "; prefix " << prefix << " + " << tail_hits << " in " << tail << " tail probes\n";
}

void changed_queries(const Codec &old, const Shifts &golden, const Shifts &plastic) {
    const auto labels = [&](Word raw) {
        const int a = raw >> 16, b = (raw >> 8) & last_byte, c = raw & last_byte;
        const int m = b + golden[a - b + last_byte], h = (a + b + 1) / 2;
        return std::array<int, 4>{c + plastic[m - c + last_byte], c + plastic[h - c + last_byte],
                                  (m + c + 1) / 2, (h + c + 1) / 2};
    };
    std::array<Runs, 4> packed;
    std::array<std::array<Runs, 4>, alphabet> clustered;
    std::array<Plan, alphabet> joined;
    Plan exact;
    const auto ranges = morph_bench::changed_envelopes(old);
    Waiting sparse{113}, full{125};
    int covered181 = 0, stored181 = 0, prefix180 = 0, tail180 = 0;
    auto cursor = old.cursor();
    for (Word k = 0; k < domain; ++k) {
        const auto raw = cursor.unpack(k);
        const auto by_rank = labels(raw), by_raw = labels(k);
        for (unsigned i = 0; i < 4; ++i) {
            packed[i].add(by_rank[i] == target);
            clustered[by_raw[0]][i].add(by_raw[i] == target);
        }
        const unsigned f = by_rank[1];
        require(morph_bench::changed_parent(old, raw) == f, "wrong residual filter");
        constexpr unsigned sparse_stride = 16;
        const bool stored = (raw * 2654435761u & (domain - 1)) < domain / sparse_stride;
        sparse.visit(k, f, ranges[f], stored);
        if (f == target + 1 && k < ranges[target].second) {
            ++covered181;
            stored181 += stored;
        }
        full.visit(k, f, ranges[f], true);
        // Direct scan: bridge one absent position even across a block boundary.
        auto &plan = joined[f];
        if (plan.empty() || plan.back().second + 1 < k) plan.emplace_back(k, k + 1);
        else plan.back().second = k + 1;
        if (f == target) {
            if (full.hits[target] < labels16) prefix180 += stored;
            else tail180 += stored;
            require(k < ranges[target - 1].second || k >= ranges[target + 1].first,
                    "a possible 180 lies outside both neighbors");
            if (exact.empty() || exact.back().second != k) exact.emplace_back(k, k + 1);
            else exact.back().second = k + 1;
        }
    }
    for (unsigned t = 0; t < alphabet; ++t) {
        require(changed_plan(old, t, Scan::bridge_one) == joined[t], "wrong one-gap plan");
        const auto [lo, hi] = ranges[t];
        require(lo == joined[t].front().first && hi == joined[t].back().second,
                "wrong covering endpoints");
        if (t) {
            const auto [a, b] = ranges[t - 1];
            require(a < lo && lo < b && b < hi, "unordered or disjoint neighboring ranges");
        }
    }
    sparse.report("stored rows");
    full.report("possible keys");

    // A threshold fixed before scanning 180 needs only a remaining deficit
    // for 181. Try the actual extension, no more hits and every possible hit.
    const int unread = full.hits[target + 1] - covered181;
    const int added = sparse.hits[target + 1] - stored181;
    constexpr int expected_prefix = 5674, expected_added = 10;
    require(stored181 == expected_prefix && added == expected_added && unread >= added, "partial 181");
    auto deficit = [](int k, int seen, int left) { return std::clamp(k - seen, 0, left + 1); };
    for (int k = 0; k <= full.hits[target + 1] + 1; ++k) {
        const int d = deficit(k, stored181, unread);
        require((d <= added) == (sparse.hits[target + 1] >= k) && (d == 0) == (stored181 >= k) &&
                (d <= unread) == (stored181 + unread >= k),
                "wrong threshold after extension");
    }
    const int n = full.hits[target];
    int bits = 0;
    while ((1 << bits) <= n) ++bits;
    std::cout << "After 179 and 181, bits for 180 (existence, count, identities): "
              << deficit(1, 0, 0) - deficit(1, n, 0) << ' ' << bits << ' ' << n << '\n';
    late_threshold(n, sparse.hits[target], prefix180, tail180);

    require(changed_plan(old, target, Scan::exact) == exact &&
            changed_plan(old, target, Scan::envelope) == Plan{{exact.front().first, exact.back().second}},
            "wrong exact or enclosing plan");
    std::cout << "At 180: change, hits, packed runs, clustered runs\n";
    for (unsigned i = 0; i < 4; ++i) {
        Word hits = 0, runs = 0;
        bool last = false;
        for (const auto &bucket : clustered) {
            const auto &r = bucket[i];
            hits += r.hits;
            runs += r.starts - (last && r.first);
            last = r.last;
        }
        require(hits == packed[i].hits, "old orders disagree on population");
        std::cout << std::array{"none", "first", "last", "both"}[i] << ' ' << hits << ' '
                  << packed[i].starts << ' ' << runs << '\n';
    }
    constexpr Word before = 0xb9b1b4, after = 0xbab1b4;
    require(old.pack(before) + 1 == old.pack(after) &&
            labels(before)[1] == target && labels(after)[1] == target + 1,
            "neighboring first-change split");
    // A third instead of a half permits two consecutive misses in one block.
    constexpr Word third_share_start = 0xc8a8b4;
    const auto start = old.pack(third_share_start);
    for (int i = 0; i < 4; ++i) {
        const auto raw = old.unpack(start + i);
        const int a = raw >> 16, b = (raw >> 8) & last_byte, c = raw & last_byte;
        const int h = (a + 2 * b + 1) / 3;
        require(b + golden[a - b + last_byte] == target && c == target &&
                c + plastic[h - c + last_byte] == (i == 0 || i == 3 ? target : target - 1),
                "third-share gap");
    }
}

// Mix the first two bytes at n/d. Keep the numerator nonnegative even
// when the left byte is smaller: integer division then rounds ties up.
int mix(int a, int b, int n, int d) {
    return (2 * (n * a + (d - n) * b) + d) / (2 * d);
}

void moving_query(const Codec &old, const Shifts &plastic) {
    for (int c : {0, 124, 179, 180, 181, 255}) {
        int lo = alphabet, hi = -1;
        for (int h = 0; h < alphabet; ++h)
            if (old.parent(h, c) == target) {
                lo = std::min(lo, h);
                hi = h;
            }
        for (int a = 0; a < alphabet; ++a) for (int b = 0; b < alphabet; ++b) {
            const int lower = 2 * (lo - b) - 1, upper = 2 * (hi - b) + 1;
            auto check = [&](int n, int d) {
                const int x = 2 * (a - b) * n;
                const bool hit = lower * d <= x && x < upper * d;
                const int h = mix(a, b, n, d);
                require(hit == (c + plastic[h - c + last_byte] == target), "moving child edge");
            };
            check(0, 1);
            check(1, 1);
            for (int edge : {lower, upper}) {
                const int n = a < b ? -edge : edge, d = 2 * std::abs(a - b);
                if (0 < n && n < d)
                    for (int side : {-1, 0, 1}) check(2 * n + side, 2 * d);
            }
        }
    }
    // Same count on either side, but a different packed row. Both hit at the tie.
    constexpr Word rising = 0xb5b4b3, falling = 0xb4b5b3;
    const auto first = old.pack(rising), second = old.pack(falling);
    for (int n : {1, 2, 3}) {
        auto hit = [&](Word k) {
            const auto r = old.unpack(k);
            return old.parent(mix(r >> 16, (r >> 8) & last_byte, n, 4), r & last_byte) == target;
        };
        require(hit(first) == (n >= 2) && hit(second) == (n <= 2), "identity swap");
    }

    // Complementary weights on (181,179,179). In eighths, 6 is both
    // the entry and exit edge: resume after the tie, before its right limit.
    struct Edge { int at; bool after; };
    constexpr Edge changes[] = {{2, false}, {4, true}, {6, false}, {6, true}};
    struct Feed { int next; bool live; };
    auto advance = [&](Feed state, int end) {
        while (state.next < 4) {
            const auto [at, after] = changes[state.next];
            if (end < at || (end == at && after)) break;
            ++state.next;
            state.live = !state.live;
        }
        const int child = mix(target + 1, target - 1, end, 8);
        require(state.live == (mix(child, target - 1, 8 - end, 8) == target), "lost rounded visit");
        return state;
    };
    Feed feed{0, false};
    for (int n = 0; n <= 6; ++n) feed = advance(feed, n);
    require(feed.live && feed.next == 3, "restart at isolated hit");
    const auto resumed = advance(advance(feed, 7), 8);
    const auto skipped = advance({0, false}, 8);
    require(!resumed.live && resumed.next == 4 && skipped.next == 4, "missing withdrawal");
    std::cout << "Complementary mixes: 2 inserts + 2 withdrawals, no endpoint change.\n";
}

int main() {
    const auto golden = reference_shifts(true);
    const auto plastic = reference_shifts(false);
    for (auto weights : {Weights::morphic, Weights::half}) {
        Codec codec(weights);
        if (weights == Weights::morphic) moving_query(codec, plastic);
        auto ascending = codec.cursor(), scattered = codec.cursor();
        unsigned shared = 0, agreed = 0;
        std::array<int,3> previous{-1,0,0};
        std::array<Word, alphabet> populations{};
        for (Word key = 0; key < domain; ++key) {
            const Word raw = ascending.unpack(key);
            require(raw < domain && codec.pack(raw) == key, "round trip failed");
            const int left = raw >> 16, right = (raw >> 8) & last_byte, third = raw & last_byte;
            const int detail = left-right;
            const int mean = right + golden[detail+last_byte];
            const int parent = third + plastic[mean-third+last_byte];
            const int half_child = (left+right+1)/2;
            const int half_parent = (half_child+third+1)/2;
            const int expected = weights == Weights::morphic ? parent : half_parent;
            require(codec.summary(raw) == static_cast<unsigned>(expected), "wrong summary");

            // The reference order sorts first by parent mean, then parent
            // detail, then child detail. Strict increase over every code and
            // an inverse on the entire finite domain proves equality of the
            // two orders without assuming either implementation's offsets.
            const int child = weights == Weights::morphic ? mean : half_child;
            std::array<int,3> tuple{expected, child-third, detail};
            require(previous < tuple, "key disagrees with reference order");
            previous = tuple;
            ++populations[expected];
            agreed += parent == half_parent;
            shared += parent == target && half_parent == target;

            // The same rank can pass both parent checks with different bytes.
            constexpr Word shared_rank = 14, gap_rank = 15;
            if (key == shared_rank) {
                const Word original = weights == Weights::morphic ? 0x010101 : 0x000300;
                require(raw == original && parent == 1 && half_parent == 1,
                        "ambiguous rank changed");
            }
            if (weights == Weights::morphic && (key == gap_rank || key == gap_rank + 1)) {
                require(raw == (key == gap_rank ? 0x020101u : 0x020001u) && parent == 1 &&
                        half_parent == (key == gap_rank ? 2 : 1), "half-mean range gap changed");
            }

            // Odd multiplier permutes the full 24-bit alphabet.
            Word other = (key*120443u + 789u) & (domain-1);
            const Word recovered = scattered.unpack(other);
            require(codec.pack(recovered) == other && codec.unpack(other) == recovered,
                    "cursor seek failed");
        }
        Word next = 0;
        for (unsigned t = 0; t < populations.size(); ++t) {
            require(codec.begin(t) == next, "wrong bin edge");
            next += populations[t];
        }
        require(next == domain && codec.begin(alphabet) == domain, "incomplete partition");
        constexpr unsigned common_hits = 4182, equal_means = 762877;
        require(shared == common_hits && agreed == equal_means, "control predicate changed");
        constexpr Word sample = 0x7f81dc, rank = 14136748, first = 14103270;
        constexpr Word morphic_hits = 90927, half_hits = 87599;
        if (weights == Weights::morphic)
            require(codec.pack(sample) == rank && codec.begin(target) == first &&
                    populations[target] == morphic_hits, "documented golden/plastic example changed");
        else
            require(populations[target] == half_hits, "half-control population changed");
        std::cout << (weights == Weights::morphic ? "golden/plastic" : "half/half")
                  << ": all " << domain << " keys, summaries, reference ranks and 257 edges verified.\n";
        if (weights == Weights::morphic) changed_queries(codec, golden, plastic);
    }
    std::cout << "At 180 both rules select 4,182 identical triples. "
                 "The two rounded means agree on 762,877 of 16,777,216 inputs.\n";
}
