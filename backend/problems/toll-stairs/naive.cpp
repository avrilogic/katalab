#include <string>
#include <vector>

#include <algorithm>
#include <climits>
#include <utility>

long long cheapest_climb(std::vector<long long> tolls) {
	const long long n = static_cast<long long>(tolls.size());
	long long best = LLONG_MAX;
	std::vector<std::pair<long long, long long>> stack{{-1, 0}};
	while (!stack.empty()) {
		auto [at, paid] = stack.back();
		stack.pop_back();
		for (long long step = at + 1; step <= at + 2; step++) {
			if (step >= n) {
				best = std::min(best, paid);
			} else {
				stack.push_back({step, paid + tolls[static_cast<std::size_t>(step)]});
			}
		}
	}
	return best;
}
