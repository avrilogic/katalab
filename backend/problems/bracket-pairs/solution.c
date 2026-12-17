#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

struct sheet {
	size_t n, count, cap;
	char *chars;
	char **out;
};

static void extend(struct sheet *s, size_t opened, size_t closed) {
	if (closed == s->n) {
		if (s->count == s->cap) {
			s->cap = 2 * s->cap + 1;
			s->out = realloc(s->out, s->cap * sizeof *s->out);
			if (s->out == NULL) {
				abort();
			}
		}
		char *str = malloc(2 * s->n + 1);
		if (str == NULL) {
			abort();
		}
		memcpy(str, s->chars, 2 * s->n + 1);
		s->out[s->count++] = str;
		return;
	}
	if (opened < s->n) {
		s->chars[opened + closed] = '(';
		extend(s, opened + 1, closed);
	}
	if (closed < opened) {
		s->chars[opened + closed] = ')';
		extend(s, opened, closed + 1);
	}
}

char **nested_strings(int64_t n, size_t *out_len) {
	struct sheet s = {(size_t)n, 0, 0, calloc(2 * (size_t)n + 1, 1), NULL};
	if (s.chars == NULL) {
		abort();
	}
	extend(&s, 0, 0);
	free(s.chars);
	*out_len = s.count;
	return s.out;
}
