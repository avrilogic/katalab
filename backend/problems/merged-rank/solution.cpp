#include <string>
#include <vector>

#include <algorithm>

long long kth_fastest(std::vector<long long> first, std::vector<long long> second, long long k) {
	const auto want = static_cast<std::size_t>(k);
	std::size_t lo = want > second.size() ? want - second.size() : 0;
	std::size_t hi = std::min(want, first.size());
	while (lo < hi) {
		std::size_t i = lo + (hi - lo) / 2;
		if (first[i] < second[want - i - 1]) {
			lo = i + 1;
		} else {
			hi = i;
		}
	}
	const std::size_t i = lo, j = want - lo;
	if (i == 0) {
		return second[j - 1];
	}
	if (j == 0) {
		return first[i - 1];
	}
	return std::max(first[i - 1], second[j - 1]);
}
