#include <string>
#include <vector>

#include <algorithm>

bool could_balance(std::string line) {
	long long low = 0, high = 0;
	for (char ch : line) {
		if (ch == '(') {
			low++;
			high++;
		} else if (ch == ')') {
			low--;
			high--;
		} else {
			low--;
			high++;
		}
		if (high < 0) {
			return false;
		}
		low = std::max(low, 0LL);
	}
	return low == 0;
}
