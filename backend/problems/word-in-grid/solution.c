#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static bool trace(const char *const *b, size_t rows, size_t cols, bool *used, const char *w, size_t r, size_t c) {
	if (*w == '\0') {
		return true;
	}
	if (r >= rows || c >= cols || used[r * cols + c] || b[r][c] != *w) {
		return false;
	}
	used[r * cols + c] = true;
	bool found = trace(b, rows, cols, used, w + 1, r + 1, c) || trace(b, rows, cols, used, w + 1, r - 1, c) ||
	             trace(b, rows, cols, used, w + 1, r, c + 1) || trace(b, rows, cols, used, w + 1, r, c - 1);
	used[r * cols + c] = false;
	return found;
}

bool hidden_word(const char *const *board, size_t board_len, const char *word) {
	if (*word == '\0') {
		return true;
	}
	size_t cols = board_len > 0 ? strlen(board[0]) : 0;
	bool *used = calloc(board_len * cols + 1, sizeof *used);
	if (used == NULL) {
		abort();
	}
	bool found = false;
	for (size_t r = 0; r < board_len && !found; r++) {
		for (size_t c = 0; c < cols && !found; c++) {
			found = trace(board, board_len, cols, used, word, r, c);
		}
	}
	free(used);
	return found;
}
