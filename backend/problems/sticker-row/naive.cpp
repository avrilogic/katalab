#include <string>
#include <vector>

#include <numeric>

long long fewest_stickers(std::vector<long long> points) {
	const std::size_t n = points.size();
	std::vector<long long> give(n, 1);
	std::size_t i = 0;
	while (i < n) {
		if (i > 0 && points[i] > points[i - 1] && give[i] <= give[i - 1]) {
			give[i] = give[i - 1] + 1;
			i = 0;
		} else if (i + 1 < n && points[i] > points[i + 1] && give[i] <= give[i + 1]) {
			give[i] = give[i + 1] + 1;
			i = 0;
		} else {
			i++;
		}
	}
	return std::accumulate(give.begin(), give.end(), 0LL);
}
