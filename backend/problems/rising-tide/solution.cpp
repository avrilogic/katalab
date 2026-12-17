#include <string>
#include <vector>

#include <algorithm>
#include <functional>
#include <queue>
#include <tuple>

long long earliest_crossing(std::vector<std::vector<long long>> flat) {
	const std::size_t rows = flat.size(), cols = flat[0].size();
	std::vector<std::vector<bool>> done(rows, std::vector<bool>(cols));
	using Item = std::tuple<long long, std::size_t, std::size_t>;
	std::priority_queue<Item, std::vector<Item>, std::greater<Item>> heap;
	heap.push({flat[0][0], 0, 0});
	while (!heap.empty()) {
		auto [t, y, x] = heap.top();
		heap.pop();
		if (done[y][x]) {
			continue;
		}
		done[y][x] = true;
		if (y == rows - 1 && x == cols - 1) {
			return t;
		}
		const std::pair<std::size_t, std::size_t> around[] = {{y + 1, x}, {y - 1, x}, {y, x + 1}, {y, x - 1}};
		for (auto [ny, nx] : around) {
			if (ny < rows && nx < cols && !done[ny][nx]) {
				heap.push({std::max(t, flat[ny][nx]), ny, nx});
			}
		}
	}
	return -1;
}
