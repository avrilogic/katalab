#include <string>
#include <vector>

#include <algorithm>

long long clear_winner(std::vector<long long> ballots) {
	for (long long b : ballots) {
		if (2 * static_cast<std::size_t>(std::ranges::count(ballots, b)) > ballots.size()) {
			return b;
		}
	}
	return -1;
}
