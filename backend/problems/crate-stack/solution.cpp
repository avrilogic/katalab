#include <string>
#include <vector>

#include <algorithm>

std::vector<long long> stack_log(std::vector<std::string> ops, std::vector<long long> weights) {
	std::vector<long long> lightest, out;
	for (std::size_t i = 0; i < ops.size(); i++) {
		if (ops[i] == "push") {
			lightest.push_back(lightest.empty() ? weights[i] : std::min(lightest.back(), weights[i]));
		} else if (ops[i] == "pop") {
			lightest.pop_back();
		} else {
			out.push_back(lightest.back());
		}
	}
	return out;
}
