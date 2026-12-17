#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct slot {
	int64_t sum, count;
	bool used;
};

static struct slot *find(struct slot *slots, size_t mask, int64_t sum) {
	uint64_t z = (uint64_t)sum * UINT64_C(0x9E3779B97F4A7C15);
	size_t i = (size_t)(z ^ (z >> 29)) & mask;
	while (slots[i].used && slots[i].sum != sum) {
		i = (i + 1) & mask;
	}
	return &slots[i];
}

int64_t count_stretches(const int64_t *changes, size_t changes_len, int64_t gain) {
	size_t size = 1;
	while (size < 2 * changes_len + 2) {
		size *= 2;
	}
	struct slot *slots = calloc(size, sizeof *slots);
	if (slots == NULL) {
		abort();
	}
	struct slot *zero = find(slots, size - 1, 0);
	*zero = (struct slot){.sum = 0, .count = 1, .used = true};
	int64_t sum = 0, total = 0;
	for (size_t i = 0; i < changes_len; i++) {
		sum += changes[i];
		struct slot *before = find(slots, size - 1, sum - gain);
		if (before->used) {
			total += before->count;
		}
		struct slot *here = find(slots, size - 1, sum);
		here->used = true;
		here->sum = sum;
		here->count++;
	}
	free(slots);
	return total;
}
