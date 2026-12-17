#include <string>
#include <vector>

#include <algorithm>

bool can_cross(std::vector<long long> stones) {
	long long far = 0;
	for (std::size_t i = 0; i < stones.size(); i++) {
		auto at = static_cast<long long>(i);
		if (at > far) {
			return false;
		}
		far = std::max(far, at + stones[i]);
	}
	return true;
}
