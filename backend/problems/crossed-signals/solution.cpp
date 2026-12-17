#include <string>
#include <vector>

bool is_mix(std::string first, std::string second, std::string heard) {
	const std::size_t n = first.size(), m = second.size();
	if (n + m != heard.size()) {
		return false;
	}
	std::vector<bool> ok(m + 1, false);
	for (std::size_t i = 0; i <= n; i++) {
		for (std::size_t j = 0; j <= m; j++) {
			if (i == 0 && j == 0) {
				ok[j] = true;
				continue;
			}
			const char c = heard[i + j - 1];
			ok[j] = (i > 0 && ok[j] && first[i - 1] == c) || (j > 0 && ok[j - 1] && second[j - 1] == c);
		}
	}
	return ok[m];
}
