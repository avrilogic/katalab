#include <string>
#include <vector>

#include <algorithm>

long long cheapest_climb(std::vector<long long> tolls) {
	long long a = 0, b = 0;
	for (long long t : tolls) {
		long long c = std::min(a, b) + t;
		a = b;
		b = c;
	}
	return std::min(a, b);
}
