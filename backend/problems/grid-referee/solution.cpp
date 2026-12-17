#include <string>
#include <vector>

#include <array>
#include <bitset>

bool fits_rules(std::vector<std::vector<long long>> grid) {
	std::array<std::bitset<10>, 9> rows, cols, boxes;
	for (std::size_t r = 0; r < grid.size(); r++) {
		for (std::size_t c = 0; c < grid[r].size(); c++) {
			const auto d = static_cast<std::size_t>(grid[r][c]);
			if (d == 0) {
				continue;
			}
			const std::size_t b = r / 3 * 3 + c / 3;
			if (rows[r][d] || cols[c][d] || boxes[b][d]) {
				return false;
			}
			rows[r][d] = cols[c][d] = boxes[b][d] = true;
		}
	}
	return true;
}
