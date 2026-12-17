#include <string>
#include <vector>

#include <algorithm>
#include <unordered_set>

bool can_split(std::string tape, std::vector<std::string> words) {
	const std::unordered_set<std::string> known(words.begin(), words.end());
	std::size_t longest = 0;
	for (const auto &w : words) {
		longest = std::max(longest, w.size());
	}
	std::vector<bool> ok(tape.size() + 1, false);
	ok[0] = true;
	for (std::size_t end = 1; end <= tape.size(); end++) {
		for (std::size_t start = end > longest ? end - longest : 0; start < end && !ok[end]; start++) {
			ok[end] = ok[start] && known.contains(tape.substr(start, end - start));
		}
	}
	return ok[tape.size()];
}
