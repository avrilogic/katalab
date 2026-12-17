#include <string>
#include <vector>

std::vector<long long> remaining_carts(std::vector<long long> carts) {
	std::vector<long long> stack;
	for (long long c : carts) {
		bool alive = true;
		while (alive && c < 0 && !stack.empty() && stack.back() > 0) {
			const long long east = stack.back();
			if (east <= -c) {
				stack.pop_back();
			}
			if (east >= -c) {
				alive = false;
			}
		}
		if (alive) {
			stack.push_back(c);
		}
	}
	return stack;
}
