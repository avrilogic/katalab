#include <string>
#include <vector>

#include <algorithm>

long long longest_run(std::vector<long long> serials) {
	long long best = 0;
	for (long long x : serials) {
		long long length = 1;
		while (std::find(serials.begin(), serials.end(), x + length) != serials.end()) {
			length++;
		}
		best = std::max(best, length);
	}
	return best;
}
