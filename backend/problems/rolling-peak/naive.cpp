#include <string>
#include <vector>

std::vector<long long> window_peaks(std::vector<long long> waves, long long k) {
	const auto span = static_cast<std::size_t>(k);
	std::vector<long long> out;
	for (std::size_t i = 0; i + span <= waves.size(); i++) {
		long long top = waves[i];
		for (std::size_t j = i + 1; j < i + span; j++) {
			if (waves[j] > top) {
				top = waves[j];
			}
		}
		out.push_back(top);
	}
	return out;
}
