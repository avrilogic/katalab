#include <string>
#include <vector>

#include <algorithm>

long long kth_loudest(std::vector<long long> levels, long long k) {
	for (long long round = 1; round < k; round++) {
		auto at = std::max_element(levels.begin(), levels.end());
		*at = levels.back();
		levels.pop_back();
	}
	return *std::max_element(levels.begin(), levels.end());
}
