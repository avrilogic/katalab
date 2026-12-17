#include <string>
#include <vector>

#include <algorithm>
#include <utility>

static bool trace(std::vector<std::string> &board, const std::string &word, std::size_t at, std::size_t r, std::size_t c) {
	if (at == word.size()) {
		return true;
	}
	if (r >= board.size() || c >= board[r].size() || board[r][c] != word[at]) {
		return false;
	}
	board[r][c] = '\0';
	const std::pair<std::size_t, std::size_t> around[] = {{r + 1, c}, {r - 1, c}, {r, c + 1}, {r, c - 1}};
	bool found = std::ranges::any_of(around, [&](auto next) { return trace(board, word, at + 1, next.first, next.second); });
	board[r][c] = word[at];
	return found;
}

bool hidden_word(std::vector<std::string> board, std::string word) {
	if (word.empty()) {
		return true;
	}
	for (std::size_t r = 0; r < board.size(); r++) {
		for (std::size_t c = 0; c < board[r].size(); c++) {
			if (trace(board, word, 0, r, c)) {
				return true;
			}
		}
	}
	return false;
}
