#include <string>
#include <vector>

long long best_bypass(std::vector<long long> gains) {
	const std::size_t n = gains.size();
	std::vector<long long> left(n + 1, 1);
	for (std::size_t i = 1; i < n; i++) {
		left[i] = left[i - 1] * gains[i - 1];
	}
	std::size_t best = 0;
	long long best_gain = 0, right = 1;
	for (std::size_t i = n; i > 0; i--) {
		const long long gain = left[i - 1] * right;
		if (i == n || gain >= best_gain) {
			best = i - 1;
			best_gain = gain;
		}
		right *= gains[i - 1];
	}
	return static_cast<long long>(best);
}
