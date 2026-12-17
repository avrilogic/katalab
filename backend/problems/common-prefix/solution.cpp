#include <string>
#include <vector>

std::string shared_prefix(std::vector<std::string> words) {
	if (words.empty()) {
		return "";
	}
	std::size_t length = words[0].size();
	for (const auto &w : words) {
		std::size_t i = 0;
		while (i < length && i < w.size() && w[i] == words[0][i]) {
			i++;
		}
		length = i;
	}
	return words[0].substr(0, length);
}
