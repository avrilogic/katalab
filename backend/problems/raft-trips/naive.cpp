#include <string>
#include <vector>

#include <algorithm>

long long fewest_rafts(std::vector<long long> weights, long long limit) {
	long long rafts = 0;
	while (!weights.empty()) {
		auto heavy = std::ranges::max_element(weights);
		const long long h = *heavy;
		weights.erase(heavy);
		rafts++;
		if (weights.empty()) {
			break;
		}
		auto light = std::ranges::min_element(weights);
		if (h + *light <= limit) {
			weights.erase(light);
		}
	}
	return rafts;
}
