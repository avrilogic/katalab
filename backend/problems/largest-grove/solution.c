#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t largest_grove(size_t survey_rows, size_t survey_cols, int64_t survey[survey_rows][survey_cols]) {
	size_t cells = survey_rows * survey_cols;
	if (cells == 0) {
		return 0;
	}
	bool *seen = calloc(cells, sizeof *seen);
	size_t *stack = malloc(cells * sizeof *stack);
	if (seen == NULL || stack == NULL) {
		abort();
	}
	int64_t best = 0;
	for (size_t start = 0; start < cells; start++) {
		if (survey[start / survey_cols][start % survey_cols] != 1 || seen[start]) {
			continue;
		}
		int64_t size = 0;
		size_t top = 0;
		seen[start] = true;
		stack[top++] = start;
		while (top > 0) {
			size_t p = stack[--top], y = p / survey_cols, x = p % survey_cols;
			size++;
			size_t next[4];
			size_t k = 0;
			if (y + 1 < survey_rows) {
				next[k++] = p + survey_cols;
			}
			if (y > 0) {
				next[k++] = p - survey_cols;
			}
			if (x + 1 < survey_cols) {
				next[k++] = p + 1;
			}
			if (x > 0) {
				next[k++] = p - 1;
			}
			for (size_t i = 0; i < k; i++) {
				size_t q = next[i];
				if (survey[q / survey_cols][q % survey_cols] == 1 && !seen[q]) {
					seen[q] = true;
					stack[top++] = q;
				}
			}
		}
		if (size > best) {
			best = size;
		}
	}
	free(seen);
	free(stack);
	return best;
}
