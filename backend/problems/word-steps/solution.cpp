#include <string>
#include <vector>

#include <unordered_set>
#include <utility>

long long fewest_moves(std::string start, std::string goal, std::vector<std::string> words) {
	if (start == goal) {
		return 0;
	}
	std::unordered_set<std::string> left(words.begin(), words.end());
	if (!left.contains(goal)) {
		return -1;
	}
	left.erase(start);
	std::vector<std::string> level{start};
	long long moves = 0;
	while (!level.empty()) {
		moves++;
		std::vector<std::string> following;
		for (std::string step : level) {
			for (char &c : step) {
				const char orig = c;
				for (char ch = 'a'; ch <= 'z'; ch++) {
					c = ch;
					if (left.erase(step) > 0) {
						if (step == goal) {
							return moves;
						}
						following.push_back(step);
					}
				}
				c = orig;
			}
		}
		level = std::move(following);
	}
	return -1;
}
