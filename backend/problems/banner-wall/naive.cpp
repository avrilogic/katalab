#include <string>
#include <vector>

#include <algorithm>

long long largest_banner(std::vector<long long> heights) {
	long long best = 0;
	for (std::size_t i = 0; i < heights.size(); i++) {
		long long lowest = heights[i];
		for (std::size_t j = i; j < heights.size(); j++) {
			lowest = std::min(lowest, heights[j]);
			best = std::max(best, lowest * static_cast<long long>(j - i + 1));
		}
	}
	return best;
}
