#include <string>
#include <vector>

#include <algorithm>
#include <functional>
#include <map>

std::vector<std::string> flight_log(std::vector<std::string> tickets) {
	std::sort(tickets.begin(), tickets.end(), std::greater<std::string>());
	std::map<std::string, std::vector<std::string>> hops;
	for (const auto &t : tickets) {
		hops[t.substr(0, 3)].push_back(t.substr(4, 3));
	}
	std::vector<std::string> route, stack{"HOM"};
	while (!stack.empty()) {
		auto &next = hops[stack.back()];
		if (next.empty()) {
			route.push_back(stack.back());
			stack.pop_back();
		} else {
			stack.push_back(next.back());
			next.pop_back();
		}
	}
	std::reverse(route.begin(), route.end());
	return route;
}
