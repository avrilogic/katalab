#include <string>
#include <vector>

#include <algorithm>

long long splice_cost(std::vector<long long> ropes) {
	long long cost = 0;
	while (ropes.size() > 1) {
		auto a = std::min_element(ropes.begin(), ropes.end());
		long long first = *a;
		*a = ropes.back();
		ropes.pop_back();
		auto b = std::min_element(ropes.begin(), ropes.end());
		*b += first;
		cost += *b;
	}
	return cost;
}
