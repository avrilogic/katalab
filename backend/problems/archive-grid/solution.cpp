#include <string>
#include <vector>

bool has_box(std::vector<std::vector<long long>> shelves, long long wanted) {
	const std::size_t rows = shelves.size(), cols = rows ? shelves[0].size() : 0;
	std::size_t lo = 0, hi = rows * cols;
	while (lo < hi) {
		std::size_t mid = lo + (hi - lo) / 2;
		long long v = shelves[mid / cols][mid % cols];
		if (v == wanted) {
			return true;
		}
		if (v < wanted) {
			lo = mid + 1;
		} else {
			hi = mid;
		}
	}
	return false;
}
