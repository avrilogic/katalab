#include <string>
#include <vector>

#include <algorithm>

long long best_circle(std::vector<long long> visitors) {
	const std::size_t n = visitors.size();
	if (n == 1) {
		return visitors[0];
	}
	long long best = 0;
	for (std::size_t cut = 0; cut < n; cut++) {
		long long take = 0, skip = 0;
		for (std::size_t k = 1; k < n; k++) {
			long long t = skip + visitors[(cut + k) % n];
			skip = std::max(take, skip);
			take = t;
		}
		best = std::max({best, take, skip});
	}
	return best;
}
