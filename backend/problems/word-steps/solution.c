#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

/* Without a hash set in C, the list is sorted and searched by halves. */
static int by_text(const void *a, const void *b) {
	return strcmp(*(const char *const *)a, *(const char *const *)b);
}

struct search {
	const char **sorted;
	size_t count, *queue, tail;
	int64_t *moves;
};

/* Queues every unvisited word one letter away from word. */
static void spread(struct search *s, const char *word, int64_t moves) {
	size_t len = strlen(word);
	char *step = malloc(len + 1);
	if (step == NULL) {
		abort();
	}
	memcpy(step, word, len + 1);
	for (size_t i = 0; i < len; i++) {
		for (char ch = 'a'; ch <= 'z'; ch++) {
			step[i] = ch;
			const char *key = step;
			const char **hit = bsearch(&key, s->sorted, s->count, sizeof *s->sorted, by_text);
			if (hit != NULL && s->moves[hit - s->sorted] < 0) {
				s->moves[hit - s->sorted] = moves;
				s->queue[s->tail++] = (size_t)(hit - s->sorted);
			}
		}
		step[i] = word[i];
	}
	free(step);
}

int64_t fewest_moves(const char *start, const char *goal, const char *const *words, size_t words_len) {
	if (strcmp(start, goal) == 0) {
		return 0;
	}
	struct search s = {malloc((words_len + 1) * sizeof(char *)), 0, malloc((words_len + 1) * sizeof(size_t)), 0,
					   malloc((words_len + 1) * sizeof(int64_t))};
	if (s.sorted == NULL || s.queue == NULL || s.moves == NULL) {
		abort();
	}
	for (size_t i = 0; i < words_len; i++) {
		s.sorted[i] = words[i];
	}
	qsort(s.sorted, words_len, sizeof *s.sorted, by_text);
	for (size_t i = 0; i < words_len; i++) {
		if (s.count == 0 || strcmp(s.sorted[s.count - 1], s.sorted[i]) != 0) {
			s.sorted[s.count++] = s.sorted[i];
		}
	}
	for (size_t i = 0; i < s.count; i++) {
		s.moves[i] = strcmp(s.sorted[i], start) == 0 ? 0 : -1;
	}
	int64_t found = -1;
	spread(&s, start, 1);
	for (size_t head = 0; head < s.tail && found < 0; head++) {
		size_t i = s.queue[head];
		if (strcmp(s.sorted[i], goal) == 0) {
			found = s.moves[i];
		} else {
			spread(&s, s.sorted[i], s.moves[i] + 1);
		}
	}
	free(s.sorted);
	free(s.queue);
	free(s.moves);
	return found;
}
