#include <string>
#include <vector>

#include <algorithm>
#include <utility>

bool all_fit(std::vector<long long> starts, std::vector<long long> lengths) {
	std::vector<std::pair<long long, long long>> slots;
	for (std::size_t i = 0; i < starts.size(); i++) {
		slots.push_back({starts[i], starts[i] + lengths[i]});
	}
	std::sort(slots.begin(), slots.end());
	for (std::size_t i = 1; i < slots.size(); i++) {
		if (slots[i - 1].second > slots[i].first) {
			return false;
		}
	}
	return true;
}
