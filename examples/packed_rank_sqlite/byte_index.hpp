// The finite search key used in the SQLite experiment. All inputs are three bytes.
// Half uses the same ordering as the morphic key and rounds ties upward.
#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>

namespace morph_bench {

enum class Weights { morphic, half };

constexpr int byte_values = 256;
constexpr int byte_max = byte_values - 1;

class Codec {
    using Key = std::uint32_t;
    static constexpr unsigned cells = byte_values;
    static constexpr unsigned pairs = cells * cells;

    // For a positive gap d, its rounded contribution reaches k iff the share
    // exceeds (2k-1)/(2d). The two irrational shares are the unique roots on
    // [0,1] of x*x-3*x+1 and (1-x)^3-x*x. Both polynomials decrease there.
    static int rounded_shift(int gap, Weights weights, bool golden_child) {
        if (weights == Weights::half) {
            return (gap + 2 * byte_max + 1) / 2 - byte_max;  // round negative ties up too
        }
        const int denominator = 2 * (gap < 0 ? -gap : gap);
        int k = 0;
        for (int numerator = 1; numerator < denominator; numerator += 2) {
            const int rest = denominator - numerator;
            const int polynomial = golden_child
                ? numerator * numerator - 3 * numerator * denominator + denominator * denominator
                : rest * rest * rest - numerator * numerator * denominator;
            if (polynomial < 0) break;
            ++k;
        }
        return gap < 0 ? -k : k;
    }

    std::array<std::int16_t, 2 * byte_max + 1> child_shift_{};
    std::array<std::int16_t, 2 * byte_max + 1> parent_shift_{};
    std::array<std::int16_t, cells> first_detail_{};
    std::array<Key, cells + 1> parent_offsets_{};
    std::array<Key, pairs> start_for_pair_{};
    std::array<Key, pairs + 1> block_start_{};
    std::array<std::uint16_t, pairs> block_pair_{};
    // Jump to the block containing the first key of each 256-key page.
    std::array<std::uint16_t, pairs> page_block_{};

    unsigned block_for(Key key) const {
        unsigned block = page_block_[key >> 8];
        while (block_start_[block + 1] <= key) ++block;
        return block;
    }

    Key restore(Key key, unsigned block) const {
        const unsigned pair = block_pair_[block];
        const int mean = pair >> 8;
        const int detail = first_detail_[mean] + static_cast<int>(key - block_start_[block]);
        const int right = mean - child_shift_[detail + byte_max];
        return (Key(right + detail) << 16) | (Key(right) << 8) | (pair & byte_max);
    }

public:
    explicit Codec(Weights weights) {
        for (int d = -byte_max; d <= byte_max; ++d) {
            child_shift_[d + byte_max] = rounded_shift(d, weights, true);
            parent_shift_[d + byte_max] = rounded_shift(d, weights, false);
        }
        std::array<unsigned, cells> child_sizes{};
        for (int detail = -byte_max; detail <= byte_max; ++detail) {
            int shift = child_shift_[detail + byte_max];
            int first = std::max(0, -detail) + shift;
            int last = std::min(byte_max, byte_max - detail) + shift;
            for (int mean = first; mean <= last; ++mean) {
                if (child_sizes[mean] == 0) first_detail_[mean] = detail;
                ++child_sizes[mean];
            }
        }

        Key next = 0;
        unsigned block = 0;
        for (unsigned parent = 0; parent < cells; ++parent) {
            parent_offsets_[parent] = next;
            for (int detail = -byte_max; detail <= byte_max; ++detail) {
                int third = static_cast<int>(parent) - parent_shift_[detail + byte_max];
                int child = third + detail;
                if (third < 0 || third > byte_max || child < 0 || child > byte_max) continue;
                unsigned pair = (unsigned(child) << 8) | unsigned(third);
                start_for_pair_[pair] = next;
                block_pair_[block] = static_cast<std::uint16_t>(pair);
                block_start_[block++] = next;
                next += child_sizes[child];
            }
        }
        block_start_[block] = parent_offsets_[cells] = next;
        block = 0;
        for (unsigned page = 0; page < pairs; ++page) {
            while (block_start_[block + 1] <= (page << 8)) ++block;
            page_block_[page] = static_cast<std::uint16_t>(block);
        }
    }

    // Precondition for the hot path: raw and packed words are in [0, 2^24).
    unsigned child(Key raw) const {
        const int left = raw >> 16, right = (raw >> 8) & byte_max;
        return right + child_shift_[left - right + byte_max];
    }

    unsigned parent(int mean, int third) const {
        return third + parent_shift_[mean - third + byte_max];
    }

    Key pack(Key raw) const {
        const int left = raw >> 16, right = (raw >> 8) & byte_max, third = raw & byte_max;
        const int detail = left - right;
        const int mean = child(raw);
        return start_for_pair_[(mean << 8) | third] + (detail - first_detail_[mean]);
    }

    unsigned summary(Key raw) const {
        return parent(child(raw), raw & byte_max);
    }

    Key begin(unsigned parent) const { return parent_offsets_[parent]; }
    Key unpack(Key key) const { return restore(key, block_for(key)); }
    std::size_t bytes() const { return sizeof(*this); }

    // Consecutive keys usually share a coarse block. Keep its decoded fields
    // between rows. Gaps and out-of-order reads still use the page directory.
    class Cursor {
        const Codec& codec_;
        Key first_ = 0, end_ = 0;
        unsigned block_ = 0, third_ = 0;
        int mean_ = 0, first_detail_ = 0;

    public:
        explicit Cursor(const Codec& codec) : codec_(codec) {}

        Key unpack(Key key) {
            if (key < first_ || key >= end_) {
                block_ = (end_ && key == end_) ? block_ + 1 : codec_.block_for(key);
                first_ = codec_.block_start_[block_];
                end_ = codec_.block_start_[block_ + 1];
                const unsigned pair = codec_.block_pair_[block_];
                mean_ = pair >> 8;
                third_ = pair & byte_max;
                first_detail_ = codec_.first_detail_[mean_];
            }
            const int detail = first_detail_ + static_cast<int>(key - first_);
            const int right = mean_ - codec_.child_shift_[detail + byte_max];
            return (Key(right + detail) << 16) | (Key(right) << 8) | third_;
        }
    };

    Cursor cursor() const { return Cursor(*this); }
};

}  // namespace morph_bench
