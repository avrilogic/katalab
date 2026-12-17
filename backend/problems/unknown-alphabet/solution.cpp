#include <string>
#include <vector>

#include <array>

std::string letter_order(std::vector<std::string> words) {
	std::array<bool, 26> used{};
	std::array<std::array<bool, 26>, 26> edge{};
	std::array<int, 26> before{};
	for (const auto &w : words) {
		for (char c : w) {
			used[static_cast<std::size_t>(c - 'a')] = true;
		}
	}
	for (std::size_t i = 1; i < words.size(); i++) {
		const std::string &a = words[i - 1], &b = words[i];
		std::size_t k = 0;
		while (k < a.size() && k < b.size() && a[k] == b[k]) {
			k++;
		}
		if (k == a.size() || k == b.size()) {
			if (a.size() > b.size()) {
				return "";
			}
			continue;
		}
		const auto x = static_cast<std::size_t>(a[k] - 'a'), y = static_cast<std::size_t>(b[k] - 'a');
		if (!edge[x][y]) {
			edge[x][y] = true;
			before[y]++;
		}
	}
	std::size_t total = 0;
	for (bool u : used) {
		total += u;
	}
	std::string out;
	for (;;) {
		std::size_t c = 0;
		while (c < 26 && !(used[c] && before[c] == 0)) {
			c++;
		}
		if (c == 26) {
			break;
		}
		used[c] = false;
		out.push_back(static_cast<char>('a' + c));
		for (std::size_t d = 0; d < 26; d++) {
			if (edge[c][d]) {
				before[d]--;
			}
		}
	}
	return out.size() == total ? out : "";
}
