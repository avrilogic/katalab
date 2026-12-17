#include <string>
#include <vector>

long long largest_side(long long tiles) {
	long long lo = 0, hi = tiles;
	while (lo < hi) {
		long long mid = lo + (hi - lo + 1) / 2;
		if (mid <= tiles / mid) {
			lo = mid;
		} else {
			hi = mid - 1;
		}
	}
	return lo;
}
