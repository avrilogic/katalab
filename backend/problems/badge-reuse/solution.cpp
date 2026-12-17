#include <string>
#include <vector>

#include <unordered_set>

bool has_repeat(std::vector<long long> badges) {
	std::unordered_set<long long> seen;
	for (long long b : badges) {
		if (!seen.insert(b).second) {
			return true;
		}
	}
	return false;
}
