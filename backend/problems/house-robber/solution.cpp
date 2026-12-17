#include <string>
#include <vector>

#include <algorithm>

long long best_route(std::vector<long long> donations) {
	long long before = 0, best = 0;
	for (long long d : donations) {
		long long take = before + d;
		before = best;
		best = std::max(best, take);
	}
	return best;
}
