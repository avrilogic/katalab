#include <string>
#include <vector>

std::vector<long long> nearest_scooters(std::vector<long long> xs, std::vector<long long> ys, long long k) {
	std::vector<long long> out;
	for (std::size_t i = 0; i < xs.size(); i++) {
		const long long di = xs[i] * xs[i] + ys[i] * ys[i];
		long long closer = 0;
		for (std::size_t j = 0; j < xs.size(); j++) {
			const long long dj = xs[j] * xs[j] + ys[j] * ys[j];
			if (dj < di || (dj == di && j < i)) {
				closer++;
			}
		}
		if (closer < k) {
			out.push_back(static_cast<long long>(i));
		}
	}
	return out;
}
