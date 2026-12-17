#include <string>
#include <vector>

#include <algorithm>

bool all_in_runs(std::vector<long long> tiles, long long w) {
	while (!tiles.empty()) {
		const long long start = *std::min_element(tiles.begin(), tiles.end());
		for (long long v = start; v < start + w; v++) {
			auto it = std::find(tiles.begin(), tiles.end(), v);
			if (it == tiles.end()) {
				return false;
			}
			*it = tiles.back();
			tiles.pop_back();
		}
	}
	return true;
}
