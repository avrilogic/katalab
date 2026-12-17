#include <string>
#include <vector>

#include <utility>

long long minutes_to_mould(std::vector<std::vector<long long>> tray) {
	const std::size_t rows = tray.size(), cols = rows ? tray[0].size() : 0;
	std::vector<std::pair<std::size_t, std::size_t>> mouldy;
	long long fresh = 0;
	for (std::size_t r = 0; r < rows; r++) {
		for (std::size_t c = 0; c < cols; c++) {
			if (tray[r][c] == 2) {
				mouldy.push_back({r, c});
			} else if (tray[r][c] == 1) {
				fresh++;
			}
		}
	}
	long long minutes = 0;
	while (!mouldy.empty() && fresh > 0) {
		minutes++;
		std::vector<std::pair<std::size_t, std::size_t>> next;
		for (auto [y, x] : mouldy) {
			const std::pair<std::size_t, std::size_t> around[] = {{y + 1, x}, {y - 1, x}, {y, x + 1}, {y, x - 1}};
			for (auto [ny, nx] : around) {
				if (ny < rows && nx < cols && tray[ny][nx] == 1) {
					tray[ny][nx] = 2;
					fresh--;
					next.push_back({ny, nx});
				}
			}
		}
		mouldy = std::move(next);
	}
	return fresh > 0 ? -1 : minutes;
}
