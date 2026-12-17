#include <string>
#include <vector>

#include <algorithm>

long long best_profit(std::vector<long long> prices) {
	long long best = 0, low = prices.empty() ? 0 : prices[0];
	for (long long p : prices) {
		best = std::max(best, p - low);
		low = std::min(low, p);
	}
	return best;
}
