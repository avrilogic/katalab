#include <string>
#include <vector>

#include <cstdlib>
#include <numeric>

long long count_endings(std::vector<long long> moves, long long target) {
	const long long total = std::accumulate(moves.begin(), moves.end(), 0LL);
	if (std::llabs(target) > total) {
		return 0;
	}
	const long long width = 2 * total + 1;
	std::vector<long long> ways(static_cast<std::size_t>(width), 0);
	ways[static_cast<std::size_t>(total)] = 1;
	for (long long m : moves) {
		std::vector<long long> after(ways.size(), 0);
		for (long long p = 0; p < width; p++) {
			const long long w = ways[static_cast<std::size_t>(p)];
			if (w == 0) {
				continue;
			}
			if (p + m < width) {
				after[static_cast<std::size_t>(p + m)] += w;
			}
			if (p - m >= 0) {
				after[static_cast<std::size_t>(p - m)] += w;
			}
		}
		ways = std::move(after);
	}
	return ways[static_cast<std::size_t>(target + total)];
}
