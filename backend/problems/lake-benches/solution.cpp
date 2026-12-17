#include <string>
#include <vector>

#include <algorithm>

static long long row(std::vector<long long>::const_iterator from, std::vector<long long>::const_iterator to) {
	long long take = 0, skip = 0;
	for (auto it = from; it != to; ++it) {
		long long t = skip + *it;
		skip = std::max(take, skip);
		take = t;
	}
	return std::max(take, skip);
}

long long best_circle(std::vector<long long> visitors) {
	if (visitors.empty()) {
		return 0;
	}
	if (visitors.size() == 1) {
		return visitors[0];
	}
	return std::max(row(visitors.begin() + 1, visitors.end()), row(visitors.begin(), visitors.end() - 1));
}
