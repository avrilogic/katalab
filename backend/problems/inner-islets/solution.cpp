#include <string>
#include <vector>

using Grid = std::vector<std::vector<long long>>;

// Turns the islet at (r, c) into water, so that it is not found again.
static void sink(Grid &photo, std::size_t r, std::size_t c) {
	const std::size_t rows = photo.size(), cols = photo[0].size();
	std::vector<std::pair<std::size_t, std::size_t>> stack{{r, c}};
	photo[r][c] = 0;
	while (!stack.empty()) {
		auto [y, x] = stack.back();
		stack.pop_back();
		const std::pair<std::size_t, std::size_t> around[] = {{y + 1, x}, {y - 1, x}, {y, x + 1}, {y, x - 1}};
		for (auto [ny, nx] : around) {
			if (ny < rows && nx < cols && photo[ny][nx] == 1) {
				photo[ny][nx] = 0;
				stack.push_back({ny, nx});
			}
		}
	}
}

long long inner_islets(Grid photo) {
	const std::size_t rows = photo.size(), cols = rows ? photo[0].size() : 0;
	for (std::size_t r = 0; r < rows; r++) {
		for (std::size_t c = 0; c < cols; c++) {
			const bool on_edge = r == 0 || r == rows - 1 || c == 0 || c == cols - 1;
			if (on_edge && photo[r][c] == 1) {
				sink(photo, r, c);
			}
		}
	}
	long long count = 0;
	for (std::size_t r = 0; r < rows; r++) {
		for (std::size_t c = 0; c < cols; c++) {
			if (photo[r][c] == 1) {
				count++;
				sink(photo, r, c);
			}
		}
	}
	return count;
}
