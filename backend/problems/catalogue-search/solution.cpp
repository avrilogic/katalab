#include <string>
#include <vector>

bool matches(std::string code, std::string pattern) {
	const std::size_t n = code.size(), m = pattern.size();
	std::vector<std::vector<bool>> ok(n + 1, std::vector<bool>(m + 1, false));
	ok[n][m] = true;
	for (std::size_t i = n + 1; i-- > 0;) {
		for (std::size_t j = m; j-- > 0;) {
			const bool first = i < n && (pattern[j] == code[i] || pattern[j] == '.');
			if (j + 1 < m && pattern[j + 1] == '*') {
				ok[i][j] = ok[i][j + 2] || (first && ok[i + 1][j]);
			} else {
				ok[i][j] = first && ok[i + 1][j + 1];
			}
		}
	}
	return ok[0][0];
}
