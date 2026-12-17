#include <string>
#include <vector>

long long evaluate(std::vector<std::string> tokens) {
	std::vector<long long> stack;
	for (const auto &t : tokens) {
		if (t == "+" || t == "-" || t == "*" || t == "/") {
			long long b = stack.back();
			stack.pop_back();
			long long a = stack.back();
			stack.pop_back();
			stack.push_back(t == "+" ? a + b : t == "-" ? a - b : t == "*" ? a * b : a / b);
		} else {
			stack.push_back(std::stoll(t));
		}
	}
	return stack.back();
}
