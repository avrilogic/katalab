#include <string>
#include <vector>

std::vector<long long> tick(std::vector<long long> digits) {
	for (std::size_t i = digits.size(); i > 0; i--) {
		if (digits[i - 1] < 9) {
			digits[i - 1]++;
			return digits;
		}
		digits[i - 1] = 0;
	}
	digits.insert(digits.begin(), 1);
	return digits;
}
