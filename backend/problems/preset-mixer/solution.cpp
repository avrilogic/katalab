#include <string>
#include <vector>

bool can_reach(std::vector<std::vector<long long>> presets, std::vector<long long> goal) {
	bool got[3] = {false, false, false};
	for (const auto &p : presets) {
		if (p[0] <= goal[0] && p[1] <= goal[1] && p[2] <= goal[2]) {
			for (std::size_t k = 0; k < 3; k++) {
				got[k] = got[k] || p[k] == goal[k];
			}
		}
	}
	return got[0] && got[1] && got[2];
}
