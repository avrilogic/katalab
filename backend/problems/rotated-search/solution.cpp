#include <string>
#include <vector>

long long find_seat(std::vector<long long> seats, long long wanted) {
	auto at = [&](long long i) { return seats[static_cast<std::size_t>(i)]; };
	long long lo = 0, hi = static_cast<long long>(seats.size()) - 1;
	while (lo <= hi) {
		long long mid = lo + (hi - lo) / 2;
		long long l = at(lo), m = at(mid), h = at(hi);
		if (m == wanted) {
			return mid;
		}
		if (l <= m) {
			if (l <= wanted && wanted < m) {
				hi = mid - 1;
			} else {
				lo = mid + 1;
			}
		} else if (m < wanted && wanted <= h) {
			lo = mid + 1;
		} else {
			hi = mid - 1;
		}
	}
	return -1;
}
