#include <string>
#include <vector>

bool has_repeat(std::vector<long long> badges) {
	for (std::size_t i = 0; i < badges.size(); i++) {
		for (std::size_t j = i + 1; j < badges.size(); j++) {
			if (badges[i] == badges[j]) {
				return true;
			}
		}
	}
	return false;
}
