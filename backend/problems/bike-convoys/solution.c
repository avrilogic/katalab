#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct rider {
	int64_t start, speed;
};

static int closest_first(const void *a, const void *b) {
	const struct rider *x = a, *y = b;
	return (x->start < y->start) - (x->start > y->start);
}

int64_t convoys(int64_t finish, const int64_t *starts, size_t starts_len, const int64_t *speeds, size_t speeds_len) {
	(void)speeds_len;
	struct rider *r = malloc((starts_len + 1) * sizeof *r);
	if (r == NULL) {
		abort();
	}
	for (size_t i = 0; i < starts_len; i++) {
		r[i] = (struct rider){starts[i], speeds[i]};
	}
	qsort(r, starts_len, sizeof *r, closest_first);
	int64_t count = 0;
	struct rider lead = {0, 0};
	for (size_t i = 0; i < starts_len; i++) {
		/* Later than the convoy in front: (finish - start) / speed > (finish - lead.start) / lead.speed. */
		if (count == 0 || (finish - r[i].start) * lead.speed > (finish - lead.start) * r[i].speed) {
			count++;
			lead = r[i];
		}
	}
	free(r);
	return count;
}
