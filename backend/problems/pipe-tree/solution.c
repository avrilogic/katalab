#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static size_t find(size_t *leader, size_t x) {
	while (leader[x] != x) {
		leader[x] = leader[leader[x]];
		x = leader[x];
	}
	return x;
}

bool is_tree(int64_t n, size_t pipes_rows, size_t pipes_cols, int64_t pipes[pipes_rows][pipes_cols]) {
	size_t tanks = (size_t)n;
	if (pipes_rows + 1 != tanks) {
		return false;
	}
	size_t *leader = malloc(tanks * sizeof *leader);
	if (leader == NULL) {
		abort();
	}
	for (size_t i = 0; i < tanks; i++) {
		leader[i] = i;
	}
	bool tree = true;
	for (size_t i = 0; i < pipes_rows && tree; i++) {
		size_t a = find(leader, (size_t)pipes[i][0]), b = find(leader, (size_t)pipes[i][1]);
		tree = a != b;
		leader[a] = b;
	}
	free(leader);
	return tree;
}
