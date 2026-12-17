#include <string>
#include <vector>

long long shortest_shift(long long target, std::vector<long long> loads) {
	std::size_t best = 0, start = 0;
	long long total = 0;
	for (std::size_t end = 0; end < loads.size(); end++) {
		total += loads[end];
		while (total >= target) {
			std::size_t length = end - start + 1;
			if (best == 0 || length < best) {
				best = length;
			}
			total -= loads[start++];
		}
	}
	return static_cast<long long>(best);
}
