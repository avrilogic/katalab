#include <string>
#include <vector>

#include <algorithm>
#include <utility>

std::vector<std::vector<long long>> turn_right(std::vector<std::vector<long long>> picture) {
	const std::size_t n = picture.size();
	for (std::size_t r = 0; r < n; r++) {
		for (std::size_t c = r + 1; c < n; c++) {
			std::swap(picture[r][c], picture[c][r]);
		}
	}
	for (auto &row : picture) {
		std::reverse(row.begin(), row.end());
	}
	return picture;
}
