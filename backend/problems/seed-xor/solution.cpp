#include <string>
#include <vector>

#include <algorithm>
#include <array>
#include <cstdint>

long long widest_xor(std::vector<long long> seeds) {
	constexpr int bits = 40;
	std::vector<std::array<std::uint32_t, 2>> next(1); // 0 is the root and means "none"
	next.reserve(seeds.size() * bits + 1);
	long long best = 0;
	for (std::size_t i = 0; i < seeds.size(); i++) {
		const long long s = seeds[i];
		if (i > 0) {
			std::uint32_t node = 0;
			long long got = 0;
			for (int bit = bits - 1; bit >= 0; bit--) {
				const auto want = static_cast<std::size_t>(((s >> bit) & 1) ^ 1);
				if (next[node][want] != 0) {
					got |= 1LL << bit;
					node = next[node][want];
				} else {
					node = next[node][want ^ 1];
				}
			}
			best = std::max(best, got);
		}
		std::uint32_t node = 0;
		for (int bit = bits - 1; bit >= 0; bit--) {
			const auto b = static_cast<std::size_t>((s >> bit) & 1);
			if (next[node][b] == 0) {
				next[node][b] = static_cast<std::uint32_t>(next.size());
				next.push_back({});
			}
			node = next[node][b];
		}
	}
	return best;
}
