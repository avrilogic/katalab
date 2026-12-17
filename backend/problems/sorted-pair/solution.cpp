#include <string>
#include <vector>

std::vector<long long> sorted_pair(std::vector<long long> prices, long long budget) {
	if (prices.size() < 2) {
		return {};
	}
	std::size_t i = 0, j = prices.size() - 1;
	while (i < j) {
		long long total = prices[i] + prices[j];
		if (total == budget) {
			return {static_cast<long long>(i), static_cast<long long>(j)};
		}
		if (total < budget) {
			i++;
		} else {
			j--;
		}
	}
	return {};
}
