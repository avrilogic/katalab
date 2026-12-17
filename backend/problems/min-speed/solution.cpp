#include <string>
#include <vector>

#include <algorithm>

long long slowest_pace(std::vector<long long> piles, long long hours) {
	long long lo = 1, hi = 1;
	for (long long p : piles) {
		hi = std::max(hi, p);
	}
	while (lo < hi) {
		long long k = lo + (hi - lo) / 2, needed = 0;
		for (long long p : piles) {
			needed += (p + k - 1) / k;
		}
		if (needed <= hours) {
			hi = k;
		} else {
			lo = k + 1;
		}
	}
	return lo;
}
