#include <string>
#include <vector>

#include <algorithm>

long long find_shelf(std::vector<long long> labels, long long wanted) {
	auto it = std::lower_bound(labels.begin(), labels.end(), wanted);
	return it != labels.end() && *it == wanted ? static_cast<long long>(it - labels.begin()) : -1;
}
