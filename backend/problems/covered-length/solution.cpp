#include <string>
#include <vector>

#include <algorithm>
#include <limits>

long long painted_length(std::vector<std::vector<long long>> strokes) {
	std::ranges::sort(strokes);
	long long total = 0, end = std::numeric_limits<long long>::min();
	for (const auto &s : strokes) {
		if (s[0] > end) {
			total += s[1] - s[0];
			end = s[1];
		} else if (s[1] > end) {
			total += s[1] - end;
			end = s[1];
		}
	}
	return total;
}
