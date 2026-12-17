#include <string>
#include <vector>

#include <algorithm>
#include <numeric>

static long long days_needed(const std::vector<long long> &crates, long long limit) {
	long long count = 1, load = 0;
	for (long long w : crates) {
		if (load + w > limit) {
			count++;
			load = 0;
		}
		load += w;
	}
	return count;
}

long long smallest_load(std::vector<long long> crates, long long days) {
	long long lo = *std::max_element(crates.begin(), crates.end());
	long long hi = std::accumulate(crates.begin(), crates.end(), 0LL);
	while (lo < hi) {
		long long mid = lo + (hi - lo) / 2;
		if (days_needed(crates, mid) <= days) {
			hi = mid;
		} else {
			lo = mid + 1;
		}
	}
	return lo;
}
