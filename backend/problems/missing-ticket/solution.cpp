#include <string>
#include <vector>

long long missing_ticket(std::vector<long long> tickets) {
	auto x = static_cast<long long>(tickets.size());
	for (std::size_t i = 0; i < tickets.size(); i++) {
		x ^= static_cast<long long>(i) ^ tickets[i];
	}
	return x;
}
