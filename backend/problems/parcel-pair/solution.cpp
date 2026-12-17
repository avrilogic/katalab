#include <string>
#include <vector>

#include <unordered_map>

std::vector<long long> parcel_pair(std::vector<long long> weights, long long limit) {
	std::unordered_map<long long, long long> seen;
	for (std::size_t j = 0; j < weights.size(); j++) {
		auto at = static_cast<long long>(j);
		if (auto it = seen.find(limit - weights[j]); it != seen.end()) {
			return {it->second, at};
		}
		seen.try_emplace(weights[j], at);
	}
	return {};
}
