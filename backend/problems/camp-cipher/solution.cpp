#include <string>
#include <vector>

long long count_readings(std::string digits) {
	const long long mod = 1000000007;
	long long prev = 1, cur = 1;
	for (std::size_t i = 0; i < digits.size(); i++) {
		long long ways = digits[i] != '0' ? cur : 0;
		if (i > 0) {
			int pair = (digits[i - 1] - '0') * 10 + (digits[i] - '0');
			if (pair >= 10 && pair <= 32) {
				ways += prev;
			}
		}
		prev = cur;
		cur = ways % mod;
	}
	return cur;
}
