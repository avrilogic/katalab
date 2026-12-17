#include <string>
#include <vector>

long long grid_paths(std::vector<std::vector<long long>> floor) {
	if (floor.empty() || floor[0].empty()) {
		return 0;
	}
	std::vector<long long> row(floor[0].size(), 0);
	row[0] = 1;
	for (const auto &line : floor) {
		for (std::size_t c = 0; c < row.size(); c++) {
			if (line[c] == 1) {
				row[c] = 0;
			} else if (c > 0) {
				row[c] += row[c - 1];
			}
		}
	}
	return row.back();
}
