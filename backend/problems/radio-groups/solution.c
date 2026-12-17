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

int64_t count_groups(int64_t n, size_t links_rows, size_t links_cols, int64_t links[links_rows][links_cols]) {
	size_t walkers = (size_t)n;
	size_t *leader = malloc(walkers * sizeof *leader), *size = malloc(walkers * sizeof *size);
	if (leader == NULL || size == NULL) {
		abort();
	}
	for (size_t i = 0; i < walkers; i++) {
		leader[i] = i;
		size[i] = 1;
	}
	int64_t groups = n;
	for (size_t i = 0; i < links_rows; i++) {
		size_t a = find(leader, (size_t)links[i][0]), b = find(leader, (size_t)links[i][1]);
		if (a == b) {
			continue;
		}
		if (size[a] < size[b]) {
			size_t t = a;
			a = b;
			b = t;
		}
		leader[b] = a;
		size[a] += size[b];
		groups--;
	}
	free(leader);
	free(size);
	return groups;
}
