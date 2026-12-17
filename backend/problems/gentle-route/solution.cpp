#include <string>
#include <vector>

#include <algorithm>
#include <functional>
#include <queue>
#include <tuple>

long long least_steepness(std::vector<std::vector<long long>> heights) {
	const std::size_t rows = heights.size(), cols = heights[0].size();
	std::vector<std::vector<bool>> done(rows, std::vector<bool>(cols));
	using Item = std::tuple<long long, std::size_t, std::size_t>;
	std::priority_queue<Item, std::vector<Item>, std::greater<Item>> heap;
	heap.push({0, 0, 0});
	while (!heap.empty()) {
		auto [ramp, y, x] = heap.top();
		heap.pop();
		if (done[y][x]) {
			continue;
		}
		done[y][x] = true;
		if (y == rows - 1 && x == cols - 1) {
			return ramp;
		}
		const std::pair<std::size_t, std::size_t> around[] = {{y + 1, x}, {y - 1, x}, {y, x + 1}, {y, x - 1}};
		for (auto [ny, nx] : around) {
			if (ny < rows && nx < cols && !done[ny][nx]) {
				const long long step = std::max(heights[ny][nx] - heights[y][x], heights[y][x] - heights[ny][nx]);
				heap.push({std::max(ramp, step), ny, nx});
			}
		}
	}
	return -1;
}
