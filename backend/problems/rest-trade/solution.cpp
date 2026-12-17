#include <string>
#include <vector>

#include <algorithm>

long long best_with_rest(std::vector<long long> prices) {
	if (prices.empty()) {
		return 0;
	}
	long long hold = -prices[0], sold = 0, rest = 0;
	for (std::size_t i = 1; i < prices.size(); i++) {
		const long long h = std::max(hold, rest - prices[i]), s = hold + prices[i];
		rest = std::max(rest, sold);
		hold = h;
		sold = s;
	}
	return std::max(sold, rest);
}
