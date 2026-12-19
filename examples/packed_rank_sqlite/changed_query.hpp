// Ask for a half-weight child and a plastic parent in the original golden/plastic order.
#pragma once

#include "byte_index.hpp"
#include <utility>
#include <vector>

namespace morph_bench {

inline unsigned half_child(std::uint32_t raw) {
    return ((raw >> 16) + ((raw >> 8) & byte_max) + 1) / 2;
}

inline unsigned changed_parent(const Codec &old, std::uint32_t raw) {
    return old.parent(half_child(raw), raw & byte_max);
}

enum class Scan { exact, bridge_one, envelope };
using Span = std::pair<std::uint32_t, std::uint32_t>;  // half open
using Plan = std::vector<Span>;
using Envelopes = std::array<Span, byte_values>;

// Holding c fixed orders pairs by old child, then first-minus-second,
// independently of c. Only the two extreme pairs per new child can set
// an endpoint, so find them once at c = 0.
inline Envelopes changed_envelopes(const Codec &old) {
    Envelopes pairs, ranges;
    constexpr unsigned end = 1u << 24;
    pairs.fill({end, 0});
    ranges.fill({end, 0});
    for (unsigned raw = 0; raw < end; raw += byte_values) {
        auto &[lo, hi] = pairs[half_child(raw)];
        const auto k = old.pack(raw);
        lo = std::min(lo, k);
        hi = std::max(hi, k + 1);
    }
    for (unsigned h = 0; h < pairs.size(); ++h) {
        const auto first = old.unpack(pairs[h].first), last = old.unpack(pairs[h].second - 1);
        for (unsigned c = 0; c < byte_values; ++c) {
            auto &[lo, hi] = ranges[old.parent(h, c)];
            lo = std::min(lo, old.pack(first | c));
            hi = std::max(hi, old.pack(last | c) + 1);
        }
    }
    return ranges;
}

// Distinct requests on one snapshot. Both endpoint lists are increasing.
// An answered neighbor covers a prefix or suffix even if it found no rows.
inline Span unread(const Envelopes &ranges, const std::array<bool, byte_values> &answered, unsigned t) {
    auto [lo, hi] = ranges[t];
    for (unsigned i = t; i > 0; --i)
        if (answered[i - 1]) {
            lo = std::max(lo, ranges[i - 1].second);
            break;
        }
    for (unsigned i = t + 1; i < ranges.size(); ++i)
        if (answered[i]) {
            hi = std::min(hi, ranges[i].first);
            break;
        }
    return {lo, std::max(lo, hi)};
}

// The input spans are sorted and disjoint. Consume each before emitting,
// so the caller can compact the plan in place or start a read immediately.
template<class Emit>
inline void join_gaps(Plan::const_iterator first, Plan::const_iterator last,
                      unsigned gap, Emit emit) {
    while (first != last) {
        auto [lo, hi] = *first++;
        while (first != last && first->first - hi <= gap)
            hi = (first++)->second;
        emit(lo, hi);
    }
}

// No occupancy information. Enumerate sums giving the requested rounded child,
// not the stored rows. Only exact reads need to sort individual matches.
inline Plan changed_plan(const Codec &old, unsigned target, Scan scan) {
    Plan spans;
    constexpr Span empty{1u << 24, 0};
    Span whole = empty;
    for (int c = 0; c < byte_values; ++c) {
        std::array<Span, byte_values> block;
        if (scan == Scan::bridge_one) block.fill(empty);
        for (int h = 0; h < byte_values; ++h) {
            if (old.parent(h, c) != target) continue;
            for (int sum : {2 * h - 1, 2 * h}) {
                for (int a = std::max(0, sum - byte_max); a <= std::min(sum, byte_max); ++a) {
                    const auto raw = (a << 16) | ((sum - a) << 8) | c;
                    const auto k = old.pack(raw);
                    if (scan == Scan::exact) {
                        spans.emplace_back(k, k + 1);
                    } else {
                        auto &span = scan == Scan::envelope ? whole : block[old.child(raw)];
                        span.first = std::min(span.first, k);
                        span.second = std::max(span.second, k + 1);
                    }
                }
            }
        }
        // At fixed (old child, c), hits on each parity are consecutive in
        // steps of two. No gap between hits can contain two misses.
        if (scan == Scan::bridge_one)
            for (auto span : block)
                if (span != empty) spans.push_back(span);
    }
    // (target,target,target) is always a hit.
    if (scan == Scan::envelope) return {whole};
    std::sort(spans.begin(), spans.end());
    const unsigned gap = scan == Scan::bridge_one ? 1 : 0;
    std::size_t n = 0;
    join_gaps(spans.begin(), spans.end(), gap,
              [&](auto lo, auto hi) { spans[n++] = {lo, hi}; });
    spans.resize(n);
    return spans;
}

}  // namespace morph_bench
