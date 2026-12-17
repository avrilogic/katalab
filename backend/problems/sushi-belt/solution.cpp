#include <string>
#include <vector>

long long cheapest_plate(std::vector<long long> prices) {
	std::size_t lo = 0, hi = prices.size() - 1;
	while (lo < hi) {
		std::size_t mid = lo + (hi - lo) / 2;
		if (prices[mid] > prices[hi]) {
			lo = mid + 1;
		} else {
			hi = mid;
		}
	}
	return prices[lo];
}
