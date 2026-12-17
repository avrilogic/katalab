#include <string>
#include <vector>

#include <algorithm>
#include <numeric>

long long typo_distance(std::string typed, std::string meant) {
	std::vector<long long> row(meant.size() + 1);
	std::iota(row.begin(), row.end(), 0LL);
	for (std::size_t i = 1; i <= typed.size(); i++) {
		long long diagonal = row[0];
		row[0] = static_cast<long long>(i);
		for (std::size_t j = 1; j <= meant.size(); j++) {
			long long above = row[j];
			row[j] = typed[i - 1] == meant[j - 1] ? diagonal : 1 + std::min({diagonal, above, row[j - 1]});
			diagonal = above;
		}
	}
	return row.back();
}
