#include <string>
#include <vector>

using Grid = std::vector<std::vector<long long>>;
using Marks = std::vector<std::vector<bool>>;

// Climbs from the squares on the stack to every square whose water runs down to them.
static void climb(const Grid &h, Marks &seen, std::vector<std::pair<std::size_t, std::size_t>> stack) {
	const std::size_t rows = h.size(), cols = h[0].size();
	while (!stack.empty()) {
		auto [y, x] = stack.back();
		stack.pop_back();
		const std::pair<std::size_t, std::size_t> around[] = {{y + 1, x}, {y - 1, x}, {y, x + 1}, {y, x - 1}};
		for (auto [ny, nx] : around) {
			if (ny < rows && nx < cols && !seen[ny][nx] && h[ny][nx] >= h[y][x]) {
				seen[ny][nx] = true;
				stack.push_back({ny, nx});
			}
		}
	}
}

long long both_rivers(Grid heights) {
	const std::size_t rows = heights.size(), cols = rows ? heights[0].size() : 0;
	if (cols == 0) {
		return 0;
	}
	Marks wend(rows, std::vector<bool>(cols)), ost = wend;
	std::vector<std::pair<std::size_t, std::size_t>> west, east;
	for (std::size_t r = 0; r < rows; r++) {
		for (std::size_t c = 0; c < cols; c++) {
			if (r == 0 || c == 0) {
				wend[r][c] = true;
				west.push_back({r, c});
			}
			if (r == rows - 1 || c == cols - 1) {
				ost[r][c] = true;
				east.push_back({r, c});
			}
		}
	}
	climb(heights, wend, west);
	climb(heights, ost, east);
	long long count = 0;
	for (std::size_t r = 0; r < rows; r++) {
		for (std::size_t c = 0; c < cols; c++) {
			count += wend[r][c] && ost[r][c];
		}
	}
	return count;
}
