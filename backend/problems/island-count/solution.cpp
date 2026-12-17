#include <string>
#include <vector>

long long count_islands(std::vector<std::vector<long long>> chart) {
	long long count = 0;
	const std::size_t rows = chart.size(), cols = rows ? chart[0].size() : 0;
	std::vector<std::pair<std::size_t, std::size_t>> stack;
	for (std::size_t r = 0; r < rows; r++) {
		for (std::size_t c = 0; c < cols; c++) {
			if (chart[r][c] != 1) {
				continue;
			}
			count++;
			chart[r][c] = 2;
			stack.push_back({r, c});
			while (!stack.empty()) {
				auto [y, x] = stack.back();
				stack.pop_back();
				const std::pair<std::size_t, std::size_t> around[] = {{y + 1, x}, {y - 1, x}, {y, x + 1}, {y, x - 1}};
				for (auto [ny, nx] : around) {
					if (ny < rows && nx < cols && chart[ny][nx] == 1) {
						chart[ny][nx] = 2;
						stack.push_back({ny, nx});
					}
				}
			}
		}
	}
	return count;
}
