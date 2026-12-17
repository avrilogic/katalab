#include <string>
#include <vector>

#include <algorithm>

static long long ways(const std::string &r, std::size_t i) {
	if (i == r.size()) {
		return 1;
	}
	long long total = 0;
	for (std::size_t j = i + 1; j <= r.size(); j++) {
		auto first = r.begin() + static_cast<std::ptrdiff_t>(i), last = r.begin() + static_cast<std::ptrdiff_t>(j);
		if (std::equal(first, last, std::make_reverse_iterator(last))) {
			total += ways(r, j);
		}
	}
	return total;
}

long long mirror_cuts(std::string ribbon) {
	return ways(ribbon, 0);
}
