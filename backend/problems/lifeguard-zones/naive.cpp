#include <string>
#include <vector>

long long narrowest_total(std::vector<long long> starts, std::vector<long long> widths, std::vector<long long> swimmers) {
	long long total = 0;
	for (long long q : swimmers) {
		long long best = -1;
		for (std::size_t i = 0; i < starts.size(); i++) {
			if (starts[i] <= q && q < starts[i] + widths[i] && (best == -1 || widths[i] < best)) {
				best = widths[i];
			}
		}
		total += best;
	}
	return total;
}
