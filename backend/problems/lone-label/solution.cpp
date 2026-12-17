#include <string>
#include <vector>

long long lone_label(std::vector<long long> codes) {
	unsigned long long ones = 0, twos = 0;
	for (long long code : codes) {
		auto c = static_cast<unsigned long long>(code);
		ones = (ones ^ c) & ~twos;
		twos = (twos ^ c) & ~ones;
	}
	return static_cast<long long>(ones);
}
