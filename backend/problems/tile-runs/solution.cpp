#include <string>
#include <vector>

#include <algorithm>
#include <utility>

bool all_in_runs(std::vector<long long> tiles, long long w) {
	if (tiles.size() % static_cast<std::size_t>(w) != 0) {
		return false;
	}
	std::sort(tiles.begin(), tiles.end());
	std::vector<std::pair<long long, long long>> left;  // (number, tiles left)
	for (long long v : tiles) {
		if (!left.empty() && left.back().first == v) {
			left.back().second++;
		} else {
			left.push_back({v, 1});
		}
	}
	for (std::size_t i = 0; i < left.size(); i++) {
		const auto [v, k] = left[i];
		if (k == 0) {
			continue;
		}
		for (long long d = 1; d < w; d++) {
			const std::size_t j = i + static_cast<std::size_t>(d);
			if (j >= left.size() || left[j].first != v + d || left[j].second < k) {
				return false;
			}
			left[j].second -= k;
		}
	}
	return true;
}
