#include <string>
#include <vector>

#include <algorithm>

long long longest_rise(std::vector<long long> points) {
	std::vector<long long> best(points.size(), 1);
	long long most = 0;
	for (std::size_t i = 0; i < points.size(); i++) {
		for (std::size_t j = 0; j < i; j++) {
			if (points[j] < points[i]) {
				best[i] = std::max(best[i], best[j] + 1);
			}
		}
		most = std::max(most, best[i]);
	}
	return most;
}
