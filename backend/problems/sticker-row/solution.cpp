#include <string>
#include <vector>

#include <algorithm>
#include <numeric>

long long fewest_stickers(std::vector<long long> points) {
	const std::size_t n = points.size();
	std::vector<long long> give(n, 1);
	for (std::size_t i = 1; i < n; i++) {
		if (points[i] > points[i - 1]) {
			give[i] = give[i - 1] + 1;
		}
	}
	for (std::size_t i = n; i-- > 1;) {
		if (points[i - 1] > points[i]) {
			give[i - 1] = std::max(give[i - 1], give[i] + 1);
		}
	}
	return std::accumulate(give.begin(), give.end(), 0LL);
}
