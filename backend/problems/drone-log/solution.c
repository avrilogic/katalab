#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

/* Docks get numbers in alphabetical order; tickets "FROM-TO" sorted as
 * text are then grouped by dock and sorted by destination. */
struct dock {
	char code[4];
};

static int by_code(const void *a, const void *b) {
	return strcmp(((const struct dock *)a)->code, ((const struct dock *)b)->code);
}

static int by_text(const void *a, const void *b) {
	return strcmp(*(const char *const *)a, *(const char *const *)b);
}

static size_t number(const struct dock *docks, size_t count, const char *code) {
	struct dock key = {{code[0], code[1], code[2], '\0'}};
	const struct dock *hit = bsearch(&key, docks, count, sizeof *docks, by_code);
	return (size_t)(hit - docks);
}

char **flight_log(const char *const *tickets, size_t tickets_len, size_t *out_len) {
	size_t m = tickets_len;
	struct dock *docks = malloc((2 * m + 1) * sizeof *docks);
	const char **sorted = malloc((m + 1) * sizeof *sorted);
	size_t *first = calloc(2 * m + 2, sizeof *first), *to = malloc((m + 1) * sizeof *to);
	size_t *stack = malloc((m + 1) * sizeof *stack), *route = malloc((m + 1) * sizeof *route);
	char **out = malloc((m + 1) * sizeof *out);
	if (docks == NULL || sorted == NULL || first == NULL || to == NULL || stack == NULL || route == NULL || out == NULL) {
		abort();
	}
	size_t count = 0;
	docks[count++] = (struct dock){"HOM"};
	for (size_t i = 0; i < m; i++) {
		sorted[i] = tickets[i];
		memcpy(docks[count++].code, tickets[i], 3);
		docks[count - 1].code[3] = '\0';
		memcpy(docks[count++].code, tickets[i] + 4, 3);
		docks[count - 1].code[3] = '\0';
	}
	qsort(docks, count, sizeof *docks, by_code);
	size_t unique = 0;
	for (size_t i = 0; i < count; i++) {
		if (unique == 0 || strcmp(docks[unique - 1].code, docks[i].code) != 0) {
			docks[unique++] = docks[i];
		}
	}
	qsort(sorted, m, sizeof *sorted, by_text);
	for (size_t i = 0; i < m; i++) {
		first[number(docks, unique, sorted[i]) + 1]++;
		to[i] = number(docks, unique, sorted[i] + 4);
	}
	for (size_t d = 0; d < unique; d++) {
		first[d + 1] += first[d];
	}
	/* first[d] is now the next unused ticket of dock d, first[d + 1] its end. */
	size_t *end = malloc((unique + 1) * sizeof *end);
	if (end == NULL) {
		abort();
	}
	for (size_t d = 0; d < unique; d++) {
		end[d] = first[d + 1];
	}
	size_t top = 0, len = 0;
	stack[top++] = number(docks, unique, "HOM");
	while (top > 0) {
		size_t d = stack[top - 1];
		if (first[d] < end[d]) {
			stack[top++] = to[first[d]++];
		} else {
			route[len++] = stack[--top];
		}
	}
	for (size_t i = 0; i < len; i++) {
		out[i] = malloc(4);
		if (out[i] == NULL) {
			abort();
		}
		memcpy(out[i], docks[route[len - 1 - i]].code, 4);
	}
	free(docks);
	free(sorted);
	free(first);
	free(to);
	free(stack);
	free(route);
	free(end);
	*out_len = len;
	return out;
}
