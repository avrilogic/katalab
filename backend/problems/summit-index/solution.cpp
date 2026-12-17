#include <string>
#include <vector>

long long summit_index(std::vector<long long> heights) {
	std::size_t lo = 0, hi = heights.size() - 1;
	while (lo < hi) {
		std::size_t mid = lo + (hi - lo) / 2;
		if (heights[mid] < heights[mid + 1]) {
			lo = mid + 1;
		} else {
			hi = mid;
		}
	}
	return static_cast<long long>(lo);
}
