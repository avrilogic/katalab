#include <string>
#include <vector>

#include <algorithm>

std::vector<std::vector<long long>> after_flood(std::vector<std::vector<long long>> tray) {
	if (tray.empty()) {
		return tray;
	}
	const std::size_t rows = tray.size(), cols = tray[0].size();
	const bool first_row = std::find(tray[0].begin(), tray[0].end(), 0) != tray[0].end();
	const bool first_col = std::any_of(tray.begin(), tray.end(), [](const auto &row) { return row[0] == 0; });
	// The first cell of a row or column marks it as flooded.
	for (std::size_t r = 1; r < rows; r++) {
		for (std::size_t c = 1; c < cols; c++) {
			if (tray[r][c] == 0) {
				tray[r][0] = 0;
				tray[0][c] = 0;
			}
		}
	}
	for (std::size_t r = 1; r < rows; r++) {
		for (std::size_t c = 1; c < cols; c++) {
			if (tray[r][0] == 0 || tray[0][c] == 0) {
				tray[r][c] = 0;
			}
		}
	}
	if (first_row) {
		std::fill(tray[0].begin(), tray[0].end(), 0);
	}
	if (first_col) {
		for (auto &row : tray) {
			row[0] = 0;
		}
	}
	return tray;
}
