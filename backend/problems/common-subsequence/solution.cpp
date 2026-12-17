#include <string>
#include <vector>

#include <algorithm>

long long shared_notes(std::string first, std::string second) {
	std::vector<long long> prev(second.size() + 1, 0), row(second.size() + 1, 0);
	for (char a : first) {
		for (std::size_t j = 0; j < second.size(); j++) {
			row[j + 1] = a == second[j] ? prev[j] + 1 : std::max(prev[j + 1], row[j]);
		}
		std::swap(prev, row);
	}
	return prev.back();
}
