#include <string>
#include <vector>

long long count_readings(std::string digits) {
	long long count = 0;
	std::vector<std::size_t> stack{0};
	while (!stack.empty()) {
		std::size_t i = stack.back();
		stack.pop_back();
		if (i == digits.size()) {
			count = (count + 1) % 1000000007;
		} else if (digits[i] != '0') {
			stack.push_back(i + 1);
			if (i + 1 < digits.size()) {
				int pair = (digits[i] - '0') * 10 + (digits[i + 1] - '0');
				if (pair >= 10 && pair <= 32) {
					stack.push_back(i + 2);
				}
			}
		}
	}
	return count;
}
