#include <string>
#include <vector>

#include <algorithm>

long long smallest_load(std::vector<long long> crates, long long days) {
	for (long long limit = *std::max_element(crates.begin(), crates.end());; limit++) {
		long long count = 1, load = 0;
		for (long long w : crates) {
			if (load + w > limit) {
				count++;
				load = 0;
			}
			load += w;
		}
		if (count <= days) {
			return limit;
		}
	}
}
