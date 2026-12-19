// Read the same three-byte values first as summaries, then as reversible keys.
#include "byte_index.hpp"

#include <array>
#include <cstdint>
#include <iostream>

static void print_bytes(std::uint32_t value) {
    std::cout << '(' << (value >> 16) << ", " << ((value >> 8) & 255) << ", " << (value & 255) << ')';
}

int main() {
    const morph_bench::Codec codec(morph_bench::Weights::morphic);
    // In raw order the middle sample separates the two matching samples.
    constexpr std::array<std::uint32_t, 3> rows{0x7f81dc, 0x808080, 0xb4b4b4};
    constexpr unsigned target = 180;
    const auto begin = codec.begin(target), end = codec.begin(target + 1);
    std::cout << "If all you receive is the rounded parent, which sample was it?\n";
    for (auto raw : rows) {
        print_bytes(raw);
        std::cout << " -> parent " << codec.summary(raw) << '\n';
    }
    std::cout << "Values with parent " << target << ": " << end - begin << " in the full three-byte domain.\n";
    std::cout << "Keep the packed rank instead. Scan [" << begin << ", " << end << ") and decode:\n";
    for (auto raw : rows) {
        const auto key = codec.pack(raw);
        const auto hit = begin <= key && key < end;
        if (hit != (raw != rows[1]) || hit != (codec.summary(raw) == target) || codec.unpack(key) != raw)
            return 1;
        std::cout << "  key " << key;
        if (hit) {
            std::cout << " -> match -> ";
            print_bytes(codec.unpack(key));
        } else {
            std::cout << " -> outside the interval";
        }
        std::cout << '\n';
    }

    const morph_bench::Codec halves(morph_bench::Weights::half);
    const auto show = [&](const morph_bench::Codec& decoder, unsigned key) {
        const auto raw = decoder.unpack(key);
        const auto parent = decoder.summary(raw);
        std::cout << "  ends [" << decoder.begin(1) << ", " << decoder.begin(2)
                  << "], key " << key << " -> parent " << parent
                  << ", offset " << key - decoder.begin(parent) << " -> ";
        print_bytes(raw);
        std::cout << " -> golden/plastic " << codec.summary(raw)
                  << ", halves " << halves.summary(raw) << '\n';
    };
    std::cout << "Read with golden/plastic, then change the query:\n";
    constexpr unsigned shared_rank = 14, gap_rank = 15;
    for (unsigned key : {shared_rank, gap_rank, gap_rank + 1}) show(codec, key);
    std::cout << "Change the decoder instead:\n";
    show(halves, shared_rank);

    std::cout << "Two old matches. How many still match parent 1 under halves?\n";
    for (unsigned second : {gap_rank, gap_rank + 1}) {
        const auto matches = (halves.summary(codec.unpack(shared_rank)) == 1)
                           + (halves.summary(codec.unpack(second)) == 1);
        if (matches != 2 - (second == gap_rank)) return 1;
        std::cout << "  keys 14 and " << second << " -> " << matches << '\n';
    }
}
