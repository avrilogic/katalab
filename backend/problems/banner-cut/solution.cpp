#include <string>
#include <vector>

#include <array>

std::string shortest_cut(std::string banner, std::string word) {
	std::array<long long, 26> need{};
	for (char c : word) {
		need[static_cast<std::size_t>(c - 'a')]++;
	}
	std::size_t missing = word.size(), best_start = 0, best_len = banner.size() + 1, start = 0;
	for (std::size_t end = 0; end < banner.size(); end++) {
		auto c = static_cast<std::size_t>(banner[end] - 'a');
		if (need[c] > 0) {
			missing--;
		}
		need[c]--;
		while (missing == 0) {
			if (end - start + 1 < best_len) {
				best_start = start;
				best_len = end - start + 1;
			}
			auto d = static_cast<std::size_t>(banner[start] - 'a');
			if (++need[d] > 0) {
				missing++;
			}
			start++;
		}
	}
	return best_len > banner.size() ? "" : banner.substr(best_start, best_len);
}
