#include <string>
#include <vector>

#include <algorithm>
#include <unordered_set>

long long count_blends(std::vector<std::string> labels) {
	std::unordered_set<std::string> blends;
	for (auto &label : labels) {
		std::ranges::sort(label);
		blends.insert(label);
	}
	return static_cast<long long>(blends.size());
}
