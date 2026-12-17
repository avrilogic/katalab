#include <string>
#include <vector>

#include <algorithm>

long long trapped_water(std::vector<long long> stacks) {
	if (stacks.empty()) {
		return 0;
	}
	std::size_t lo = 0, hi = stacks.size() - 1;
	long long left = 0, right = 0, water = 0;
	while (lo < hi) {
		if (stacks[lo] < stacks[hi]) {
			left = std::max(left, stacks[lo]);
			water += left - stacks[lo++];
		} else {
			right = std::max(right, stacks[hi]);
			water += right - stacks[hi--];
		}
	}
	return water;
}
