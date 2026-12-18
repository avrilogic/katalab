#include <stdio.h>

struct item {
	long price;
	long count;
};

long total(const struct item *items, long n);

int main(void) {
	struct item a[] = {{5, 2}, {3, 1}, {10, 4}};
	struct item b[] = {{100, 0}};
	struct item c[] = {{-2, 3}, {4, 5}};
	struct {
		const struct item *items;
		long n, want;
		const char *shown;
	} cases[] = {{a, 3, 53, "{5, 2}, {3, 1}, {10, 4}"}, {b, 1, 0, "{100, 0}"}, {c, 2, 14, "{-2, 3}, {4, 5}"}, {a, 0, 0, "none"}};
	for (int i = 0; i < 4; i++) {
		long got = total(cases[i].items, cases[i].n);
		printf("total(%s) = %ld", cases[i].shown, got);
		if (got != cases[i].want) {
			printf(", expected %ld\n", cases[i].want);
			return 1;
		}
		puts("");
	}
	return 0;
}
