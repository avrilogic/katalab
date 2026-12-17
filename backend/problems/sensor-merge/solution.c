#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct head {
	int64_t time;
	size_t log, at;
};

static void swap(struct head *h, size_t a, size_t b) {
	struct head t = h[a];
	h[a] = h[b];
	h[b] = t;
}

static void sift_down(struct head *h, size_t n, size_t c) {
	for (;;) {
		size_t l = 2 * c + 1, r = l + 1, m = c;
		if (l < n && h[l].time < h[m].time) {
			m = l;
		}
		if (r < n && h[r].time < h[m].time) {
			m = r;
		}
		if (m == c) {
			return;
		}
		swap(h, c, m);
		c = m;
	}
}

int64_t *merge_logs(size_t logs_rows, size_t logs_cols, int64_t logs[logs_rows][logs_cols], size_t *out_len) {
	size_t total = logs_rows * logs_cols, n = 0;
	struct head *h = malloc((logs_rows + 1) * sizeof *h); /* min-heap of the first unused time of each log */
	int64_t *out = malloc((total + 1) * sizeof *out);
	if (h == NULL || out == NULL) {
		abort();
	}
	if (logs_cols > 0) {
		for (size_t r = 0; r < logs_rows; r++) {
			h[n++] = (struct head){logs[r][0], r, 0};
		}
	}
	for (size_t i = n / 2; i-- > 0;) {
		sift_down(h, n, i);
	}
	*out_len = 0;
	while (n > 0) {
		out[(*out_len)++] = h[0].time;
		if (++h[0].at < logs_cols) {
			h[0].time = logs[h[0].log][h[0].at];
		} else {
			h[0] = h[--n];
		}
		sift_down(h, n, 0);
	}
	free(h);
	return out;
}
