#include <string>
#include <vector>

#include <algorithm>
#include <utility>

long long longest_trail(std::vector<std::vector<long long>> heights) {
	const std::size_t rows = heights.size(), cols = rows ? heights[0].size() : 0;
	std::vector<std::pair<std::size_t, std::size_t>> order;
	for (std::size_t r = 0; r < rows; r++) {
		for (std::size_t c = 0; c < cols; c++) {
			order.push_back({r, c});
		}
	}
	std::sort(order.begin(), order.end(), [&](auto a, auto b) { return heights[a.first][a.second] > heights[b.first][b.second]; });
	std::vector<std::vector<long long>> up(rows, std::vector<long long>(cols, 1));
	long long best = 0;
	for (auto [r, c] : order) {
		const std::pair<std::size_t, std::size_t> around[] = {{r + 1, c}, {r - 1, c}, {r, c + 1}, {r, c - 1}};
		for (auto [y, x] : around) {
			if (y < rows && x < cols && heights[y][x] > heights[r][c]) {
				up[r][c] = std::max(up[r][c], up[y][x] + 1);
			}
		}
		best = std::max(best, up[r][c]);
	}
	return best;
}
