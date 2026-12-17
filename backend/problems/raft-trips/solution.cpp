#include <string>
#include <vector>

#include <algorithm>

long long fewest_rafts(std::vector<long long> weights, long long limit) {
	std::ranges::sort(weights);
	long long rafts = 0;
	std::size_t lo = 0, hi = weights.size();
	while (lo < hi) {
		if (lo + 1 < hi && weights[lo] + weights[hi - 1] <= limit) {
			lo++;
		}
		hi--;
		rafts++;
	}
	return rafts;
}
