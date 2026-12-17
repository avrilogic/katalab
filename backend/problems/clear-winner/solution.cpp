#include <string>
#include <vector>

#include <algorithm>

long long clear_winner(std::vector<long long> ballots) {
	long long candidate = -1, lead = 0;
	for (long long b : ballots) {
		if (lead == 0) {
			candidate = b;
		}
		lead += b == candidate ? 1 : -1;
	}
	const auto votes = std::ranges::count(ballots, candidate);
	return 2 * static_cast<std::size_t>(votes) > ballots.size() ? candidate : -1;
}
