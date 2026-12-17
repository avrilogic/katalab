#include <string>
#include <vector>

#include <algorithm>
#include <unordered_set>

long long longest_run(std::vector<long long> serials) {
	const std::unordered_set<long long> have(serials.begin(), serials.end());
	long long best = 0;
	for (long long x : have) {
		if (have.contains(x - 1)) {
			continue;
		}
		long long length = 1;
		while (have.contains(x + length)) {
			length++;
		}
		best = std::max(best, length);
	}
	return best;
}
