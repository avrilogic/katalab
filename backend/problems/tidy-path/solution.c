#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

char *tidy_path(const char *path) {
	size_t n = strlen(path);
	char *out = malloc(n + 2);
	size_t *starts = malloc((n + 1) * sizeof *starts);
	if (out == NULL || starts == NULL) {
		abort();
	}
	/* out holds "/name/name"; starts[k] is where the k-th "/name" begins. */
	size_t len = 0, depth = 0;
	for (size_t i = 0; i < n;) {
		while (i < n && path[i] == '/') {
			i++;
		}
		size_t from = i;
		while (i < n && path[i] != '/') {
			i++;
		}
		size_t part = i - from;
		if (part == 0 || (part == 1 && path[from] == '.')) {
			continue;
		}
		if (part == 2 && path[from] == '.' && path[from + 1] == '.') {
			if (depth > 0) {
				len = starts[--depth];
			}
			continue;
		}
		starts[depth++] = len;
		out[len++] = '/';
		memcpy(out + len, path + from, part);
		len += part;
	}
	if (len == 0) {
		out[len++] = '/';
	}
	out[len] = '\0';
	free(starts);
	return out;
}
