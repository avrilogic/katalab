#include <string>
#include <vector>

#include <algorithm>

long long longest_rise(std::vector<long long> points) {
	std::vector<long long> tails;
	for (long long p : points) {
		auto it = std::lower_bound(tails.begin(), tails.end(), p);
		if (it == tails.end()) {
			tails.push_back(p);
		} else {
			*it = p;
		}
	}
	return static_cast<long long>(tails.size());
}
