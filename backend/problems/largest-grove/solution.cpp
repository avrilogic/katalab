#include <string>
#include <vector>

#include <algorithm>

long long largest_grove(std::vector<std::vector<long long>> survey) {
	long long best = 0;
	const std::size_t rows = survey.size(), cols = rows ? survey[0].size() : 0;
	std::vector<std::pair<std::size_t, std::size_t>> stack;
	for (std::size_t r = 0; r < rows; r++) {
		for (std::size_t c = 0; c < cols; c++) {
			if (survey[r][c] != 1) {
				continue;
			}
			long long size = 0;
			survey[r][c] = 2;
			stack.push_back({r, c});
			while (!stack.empty()) {
				auto [y, x] = stack.back();
				stack.pop_back();
				size++;
				const std::pair<std::size_t, std::size_t> around[] = {{y + 1, x}, {y - 1, x}, {y, x + 1}, {y, x - 1}};
				for (auto [ny, nx] : around) {
					if (ny < rows && nx < cols && survey[ny][nx] == 1) {
						survey[ny][nx] = 2;
						stack.push_back({ny, nx});
					}
				}
			}
			best = std::max(best, size);
		}
	}
	return best;
}
