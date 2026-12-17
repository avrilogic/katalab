#include <string>
#include <vector>

long long best_profit(std::vector<long long> prices) {
	long long best = 0;
	for (std::size_t i = 0; i < prices.size(); i++) {
		for (std::size_t j = i + 1; j < prices.size(); j++) {
			if (prices[j] - prices[i] > best) {
				best = prices[j] - prices[i];
			}
		}
	}
	return best;
}
