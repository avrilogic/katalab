#include <string>
#include <vector>

#include <algorithm>

long long trapped_water(std::vector<long long> stacks) {
	long long water = 0;
	const auto begin = stacks.begin();
	for (auto at = begin; at != stacks.end(); ++at) {
		const long long left = *std::max_element(begin, at + 1);
		const long long right = *std::max_element(at, stacks.end());
		water += std::min(left, right) - *at;
	}
	return water;
}
