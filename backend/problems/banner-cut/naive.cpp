#include <string>
#include <vector>

#include <array>

std::string shortest_cut(std::string banner, std::string word) {
	std::array<long long, 26> need{};
	for (char c : word) {
		need[static_cast<std::size_t>(c - 'a')]++;
	}
	std::size_t best_start = 0, best_len = banner.size() + 1;
	for (std::size_t start = 0; start < banner.size(); start++) {
		std::array<long long, 26> have{};
		for (std::size_t end = start; end < banner.size(); end++) {
			have[static_cast<std::size_t>(banner[end] - 'a')]++;
			bool covered = true;
			for (std::size_t i = 0; i < 26; i++) {
				if (have[i] < need[i]) {
					covered = false;
				}
			}
			if (covered) {
				if (end - start + 1 < best_len) {
					best_start = start;
					best_len = end - start + 1;
				}
				break;
			}
		}
	}
	return best_len > banner.size() ? "" : banner.substr(best_start, best_len);
}
