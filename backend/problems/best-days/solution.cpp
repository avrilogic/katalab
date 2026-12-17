#include <string>
#include <vector>

#include <algorithm>
#include <numeric>

long long best_days(std::vector<long long> balance, long long k) {
	const auto span = static_cast<std::ptrdiff_t>(k);
	long long total = std::accumulate(balance.begin(), balance.begin() + span, 0LL);
	long long best = total;
	for (std::size_t i = static_cast<std::size_t>(span); i < balance.size(); i++) {
		total += balance[i] - balance[i - static_cast<std::size_t>(span)];
		best = std::max(best, total);
	}
	return best;
}
